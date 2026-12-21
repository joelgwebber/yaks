//! The fuzzy picker (go to, add-dep / reparent, link completion) and the inline
//! search box (list search + detail find). Split out of `tui.rs`
//! (yaks-b1cc / b1cc/4). Both are single-line edtui editors; App owns their key
//! handling and the render layer paints their query lines via
//! `editor::render_query_line`, so only the types, their constructors, the
//! candidate ranking, and the results list live here.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};

use edtui::{EditorEventHandler, EditorMode, EditorState, Lines};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, ListState, Paragraph};

use super::doks_tab::DocGroup;
use super::{App, Overlay, make_handler};

/// A filter-as-you-type picker over the farm's yaks, doks, sources and session
/// notes (yaks only for add-dependency and reparent). The
/// query is an edtui single-line editor; candidates are ranked substring
/// matches ([`candidates`]). `RefCell` for the same render-purity reason.
pub(crate) struct FuzzyPick {
    pub(crate) label: String,
    pub(crate) query: RefCell<EditorState>,
    pub(crate) handler: EditorEventHandler,
    /// Ids never offered (self, existing deps/parents, cycle- or loop-forming).
    pub(crate) exclude: HashSet<String>,
    /// When set, the picker offers ONLY these yak ids and document paths
    /// (uncapped), each row tagged with its value: the `B` find-references
    /// picker, where the tag says how that row refers to the subject (`child`,
    /// `depends`, `body:L3`, `L16`, `note:<ts>`, ...).
    pub(crate) only: Option<BTreeMap<String, String>>,
    /// When true, a synthetic top row clears the parent (reparent to root).
    pub(crate) allow_none: bool,
    pub(crate) sel: usize,
    pub(crate) action: FuzzyAction,
    /// The overlay to restore when this picker closes (commit or cancel). Set
    /// when the picker is opened *over* another overlay — e.g. the editor that
    /// ref-autocomplete inserts back into — so closing returns there instead of
    /// to the bare board.
    pub(crate) return_to: Option<Box<Overlay>>,
    /// Chars of the already-typed partial token (e.g. `yaks-`) to delete from the
    /// editor before inserting the chosen id, so autocomplete doesn't duplicate
    /// the prefix. Only meaningful for [`FuzzyAction::InsertRef`].
    pub(crate) replace_len: usize,
    /// The token was typed inside a link's destination (`[x](/doks/…`): insert
    /// only the destination, not a whole `[text](dest)` link.
    pub(crate) dest_only: bool,
    /// Tag completion in the form's `tags` field: offer these `(tag, row text)`
    /// pairs, best first (the farm's known tags, then those in use by count),
    /// instead of the candidates ([`tag_candidates`]).
    pub(crate) tags: Option<Vec<(String, String)>>,
    /// A link completion that lists neither yaks nor documents (`code:`,
    /// `commit:`, `<id>/`, `#`): these rows instead ([`super::linkpick`]).
    pub(crate) rows: Option<super::linkpick::LinkRows>,
    /// The rows that are neither a yak nor a document entry (attachments,
    /// directories, sheds), gathered once when the `#` picker opens
    /// ([`goto_files`]); empty for every other picker, which is how they keep
    /// their kind filters.
    pub(crate) files: Vec<PickFile>,
    /// The ranking of the latest query ([`ranked`]), so a frame and a key
    /// press read it instead of ranking again.
    ranked: RefCell<Option<Ranked>>,
}

pub(crate) enum FuzzyAction {
    AddDep(String),
    Reparent(String),
    /// Insert a markdown link to the pick at the cursor of the editor stashed
    /// in `FuzzyPick::return_to` (link completion while editing).
    InsertRef,
    /// Open the pick in the pane, as following a link to it would (the `#`
    /// picker, yaks-63f3): a yak's detail, a document in the viewer.
    Goto,
}

/// Inline incremental search box. Editing it updates `App.query` (the list's
/// `/`) or `App.register` (the pane's `/`, [`Overlay::Find`]) on every
/// keystroke (live preview); Esc restores the value from before.
pub(crate) struct SearchBox {
    pub(crate) query: RefCell<EditorState>,
    pub(crate) handler: EditorEventHandler,
    /// The `App.query` / `App.register` value before opening, restored on
    /// cancel.
    pub(crate) saved: Option<String>,
    /// Pane find only: `(scroll, line, matched)` of the open dok's `LineNav`
    /// captured when the find opened, restored on cancel so Esc returns to the
    /// pre-find position (vi-like). `None` for the list search box.
    pub(crate) find_origin: Option<(u16, usize, Option<usize>)>,
    /// List search only: `Enter` widens the kept query to All
    /// ([`App::widen`]), as `s` with no query does.
    pub(crate) widen: bool,
}

impl SearchBox {
    pub(crate) fn new(vim: bool, initial: Option<String>) -> Self {
        let seed = initial.clone().unwrap_or_default();
        let mut st = EditorState::new(Lines::from(seed.as_str()));
        st.set_single_line(true);
        st.mode = EditorMode::Insert;
        SearchBox {
            query: RefCell::new(st),
            handler: make_handler(vim),
            saved: initial,
            find_origin: None,
            widen: false,
        }
    }

    pub(crate) fn query_text(&self) -> String {
        self.query.borrow().lines.to_string()
    }
}

impl FuzzyPick {
    pub(crate) fn new(
        vim: bool,
        label: String,
        exclude: HashSet<String>,
        allow_none: bool,
        action: FuzzyAction,
    ) -> Self {
        let mut st = EditorState::new(Lines::from(""));
        st.set_single_line(true);
        st.mode = EditorMode::Insert;
        FuzzyPick {
            label,
            query: RefCell::new(st),
            handler: make_handler(vim),
            exclude,
            only: None,
            allow_none,
            sel: 0,
            action,
            return_to: None,
            replace_len: 0,
            dest_only: false,
            tags: None,
            rows: None,
            files: Vec::new(),
            ranked: RefCell::new(None),
        }
    }

    pub(crate) fn query_text(&self) -> String {
        self.query.borrow().lines.to_string()
    }
}

/// What a picker row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PickKind {
    Yak,
    Dok,
    Source,
    Session,
    /// A file attached to a yak or a dok.
    Attachment,
    /// A directory of the farm: an attachment directory, or a folder of doks.
    Directory,
    /// A worker of the Sheds tab, by actor name.
    Shed,
}

impl PickKind {
    fn of(group: DocGroup) -> Self {
        match group {
            DocGroup::Dok => PickKind::Dok,
            DocGroup::Source => PickKind::Source,
            DocGroup::Session => PickKind::Session,
        }
    }

    /// The row's kind column.
    pub(crate) fn label(self) -> &'static str {
        match self {
            PickKind::Yak => "yak",
            PickKind::Dok => "dok",
            PickKind::Source => "source",
            PickKind::Session => "session",
            PickKind::Attachment => "attach",
            PickKind::Directory => "dir",
            PickKind::Shed => "shed",
        }
    }
}

/// One row of the picker: a yak, a document, or (in `#` only) an attachment,
/// a directory or a shed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Candidate<'a> {
    pub(crate) kind: PickKind,
    /// What the row says it is: a yak's id; a document's farm-relative path;
    /// an attachment's or directory's name under its owner (`yaks-1a2b/x.png`,
    /// `doks/x/`); a shed's actor name.
    pub(crate) key: &'a str,
    /// What opens it: the key for a yak and a document, the link destination
    /// for an attachment or directory, the actor for a shed.
    pub(crate) open: &'a str,
    /// A yak's or document's title; for an attachment or directory its
    /// owner's; for a shed how it is doing.
    pub(crate) title: &'a str,
}

impl Candidate<'_> {
    /// The link destination of the pick: a yak's file, a document's path,
    /// from the farm root (the form every farm link takes).
    pub(crate) fn dest(&self) -> String {
        match self.kind {
            PickKind::Yak => crate::links::yak_link(self.key),
            _ => format!("/{}", self.key),
        }
    }

    /// The markdown link the picker inserts: `[id](dest)` for a yak,
    /// `[title](dest)` for a document (its file name if it has no title).
    pub(crate) fn link(&self) -> String {
        let text = match self.kind {
            PickKind::Yak => self.key,
            _ if self.title.trim().is_empty() => self.key.rsplit('/').next().unwrap_or(self.key),
            _ => self.title.trim(),
        };
        let text = text.replace('[', "\\[").replace(']', "\\]");
        format!("[{text}]({})", self.dest())
    }
}

/// A row of the `#` picker that is not a yak or a document entry: gathered
/// once when it opens ([`goto_files`]), so a keystroke only ranks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PickFile {
    pub(crate) kind: PickKind,
    /// See [`Candidate::key`].
    pub(crate) key: String,
    /// See [`Candidate::open`].
    pub(crate) open: String,
    /// See [`Candidate::title`].
    pub(crate) detail: String,
    /// The kind a `kind:` scope reads the row as: its owner's (a shed's is a
    /// yak's). The narrowing chips (yaks-4d69) give these kinds of their own.
    scope: crate::query::Kind,
    /// The farm-relative file of the yak or document that owns it: its
    /// modified time orders the row.
    owner: Option<String>,
    /// A shed's last write, in seconds.
    at: Option<i64>,
}

/// The `#` picker's attachments, directories and sheds. Attachments are those
/// of every yak and of every document that takes them
/// ([`crate::attachments::attachments_of`], the CLI's rule); a directory is a yak's
/// attachment directory or a document's sibling directory, with the
/// directories inside it, each only when there is something in it. A shed is
/// a worker the Sheds tab has scanned.
pub(crate) fn goto_files(app: &App) -> Vec<PickFile> {
    use crate::address::Address;
    use crate::query::Kind;
    let mut out = Vec::new();
    if let Some(farm) = &app.farm {
        let root = farm.root();
        for t in &app.all {
            let dir = crate::store::yak_rel_dir(&t.id);
            let files = crate::attachments::list_attachments(root, &t.id);
            owned_files(
                &mut out,
                root,
                Owned {
                    dir: &dir,
                    shown: &t.id,
                    open: &t.id,
                    detail: &t.title,
                    scope: Kind::Yak,
                    owner: crate::store::yak_rel(&t.id),
                },
                files,
            );
        }
        for e in app.doks.entries.iter().flatten() {
            let Some(stem) = e.path.strip_suffix(".md") else {
                continue;
            };
            let kind = crate::kinds::of_path(&e.path, None);
            let address = kind.map(|kind| Address::Doc {
                rel: e.path.clone(),
                kind,
            });
            let files = address
                .as_ref()
                .map(|a| {
                    // Directories are its own rows below.
                    let mut v = crate::attachments::attachments_of(root, a);
                    v.retain(|f| !f.is_dir);
                    v
                })
                .unwrap_or_default();
            let open = format!("/{stem}");
            owned_files(
                &mut out,
                root,
                Owned {
                    dir: stem,
                    shown: stem,
                    open: &open,
                    detail: &e.title,
                    scope: match e.group {
                        DocGroup::Dok => Kind::Dok,
                        DocGroup::Source => Kind::Source,
                        DocGroup::Session => Kind::Session,
                    },
                    owner: e.path.clone(),
                },
                files,
            );
        }
    }
    if let Some(snap) = &app.sheds.snapshot {
        for s in snap.sheds() {
            out.push(PickFile {
                kind: PickKind::Shed,
                key: s.name.clone(),
                open: s.name.clone(),
                detail: crate::sheds::status_text(s, snap.report.now),
                scope: Kind::Yak,
                owner: None,
                at: crate::store::parse_ts(&s.last_write).map(|t| t.timestamp()),
            });
        }
    }
    out
}

/// What owns a directory of files: the farm-relative `dir`, the name rows
/// show for it (`shown`), the link destination that opens it (`open`; a yak's
/// is its bare id, a document's starts with `/`), and what the rows say and
/// scope as.
struct Owned<'a> {
    dir: &'a str,
    shown: &'a str,
    open: &'a str,
    detail: &'a str,
    scope: crate::query::Kind,
    owner: String,
}

/// The rows of one owner's directory: a row for the directory when it holds
/// anything, one per attachment `files` and one per directory inside it.
fn owned_files(
    out: &mut Vec<PickFile>,
    root: &std::path::Path,
    o: Owned<'_>,
    files: Vec<crate::attachments::FoundAttachment>,
) {
    let Ok(rd) = std::fs::read_dir(root.join(o.dir)) else {
        return;
    };
    let row = |kind, key: String, open: String| PickFile {
        kind,
        key,
        open,
        detail: o.detail.to_string(),
        scope: o.scope,
        owner: Some(o.owner.clone()),
        at: None,
    };
    let mut subdirs: Vec<String> = rd
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with('.'))
        .collect();
    if files.is_empty() && subdirs.is_empty() {
        return;
    }
    out.push(row(
        PickKind::Directory,
        format!("{}/", o.shown),
        format!("{}/", o.open),
    ));
    subdirs.sort();
    for d in subdirs {
        out.push(row(
            PickKind::Directory,
            format!("{}/{d}/", o.shown),
            format!("{}/{}/", o.open, crate::links::percent_encode_path(&d)),
        ));
    }
    for f in files {
        out.push(row(
            PickKind::Attachment,
            format!("{}/{}", o.shown, f.name),
            format!("{}/{}", o.open, crate::links::percent_encode_path(&f.name)),
        ));
    }
}

/// Whether the picker offers documents as well as yaks: the pickers that
/// open or link anything do (find-references, a `Goto` over [`FuzzyPick::only`],
/// offers the documents among its rows); add-dependency and reparent are about
/// yaks.
pub(crate) fn offers_docs(fp: &FuzzyPick) -> bool {
    matches!(fp.action, FuzzyAction::Goto | FuzzyAction::InsertRef)
}

/// Where a ranked row is.
#[derive(Clone, Copy)]
enum Row {
    Yak(usize),
    Doc(usize),
    File(usize),
}

/// A ranking and what it was made for: the query and the data it ranked.
struct Ranked {
    stamp: (String, u64, usize, usize),
    rows: Vec<Row>,
}

/// Ranked matches over the yaks (and, for a picker that offers them, the
/// documents; for `#`, the attachments, directories and sheds), honoring the
/// picker's exclude set and query. The query is the
/// shared text query, as-you-type ([`crate::query::text`]: whole words, the
/// last a prefix, case and accents ignored, `tag:`/`status:`/`kind:`
/// scopes), matched against a row's id or path, title and tags: a picker
/// names a thing, so bodies are not searched (an attachment or directory is
/// found by its name, not its owner's title). Empty query lists everything
/// (capped). Ranked by [`crate::query::Rank`] (an id or path prefix first,
/// then title hits over tag and id hits), then priority (yaks before
/// everything else), then recency (the index's modified time of the row, or
/// of its owner; newest first, a row with none last), then id or path.
///
/// Ranked once per query and data generation, kept in the picker: a frame and
/// a key press read that.
pub(crate) fn candidates<'a>(app: &'a App, fp: &'a FuzzyPick) -> Vec<Candidate<'a>> {
    let stamp = (
        fp.query_text(),
        app.data_gen,
        app.all.len(),
        app.doks.entries.as_ref().map_or(0, Vec::len),
    );
    let rows = {
        let mut kept = fp.ranked.borrow_mut();
        match &*kept {
            Some(r) if r.stamp == stamp => r.rows.clone(),
            _ => {
                let rows = rank(app, fp);
                *kept = Some(Ranked {
                    stamp,
                    rows: rows.clone(),
                });
                rows
            }
        }
    };
    rows.into_iter()
        .map(|r| match r {
            Row::Yak(i) => {
                let t = &app.all[i];
                Candidate {
                    kind: PickKind::Yak,
                    key: &t.id,
                    open: &t.id,
                    title: &t.title,
                }
            }
            Row::Doc(i) => {
                let e = app.doks.entries.as_ref().map(|v| &v[i]).expect("ranked");
                Candidate {
                    kind: PickKind::of(e.group),
                    key: &e.path,
                    open: &e.path,
                    title: &e.title,
                }
            }
            Row::File(i) => {
                let f = &fp.files[i];
                Candidate {
                    kind: f.kind,
                    key: &f.key,
                    open: &f.open,
                    title: &f.detail,
                }
            }
        })
        .collect()
}

#[cfg(test)]
thread_local! {
    static RANKINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times [`rank`] ran on this thread, so a test can pin that a frame
/// does not rank again.
#[cfg(test)]
pub(crate) fn rankings() -> usize {
    RANKINGS.with(|c| c.get())
}

/// [`candidates`]' ranking, in the rows' order.
fn rank(app: &App, fp: &FuzzyPick) -> Vec<Row> {
    #[cfg(test)]
    RANKINGS.with(|c| c.set(c.get() + 1));
    use super::tree::Item;
    use crate::matcher::Field;
    use crate::query::{self, Ctx, Kind, Loose, Rank};
    let node = query::text(&fp.query_text(), true);
    let cx = Ctx::empty();
    let score = |kind: Kind,
                 key: &str,
                 title: &str,
                 tags: &[String],
                 extra: Vec<(&'static str, Vec<String>)>|
     -> Option<Rank> {
        if node.is_all() {
            return Some(Rank::default());
        }
        let key_name = if kind == Kind::Yak { "id" } else { "path" };
        let mut fields = vec![
            Field::id(key_name, key.to_string()),
            Field::new("title", title.to_string()),
        ];
        fields.extend(tags.iter().map(|t| Field::new("tags", t.clone())));
        let mut values = vec![
            (key_name, vec![key.to_string()]),
            ("title", vec![title.to_string()]),
            ("tags", tags.to_vec()),
        ];
        values.extend(extra);
        let subject = Loose {
            kind,
            values,
            fields,
        };
        node.eval(&subject, &cx)
            .then(|| query::rank(&node, &subject))
    };
    struct Scored<'a> {
        rank: Rank,
        /// A yak's priority; everything else sorts after the yaks of its tier.
        priority: u8,
        at: Option<i64>,
        key: &'a str,
        row: Row,
    }
    let mut scored: Vec<Scored> = Vec::new();
    for (i, t) in app.all.iter().enumerate() {
        if fp.exclude.contains(&t.id) {
            continue;
        }
        if fp.only.as_ref().is_some_and(|o| !o.contains_key(&t.id)) {
            continue;
        }
        let extra = vec![
            ("status", vec![t.status.as_str().to_string()]),
            ("type", vec![t.kind.clone()]),
            ("priority", vec![t.priority.to_string()]),
            ("herd", vec![crate::store::herd_of(&t.id).to_string()]),
        ];
        let Some(rank) = score(Kind::Yak, &t.id, &t.title, &t.tags, extra) else {
            continue;
        };
        scored.push(Scored {
            rank,
            priority: t.priority,
            at: app.modified_at(Item::Yak(t)),
            key: &t.id,
            row: Row::Yak(i),
        });
    }
    if offers_docs(fp) {
        for (i, e) in app.doks.entries.iter().flatten().enumerate() {
            if fp.only.as_ref().is_some_and(|o| !o.contains_key(&e.path)) {
                continue;
            }
            let kind = match e.group {
                DocGroup::Dok => Kind::Dok,
                DocGroup::Source => Kind::Source,
                DocGroup::Session => Kind::Session,
            };
            let extra = vec![("type", vec![e.kind.clone()])];
            let Some(rank) = score(kind, &e.path, &e.title, &e.tags, extra) else {
                continue;
            };
            scored.push(Scored {
                rank,
                priority: u8::MAX,
                at: app.modified_at(Item::Doc(e)),
                key: &e.path,
                row: Row::Doc(i),
            });
        }
    }
    for (i, f) in fp.files.iter().enumerate() {
        let Some(rank) = score(f.scope, &f.key, "", &[], Vec::new()) else {
            continue;
        };
        scored.push(Scored {
            rank,
            priority: u8::MAX,
            at: f.at.or_else(|| app.modified_at_path(f.owner.as_deref()?)),
            key: &f.key,
            row: Row::File(i),
        });
    }
    scored.sort_by(|a, b| {
        b.rank
            .cmp(&a.rank)
            .then(a.priority.cmp(&b.priority))
            .then(b.at.cmp(&a.at))
            .then_with(|| a.key.cmp(b.key))
    });
    // A restricted universe (find-references) is shown whole; the open
    // pickers stay capped.
    let cap = if fp.only.is_some() { usize::MAX } else { 20 };
    scored.into_iter().take(cap).map(|s| s.row).collect()
}

/// The tags of a tag completion matching the query: tag-prefix < tag-substring
/// < text-substring, then the order given (known tags before tags in use).
pub(crate) fn tag_candidates(fp: &FuzzyPick) -> Vec<&(String, String)> {
    let q = fp.query_text().to_lowercase();
    let mut scored: Vec<(u8, &(String, String))> = Vec::new();
    for t in fp.tags.iter().flatten() {
        let tag = t.0.to_lowercase();
        let score = if q.is_empty() || tag.starts_with(&q) {
            0
        } else if tag.contains(&q) {
            1
        } else if t.1.to_lowercase().contains(&q) {
            2
        } else {
            continue;
        };
        scored.push((score, t));
    }
    // Stable: equal scores keep the order the opener gave.
    scored.sort_by_key(|(score, _)| *score);
    scored.into_iter().take(20).map(|(_, t)| t).collect()
}

/// Number of selectable rows (candidates plus the optional clear-parent row).
pub(crate) fn fuzzy_total(app: &App, fp: &FuzzyPick) -> usize {
    if fp.tags.is_some() {
        return tag_candidates(fp).len();
    }
    if let Some(rows) = &fp.rows {
        return rows.ranked(&fp.query_text()).len();
    }
    candidates(app, fp).len() + fp.allow_none as usize
}

pub(crate) fn render_fuzzy_results(app: &App, fp: &FuzzyPick, frame: &mut Frame, area: Rect) {
    let [head, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    if fp.tags.is_some() {
        return render_tag_results(fp, frame, area);
    }
    if let Some(rows) = &fp.rows {
        return render_link_rows(fp, rows, frame, area);
    }
    let cands = candidates(app, fp);
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!("{}  ({} matches)", fp.label, cands.len()),
            Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )),
        head,
    );
    let mut items: Vec<ListItem> = Vec::new();
    if fp.allow_none {
        items.push(ListItem::new(Line::from(Span::styled(
            "(clear parent — make top-level)",
            Style::new().fg(Color::DarkGray),
        ))));
    }
    // The list's row (`super::row`): a key column as wide as the widest
    // key on offer (a document's display key, cut in the middle), the meta
    // (a yak's priority, type and status; any other row's kind), the title.
    let cols: Vec<crate::columns::Columns> = cands
        .iter()
        .map(|c| {
            let col = match c.kind {
                PickKind::Yak => match app.task(c.key) {
                    Some(t) => crate::columns::Columns::yak(t, app.clock.now(), app.clock.zone()),
                    None => crate::columns::Columns::other(c.key.to_string(), "yak", c.title, &[]),
                },
                PickKind::Dok | PickKind::Source | PickKind::Session => {
                    let e = app.doks.entries.iter().flatten().find(|e| e.path == c.key);
                    let kind = e.map_or(c.kind.label(), |e| e.kind.as_str());
                    let tags = e.map_or(&[][..], |e| e.tags.as_slice());
                    crate::columns::Columns::doc(
                        c.key,
                        kind,
                        c.title,
                        tags,
                        crate::columns::KeyForm::Flat,
                    )
                }
                _ => {
                    crate::columns::Columns::other(c.key.to_string(), c.kind.label(), c.title, &[])
                }
            };
            // Find-references: how this yak or document refers to the subject,
            // ahead of the title. (A right-edge `Badge::Note` is dropped
            // unless the whole title fits, and here the tag is the point of
            // the row.)
            match fp.only.as_ref().and_then(|o| o.get(c.key)) {
                Some(tag) => crate::columns::Columns {
                    title: format!("[{tag}] {}", col.title),
                    ..col
                },
                None => col,
            }
        })
        .collect();
    let key_w =
        crate::columns::key_width(cols.iter().map(|c| c.key_width()), crate::columns::KEY_W);
    let row_frame = super::row::Frame {
        key_w,
        meta_w: super::row::meta_w(&cols),
        width: body.width as usize,
        multi_herd: app.is_multi_herd(),
    };
    for c in &cols {
        items.push(ListItem::new(super::row::line(
            c,
            row_frame,
            super::row::Marks::default(),
        )));
    }
    let total = cands.len() + fp.allow_none as usize;
    let mut state = ListState::default();
    if total > 0 {
        state.select(Some(fp.sel.min(total - 1)));
    }
    frame.render_stateful_widget(
        List::new(items).highlight_style(Style::new().bg(toque::theme::selected())),
        body,
        &mut state,
    );
}

/// The tag picker's rows: the tag, then its description (a known tag) or how
/// many yaks carry it (a tag only in use).
fn render_tag_results(fp: &FuzzyPick, frame: &mut Frame, area: Rect) {
    let [head, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    let cands = tag_candidates(fp);
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!("{}  ({} matches)", fp.label, cands.len()),
            Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )),
        head,
    );
    let items: Vec<ListItem> = cands
        .iter()
        .map(|(tag, text)| {
            ListItem::new(Line::from(vec![
                Span::raw(format!("{tag}  ")),
                Span::styled(text.clone(), Style::new().fg(Color::DarkGray)),
            ]))
        })
        .collect();
    let mut state = ListState::default();
    if !cands.is_empty() {
        state.select(Some(fp.sel.min(cands.len() - 1)));
    }
    frame.render_stateful_widget(
        List::new(items).highlight_style(Style::new().bg(toque::theme::selected())),
        body,
        &mut state,
    );
}

/// The rows of a `code:`, `commit:`, `<id>/` or `#` completion: the name, then
/// what it says, dimmed.
fn render_link_rows(
    fp: &FuzzyPick,
    rows: &super::linkpick::LinkRows,
    frame: &mut Frame,
    area: Rect,
) {
    let [head, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    let cands = rows.ranked(&fp.query_text());
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!("{}  ({} matches)", fp.label, cands.len()),
            Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )),
        head,
    );
    let items: Vec<ListItem> = cands
        .iter()
        .map(|r| {
            ListItem::new(Line::from(vec![
                Span::raw(format!("{}  ", r.name)),
                Span::styled(r.detail.clone(), Style::new().fg(Color::DarkGray)),
            ]))
        })
        .collect();
    let mut state = ListState::default();
    if !cands.is_empty() {
        state.select(Some(fp.sel.min(cands.len() - 1)));
    }
    frame.render_stateful_widget(
        List::new(items).highlight_style(Style::new().bg(toque::theme::selected())),
        body,
        &mut state,
    );
}
