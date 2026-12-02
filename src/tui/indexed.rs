//! The derived index inside the TUI (yaks-fe9b, yaks-7183; the index itself is
//! `crate::index`, yaks-9bcd).
//!
//! It does two jobs, as it does for the commands:
//!
//! - **Order.** The All list is every kind, newest first by the index's
//!   modified time ([`App::modified_at`]), the time `list --sort modified`
//!   prints. Until the index has answered (or when it cannot: an unwritable
//!   cache, `YAKS_NO_INDEX=1`, no git) there are no times and All keeps its
//!   fallback order, silently: the yaks by id, then the documents.
//! - **Narrowing.** `/` asks the index which files can match the text of the
//!   query ([`App::index_skips`]) so that only they are evaluated. As in the
//!   commands, the index only narrows: what stays is decided by the same
//!   evaluator a scan runs ([`tree::query_matches`]), so the answer is the
//!   scan's.
//!
//! Building or refreshing the index can take seconds (a cold build reads the
//! farm and its whole history), so it runs on a thread, as the Sheds scan
//! does: [`App::request_index_refresh`] starts it (on every reload: a change
//! to the farm is a change to the index) and [`App::settle_index`] collects it
//! on the event loop's tick. While a refresh runs the index is out on that
//! thread: nothing narrows then, so a file changed since the last refresh is
//! never hidden by a stale index; the times of the last refresh keep ordering
//! All, and a path they do not know sorts as newest.

use super::*;
use crate::index::{self, Index};
use std::collections::HashMap;
use std::sync::mpsc::TryRecvError;

type Refresh = Option<(Index, HashMap<String, i64>)>;

/// The index's state in the app.
#[derive(Default)]
pub(crate) struct IndexTab {
    /// Whether to build an index at all (the TUI has a farm to read); `false`
    /// for the read-only and test constructors, so a test never writes the
    /// user's cache. A test that wants one sets it and [`IndexTab::dir`].
    pub scan: bool,
    /// Where the index lives, when not the per-user cache (tests).
    pub dir: Option<PathBuf>,
    /// The modified time of every indexed file, by farm-relative path, as of
    /// the last refresh that worked.
    times: Option<HashMap<String, i64>>,
    /// The index, while no refresh holds it.
    idle: Option<Index>,
    in_flight: Option<Receiver<Refresh>>,
    /// A reload came while a refresh ran: run another when it is done.
    queued: bool,
    /// The files the index names for a query's text, by query: `None` when
    /// the query has no text to narrow by. Dropped with every refresh.
    narrows: RefCell<HashMap<String, Option<Rc<HashSet<String>>>>>,
    /// The answers of [`App::matches_query`] for the latest query.
    seen: RefCell<Seen>,
}

/// Whether each file matched `query`, as of data generation `gen_of`
/// ([`App::touch`] bumps it whenever what a row is made of is replaced).
#[derive(Default)]
struct Seen {
    gen_of: u64,
    query: String,
    answers: HashMap<String, bool>,
}

impl IndexTab {
    /// Whether an index has answered: All is ordered by modified time.
    #[cfg(test)]
    pub(crate) fn has_times(&self) -> bool {
        self.times.is_some()
    }
}

/// The farm-relative path of the file a row is: a yak's, a document's. A shed
/// or a place is no indexed file.
fn path_of(item: tree::Item<'_>) -> Option<String> {
    match item {
        tree::Item::Yak(t) => Some(crate::query::yak_path(&t.id)),
        tree::Item::Doc(e) => Some(e.path.clone()),
        tree::Item::Shed(_) | tree::Item::Place(_) | tree::Item::Header(_) | tree::Item::Dir(_) => {
            None
        }
    }
}

impl App {
    /// Bring the index up to date in the background (a no-op without a farm,
    /// and for a constructor that does not index). One refresh runs at a
    /// time; one asked for meanwhile follows it.
    pub(crate) fn request_index_refresh(&mut self) {
        let (true, Some(farm)) = (self.index.scan, self.farm.as_ref()) else {
            return;
        };
        if self.index.in_flight.is_some() {
            self.index.queued = true;
            return;
        }
        let root = farm.root().to_path_buf();
        let dir = self.index.dir.clone();
        let idle = self.index.idle.take();
        self.index.narrows.borrow_mut().clear();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(index::lookup::refreshed(&root, dir.as_deref(), idle));
        });
        self.index.in_flight = Some(rx);
    }

    /// Pick up a finished refresh. Cheap; the event loop calls it every tick.
    /// `block` waits for a running one (toque's `settle`, so a headless frame
    /// shows the settled state).
    pub(crate) fn settle_index(&mut self, block: bool) {
        let Some(rx) = &self.index.in_flight else {
            return;
        };
        let got = if block {
            Some(rx.recv().unwrap_or(None))
        } else {
            match rx.try_recv() {
                Ok(r) => Some(r),
                Err(TryRecvError::Empty) => None,
                // The thread died (a panic): no index, as when it fails.
                Err(TryRecvError::Disconnected) => Some(None),
            }
        };
        let Some(refreshed) = got else {
            return;
        };
        self.index.in_flight = None;
        // The new times may reorder the list: the cursor stays on its row.
        let was = self.selected_row().map(|i| i.key());
        match refreshed {
            Some((i, times)) => {
                self.index.idle = Some(i);
                self.index.times = Some(times);
            }
            None => {
                self.index.idle = None;
                self.index.times = None;
            }
        }
        self.index.narrows.borrow_mut().clear();
        self.touch();
        let at = was.and_then(|k| self.rows().iter().position(|r| r.item.key() == k));
        match at {
            Some(i) => self.cursor = i,
            None => self.clamp_cursor(),
        }
        if std::mem::take(&mut self.index.queued) {
            self.request_index_refresh();
        }
    }

    /// The modified time of the file `item` is, in seconds; `None` when no
    /// index has answered or the item is no file. A file the index has not
    /// seen (created since its refresh) is the newest there is.
    pub(crate) fn modified_at(&self, item: tree::Item<'_>) -> Option<i64> {
        self.modified_at_path(&path_of(item)?)
    }

    /// [`App::modified_at`] of the farm file at `path` (farm-relative).
    pub(crate) fn modified_at_path(&self, path: &str) -> Option<i64> {
        let times = self.index.times.as_ref()?;
        Some(times.get(path).copied().unwrap_or(i64::MAX))
    }

    /// Whether the index rules `item` out for query `q`: it holds the file and
    /// the files that can match `q`'s text do not include it. `false` (read
    /// it and decide) with no index at hand, no text in the query to narrow
    /// by, or a file the index does not hold.
    pub(crate) fn index_skips(&self, q: &str, item: tree::Item<'_>) -> bool {
        let (Some(index), Some(times)) = (&self.index.idle, &self.index.times) else {
            return false;
        };
        let Some(path) = path_of(item) else {
            return false;
        };
        if !times.contains_key(&path) {
            return false;
        }
        let mut narrows = self.index.narrows.borrow_mut();
        if !narrows.contains_key(q) {
            // A person types a few queries between refreshes; bound it anyway.
            if narrows.len() >= 16 {
                narrows.clear();
            }
            let node = crate::query::text(q, true);
            let found = node
                .text()
                .and_then(|text| index.candidates(text).ok().flatten())
                .map(Rc::new);
            narrows.insert(q.to_string(), found);
        }
        narrows[q].as_ref().is_some_and(|c| !c.contains(&path))
    }

    /// [`tree::query_matches`] with the index's narrowing in front, and the
    /// answers kept for the latest query.
    pub(crate) fn matches_query(&self, item: tree::Item<'_>, q: &str) -> bool {
        // A frame asks the same question of the same row several times (each
        // tab's count, then the rows), so the answers to the latest query are
        // kept, as long as the data is the one they were given for.
        let Some(path) = path_of(item) else {
            return tree::query_matches(item, q);
        };
        {
            let seen = self.index.seen.borrow();
            if seen.gen_of == self.data_gen && seen.query == q {
                if let Some(&hit) = seen.answers.get(&path) {
                    return hit;
                }
            }
        }
        let hit = !self.index_skips(q, item) && tree::query_matches(item, q);
        let mut seen = self.index.seen.borrow_mut();
        if seen.gen_of != self.data_gen || seen.query != q {
            *seen = Seen {
                gen_of: self.data_gen,
                query: q.to_string(),
                answers: HashMap::new(),
            };
        }
        seen.answers.insert(path, hit);
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::test_support::*;
    use std::time::{Duration, SystemTime};
    use toque::HeadlessApp;

    fn at(root: &Path, rel: &str, secs_ago: u64) {
        let f = std::fs::File::options()
            .write(true)
            .open(root.join(rel))
            .unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(secs_ago))
            .unwrap();
    }

    /// A live app on a farm of two yaks and a dok, the dok modified between
    /// them (the farm is no git repository, so the index dates a file by its
    /// own time), with an index of its own in the project's directory.
    fn app_with_index() -> (PathBuf, App) {
        let (proj, farm) = temp_farm(&[
            task("yak-0001", "Older yak", Status::Hairy, 3, None),
            task("yak-0002", "Newer yak", Status::Hairy, 3, None),
        ]);
        let root = farm.root().to_path_buf();
        std::fs::create_dir_all(root.join("doks")).unwrap();
        std::fs::write(
            root.join("doks/middle.md"),
            "---\ntype: note\ntitle: Middle dok\n---\n\nThe middle one.\n",
        )
        .unwrap();
        at(&root, "yak/yaks/00/yak-0001.md", 3000);
        at(&root, "doks/middle.md", 2000);
        at(&root, "yak/yaks/00/yak-0002.md", 1000);
        let mut app = App::with_farm(farm).unwrap();
        app.index.dir = Some(proj.join("cache"));
        app.index.scan = true;
        let all = app
            .views
            .iter()
            .position(|v| v.key == view::ALL_KEY)
            .unwrap();
        app.set_view(all);
        (proj, app)
    }

    fn labels(app: &App) -> Vec<String> {
        app.rows()
            .iter()
            .map(|r| match r.item {
                tree::Item::Yak(t) => t.id.clone(),
                tree::Item::Doc(e) => e.path.clone(),
                _ => unreachable!(),
            })
            .collect()
    }

    /// yaks-7183: All is every kind, newest first by the index's modified time
    /// (yaks first and the documents after only without it).
    #[test]
    fn all_mixes_every_kind_newest_first_once_the_index_answers() {
        let (proj, mut app) = app_with_index();
        // Before it has answered there are no times: the yaks in their
        // loaded order (by id), then the documents.
        assert_eq!(
            labels(&app),
            ["yak-0001", "yak-0002", "doks/middle.md"],
            "the fallback order"
        );
        app.request_index_refresh();
        assert!(app.index.in_flight.is_some(), "built off the UI thread");
        HeadlessApp::settle(&mut app);
        assert_eq!(
            labels(&app),
            ["yak-0002", "doks/middle.md", "yak-0001"],
            "by modified time"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    /// yaks-1b9e: the `#` picker breaks a tie by recency, after rank and
    /// priority: equal yaks list newest first once the index has answered
    /// (by id before it), and an attachment is as new as its owner.
    #[test]
    fn the_goto_picker_breaks_ties_by_modified_time() {
        let (proj, mut app) = app_with_index();
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        for id in ["yak-0001", "yak-0002"] {
            let dir = crate::store::artifact_dir(&root, id);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("shot.txt"), "x").unwrap();
        }
        let picked = |app: &mut App, query: &str| -> Vec<String> {
            app.open_goto_picker();
            let Overlay::Fuzzy(fp) = &app.overlay else {
                panic!("the picker")
            };
            fp.query.borrow_mut().lines = Lines::from(query);
            let rows = crate::tui::fuzzy::candidates(app, fp)
                .iter()
                .filter(|c| c.kind != crate::tui::fuzzy::PickKind::Directory)
                .map(|c| c.key.to_string())
                .collect();
            app.overlay = Overlay::None;
            rows
        };
        let before = picked(&mut app, "yak-000");
        assert_eq!(before[..2], ["yak-0001", "yak-0002"], "by id without times");
        app.request_index_refresh();
        HeadlessApp::settle(&mut app);
        let after = picked(&mut app, "yak-000");
        assert_eq!(after[..2], ["yak-0002", "yak-0001"], "newest first");
        let files = picked(&mut app, "shot");
        assert_eq!(
            files,
            ["yak-0002/shot.txt", "yak-0001/shot.txt"],
            "an attachment takes its owner's time"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    /// The cursor stays on its row when the times reorder the list.
    #[test]
    fn the_cursor_stays_on_its_row_when_the_index_reorders_all() {
        let (proj, mut app) = app_with_index();
        app.cursor = 2; // the document, last in the fallback order
        assert_eq!(app.selected_doc().unwrap().path, "doks/middle.md");
        app.request_index_refresh();
        HeadlessApp::settle(&mut app);
        assert_eq!(app.cursor, 1);
        assert_eq!(app.selected_doc().unwrap().path, "doks/middle.md");
        let _ = std::fs::remove_dir_all(proj);
    }

    /// `YAKS_NO_INDEX` and a refresh that fails are the fallback order.
    #[test]
    fn a_refresh_that_fails_leaves_the_fallback_order() {
        let (proj, mut app) = app_with_index();
        // The cache directory is a file: the index cannot be created.
        std::fs::write(proj.join("cache"), "x").unwrap();
        app.request_index_refresh();
        HeadlessApp::settle(&mut app);
        assert!(!app.index.has_times());
        assert_eq!(labels(&app), ["yak-0001", "yak-0002", "doks/middle.md"]);
        let _ = std::fs::remove_dir_all(proj);
    }

    /// `/` narrows through the index and answers what a scan answers, for
    /// text, a phrase, a prefix, a scope and a negation; a file the index has
    /// not seen is never skipped.
    #[test]
    fn slash_through_the_index_is_the_scans_answer() {
        let (proj, mut app) = app_with_index();
        let queries = [
            "middle",
            "mid",
            "\"middle one\"",
            "yak",
            "newer",
            "yak -older",
            "tag:none",
            "kind:dok",
            "status:hairy older",
            "zzz",
        ];
        let scan: Vec<Vec<String>> = queries
            .iter()
            .map(|q| {
                app.query = Some(q.to_string());
                labels(&app)
            })
            .collect();
        app.request_index_refresh();
        HeadlessApp::settle(&mut app);
        assert!(app.index.has_times());
        for (q, want) in queries.iter().zip(&scan) {
            app.query = Some(q.to_string());
            let mut got = labels(&app);
            let mut want = want.clone();
            got.sort();
            want.sort();
            assert_eq!(got, want, "/{q}");
        }
        // The index really narrowed: it holds the files and rules one out.
        let doc = app.doks.entries.as_ref().unwrap()[0].clone();
        assert!(app.index_skips("newer", tree::Item::Doc(&doc)));
        assert!(!app.index_skips("middle", tree::Item::Doc(&doc)));
        // A document written after the refresh is not in the index: not skipped.
        let mut fresh = doc.clone();
        fresh.path = "doks/fresh.md".into();
        assert!(!app.index_skips("newer", tree::Item::Doc(&fresh)));
        let _ = std::fs::remove_dir_all(proj);
    }
}
