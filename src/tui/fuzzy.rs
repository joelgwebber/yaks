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
use crate::model::Status;

/// A filter-as-you-type picker over the farm's yaks, doks, sources and session
/// notes (yaks only for add-dependency, reparent and find-references). The
/// query is an edtui single-line editor; candidates are ranked substring
/// matches ([`candidates`]). `RefCell` for the same render-purity reason.
pub(crate) struct FuzzyPick {
    pub(crate) label: String,
    pub(crate) query: RefCell<EditorState>,
    pub(crate) handler: EditorEventHandler,
    /// Ids never offered (self, existing deps/parents, cycle- or loop-forming).
    pub(crate) exclude: HashSet<String>,
    /// When set, the picker offers ONLY these ids (uncapped), each row tagged
    /// with its value: the `B` find-references picker, where the tag says how
    /// that yak refers to the subject (`child`, `depends`, `body:L3`, ...).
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
        }
    }
}

/// One row of the picker: a yak or a document.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Candidate<'a> {
    pub(crate) kind: PickKind,
    /// A yak's id; a document's farm-relative path.
    pub(crate) key: &'a str,
    pub(crate) title: &'a str,
    /// A yak's status (the row's emoji); `None` for a document.
    pub(crate) status: Option<Status>,
    /// A yak's priority; a document sorts after the yaks of its tier.
    priority: u8,
}

impl Candidate<'_> {
    /// The link destination of the pick: a yak's file, a document's path,
    /// from the farm root (the form every farm link takes).
    pub(crate) fn dest(&self) -> String {
        match self.kind {
            PickKind::Yak => format!("/{}/yaks/{}.md", crate::store::herd_of(self.key), self.key),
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

/// Whether the picker offers documents as well as yaks: the pickers that
/// open or link anything do; add-dependency, reparent and find-references are
/// about yaks.
pub(crate) fn offers_docs(fp: &FuzzyPick) -> bool {
    fp.only.is_none() && matches!(fp.action, FuzzyAction::Goto | FuzzyAction::InsertRef)
}

/// Ranked matches over the yaks (and, for a picker that offers them, the
/// documents), honoring the picker's exclude set and query. The query is the
/// shared text query, as-you-type ([`crate::query::text`]: whole words, the
/// last a prefix, case and accents ignored, `tag:`/`status:`/`kind:`
/// scopes), matched against a row's id or path, title and tags: a picker
/// names a thing, so bodies are not searched. Empty query lists everything
/// (capped). Ranked by [`crate::query::Rank`] (an id or path prefix first,
/// then title hits over tag and id hits), then priority (yaks before
/// documents), then id or path.
pub(crate) fn candidates<'a>(app: &'a App, fp: &FuzzyPick) -> Vec<Candidate<'a>> {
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
    let mut scored: Vec<(Rank, Candidate)> = Vec::new();
    for t in &app.all {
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
        let Some(score) = score(Kind::Yak, &t.id, &t.title, &t.tags, extra) else {
            continue;
        };
        scored.push((
            score,
            Candidate {
                kind: PickKind::Yak,
                key: &t.id,
                title: &t.title,
                status: Some(t.status),
                priority: t.priority,
            },
        ));
    }
    if offers_docs(fp) {
        for e in app.doks.entries.iter().flatten() {
            let kind = match e.group {
                DocGroup::Dok => Kind::Dok,
                DocGroup::Source => Kind::Source,
                DocGroup::Session => Kind::Session,
            };
            let extra = vec![("type", vec![e.kind.clone()])];
            let Some(score) = score(kind, &e.path, &e.title, &e.tags, extra) else {
                continue;
            };
            scored.push((
                score,
                Candidate {
                    kind: PickKind::of(e.group),
                    key: &e.path,
                    title: &e.title,
                    status: None,
                    priority: u8::MAX,
                },
            ));
        }
    }
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(a.1.priority.cmp(&b.1.priority))
            .then_with(|| a.1.key.cmp(b.1.key))
    });
    // A restricted universe (find-references) is shown whole; the open
    // pickers stay capped.
    let cap = if fp.only.is_some() { usize::MAX } else { 20 };
    scored.into_iter().take(cap).map(|(_, c)| c).collect()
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
    candidates(app, fp).len() + fp.allow_none as usize
}

pub(crate) fn render_fuzzy_results(app: &App, fp: &FuzzyPick, frame: &mut Frame, area: Rect) {
    let [head, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    if fp.tags.is_some() {
        return render_tag_results(fp, frame, area);
    }
    let cands = candidates(app, fp);
    let kinds = offers_docs(fp);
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
    for c in &cands {
        // Status emoji (matching the list, tab bar and detail pane) rather than
        // a bracketed letter glyph; a document has none (its kind says what it
        // is, in the picker that offers more than yaks).
        let mut spans = vec![Span::raw(match c.status {
            Some(s) => format!("{}  ", s.emoji()),
            None if kinds => "    ".to_string(),
            None => String::new(),
        })];
        if kinds {
            spans.push(Span::styled(
                format!("{:<8}", c.kind.label()),
                Style::new().fg(Color::Blue),
            ));
        }
        spans.push(Span::styled(
            format!("{} ", c.key),
            Style::new().fg(Color::DarkGray),
        ));
        // Find-references: how this yak refers to the subject.
        if let Some(tag) = fp.only.as_ref().and_then(|o| o.get(c.key)) {
            spans.push(Span::styled(
                format!("[{tag}] "),
                Style::new().fg(Color::Yellow),
            ));
        }
        spans.push(Span::raw(c.title.to_string()));
        items.push(ListItem::new(Line::from(spans)));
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
