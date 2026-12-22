//! The Doks tab (yaks-ebb2): the farm's doks, saved sources and session notes,
//! one flat list (doks from `doks/` and each `<herd>/doks/`, then `sources/`,
//! then `sessions/`, yaks-85a6), each group sorted by path, with title, kind
//! and tags. Enter opens one in the text viewer ([`App::read_farm_doc`]): a
//! dok's or session note's frontmatter as field rows above its rendered body,
//! a source's file (its provenance, then its text).
//!
//! The data is the CLI's: [`doks::load_all`], [`sources::list`] and
//! [`sessions::load_all`]. It is
//! read when the tab is shown and again on every farm reload, so an edit
//! made elsewhere appears as soon as the watcher sees it.
//!
//! The tab is a built-in view (`view::doks_view`) whose rows are documents
//! ([`tree::Item::Doc`], from [`App::build_rows`]): the list's own cursor,
//! rendering and key dispatch serve it, and its keys are the `Doc` bindings of
//! `keymap`. Yak keys find no yak there and do nothing. `/` is the yak tabs'
//! inline search: it edits the global query, which the shared row builder
//! matches against a document's title, path, kind and tags and its text.
//! The rows are a tree by directory (`lens::Arrange::Tree`): a directory is
//! a row of its own ([`tree::Item::Dir`]), collapsible, and Enter on it
//! opens the directory view.

#[cfg(test)]
use super::handlers::DocKind;
use super::*;
use crate::{doks, sessions, sources};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::Paragraph;

/// Which of the farm's document collections a row comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DocGroup {
    Dok,
    /// A saved source (`sources/YYYY/MM/<id>.md`).
    Source,
    /// A session note (`sessions/YYYY/MM/...md`).
    Session,
}

/// One row of the list: a dok, a source or a session note.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DoksEntry {
    /// Farm-relative path of the file the viewer opens: the dok, a source's
    /// file (`sources/YYYY/MM/<name>.md`), or the session note.
    pub path: String,
    pub title: String,
    /// The dok's kind (`note`, `topic`, a typed kind), `source` or `session`.
    pub kind: String,
    pub tags: Vec<String>,
    pub group: DocGroup,
    /// What the query searches besides the fields above, lowercased once
    /// here (matching is case-insensitive): a dok's file (frontmatter and
    /// body), a source's file, as `yaks find` reads it. Held in memory for every document, so a query costs no reads.
    pub text: String,
}

impl DoksEntry {
    /// The path shown in the list: the file's.
    pub(crate) fn shown_path(&self) -> &str {
        &self.path
    }

    /// Its kind in the registry ([`crate::kinds`]): a dok of `type: release`
    /// is a release, as `kinds::of_path` reads the file.
    pub(crate) fn doc_kind(&self) -> &'static crate::kinds::Kind {
        match self.group {
            DocGroup::Source => &crate::kinds::SOURCE,
            DocGroup::Session => &crate::kinds::SESSION,
            DocGroup::Dok if self.kind == crate::release::DOK_KIND => &crate::kinds::RELEASE,
            DocGroup::Dok => &crate::kinds::DOK,
        }
    }
}

/// The tab's state: the entries last read (the list's rows index them).
#[derive(Default)]
pub(crate) struct DoksTab {
    /// `None` until first read (the tab has not been shown, or there is no
    /// farm: read-only and test constructors fill it directly).
    pub entries: Option<Vec<DoksEntry>>,
    /// The read failed: why.
    pub error: Option<String>,
    /// The [`doks_stamp`] of the files `entries` was read from: a reload with
    /// the same stamp keeps them.
    pub stamp: Option<Vec<(PathBuf, u64, Option<std::time::SystemTime>)>>,
}

/// Every dok, source and session note of the farm at `root`, in that order,
/// each group sorted by path (so session notes run oldest first).
pub(crate) fn read_entries(root: &Path) -> Result<Vec<DoksEntry>> {
    let mut out: Vec<DoksEntry> = doks::load_all(root)?
        .into_iter()
        .map(|p| DoksEntry {
            title: p.title(),
            kind: p.kind(),
            tags: p.tags(),
            text: p.render().to_lowercase(),
            path: p.0.path,
            group: DocGroup::Dok,
        })
        .collect();
    out.extend(sources::list(root).into_iter().map(|s| {
        let path = sources::source_file(&s.dir);
        DoksEntry {
            text: std::fs::read_to_string(root.join(&path))
                .unwrap_or_default()
                .to_lowercase(),
            path,
            title: s.title,
            kind: "source".into(),
            tags: doks::Dok::new("", s.fields, "").tags(),
            group: DocGroup::Source,
        }
    }));
    out.extend(sessions::load_all(root)?.into_iter().map(|s| DoksEntry {
        title: s.title(),
        kind: "session".into(),
        tags: s.tags(),
        text: s.render().to_lowercase(),
        path: s.0.path,
        group: DocGroup::Session,
    }));
    Ok(out)
}

/// A fingerprint of every file the Doks list is read from: the doks, sources
/// and sessions trees, each file's path, size and mtime. A stat walk, about a
/// sixth of a re-read on a farm of a thousand documents (yaks-15e4), so a
/// reload that changed no document (a yak write) can skip the re-read.
fn doks_stamp(root: &Path) -> Vec<(PathBuf, u64, Option<std::time::SystemTime>)> {
    let mut out = Vec::new();
    let mut roots: Vec<PathBuf> = vec![
        root.join("doks"),
        root.join(sources::SOURCES_DIR),
        root.join(sessions::DIR),
    ];
    // Each herd's own `doks/` (a herd is a top-level directory).
    if let Ok(rd) = std::fs::read_dir(root) {
        for e in rd.flatten() {
            let name = e.file_name();
            if e.path().is_dir() && !name.to_string_lossy().starts_with('.') {
                roots.push(e.path().join("doks"));
            }
        }
    }
    let rule = crate::layout::Walk {
        skip_dot: false,
        symlinks: crate::layout::Symlinks::AsFile,
        strict: false,
    };
    for dir in roots {
        let _ = crate::layout::walk_files(&dir, rule, &mut |f| {
            if let Some(meta) = f.meta {
                out.push((f.path, meta.len(), meta.modified().ok()));
            }
        });
    }
    out.sort();
    out
}

impl App {
    /// Re-read the farm's doks, sources and session notes (a no-op without a
    /// farm), keeping the cursor on the same path. A reload that changed none of
    /// those files (a yak write) keeps the list it has ([`doks_stamp`]).
    pub(crate) fn reload_doks(&mut self) {
        let Some(root) = self.farm.as_ref().map(|f| f.root().to_path_buf()) else {
            return;
        };
        let stamp = doks_stamp(&root);
        if self.doks.stamp.as_ref() != Some(&stamp) || self.doks.entries.is_none() {
            match read_entries(&root) {
                Ok(e) => {
                    self.set_doks_entries(e);
                    self.doks.stamp = Some(stamp);
                }
                Err(e) => self.doks.error = Some(format!("{e:#}")),
            }
        }
        // Every reload of the farm is a change to the index too.
        self.request_index_refresh();
    }

    /// Swap in a new list of entries, the cursor kept on its row
    /// ([`App::keeping_cursor`]).
    pub(crate) fn set_doks_entries(&mut self, entries: Vec<DoksEntry>) {
        self.keeping_cursor(|app| {
            app.doks.entries = Some(entries);
            app.doks.error = None;
            // The rows index the entries: rebuild them.
            app.touch();
        });
    }

    /// The searches a row must match: the query `q` when it narrows the list
    /// ([`App::narrows`]), and the view's own search when it has one (the
    /// drawer's search row, a saved view's) in `filter`. Documents and sheds
    /// have no other content facet; a yak's own search is the filter's.
    pub(crate) fn searches_under<'a>(
        &'a self,
        q: Option<&'a str>,
        filter: &'a FilterSpec,
    ) -> impl Iterator<Item = &'a str> {
        [q, filter.search.as_deref()]
            .into_iter()
            .flatten()
            .filter(|q| !q.is_empty())
    }

    /// Whether `item` (a document or a shed) matches every search: `q` and
    /// `filter`'s.
    pub(crate) fn search_keeps(
        &self,
        item: tree::Item<'_>,
        q: Option<&str>,
        filter: &FilterSpec,
    ) -> bool {
        self.searches_under(q, filter)
            .all(|q| self.matches_query(item, q))
    }

    /// The directory under the cursor in a tree of documents.
    pub(crate) fn selected_dir(&self) -> Option<&'static str> {
        match self.selected_row()? {
            tree::Item::Dir(d) => Some(d),
            _ => None,
        }
    }

    /// Enter on a directory row: open it in the directory view, a jump.
    pub(crate) fn open_selected_dir(&mut self) {
        if let Some(d) = self.selected_dir() {
            self.open_dir(d.trim_end_matches('/'));
        }
    }

    /// Enter / l: open the selected dok or source in the viewer. A dok has
    /// no pane until it is opened, so this is a jump: `o` returns to the row.
    pub(crate) fn open_doks_entry(&mut self) {
        let Some(e) = self.selected_doc().cloned() else {
            return;
        };
        match self.read_farm_doc(&e.path, None) {
            Ok(v) => self.follow_to_doc(DocView::Text(v)),
            Err(msg) => self.notification = Some(msg),
        }
    }

    /// N: a one-line prompt for a new dok's path, seeded with `doks/`.
    pub(crate) fn open_new_dok(&mut self) {
        if self.farm.is_none() {
            return;
        }
        self.new_dok_prompt("doks/");
    }

    fn new_dok_prompt(&mut self, seed: &str) {
        let ed = Editor::new(
            self.editor_vim(),
            true,
            "New dok (doks/<path>.md or <herd>/doks/<path>.md): ".into(),
            seed,
            EditAction::NewDok,
        );
        // Typing goes straight on after the seed, in Insert.
        ed.state.borrow_mut().mode = EditorMode::Insert;
        ed.state.borrow_mut().cursor = edtui::Index2::new(0, seed.chars().count());
        self.overlay = Overlay::Edit(ed);
    }

    /// The new-dok prompt's Enter: create the dok (`Farm::dok_new`: kind
    /// `note`, a title from the file name, any schema defaults; one commit),
    /// select it in the list and open it in the editor for its body. A bad
    /// or taken path keeps the prompt open with the reason.
    pub(crate) fn commit_new_dok(&mut self, text: &str) {
        let mut path = doks::normalize(text.trim());
        if path.is_empty() || path == "doks/" {
            self.notification = Some("no dok created".into());
            return;
        }
        if !path.ends_with(".md") {
            path.push_str(".md");
        }
        let Some(farm) = self.farm.as_ref() else {
            return;
        };
        if let Err(e) = farm.dok_new(&path, None, None, &[], "") {
            self.notification = Some(format!("{e:#}"));
            self.new_dok_prompt(&path);
            return;
        }
        self.reload_doks();
        self.refresh_farm_sync();
        if let Some(i) = self
            .rows()
            .iter()
            .position(|r| matches!(r.item, tree::Item::Doc(e) if e.path == path))
        {
            self.cursor = i;
        }
        match self.read_farm_doc(&path, None) {
            Ok(v) => {
                self.follow_to_doc(DocView::Text(v));
                self.open_attachment_edit();
                self.notification = Some(format!("created {path}"));
            }
            Err(e) => self.notification = Some(e),
        }
    }

    /// E on the list: edit the selected dok (open it, then the editor).
    pub(crate) fn edit_doks_entry(&mut self) {
        self.open_doks_entry();
        if self.attach().is_some() {
            self.open_attachment_edit();
        }
    }

    /// y: copy the selected entry's path.
    pub(crate) fn copy_doks_path(&mut self) {
        let path = self
            .selected_doc()
            .map(|e| e.shown_path().to_string())
            .or_else(|| self.selected_dir().map(String::from));
        let Some(path) = path else {
            return;
        };
        self.notification = Some(if crate::clipboard::copy_text(&path) {
            format!("copied {path}")
        } else {
            "clipboard unavailable".into()
        });
    }

    /// toque's state-header digest on the Doks tab.
    pub(crate) fn doks_state_header(&self) -> String {
        let at = self
            .selected_doc()
            .map_or_else(|| "-".into(), |e| e.path.clone());
        let n = self.view_count(&self.active_view().clone());
        format!("doks={n} \u{b7} entry={at}")
    }

    /// `r`: read the doks again.
    pub(crate) fn reread_doks(&mut self) {
        self.reload_doks();
        self.notification = Some("reread the doks".into());
    }
}

// -- rendering ---------------------------------------------------------------

fn dim() -> Style {
    Style::new().add_modifier(Modifier::DIM)
}

/// What the Doks view's list says instead of rows: why the read failed, or
/// that nothing is there or nothing matches. `None` when there are rows.
pub(crate) fn doks_notice(app: &App, no_rows: bool) -> Option<Paragraph<'static>> {
    if let Some(e) = &app.doks.error {
        return Some(Paragraph::new(Span::styled(
            format!("reading the doks failed: {e}"),
            Style::new().fg(Color::Red),
        )));
    }
    no_rows.then(|| {
        let msg = if app.doks.entries.as_ref().is_some_and(|e| !e.is_empty()) {
            "No dok matches the search."
        } else {
            "No doks yet. `yaks dok new doks/<name>.md` writes one."
        };
        Paragraph::new(Span::styled(msg, dim()))
    })
}

/// A small doks for tests and doc shots: two farm-wide doks in folders,
/// a herd dok, a source and a session note.
#[cfg(test)]
pub(crate) mod fixture {
    use super::*;

    /// Write the fixture's files into the farm at `root`.
    pub(crate) fn write(root: &Path) {
        let files: &[(&str, &str)] = &[
            (
                "doks/topics/vector-search.md",
                "---\ntype: topic\ntitle: Vector search in Postgres\ndescription: pgvector, indexes and when to use them.\ntags: [databases, search]\nsources:\n  - sources/2026/10/2026-10-22-1a2b3c4d.md\n---\n\n# Vector search\n\nStore embeddings in a `vector` column and index them with **HNSW**.\n\n## Indexes\n\n- HNSW: fast queries, slow builds.\n- IVFFlat: quick to build.\n\nSee [full-text search](full-text-search.md) and yaks-0001.\n",
            ),
            (
                "doks/topics/full-text-search.md",
                "---\ntype: topic\ntitle: Full-text search\ntags: [search]\n---\n\nUse `tsvector` and a GIN index.\n",
            ),
            (
                "doks/howto/release.md",
                "---\ntype: howto\ntitle: Cut a release\n---\n\n1. Tag `vX.Y.Z`.\n2. Watch the workflow.\n",
            ),
            (
                "yaks/doks/tui-layout.md",
                "---\ntitle: TUI layout\ntags: [tui]\n---\n\nThe list on the left, the detail on the right.\n",
            ),
            (
                "sources/2026/10/2026-10-22-1a2b3c4d.md",
                "---\ntype: source\ntitle: pgvector README\nmedia_type: text/markdown\nsources:\n  - resource: https://github.com/pgvector/pgvector\n---\n\n# pgvector\n\nOpen-source vector similarity search for Postgres.\n",
            ),
            (
                "sessions/2026/10/herd-2026-10-23-0915-pick-an-index.md",
                "---\ntype: session-review\ntitle: Pick an index\nsource: session-note\nactor: herd\nday: 2026-10-23\ngood: 1\n---\n\n## Summary\n\nChose HNSW for [vector search](/doks/topics/vector-search.md).\n\n## Turns\n\n- good: pick an index\n\n## Lessons\n\n- none\n",
            ),
        ];
        for (rel, text) in files {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::test_support::*;

    /// The document rows of the list, in order (directories left out).
    fn doc_rows(app: &App) -> Vec<DoksEntry> {
        app.rows()
            .iter()
            .filter_map(|r| match r.item {
                tree::Item::Doc(e) => Some(e.clone()),
                _ => None,
            })
            .collect()
    }

    /// A live app on a temp farm holding the fixture doks and one yak,
    /// switched to the Doks tab.
    pub(crate) fn on_doks() -> (PathBuf, App) {
        let (proj, farm) = temp_farm(&[task(
            "yaks-0001",
            "Search",
            crate::model::Status::Hairy,
            2,
            None,
        )]);
        fixture::write(farm.root());
        let mut app = App::with_farm(farm).unwrap();
        let i = app
            .views
            .iter()
            .position(|v| v.key == view::DOKS_KEY)
            .unwrap();
        app.set_view(i);
        (proj, app)
    }

    /// A reload re-reads the doks only when a document changed (yaks-15e4):
    /// a yak write keeps the list, while a new or edited dok shows at once.
    #[test]
    fn a_reload_rereads_the_doks_only_when_a_document_changed() {
        let (proj, mut app) = on_doks();
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        app.reload_doks();
        let before = doc_rows(&app).len();
        assert!(before > 0);
        assert!(app.doks.stamp.is_some(), "the read records its stamp");

        // Nothing changed: the same list, and the same stamp.
        let stamp = app.doks.stamp.clone();
        app.reload_doks();
        assert_eq!(app.doks.stamp, stamp, "no document changed");
        assert_eq!(doc_rows(&app).len(), before);

        // A new dok: the list grows.
        std::fs::create_dir_all(root.join("doks/new")).unwrap();
        std::fs::write(
            root.join("doks/new/fresh.md"),
            "---\ntype: topic\ntitle: Fresh dok\n---\n\nBody.\n",
        )
        .unwrap();
        app.reload_doks();
        assert_eq!(doc_rows(&app).len(), before + 1, "a new dok shows");

        // An edit to a dok: its new title shows.
        std::fs::write(
            root.join("doks/new/fresh.md"),
            "---\ntype: topic\ntitle: Retitled dok\n---\n\nBody.\n",
        )
        .unwrap();
        app.reload_doks();
        assert!(
            doc_rows(&app).iter().any(|e| e.title == "Retitled dok"),
            "an edited dok shows its new title"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn the_doks_tab_sits_after_starred_and_before_sheds() {
        let keys: Vec<String> = view::default_views().into_iter().map(|v| v.key).collect();
        let doks = keys.iter().position(|k| k == view::DOKS_KEY).unwrap();
        assert_eq!(keys[doks - 1], "working-set");
        assert_eq!(keys[doks + 1], view::SHEDS_KEY);
    }

    /// The rows as `dir:<path>` / `<path>`, each indented two spaces per
    /// level.
    fn tree_names(app: &App) -> Vec<String> {
        app.rows()
            .iter()
            .map(|r| {
                let name = match r.item {
                    tree::Item::Dir(d) => format!("dir:{d}"),
                    tree::Item::Doc(e) => e.path.clone(),
                    _ => "?".into(),
                };
                format!("{}{name}", "  ".repeat(r.depth as usize))
            })
            .collect()
    }

    /// yaks-0fa8: the Doks is a tree by directory. Each directory is a row,
    /// a dok sits under its directory, and the view opens on the first
    /// document, not the first directory.
    #[test]
    fn the_doks_are_a_tree_by_directory() {
        let (proj, mut app) = on_doks();
        assert_eq!(
            tree_names(&app),
            [
                "dir:doks/",
                "  dir:doks/howto/",
                "    doks/howto/release.md",
                "  dir:doks/topics/",
                "    doks/topics/full-text-search.md",
                "    doks/topics/vector-search.md",
                "dir:yaks/",
                "  dir:yaks/doks/",
                "    yaks/doks/tui-layout.md",
                "dir:sources/",
                "  dir:sources/2026/",
                "    dir:sources/2026/10/",
                "      sources/2026/10/2026-10-22-1a2b3c4d.md",
                "dir:sessions/",
                "  dir:sessions/2026/",
                "    dir:sessions/2026/10/",
                "      sessions/2026/10/herd-2026-10-23-0915-pick-an-index.md",
            ]
        );
        assert_eq!(app.selected_doc().unwrap().path, "doks/howto/release.md");
        press(&mut app, "j");
        assert_eq!(app.selected_dir(), Some("doks/topics/"));
        press(&mut app, "j");
        assert_eq!(
            app.selected_doc().unwrap().path,
            "doks/topics/full-text-search.md"
        );
        press(&mut app, "G");
        assert_eq!(app.selected_doc().unwrap().group, DocGroup::Session);
        // The count is the documents, not the directories.
        let v = app.active_view().clone();
        assert_eq!(app.view_count(&v), 6);
        let _ = std::fs::remove_dir_all(proj);
    }

    /// A directory row collapses (Space, `h`) and expands (`l`) as a yak
    /// family does, and Enter opens it in the directory view.
    #[test]
    fn a_directory_row_collapses_and_enter_opens_the_directory_view() {
        let (proj, mut app) = on_doks();
        press(&mut app, "j"); // doks/topics/
        press(&mut app, " ");
        assert!(
            app.collapsed
                .contains(&tree::dir_collapse_key("doks/topics/"))
        );
        let topics = app.rows()[app.cursor].hidden;
        assert_eq!(topics, 2, "its two doks hidden");
        assert!(draw(&app, 120, 20).contains("topics/"), "the row stays");
        press(&mut app, "l");
        assert!(
            !app.collapsed
                .contains(&tree::dir_collapse_key("doks/topics/"))
        );
        press(&mut app, "h");
        assert!(
            app.collapsed
                .contains(&tree::dir_collapse_key("doks/topics/"))
        );
        press(&mut app, "l");
        enter_key(&mut app);
        assert_eq!(app.dir().expect("the directory view").rel, "doks/topics");
        press(&mut app, "o");
        assert!(app.doc.is_none());
        assert_eq!(app.selected_dir(), Some("doks/topics/"), "back on the row");
        let _ = std::fs::remove_dir_all(proj);
    }

    /// Family on a tree of documents offers lone and all only (nothing there
    /// is finished): all, the default, brings a matching directory's whole
    /// subtree; lone only the matches and their directories.
    #[test]
    fn family_on_the_doks_cycles_lone_and_all() {
        let (proj, mut app) = on_doks();
        app.query = Some("topics".into());
        app.narrowed = true;
        // `topics` names the directory (its path) and both doks under it.
        let all = tree_names(&app);
        press(&mut app, "F");
        assert_eq!(app.notification.as_deref(), Some("family: lone"));
        let lone = tree_names(&app);
        assert!(all.contains(&"  dir:doks/topics/".to_string()), "{all:?}");
        assert!(lone.len() <= all.len());
        press(&mut app, "F");
        assert_eq!(app.notification.as_deref(), Some("family: ~all"));
        // A search only a dok's body matches: lone keeps its directories.
        app.query = Some("hnsw".into());
        press(&mut app, "F");
        assert_eq!(
            tree_names(&app),
            [
                "dir:doks/",
                "  dir:doks/topics/",
                "    doks/topics/vector-search.md",
                "dir:sessions/",
                "  dir:sessions/2026/",
                "    dir:sessions/2026/10/",
                "      sessions/2026/10/herd-2026-10-23-0915-pick-an-index.md",
            ]
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_document_row_is_no_yak_and_yak_keys_do_nothing_on_it() {
        let (proj, mut app) = on_doks();
        assert!(app.selected().is_none());
        assert!(app.selected_doc().is_some());
        assert!(matches!(app.selected_row(), Some(tree::Item::Doc(_))));
        for keys in [
            "S", "P", "T", "Y", "X", "D", "M", "a", "Q", "A", "*", "m", "C",
        ] {
            press(&mut app, keys);
            assert!(
                matches!(app.overlay, Overlay::None),
                "{keys} opened an overlay on a document row"
            );
        }
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn enter_on_a_document_row_opens_the_viewer() {
        let (proj, mut app) = on_doks();
        enter_key(&mut app);
        let Some(v) = app.attach() else {
            panic!("no viewer")
        };
        assert_eq!(v.target, "doks/howto/release.md");
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn an_empty_doks_view_still_takes_the_document_keys() {
        let (proj, mut app) = on_doks();
        app.filter.search = Some("no such dok".into());
        assert_eq!(app.row_count(), 0);
        press(&mut app, "c");
        assert!(matches!(app.overlay, Overlay::Edit(_)), "c: new dok prompt");
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn it_lists_doks_then_sources_then_sessions_and_counts_doks() {
        let (proj, app) = on_doks();
        let rows = doc_rows(&app);
        let paths: Vec<&str> = rows.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "doks/howto/release.md",
                "doks/topics/full-text-search.md",
                "doks/topics/vector-search.md",
                "yaks/doks/tui-layout.md",
                "sources/2026/10/2026-10-22-1a2b3c4d.md",
                "sessions/2026/10/herd-2026-10-23-0915-pick-an-index.md",
            ]
        );
        let v = app.active_view().clone();
        assert_eq!(
            app.view_count(&v),
            6,
            "the count is the rows: doks, sources, sessions"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn yak_keys_are_inert_on_the_doks_tab() {
        let (proj, mut app) = on_doks();
        for c in ['S', 'X', 'C', 'D', 'M', 'f', '*', 'm', 'a'] {
            press(&mut app, &c.to_string());
            assert!(
                matches!(app.overlay, Overlay::None),
                "{c} opened an overlay on the Doks tab"
            );
        }
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn slash_filters_the_list_and_esc_reverts() {
        let (proj, mut app) = on_doks();
        press(&mut app, "/search");
        enter_key(&mut app);
        // Highlighted, every row stays (yaks-32d1); `z` narrows to the matches.
        assert_eq!(doc_rows(&app).len(), 6);
        press(&mut app, "z");
        let rows = doc_rows(&app);
        let titles: Vec<&str> = rows.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(
            titles,
            // The source's text says "search" too, and so does the
            // session note (its link to the vector-search dok).
            vec![
                "Full-text search",
                "Vector search in Postgres",
                "pgvector README",
                "Pick an index"
            ]
        );
        assert_eq!(
            app.view_count(&app.active_view().clone()),
            4,
            "the count is the rows"
        );
        // A tag matches too (Esc first: `/` reopens seeded with the query).
        esc_key(&mut app);
        press(&mut app, "/tui");
        enter_key(&mut app);
        press(&mut app, "z");
        assert_eq!(doc_rows(&app).len(), 1);
        esc_key(&mut app);
        assert_eq!(doc_rows(&app).len(), 6);
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn enter_opens_a_dok_with_its_frontmatter_above_the_body() {
        let (proj, mut app) = on_doks();
        cursor_to_doc(&mut app, "doks/topics/vector-search.md");
        assert_eq!(
            app.selected_doc().unwrap().title,
            "Vector search in Postgres"
        );
        enter_key(&mut app);
        let Some(v) = app.attach() else {
            panic!("the viewer should be open");
        };
        assert_eq!(v.doc, DocKind::Farm(Some(&crate::kinds::DOK)));
        let frame = draw(&app, 140, 30);
        assert!(
            frame.contains("doks/topics/vector-search.md  topic"),
            "{frame}"
        );
        assert!(frame.contains("tags:        #databases #search"), "{frame}");
        // A source is drawn by its title, not its path.
        assert!(frame.contains("sources:     pgvector README"), "{frame}");
        assert!(!frame.contains("2026-10-22-1a2b3c4d"), "{frame}");
        // The body is rendered: heading markers hidden, bold drawn.
        assert!(
            frame.contains("Vector search") && !frame.contains("# Vector"),
            "{frame}"
        );
        // The detail pane's navigation: Tab finds the links, the titled
        // source in the frontmatter first, then the body's.
        tab_key(&mut app);
        let Some(v) = app.attach() else { panic!() };
        assert_eq!(v.nav.line, 4, "the `sources:` row");
        tab_key(&mut app);
        let Some(v) = app.attach() else { panic!() };
        assert!(v.nav.line > 5, "past the frontmatter rows");
        // Esc closes back to the list.
        esc_key(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        assert!(app.scope() == Scope::Docs);
        let _ = std::fs::remove_dir_all(proj);
    }

    /// `sources:`, `part_of:` and `superseded_by:` entries draw as the title
    /// of what they name, one row each, a link Tab reaches and Enter follows;
    /// one that names nothing keeps its raw text, as no link (yaks-66af).
    #[test]
    fn link_fields_draw_as_titled_links_and_a_broken_one_keeps_its_text() {
        let (proj, mut app) = on_doks();
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        std::fs::write(
            root.join("doks/topics/cited.md"),
            "---\ntype: topic\ntitle: Cited\nsources:\n  - /sources/2026/10/2026-10-22-1a2b3c4d.md\n  - sources/2026/10/2026-10-99-deadbeef-gone.md\nsuperseded_by: /doks/topics/full-text-search.md\n---\n\nBody.\n",
        )
        .unwrap();
        app.reload_doks();
        cursor_to_doc(&mut app, "doks/topics/cited.md");
        enter_key(&mut app);
        let frame = draw(&app, 140, 30);
        // One row per entry, the label on the first, the value column past
        // the longest label.
        assert!(frame.contains("sources:     pgvector README"), "{frame}");
        assert!(
            frame.contains("             sources/2026/10/2026-10-99-deadbeef-gone.md"),
            "{frame}"
        );
        assert!(frame.contains("superseded_by: Full-text search"), "{frame}");
        assert!(!frame.contains("2026-10-22-1a2b3c4d"), "{frame}");
        let Some(v) = app.attach() else { panic!() };
        let rows = app.viewer_rows(v, 140);
        let linked: Vec<_> = rows.iter().filter(|r| !r.links.is_empty()).collect();
        assert_eq!(linked.len(), 2, "the source and the superseding dok");
        let broken = rows
            .iter()
            .find(|r| r.text.contains("deadbeef"))
            .expect("the broken entry");
        assert!(broken.links.is_empty(), "a broken entry is not a link");
        assert!(
            broken
                .md
                .iter()
                .any(|s| s.style == crate::tui::palette::broken_link()),
            "it is marked broken"
        );
        // Tab reaches the first title, Enter follows it to the source.
        tab_key(&mut app);
        enter_key(&mut app);
        let Some(v) = app.attach() else { panic!() };
        assert_eq!(v.target, "sources/2026/10/2026-10-22-1a2b3c4d.md");
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_source_opens_as_one_page_with_its_provenance_and_its_text() {
        let (proj, mut app) = on_doks();
        cursor_to_doc(&mut app, "sources/2026/10/2026-10-22-1a2b3c4d.md");
        enter_key(&mut app);
        let frame = draw(&app, 140, 30);
        assert!(
            frame.contains("sources/2026/10/2026-10-22-1a2b3c4d.md  source"),
            "{frame}"
        );
        // The frontmatter and the text are one document: no second section.
        assert!(frame.contains("media_type:"), "{frame}");
        assert!(!frame.contains("extracted.md"), "{frame}");
        assert!(
            frame.contains("Open-source vector similarity search"),
            "{frame}"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    /// yaks-760a: a viewer's rows are built once per width (and text), not
    /// per keypress, frame or `attachment_rows()` call; a resize and a new
    /// text each rebuild them once.
    #[test]
    fn a_viewer_keypress_builds_its_rows_once_per_width_and_text() {
        use crate::tui::memo::VIEWER_ROWS_CALLS;
        let builds = |f: &mut dyn FnMut()| {
            let before = VIEWER_ROWS_CALLS.with(|c| c.get());
            f();
            VIEWER_ROWS_CALLS.with(|c| c.get()) - before
        };
        let (proj, mut app) = on_doks();
        cursor_to_doc(&mut app, "sources/2026/10/2026-10-22-1a2b3c4d.md");
        enter_key(&mut app);
        assert_eq!(builds(&mut || drop(draw(&app, 140, 30))), 1, "first frame");
        let n = builds(&mut || {
            for k in ["j", "j", "k", "j", "G", "g"] {
                press(&mut app, k);
                let _ = draw(&app, 140, 30);
                let _ = app.attachment_rows();
                let _ = app.attachment_rows();
            }
        });
        assert_eq!(n, 0, "movement and redraws rebuilt the rows");
        assert_eq!(builds(&mut || drop(draw(&app, 100, 30))), 1, "a resize");
        assert_eq!(builds(&mut || drop(draw(&app, 100, 30))), 0);
        let text = app.attach().unwrap().text.clone() + "\nMore.\n";
        app.attach_mut().unwrap().set_text(text);
        assert_eq!(builds(&mut || drop(draw(&app, 100, 30))), 1, "a new text");
        let _ = std::fs::remove_dir_all(proj);
    }

    /// yaks-85a6: a session note is a row of its own kind, opens like a dok
    /// (frontmatter rows above the rendered body), and a dok's link to one
    /// opens it.
    #[test]
    fn a_session_note_is_listed_and_opens_like_a_dok() {
        let (proj, mut app) = on_doks();
        let list = draw(&app, 140, 30);
        assert!(list.contains("Pick an index"), "{list}");
        assert!(list.contains("session"), "{list}");
        press(&mut app, "G");
        enter_key(&mut app);
        let Some(v) = app.attach() else {
            panic!("the viewer should be open");
        };
        assert_eq!(v.doc, DocKind::Farm(Some(&crate::kinds::SESSION)));
        let frame = draw(&app, 140, 30);
        assert!(frame.contains("actor:"), "{frame}");
        assert!(
            frame.contains("Summary") && !frame.contains("## Summary"),
            "{frame}"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn an_edit_on_disk_shows_after_a_reload() {
        let (proj, mut app) = on_doks();
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        std::fs::write(root.join("doks/new.md"), "---\ntitle: Brand new\n---\n").unwrap();
        app.apply_write(crate::tui::refresh::Keep::Selection);
        assert!(doc_rows(&app).iter().any(|e| e.title == "Brand new"));
        assert_eq!(doc_rows(&app).len(), 7, "six entries and the new one");
        let _ = std::fs::remove_dir_all(proj);
    }

    fn ctrl(app: &mut App, c: char) {
        crate::tui::handle_key(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
    }

    /// The open editor's text (the `E` overlay).
    fn editor_text(app: &App) -> String {
        match &app.overlay {
            Overlay::Edit(ed) => ed.text(),
            _ => panic!("the editor should be open"),
        }
    }

    /// Replace the open editor's text, as a user selecting all and typing.
    fn set_editor_text(app: &mut App, text: &str) {
        let Overlay::Edit(ed) = &mut app.overlay else {
            panic!("the editor should be open");
        };
        *ed.state.borrow_mut() = edtui::EditorState::new(edtui::Lines::from(text));
    }

    #[test]
    fn e_edits_a_dok_as_raw_frontmatter_and_body_and_saves_it() {
        let (proj, mut app) = on_doks();
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        cursor_to_doc(&mut app, "doks/topics/full-text-search.md");
        enter_key(&mut app);
        press(&mut app, "E");
        let text = editor_text(&app);
        assert!(
            text.starts_with("---\ntype: topic\ntitle: Full-text search\n"),
            "{text}"
        );
        set_editor_text(
            &mut app,
            "---\ntype: topic\ntitle: Full-text search in Postgres\ntags: [search, postgres]\n---\n\nUse `tsvector`.\n",
        );
        ctrl(&mut app, 's');
        assert_eq!(
            app.notification.as_deref(),
            Some("saved doks/topics/full-text-search.md")
        );
        assert!(app.attach().is_some(), "back in the viewer");
        let on_disk =
            std::fs::read_to_string(root.join("doks/topics/full-text-search.md")).unwrap();
        assert_eq!(
            on_disk,
            "---\ntype: topic\ntitle: Full-text search in Postgres\ntags: [search, postgres]\n---\n\nUse `tsvector`.\n"
        );
        // The list shows the new title and tag.
        let e = doc_rows(&app)
            .into_iter()
            .find(|e| e.path.ends_with("full-text-search.md"))
            .unwrap();
        assert_eq!(e.title, "Full-text search in Postgres");
        assert_eq!(e.tags, vec!["search", "postgres"]);
        // E on the list goes straight to the editor.
        esc_key(&mut app);
        press(&mut app, "E");
        assert!(editor_text(&app).contains("in Postgres"));
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_dok_without_frontmatter_or_changed_on_disk_is_not_saved() {
        let (proj, mut app) = on_doks();
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        let file = root.join("doks/howto/release.md");
        let before = std::fs::read_to_string(&file).unwrap();
        enter_key(&mut app); // Cut a release
        press(&mut app, "E");
        set_editor_text(&mut app, "No fence at all.\n");
        ctrl(&mut app, 's');
        assert!(matches!(app.overlay, Overlay::Edit(_)), "still editing");
        assert!(app.notification.as_deref().unwrap().contains("frontmatter"));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
        // Someone else writes the dok meanwhile: the save stops; a second
        // Ctrl-S overwrites.
        std::fs::write(&file, "---\ntitle: Theirs\n---\n").unwrap();
        set_editor_text(&mut app, "---\ntitle: Mine\n---\n");
        ctrl(&mut app, 's');
        assert!(
            app.notification
                .as_deref()
                .unwrap()
                .contains("changed on disk")
        );
        assert!(std::fs::read_to_string(&file).unwrap().contains("Theirs"));
        ctrl(&mut app, 's');
        assert!(std::fs::read_to_string(&file).unwrap().contains("Mine"));
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_source_is_read_only() {
        let (proj, mut app) = on_doks();
        cursor_to_doc(&mut app, "sources/2026/10/2026-10-22-1a2b3c4d.md");
        enter_key(&mut app);
        press(&mut app, "E");
        assert!(app.attach().is_some());
        assert!(
            app.notification
                .as_deref()
                .unwrap()
                .contains("written once")
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn n_creates_a_dok_then_edits_it() {
        let (proj, mut app) = on_doks();
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        press(&mut app, "c");
        let Overlay::Edit(ed) = &app.overlay else {
            panic!("the path prompt should be open")
        };
        assert_eq!(ed.text(), "doks/");
        // A bad name keeps the prompt, with the reason.
        press(&mut app, "Bad Name");
        enter_key(&mut app);
        assert!(
            app.notification
                .as_deref()
                .unwrap()
                .contains("lowercase-kebab"),
            "{:?}",
            app.notification
        );
        assert!(matches!(&app.overlay, Overlay::Edit(ed) if ed.text() == "doks/Bad Name.md"));
        // Fix it: `.md` is added.
        set_editor_text(&mut app, "doks/topics/hnsw-tuning");
        enter_key(&mut app);
        assert_eq!(
            app.notification.as_deref(),
            Some("created doks/topics/hnsw-tuning.md")
        );
        let file = root.join("doks/topics/hnsw-tuning.md");
        // `created:` is now (yaks-c316); the rest is the template.
        let text = std::fs::read_to_string(&file).unwrap();
        let (head, rest) = text.split_once("created: '").unwrap();
        let (stamp, tail) = rest.split_once("'\n").unwrap();
        assert!(
            chrono::DateTime::parse_from_rfc3339(stamp).is_ok(),
            "{stamp}"
        );
        assert_eq!(
            format!("{head}{tail}"),
            "---\ntype: note\ntitle: Hnsw tuning\n---\n"
        );
        assert_eq!(
            app.selected_doc().unwrap().path,
            "doks/topics/hnsw-tuning.md"
        );
        assert_eq!(doc_rows(&app).len(), 7, "six entries and the new one");
        // The editor is open on it; type a body and save.
        let text = editor_text(&app);
        set_editor_text(&mut app, &format!("{text}\nRaise ef_search for recall.\n"));
        ctrl(&mut app, 's');
        assert!(
            std::fs::read_to_string(&file)
                .unwrap()
                .ends_with("Raise ef_search for recall.\n")
        );
        // A path that exists is refused.
        esc_key(&mut app);
        press(&mut app, "c");
        set_editor_text(&mut app, "doks/topics/hnsw-tuning.md");
        enter_key(&mut app);
        assert!(
            app.notification
                .as_deref()
                .unwrap()
                .contains("already exists")
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    /// A farm on its own `yaks` branch (so writes commit, yaks-a838) holding
    /// the fixture doks, committed.
    fn branch_farm() -> (PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!(
            "yaks-doks-branch-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let git = |dir: &Path, args: &[&str]| {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
                .args(["-c", "commit.gpgsign=false"])
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        let (code, wt) = (base.join("code"), base.join("farm"));
        std::fs::create_dir_all(&code).unwrap();
        git(&code, &["init", "-q", "-b", "main"]);
        git(&code, &["config", "user.name", "t"]);
        git(&code, &["config", "user.email", "t@example.com"]);
        std::fs::write(code.join("code.rs"), "fn main() {}").unwrap();
        git(&code, &["add", "."]);
        git(&code, &["commit", "-q", "-m", "code"]);
        git(
            &code,
            &["worktree", "add", "-q", "--detach", wt.to_str().unwrap()],
        );
        git(&wt, &["checkout", "-q", "--orphan", "yaks"]);
        git(&wt, &["rm", "-rfq", "."]);
        let root = wt.join(".yaks");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("schema"), crate::store::SCHEMA.to_string()).unwrap();
        std::fs::write(root.join("config.yaml"), "herd: yak\n").unwrap();
        std::fs::write(root.join(".gitignore"), ".lock\n").unwrap();
        fixture::write(&root);
        git(&wt, &["add", "."]);
        git(&wt, &["commit", "-q", "-m", "farm"]);
        (base, root)
    }

    #[test]
    fn a_dok_save_is_one_commit_on_the_farm_branch() {
        let (base, root) = branch_farm();
        let Ok(farm) = crate::farm::Farm::at(&root) else {
            panic!("open the branch farm")
        };
        crate::autocommit::set_coalesce(true);
        let mut app = App::with_farm(farm).unwrap();
        let i = app
            .views
            .iter()
            .position(|v| v.key == view::DOKS_KEY)
            .unwrap();
        app.set_view(i);
        let count = || {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["rev-list", "--count", "HEAD"])
                .output()
                .unwrap();
            let n = String::from_utf8_lossy(&out.stdout).trim().to_string();
            n.parse::<u32>().unwrap_or_else(|_| {
                panic!("rev-list: {n:?} {}", String::from_utf8_lossy(&out.stderr))
            })
        };
        let before = count();
        cursor_to_doc(&mut app, "doks/topics/full-text-search.md");
        press(&mut app, "E");
        set_editor_text(
            &mut app,
            "---\ntype: topic\ntitle: Full-text search\n---\n\nEdited in the TUI.\n",
        );
        ctrl(&mut app, 's');
        assert_eq!(
            app.notification.as_deref(),
            Some("saved doks/topics/full-text-search.md")
        );
        assert_eq!(count(), before + 1, "one commit for the save");
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["show", "--stat", "--format=%s", "HEAD"])
            .output()
            .unwrap();
        let show = String::from_utf8_lossy(&out.stdout);
        assert!(show.contains("doks/topics/full-text-search.md"), "{show}");
        assert_eq!(show.matches(" | ").count(), 1, "only the dok: {show}");
        let _ = std::fs::remove_dir_all(base);
    }

    /// A dok edited in place stores its links as every other writer does
    /// (yaks-ca59): a bare yak id is written as the path a markdown host can
    /// follow, while the editor saw what was typed.
    #[test]
    fn a_dok_edited_in_the_tui_stores_a_bare_yak_id_as_its_path() {
        let (base, root) = branch_farm();
        let Ok(farm) = crate::farm::Farm::at(&root) else {
            panic!("open the branch farm")
        };
        let new = crate::farm::NewTask {
            title: "Linked".into(),
            ..Default::default()
        };
        let Ok(crate::farm::CreateOutcome::Created(t)) = farm.create(new) else {
            panic!("create a yak")
        };
        let id = t.id;
        let mut app = App::with_farm(farm).unwrap();
        let i = app
            .views
            .iter()
            .position(|v| v.key == view::DOKS_KEY)
            .unwrap();
        app.set_view(i);
        cursor_to_doc(&mut app, "doks/topics/full-text-search.md");
        press(&mut app, "E");
        set_editor_text(
            &mut app,
            &format!("---\ntype: topic\ntitle: Full-text search\n---\n\nSee [it]({id}).\n"),
        );
        ctrl(&mut app, 's');
        let saved = std::fs::read_to_string(root.join("doks/topics/full-text-search.md")).unwrap();
        assert!(
            saved.contains(&format!("See [it](/{}).", crate::store::yak_rel(&id))),
            "{saved}"
        );
        let _ = std::fs::remove_dir_all(base);
    }

    /// An app with no farm (so a star is not persisted to the user's config)
    /// holding one yak and the fixture's entries, on the Doks tab.
    fn on_doks_unpersisted() -> App {
        let mut app = App::new(vec![task(
            "yaks-0001",
            "Search",
            crate::model::Status::Hairy,
            2,
            None,
        )]);
        // One directory per call: tests run in parallel, and each removes its own.
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "yaks-star-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fixture::write(&root);
        app.set_doks_entries(read_entries(&root).unwrap());
        let _ = std::fs::remove_dir_all(root);
        let i = app
            .views
            .iter()
            .position(|v| v.key == view::DOKS_KEY)
            .unwrap();
        app.set_view(i);
        app
    }

    fn starred_view_paths(app: &mut App) -> Vec<String> {
        let i = app
            .views
            .iter()
            .position(|v| v.key == "working-set")
            .unwrap();
        app.set_view(i);
        app.rows()
            .iter()
            .map(|r| match r.item {
                tree::Item::Yak(t) => t.id.clone(),
                tree::Item::Doc(e) => e.path.clone(),
                tree::Item::Shed(s) => s.name.clone(),
                tree::Item::Place(d) => d.to_string(),
                tree::Item::Header(h) => format!("header:{h}"),
                tree::Item::Dir(d) => format!("dir:{d}"),
            })
            .collect()
    }

    #[test]
    fn star_in_the_doks_tab_lists_the_dok_in_starred_and_again_removes_it() {
        let mut app = on_doks_unpersisted();
        assert_eq!(app.selected_doc().unwrap().path, "doks/howto/release.md");
        press(&mut app, "*");
        assert!(app.is_starred("doks/howto/release.md"));
        assert_eq!(
            app.notification.as_deref(),
            Some("pinned /doks/howto/release.md")
        );
        // Yaks first, then doks: star the yak after the dok.
        let doks = app.view;
        let yaks = app
            .views
            .iter()
            .position(|v| v.key == view::ALL_KEY)
            .unwrap();
        app.set_view(yaks);
        press(&mut app, "*");
        assert_eq!(
            starred_view_paths(&mut app),
            ["yaks-0001", "doks/howto/release.md"]
        );
        assert_eq!(app.view_count(&app.views[app.view].clone()), 2);
        // Back on the Doks tab, `*` again removes the dok.
        app.set_view(doks);
        press(&mut app, "*");
        assert!(!app.is_starred("doks/howto/release.md"));
        assert_eq!(starred_view_paths(&mut app), ["yaks-0001"]);
    }

    #[test]
    fn enter_on_a_starred_dok_opens_it() {
        // `working_set` is set directly: a farm-backed app persists a star to
        // the user's config, which a test must not write.
        let (proj, mut app) = on_doks();
        app.working_set = vec!["doks/howto/release.md".into()];
        assert_eq!(starred_view_paths(&mut app), ["doks/howto/release.md"]);
        enter_key(&mut app);
        assert_eq!(
            app.attach().map(|v| v.target.as_str()),
            Some("doks/howto/release.md")
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_source_and_a_session_note_can_be_starred() {
        let mut app = on_doks_unpersisted();
        press(&mut app, "G"); // the session note
        assert_eq!(app.selected_doc().unwrap().group, DocGroup::Session);
        press(&mut app, "*");
        let session = app.selected_doc().unwrap().path.clone();
        assert_eq!(app.working_set, [format!("/{session}")]);
        assert_eq!(app.notification, Some(format!("pinned /{session}")));
        cursor_to_doc(&mut app, "sources/2026/10/2026-10-22-1a2b3c4d.md");
        assert_eq!(app.selected_doc().unwrap().group, DocGroup::Source);
        press(&mut app, "*");
        let source = app.selected_doc().unwrap().path.clone();
        assert_eq!(
            app.working_set,
            [format!("/{session}"), format!("/{source}")]
        );
        // Both list in Starred, as document rows.
        assert_eq!(
            starred_view_paths(&mut app),
            [session.clone(), source.clone()]
        );
        // `*` on the Starred row unstars it.
        press(&mut app, "*");
        assert_eq!(app.working_set, [format!("/{source}")]);
    }

    #[test]
    fn a_legacy_working_set_entry_is_the_same_star_as_its_destination() {
        let mut app = on_doks_unpersisted();
        // The file an older yaks wrote: a bare farm path.
        app.set_working_set(vec![
            "doks/howto/release.md".into(),
            "/doks/howto/release.md".into(),
        ]);
        assert_eq!(app.working_set, ["/doks/howto/release.md"], "one star");
        assert!(app.is_starred("doks/howto/release.md"));
        assert_eq!(starred_view_paths(&mut app), ["doks/howto/release.md"]);
        // `*` on the dok unstars that star (it does not add a second).
        let i = app
            .views
            .iter()
            .position(|v| v.key == view::DOKS_KEY)
            .unwrap();
        app.set_view(i);
        assert_eq!(app.selected_doc().unwrap().path, "doks/howto/release.md");
        press(&mut app, "*");
        assert!(app.working_set.is_empty());
    }

    #[test]
    fn a_stale_starred_dok_is_skipped() {
        let mut app = on_doks_unpersisted();
        app.working_set = vec!["doks/gone.md".into(), "doks/howto/release.md".into()];
        assert_eq!(starred_view_paths(&mut app), ["doks/howto/release.md"]);
    }

    #[test]
    fn star_with_a_dok_open_stars_that_dok() {
        let mut app = on_doks_unpersisted();
        let root = std::env::temp_dir().join(format!("yaks-star-open-{}", std::process::id()));
        fixture::write(&root);
        let rel = "doks/howto/release.md";
        let text = std::fs::read_to_string(root.join(rel)).unwrap();
        let v = handlers::AttachView::farm_doc(rel, root.join(rel), text, None);
        app.follow_to_doc(DocView::Text(v));
        let _ = std::fs::remove_dir_all(root);
        assert_eq!(app.surface_ctx(), keymap::Ctx::Viewer);
        press(&mut app, "*");
        assert!(app.is_starred(rel));
        assert!(app.attach().is_some(), "the dok stays open");
        press(&mut app, "*");
        assert!(!app.is_starred(rel));
    }

    #[test]
    fn doks_tab_frames() {
        let (proj, mut app) = on_doks();
        insta::assert_snapshot!("doks_tab_list", draw(&app, 120, 20));
        cursor_to_doc(&mut app, "doks/topics/vector-search.md");
        enter_key(&mut app);
        insta::assert_snapshot!("doks_tab_dok", draw(&app, 150, 26));
        let _ = std::fs::remove_dir_all(proj);
    }
}
