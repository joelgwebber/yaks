//! Memoized view-model reads (yaks-bc30): the visible row list and the wrapped
//! detail lines are rebuilt only when an input they read has changed, not on
//! every `App::rows()` / `App::detail_dlines()` call (a keypress asks a dozen
//! times; each rebuild costs 1.5–3.5 ms on a 450-yak farm, see yaks-48d6).
//!
//! # Staleness rule
//!
//! Each cache stores the inputs its value was built from (its *key*) and is
//! used only while the live inputs still equal the key. Most inputs are small
//! `App` fields compared directly (view, live filter, collapsed set, family
//! scope, starred set, detail width, edit slot, the clock's minute), so no
//! mutation point can forget to invalidate them. The two big inputs, the farm
//! tasks (`App::all`) and the sheds snapshot, are compared by a generation
//! counter, `App::data_gen`: **anything that replaces `all` or
//! `sheds.snapshot` must call [`App::touch`]**. Under `cfg(test)` every cache
//! hit is checked against a fresh build, so a missed `touch` fails a test
//! instead of showing stale output.
//!
//! Neither cache holds a borrow: a cached row names its yak by [`Loc`] (an
//! index), so `App::rows` can hand out `Row<'_>` borrowing `self` as before.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::*;

/// Where a cached row's item lives: a yak's index in this farm's tasks, a
/// document's index in `App.doks.entries`, a shed's index in the sheds
/// snapshot, or a starred place's index in `App.working_set`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Loc {
    Home(usize),
    Doc(usize),
    Shed(usize),
    Star(usize),
    Header(&'static str),
    Dir(&'static str),
}

/// A `tree::Row` with its `Item` replaced by a [`Loc`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct CachedRow {
    pub loc: Loc,
    pub depth: u16,
    pub ghost: bool,
    pub matched: bool,
    pub has_children: bool,
    pub collapsed: bool,
    pub hidden: usize,
}

/// Everything `App::build_rows` reads.
pub(super) struct RowsKey {
    data_gen: u64,
    view_key: String,
    lens: crate::lens::Lens,
    limit: Option<usize>,
    filter: FilterSpec,
    query: Option<String>,
    /// Whether the query narrows the rows ([`App::narrows`]).
    narrowed: bool,
    collapsed: HashSet<String>,
    family_scope: HashMap<String, view::FamilyScope>,
    working_set: Vec<String>,
}

impl RowsKey {
    pub(super) fn of(app: &App) -> RowsKey {
        RowsKey::of_view(app, app.active_view(), &app.filter)
    }

    /// The inputs of view `v`'s rows under `filter` (the live filter for the
    /// active view, else `v`'s own spec: [`App::filter_of`]).
    pub(super) fn of_view(app: &App, v: &view::View, filter: &FilterSpec) -> RowsKey {
        RowsKey {
            data_gen: app.data_gen,
            view_key: v.key.clone(),
            lens: v.lens.clone(),
            limit: v.limit,
            filter: filter.clone(),
            query: app.query.clone(),
            narrowed: app.narrows(v),
            collapsed: app.collapsed.clone(),
            family_scope: app.family_scope.clone(),
            working_set: app.working_set.clone(),
        }
    }

    /// `self == RowsKey::of(app)` without cloning the live inputs.
    pub(super) fn is_current(&self, app: &App, v: &view::View, filter: &FilterSpec) -> bool {
        self.data_gen == app.data_gen
            && self.view_key == v.key
            && self.lens == v.lens
            && self.limit == v.limit
            && self.filter == *filter
            && self.query == app.query
            && self.narrowed == app.narrows(v)
            && self.collapsed == app.collapsed
            && self.family_scope == app.family_scope
            && self.working_set == app.working_set
    }
}

pub(super) struct RowsCache {
    pub key: RowsKey,
    pub rows: Rc<Vec<CachedRow>>,
    /// The key and meta column widths of the view's rows, measured before
    /// anything is collapsed ([`super::row::widths`]).
    pub widths: (usize, usize),
}

/// A tab's memoized count, by view key: one entry per view, each valid while
/// the inputs of that view's rows are unchanged ([`RowsKey`]).
pub(super) type CountCache = HashMap<String, (RowsKey, usize)>;

/// A view's memoized keys, by view key (yaks-abdc): the [`tree::Key`] of every
/// row it lists but its ghosts, valid while the inputs of its rows are
/// unchanged ([`RowsKey`]). Asked per tab on every frame while a pane is open,
/// to dim the views that do not hold the pane's subject.
pub(super) type HeldCache = HashMap<String, (RowsKey, Rc<HashSet<tree::Key>>)>;

/// Everything `App::build_dlines` reads besides the rows key: which yak is
/// selected, the layout width, the in-place editor's slot and the clock.
#[derive(PartialEq)]
pub(super) struct DlinesKey {
    pub data_gen: u64,
    pub loc: Loc,
    pub width: usize,
    pub slot: Option<detail::EditSlot>,
    /// Inline images: the cell size and tallest image that sized the layout
    /// (`None` when off), so a resize or a new picker rebuilds it.
    pub images: Option<((u16, u16), u16)>,
    /// Relative dates ("5m ago") are good to the minute.
    pub minute: i64,
}

pub(super) struct DlinesCache {
    pub key: DlinesKey,
    pub lines: Rc<Vec<detail::DLine>>,
}

/// What [`AttachView::rows`] reads besides the viewer's own text: the pane
/// width, the farm's yak ids (which links are known), and the inline-image
/// layout. The text itself is not in the key: the cache lives on the
/// [`AttachView`] and is dropped when its text changes
/// ([`AttachView::set_text`]).
#[derive(PartialEq)]
pub(super) struct ViewerRowsKey {
    pub data_gen: u64,
    pub width: u16,
    pub images: Option<((u16, u16), u16)>,
    /// Relative dates in a note's header ("5m ago") are good to the minute.
    pub minute: i64,
}

/// A text viewer's wrapped rows, built once per [`ViewerRowsKey`] (yaks-760a):
/// a big source's text is 11k rows and 50 ms to render, and a
/// keypress asked for them three times.
pub(crate) struct ViewerRows {
    pub(super) key: ViewerRowsKey,
    pub(super) rows: Rc<Vec<detail::DLine>>,
}

#[cfg(test)]
thread_local! {
    /// How many times a text viewer's rows were actually built on this thread
    /// (cache misses), so tests can pin the rebuild count of a keypress.
    pub(crate) static VIEWER_ROWS_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl App {
    /// The memoized rows of text viewer `v` at `width` ([`AttachView::rows`]
    /// behind a cache, see [`ViewerRows`]). Under `cfg(test)` every hit is
    /// checked against a fresh build.
    pub(crate) fn viewer_rows(
        &self,
        v: &handlers::AttachView,
        width: u16,
    ) -> Rc<Vec<detail::DLine>> {
        let width = width.max(1);
        let key = ViewerRowsKey {
            data_gen: self.data_gen,
            width,
            images: self.image_key(),
            minute: self.clock.minute(),
        };
        let build = || {
            // A neighbour's document is laid out in its farm: its links name
            // its yaks, files and checkout, and its pictures are its own.
            let home = v.foreign.as_ref().and_then(|f| self.neighbor_home(f).ok());
            let theirs = home.as_ref().map(|h| self.farms.yak_ids(&h.farm));
            let known: HashSet<&str> = match &theirs {
                Some(ids) => ids.iter().map(String::as_str).collect(),
                None => self.all.iter().map(|t| t.id.as_str()).collect(),
            };
            let space = super::follow::LazySpace::in_home(self, home.as_ref());
            let resolve = |l| space.resolve(l);
            let env = self.image_env(&resolve).map(|e| match &home {
                Some(h) => detail::ImageEnv { root: &h.farm, ..e },
                None => e,
            });
            // Its link-typed fields would be titled from this farm's doks.
            let farm = self.farm.as_ref().filter(|_| home.is_none());
            v.rows(width, &known, env.as_ref(), &self.clock, farm)
        };
        if let Some(c) = &*v.rows_cache.borrow() {
            if c.key == key {
                #[cfg(test)]
                assert_eq!(*c.rows, build(), "stale viewer rows cache");
                return c.rows.clone();
            }
        }
        #[cfg(test)]
        VIEWER_ROWS_CALLS.with(|c| c.set(c.get() + 1));
        let rows = Rc::new(build());
        *v.rows_cache.borrow_mut() = Some(ViewerRows {
            key,
            rows: rows.clone(),
        });
        rows
    }

    /// Record that `all`, the doks entries (or the sheds snapshot) were replaced, so the memoized
    /// rows and detail lines are rebuilt. See the module docs.
    pub(crate) fn touch(&mut self) {
        self.data_gen += 1;
    }

    /// Index of `item` in `all`, the doks entries or the sheds: the inverse of
    /// [`App::resolve_item`]. It must be borrowed from one of them.
    pub(super) fn locate(&self, item: tree::Item<'_>) -> Loc {
        fn within<T>(base: &[T], x: &T) -> Option<usize> {
            let size = std::mem::size_of::<T>();
            let (addr, start) = (x as *const T as usize, base.as_ptr() as usize);
            (addr >= start && addr < start + base.len() * size).then(|| (addr - start) / size)
        }
        match item {
            tree::Item::Yak(t) => match within(&self.all, t) {
                Some(i) => Loc::Home(i),
                None => unreachable!("row task {} is not a task of this farm", t.id),
            },
            tree::Item::Doc(e) => {
                match within(self.doks.entries.as_deref().unwrap_or_default(), e) {
                    Some(i) => Loc::Doc(i),
                    None => unreachable!("row document {} is not a dok entry", e.path),
                }
            }
            tree::Item::Shed(s) => {
                let sheds = self.sheds.snapshot.as_ref().map_or(&[][..], |n| n.sheds());
                match within(sheds, s) {
                    Some(i) => Loc::Shed(i),
                    None => unreachable!("row shed {} is not in the snapshot", s.name),
                }
            }
            tree::Item::Place(d) => match self.working_set.iter().position(|s| s == d) {
                Some(i) => Loc::Star(i),
                None => unreachable!("row place {d} is not starred"),
            },
            tree::Item::Header(label) => Loc::Header(label),
            tree::Item::Dir(path) => Loc::Dir(path),
        }
    }

    /// The item at `loc`: the inverse of [`App::locate`].
    pub(super) fn resolve_item(&self, loc: Loc) -> tree::Item<'_> {
        match loc {
            Loc::Home(i) => tree::Item::Yak(&self.all[i]),
            Loc::Doc(i) => tree::Item::Doc(&self.doks.entries.as_deref().unwrap_or_default()[i]),
            Loc::Shed(i) => {
                let snap = self.sheds.snapshot.as_ref();
                tree::Item::Shed(&snap.expect("a shed row has a snapshot").sheds()[i])
            }
            Loc::Star(i) => tree::Item::Place(&self.working_set[i]),
            Loc::Header(label) => tree::Item::Header(label),
            Loc::Dir(path) => tree::Item::Dir(path),
        }
    }

    /// The memoized visible rows (see the module docs).
    pub(super) fn cached_rows(&self) -> Rc<Vec<CachedRow>> {
        self.cached_rows_and_widths().0
    }

    /// The list's key and meta column widths: fixed per view, from all of
    /// its rows (collapsed ones too), so they never move while it scrolls.
    pub(crate) fn column_widths(&self) -> (usize, usize) {
        self.cached_rows_and_widths().1
    }

    fn cached_rows_and_widths(&self) -> (Rc<Vec<CachedRow>>, (usize, usize)) {
        if let Some(c) = &*self.rows_cache.borrow() {
            if c.key.is_current(self, self.active_view(), &self.filter) {
                #[cfg(test)]
                assert_eq!(*c.rows, self.build_cached_rows().0, "stale rows cache");
                return (c.rows.clone(), c.widths);
            }
        }
        #[cfg(test)]
        viewmodel::ROWS_CALLS.with(|c| c.set(c.get() + 1));
        let (rows, widths) = self.build_cached_rows();
        let rows = Rc::new(rows);
        *self.rows_cache.borrow_mut() = Some(RowsCache {
            key: RowsKey::of(self),
            rows: rows.clone(),
            widths,
        });
        (rows, widths)
    }

    /// A view's tab count ([`App::count_rows`]) behind a per-view cache: every
    /// pinned tab asks on every frame, and each count is a full row build.
    /// Under `cfg(test)` every hit is checked against a fresh count.
    pub(super) fn cached_count(&self, v: &view::View) -> usize {
        let filter = self.filter_of(v);
        if let Some((key, n)) = self.count_cache.borrow().get(&v.key) {
            if key.is_current(self, v, filter) {
                #[cfg(test)]
                assert_eq!(*n, self.count_rows(v), "stale count cache for {}", v.key);
                return *n;
            }
        }
        let n = self.count_rows(v);
        self.count_cache
            .borrow_mut()
            .insert(v.key.clone(), (RowsKey::of_view(self, v, filter), n));
        n
    }

    /// Whether view `v` lists `key` (a ghost, dimmed context, is not a
    /// listing): the test behind the tab strip's dimming and `}`/`{` with a
    /// pane open. Collapsed rows count, as in a tab's count.
    pub(super) fn view_holds(&self, v: &view::View, key: &tree::Key) -> bool {
        self.held_keys(v).contains(key)
    }

    /// The keys of view `v`'s rows ([`HeldCache`]). Under `cfg(test)` every
    /// hit is checked against a fresh build.
    fn held_keys(&self, v: &view::View) -> Rc<HashSet<tree::Key>> {
        let filter = self.filter_of(v);
        if let Some((key, set)) = self.held_cache.borrow().get(&v.key) {
            if key.is_current(self, v, filter) {
                #[cfg(test)]
                assert_eq!(
                    **set,
                    self.build_held_keys(v),
                    "stale held keys for {}",
                    v.key
                );
                return set.clone();
            }
        }
        let set = Rc::new(self.build_held_keys(v));
        self.held_cache.borrow_mut().insert(
            v.key.clone(),
            (RowsKey::of_view(self, v, filter), set.clone()),
        );
        set
    }

    fn build_held_keys(&self, v: &view::View) -> HashSet<tree::Key> {
        self.view_rows(v, self.filter_of(v), self.narrows(v))
            .iter()
            .filter(|r| !r.ghost && !matches!(r.item, tree::Item::Header(_)))
            .map(|r| r.item.key())
            .collect()
    }

    fn build_cached_rows(&self) -> (Vec<CachedRow>, (usize, usize)) {
        let v = self.active_view();
        let all = self.view_rows(v, &self.filter, self.narrowed);
        let form = super::row::key_form(v.lens.arrange.is_tree());
        let widths = super::row::widths(self, &all, form, crate::columns::KEY_W);
        let rows = tree::apply_collapse(all, &self.collapsed)
            .into_iter()
            .map(|r| CachedRow {
                loc: self.locate(r.item),
                depth: r.depth,
                ghost: r.ghost,
                matched: r.matched,
                has_children: r.has_children,
                collapsed: r.collapsed,
                hidden: r.hidden,
            })
            .collect();
        (rows, widths)
    }
}

#[cfg(test)]
thread_local! {
    /// How many times the detail lines were actually built on this thread
    /// (cache misses), so tests can pin the rebuild count of a keypress.
    pub(crate) static DLINES_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Per-keystroke cost at farm scale (yaks-6a05). Run it with
/// `cargo test --release -p yaks keystroke_bench -- --ignored --nocapture`.
#[cfg(test)]
mod bench {
    use super::*;
    use crate::tui::test_support::{draw, key};
    use std::time::Instant;

    const N: usize = 800;

    /// ~`N` yaks: a forest with a few levels, mixed statuses, tags, deps and
    /// a body each, like a real farm.
    fn farm() -> Vec<Task> {
        let statuses = [
            Status::Hairy,
            Status::Hairy,
            Status::Shaving,
            Status::Shorn,
            Status::Shorn,
            Status::Shorn,
            Status::Shorn,
            Status::Dead,
        ];
        (0..N)
            .map(|i| {
                let parent = (i % 5 != 0).then(|| format!("y-{:04}", i / 5));
                let mut t = crate::tui::test_support::task(
                    &format!("y-{i:04}"),
                    &format!("Yak number {i} about widget {} and more words", i % 37),
                    statuses[i % statuses.len()],
                    (i % 4) as u8 + 1,
                    parent.as_deref(),
                );
                t.tags = vec![format!("t{}", i % 7), "perf".into()];
                if i % 9 == 0 && i > 0 {
                    t.depends_on = vec![format!("y-{:04}", i - 1)];
                }
                t.created = Some(format!("2026-11-{:02}T10:{:02}:00Z", i % 28 + 1, i % 60));
                t.body = format!("Body of yak {i}.\n\n- one\n- two\n\nSee y-0001.\n");
                t
            })
            .collect()
    }

    fn time(label: &str, app: &mut App, keys: &[char]) {
        let mut ms: Vec<f64> = Vec::new();
        let (mut key_ms, mut draw_ms) = (0.0, 0.0);
        for &c in keys {
            let t0 = Instant::now();
            handle_key(app, key(c));
            let t1 = Instant::now();
            draw(app, 200, 100);
            let t2 = Instant::now();
            key_ms += (t1 - t0).as_secs_f64() * 1e3;
            draw_ms += (t2 - t1).as_secs_f64() * 1e3;
            ms.push((t2 - t0).as_secs_f64() * 1e3);
        }
        let n = keys.len() as f64;
        println!(
            "  handle_key {:.2} ms, render {:.2} ms (mean)",
            key_ms / n,
            draw_ms / n
        );
        ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mean = ms.iter().sum::<f64>() / ms.len() as f64;
        println!(
            "{label:<28} n={:<3} mean {mean:6.2} ms  median {:6.2}  max {:6.2}",
            ms.len(),
            ms[ms.len() / 2],
            ms[ms.len() - 1]
        );
    }

    #[test]
    #[ignore = "timing, not correctness"]
    fn keystroke_bench() {
        let mut app = App::new(farm());
        let t0 = Instant::now();
        draw(&app, 200, 100);
        println!(
            "first frame (Hairy)          {:.2} ms",
            t0.elapsed().as_secs_f64() * 1e3
        );
        time("Hairy tab: j", &mut app, &['j'; 60]);
        let all = app
            .views
            .iter()
            .position(|v| v.key == view::ALL_KEY)
            .unwrap();
        app.set_view(all);
        time("All tab: j", &mut app, &['j'; 60]);
        time(
            "All tab: /, then typing",
            &mut app,
            &['/', 'w', 'i', 'd', 'g', 'e', 't', ' ', '1', '2'],
        );
        handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        time("All tab: Enter (detail)", &mut app, &['\n']);
        // The tab strip asks every tab whether it holds the pane's subject on
        // every frame while the pane is open (yaks-abdc).
        time("pane open: j (detail line)", &mut app, &['j'; 60]);
        time("pane open: } then {", &mut app, &['}', '{', '}', '{']);
    }
}
