//! Embedded text editors (edtui glue) and their rendering.
//!
//! Everything here reduces to an `EditorEventHandler` + a `RefCell<EditorState>`:
//! the standalone `Editor` overlay (comments, labels, ask/answer, …) and the
//! create-form description both build on the same primitives. Split out of
//! `tui.rs` (yaks-b1cc / b1cc/2).

use std::cell::RefCell;

use edtui::{EditorEventHandler, EditorMode, EditorState, EditorTheme, EditorView, Lines};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use super::{disp_width, markdown};

/// `EditorState` is `RefCell`-wrapped because `EditorView` needs `&mut` at
/// render time, while our `render(&App, ..)` borrows the app immutably.
pub(crate) struct Editor {
    pub(crate) state: RefCell<EditorState>,
    pub(crate) handler: EditorEventHandler,
    pub(crate) single_line: bool,
    /// Whether this editor uses the vim keybinding profile. When true, `Esc`
    /// leaves Insert for Normal mode instead of closing the overlay, so the
    /// full normal-mode keymap is reachable even in single-line fields.
    pub(crate) vim: bool,
    /// Prompt label (bottom-line prefix for fields; header for the body panel).
    pub(crate) label: String,
    pub(crate) action: EditAction,
}

pub(crate) enum EditAction {
    Labels(String),
    Comment(String),
    /// Replace content block `block` (0 = description, 1.. = comments) of `id`
    /// with the typed text: the in-place editor's save (yaks-597d). A new
    /// comment is `Comment` instead.
    Block {
        id: String,
        block: usize,
    },
    Attach(String),
    /// Name a clipboard PNG before attaching it to `id` (empty input keeps
    /// the `default` `paste-<ts>.png` name).
    AttachPaste {
        id: String,
        default: String,
        data: Vec<u8>,
    },
    /// Rename attachment `old` under `.yaks/<id>/`.
    RenameAttachment {
        id: String,
        old: String,
    },
    /// Write the typed text back to the text attachment open in the viewer
    /// (`E` there, yaks-56c1), then reopen the viewer on it. Carries the view
    /// as opened: its path, and the text the edit started from (the dirty
    /// check, and the guard against a file changed on disk meanwhile). The
    /// pane is emptied while the editor is up: the view and its `from` ride
    /// here and go back to `App.doc` on commit or cancel.
    EditAttachment(super::handlers::AttachView, super::Focus),
    /// Append the typed text as a note to the dok open in the viewer (`M`
    /// there, the notes capability): the view rides here as for
    /// `EditAttachment`, and goes back to the pane on commit or cancel.
    NoteOnDok(super::handlers::AttachView, super::Focus),
    /// Create a dok at the typed farm path (`N` on the Doks tab, yaks-1532),
    /// then edit it.
    NewDok,
    SaveView,
    RenameView {
        index: usize,
    },
    /// Raise a `needs` block on this id (default `human`) and record the typed
    /// question as an attributed note. TUI counterpart of CLI `ask`.
    Ask(String),
    /// Answer this id (hands it to an agent: `needs: agent`) and record the
    /// typed reply. TUI counterpart of CLI `answer`.
    Answer(String),
    /// Request work on this id from an agent (`needs: agent`, no prior
    /// question) and record the typed request. TUI counterpart of CLI
    /// `request`.
    Request(String),
    /// Shear the target, first recording the typed comment (if any) as an
    /// attributed note on each yak (yaks-27c6).
    Shear(ShearTarget),
    /// Move the `due:` of these yaks to the typed date (`+1d`, `+1w`, a date;
    /// empty is `+1d`), leaving a `kind: snooze` note on each (yaks-2986).
    Snooze(Vec<String>),
}

/// Which `needs` verb a new-note editor performs on save: `Q` asks, `a`
/// answers (on a yak awaiting a human) or requests (otherwise).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NeedsVerb {
    Ask,
    Answer,
    Request,
}

/// Which yak(s) a shear-comment prompt shears: the single-yak state picker,
/// or the bulk picker over the marked set.
pub(crate) enum ShearTarget {
    One(String),
    Bulk(Vec<String>),
}

/// What a context-sensitive `E` in the detail pane should edit, derived from
/// the line the cursor sits on.
#[derive(Clone, Copy)]
pub(crate) enum EditTarget {
    Title,
    Type,
    Priority,
    Labels,
    /// The external `source:` URL row (yaks-b0b4).
    Source,
    /// The `due:`, `every:` and `wake:` rows (yaks-2986).
    Due,
    Every,
    Wake,
    /// The herd (id prefix) chip row — present in the edit form on a multi-herd
    /// farm; committing a change renames the yak's prefix (yaks-71d1).
    Herd,
    Status,
    /// A content block: `0` = description, `1..` = comments.
    Content(usize),
}

pub(crate) fn make_handler(vim: bool) -> EditorEventHandler {
    if vim {
        EditorEventHandler::vim_mode()
    } else {
        EditorEventHandler::emacs_mode()
    }
}

impl Editor {
    pub(crate) fn new(
        vim: bool,
        single_line: bool,
        label: String,
        initial: &str,
        action: EditAction,
    ) -> Self {
        let mut state = EditorState::new(Lines::from(initial));
        state.set_single_line(single_line);
        // Enter continues markdown lists and quotes (edtui fork, yaks-1f84).
        state.set_markdown_continuation(!single_line);
        // Vim users expect to land in Normal when reviewing existing multiline
        // content; an empty editor (and every single-line field) opens in Insert
        // so you can type immediately.
        state.mode = if vim && !single_line && !initial.is_empty() {
            EditorMode::Normal
        } else {
            EditorMode::Insert
        };
        Editor {
            state: RefCell::new(state),
            handler: make_handler(vim),
            single_line,
            vim,
            label,
            action,
        }
    }

    pub(crate) fn text(&self) -> String {
        self.state.borrow().lines.to_string()
    }
}

/// Insert `s` at an edtui cursor by replaying it as Insert-mode keystrokes, so
/// edtui advances the cursor and records undo exactly as if the user typed it.
/// Works on any embedded editor (the comment `Editor` and the create-form
/// content blocks both reduce to a handler + a `RefCell<EditorState>`).
pub(crate) fn insert_into(handler: &mut EditorEventHandler, state: &RefCell<EditorState>, s: &str) {
    state.borrow_mut().mode = EditorMode::Insert;
    for c in s.chars() {
        let k = KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
        handler.on_key_event(k, &mut state.borrow_mut());
    }
}

/// Bulk-insert pasted `text` at the cursor as literal text (yaks-f2aa). Unlike
/// a keystroke replay this never runs keymap commands (a vim Normal-mode paste
/// inserts, it doesn't execute `dd`…), never triggers Tab ref-completion, and —
/// being one call — costs one redraw instead of one per char. Enters Insert via
/// `SwitchMode` so a paste from Normal is one undo step. CRLF/CR normalize to
/// `\n`; a single-line field flattens newlines to spaces.
pub(crate) fn paste_into(state: &RefCell<EditorState>, text: &str) {
    use edtui::actions::{InsertChar, SwitchMode};
    let mut st = state.borrow_mut();
    if st.mode != EditorMode::Insert {
        st.execute(SwitchMode(EditorMode::Insert));
    }
    let single = st.is_single_line();
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    for c in text.chars() {
        let c = if single && c == '\n' { ' ' } else { c };
        st.execute(InsertChar(c));
    }
}

/// Delete the `n` chars before the cursor by replaying Backspace. Used to drop
/// the typed `<prefix>-` before an autocompleted id is inserted in its place.
pub(crate) fn delete_into(
    handler: &mut EditorEventHandler,
    state: &RefCell<EditorState>,
    n: usize,
) {
    state.borrow_mut().mode = EditorMode::Insert;
    for _ in 0..n {
        let k = KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE);
        handler.on_key_event(k, &mut state.borrow_mut());
    }
}

/// Whether edtui can convert this key without panicking. edtui's
/// `KeyCode: From<crossterm::event::KeyCode>` is `unimplemented!` for anything
/// outside this whitelist (e.g. `BackTab`, `Insert`, the F-keys), so forwarding
/// such a key would panic the whole TUI. Guard every edtui forward with this.
pub(crate) fn edtui_can_handle(code: KeyCode) -> bool {
    matches!(
        code,
        KeyCode::Char(_)
            | KeyCode::Enter
            | KeyCode::Esc
            | KeyCode::Backspace
            | KeyCode::Delete
            | KeyCode::Tab
            | KeyCode::Left
            | KeyCode::Right
            | KeyCode::Up
            | KeyCode::Down
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::PageUp
            | KeyCode::PageDown
    )
}

/// What Tab completes at the cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CompleteKind {
    /// A link to any yak, dok, source or session note: after `<herd>-` (a yak
    /// id) or at the start of a farm-root path (`/doks/`, `/<herd>/doks/`,
    /// `/sources/`, `/sessions/`). One picker offers them all
    /// ([`super::fuzzy::candidates`]).
    Link,
    /// A tag, in a tags field: the form's, the `T` editor's or the filter
    /// drawer's ([`tag_completion`]).
    Tag,
    /// A file or directory of the code checkout, after `code:`.
    Code,
    /// A recent commit of the code repo, after `commit:`.
    Commit,
    /// An attachment of the yak, after `<id>/`.
    Attachment(String),
    /// A heading of a document or a note of a yak, after `#` right behind
    /// the destination.
    Anchor(AnchorOf),
    /// Something of a neighbour farm (yaks-ad4c): after its herd's `<herd>-`
    /// or its `<name>:`.
    Neighbor { name: String, of: NeighborOf },
}

/// What of a neighbour farm Tab offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NeighborOf {
    /// The neighbour's yaks of one herd, after `<herd>-`.
    Yaks(String),
    /// Its link forms (`/`, `code:`, `commit:`), after `<name>:`.
    Forms,
    /// Its doks, sources and session notes, after `<name>:/`.
    Docs,
    /// Its repo's files and directories, after `<name>:code:`.
    Code,
    /// Its repo's recent commits, after `<name>:commit:`.
    Commit,
}

/// What Tab completes beyond the farm's own words: its herds, which are the
/// `<herd>-` prefixes, and its neighbours.
#[derive(Clone, Debug, Default)]
pub(crate) struct LinkScope {
    pub(crate) herds: Vec<String>,
    pub(crate) neighbors: crate::neighbors::Neighbors,
}

impl CompleteKind {
    /// The prefix this completes after, for a message.
    pub(crate) fn what(&self) -> String {
        let form = match self {
            CompleteKind::Link => Form::FarmPath,
            CompleteKind::Tag => return "the tag".into(),
            CompleteKind::Code => Form::Code,
            CompleteKind::Commit => Form::Commit,
            CompleteKind::Attachment(_) => Form::Attachment,
            CompleteKind::Anchor(_) => Form::Anchor,
            CompleteKind::Neighbor { name, of } => {
                return match of {
                    NeighborOf::Yaks(herd) => format!("{herd}-"),
                    NeighborOf::Forms => format!("{name}:"),
                    NeighborOf::Docs => format!("{name}:/"),
                    NeighborOf::Code => format!("{name}:code:"),
                    NeighborOf::Commit => format!("{name}:commit:"),
                };
            }
        };
        LINK_FORMS
            .iter()
            .find(|f| f.form == form)
            .map_or("the link", |f| f.prefix)
            .into()
    }
}

/// What a `#` after a link destination completes: the thing the destination
/// names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AnchorOf {
    /// A yak, by id: its notes.
    Yak(String),
    /// A farm document, by farm-relative path: its headings.
    Doc(String),
}

/// A completion context at the cursor: the whole typed token to drop on
/// commit, and the text after its trigger to seed the picker query with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Completion {
    /// Chars of the typed token to replace with the chosen one.
    pub(crate) len: usize,
    pub(crate) seed: String,
    pub(crate) kind: CompleteKind,
    /// The token sits in a link's destination (`[text](` just before it): the
    /// pick inserts only the destination, not a whole `[text](dest)` link.
    pub(crate) in_dest: bool,
}

/// One link form Tab completes: the table [`completion_context`] reads, the
/// `F1` editor rows list (`keymap/editor.rs`) and `docs/tui.md` ("Completing a
/// link") says. A new form is a row here, a match arm in [`detect`] and a line
/// in the docs (`tests::the_docs_list_every_link_form` fails until it is).
pub(crate) struct LinkForm {
    pub(crate) form: Form,
    /// The prefix, as the popup and the docs write it.
    pub(crate) prefix: &'static str,
    /// What Tab after it offers, as a sentence's tail.
    pub(crate) offers: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    Herd,
    FarmPath,
    Code,
    Commit,
    Attachment,
    Anchor,
    NeighborHerd,
    Neighbor,
}

/// The forms, in the order [`completion_context`] tries them: a longer
/// context before a shorter one that could also match its tail (a path or a
/// `code:` path before the `<herd>-…` its last segment can look like; a
/// neighbour's `<name>:code:…` before `code:`, and its herd after this
/// farm's own, which a link to one of its yaks is never read as).
pub(crate) const LINK_FORMS: &[LinkForm] = &[
    LinkForm {
        form: Form::Anchor,
        prefix: "](dest#",
        offers: "a heading, or a yak's note",
    },
    LinkForm {
        form: Form::Neighbor,
        prefix: "<name>:",
        offers: "a neighbour's doks (/), files (code:) or commits (commit:)",
    },
    LinkForm {
        form: Form::Code,
        prefix: "code:",
        offers: "a file or directory of the code repo",
    },
    LinkForm {
        form: Form::Commit,
        prefix: "commit:",
        offers: "a recent commit of the code repo",
    },
    LinkForm {
        form: Form::FarmPath,
        prefix: "/",
        offers: "a dok, source or session note",
    },
    LinkForm {
        form: Form::Attachment,
        prefix: "<id>/",
        offers: "an attachment of that yak",
    },
    LinkForm {
        form: Form::Herd,
        prefix: "<herd>-",
        offers: "a yak of any herd of the farm",
    },
    LinkForm {
        form: Form::NeighborHerd,
        prefix: "<neighbour herd>-",
        offers: "a yak of a neighbour farm",
    },
];

/// Whether `c` can be part of a link token: anything but a space or a
/// bracket, quote or `#` that ends one.
fn is_link_char(c: char) -> bool {
    !c.is_whitespace()
        && !matches!(
            c,
            '(' | ')' | '[' | ']' | '<' | '>' | '"' | '\'' | '`' | '#'
        )
}

/// The chars of `before` back from `end` that are `ok`, as `(text, start)`.
fn run_back(before: &[char], end: usize, ok: impl Fn(char) -> bool) -> (String, usize) {
    let mut i = end;
    while i > 0 && ok(before[i - 1]) {
        i -= 1;
    }
    (before[i..end].iter().collect(), i)
}

/// The text of the cursor's line up to the cursor.
fn line_before_cursor(state: &RefCell<EditorState>) -> Vec<char> {
    let st = state.borrow();
    let full = st.lines.to_string();
    let line = full.split('\n').nth(st.cursor.row).unwrap_or("");
    line.chars().take(st.cursor.col).collect()
}

/// Whether the token starting at `start` sits right after `](`, the start of
/// a link's destination.
fn after_link_open(before: &[char], start: usize) -> bool {
    start >= 2 && before[start - 2] == ']' && before[start - 1] == '('
}

/// Whether `tok` starts a farm-root document path: `/doks/…`,
/// `/<herd>/doks/…` (the herd is one non-reserved path segment), `/sources/…`
/// or `/sessions/…`.
fn is_doc_path(tok: &str) -> bool {
    let Some(rest) = tok.strip_prefix('/') else {
        return false;
    };
    if ["doks/", "sources/", "sessions/"]
        .iter()
        .any(|d| rest.starts_with(d))
    {
        return true;
    }
    let Some((herd, rest)) = rest.split_once('/') else {
        return false;
    };
    !herd.is_empty()
        && !crate::store::RESERVED_HERD_NAMES.contains(&herd)
        && rest.starts_with("doks/")
}

/// Whether `tok` is a yak id of one of `herds`: `<herd>-<rest>` with a rest.
fn is_yak_id(tok: &str, herds: &[String]) -> bool {
    tok.chars().all(crate::refs::is_ref_char)
        && herds.iter().any(|h| {
            tok.strip_prefix(h.as_str())
                .and_then(|r| r.strip_prefix('-'))
                .is_some_and(|r| !r.is_empty())
        })
}

/// The completion context at the cursor, if any: the first of [`LINK_FORMS`]
/// whose prefix the text before the cursor ends with. The `scope` has the
/// farm's herds (the default one among them), each a `<herd>-` prefix, and its
/// neighbours.
pub(crate) fn completion_context(
    state: &RefCell<EditorState>,
    scope: &LinkScope,
) -> Option<Completion> {
    detect(&line_before_cursor(state), scope)
}

/// [`completion_context`] on the line's chars before the cursor.
fn detect(before: &[char], scope: &LinkScope) -> Option<Completion> {
    LINK_FORMS
        .iter()
        .find_map(|f| detect_form(f.form, before, scope))
}

/// The link forms of a neighbour that follow its `<name>:`, in the order the
/// offer lists them.
const NEIGHBOR_FORMS: [&str; 3] = ["/", "code:", "commit:"];

fn detect_form(form: Form, before: &[char], scope: &LinkScope) -> Option<Completion> {
    let herds = &scope.herds;
    let end = before.len();
    // The whole link-ish token before the cursor, and where it starts.
    let (tok, start) = run_back(before, end, is_link_char);
    let len = end - start;
    let in_dest = after_link_open(before, start);
    let link = |kind: CompleteKind, seed: &str, len: usize, in_dest: bool| Completion {
        len,
        seed: seed.to_string(),
        kind,
        in_dest,
    };
    match form {
        Form::Anchor => {
            // `](<dest>#<partial>`: the partial anchor, then the `#`, then a
            // destination that starts the link.
            let (partial, p) = run_back(before, end, |c| {
                c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.')
            });
            if p == 0 || before[p - 1] != '#' {
                return None;
            }
            let (dest, d) = run_back(before, p - 1, is_link_char);
            if dest.is_empty() || !after_link_open(before, d) {
                return None;
            }
            let of = match crate::links::parse(&dest, crate::links::From::Cli, |id| {
                is_yak_id(id, herds)
            }) {
                crate::links::Link::Yak { id, .. } => AnchorOf::Yak(id),
                crate::links::Link::Farm { path, .. }
                    if dest.starts_with('/') && path.ends_with(".md") =>
                {
                    AnchorOf::Doc(path)
                }
                _ => return None,
            };
            Some(link(CompleteKind::Anchor(of), &partial, end - p, false))
        }
        Form::Code => tok
            .strip_prefix("code:")
            .map(|tail| link(CompleteKind::Code, tail, len, in_dest)),
        Form::Commit => tok
            .strip_prefix("commit:")
            .map(|tail| link(CompleteKind::Commit, tail, len, in_dest)),
        Form::FarmPath => {
            // A bare `/` is a path only as a destination: in prose it is a
            // slash.
            let wanted = is_doc_path(&tok) || (tok == "/" && in_dest);
            wanted.then(|| link(CompleteKind::Link, &tok[1..], len, in_dest))
        }
        Form::Attachment => {
            let (id, tail) = tok.split_once('/')?;
            is_yak_id(id, herds)
                .then(|| link(CompleteKind::Attachment(id.to_string()), tail, len, in_dest))
        }
        Form::Neighbor => {
            let (name, tail) = tok.split_once(':')?;
            scope.neighbors.by_name(name)?;
            let name = name.to_string();
            let (of, seed) = if let Some(t) = tail.strip_prefix('/') {
                (NeighborOf::Docs, t)
            } else if let Some(t) = tail.strip_prefix("code:") {
                (NeighborOf::Code, t)
            } else if let Some(t) = tail.strip_prefix("commit:") {
                (NeighborOf::Commit, t)
            } else if NEIGHBOR_FORMS.iter().any(|f| f.starts_with(tail)) {
                (NeighborOf::Forms, tail)
            } else {
                return None;
            };
            Some(link(
                CompleteKind::Neighbor { name, of },
                seed,
                len,
                in_dest,
            ))
        }
        Form::NeighborHerd => {
            let (tok, start) = run_back(before, end, crate::refs::is_ref_char);
            let (n, tail, herd) = scope.neighbors.iter().find_map(|n| {
                n.herds.iter().find_map(|h| {
                    let tail = tok.strip_prefix(h.as_str())?.strip_prefix('-')?;
                    Some((n, tail, h))
                })
            })?;
            Some(link(
                CompleteKind::Neighbor {
                    name: n.name.clone(),
                    of: NeighborOf::Yaks(herd.to_string()),
                },
                tail,
                end - start,
                after_link_open(before, start),
            ))
        }
        Form::Herd => {
            let (tok, start) = run_back(before, end, crate::refs::is_ref_char);
            herds
                .iter()
                .filter_map(|h| tok.strip_prefix(h.as_str())?.strip_prefix('-'))
                .min_by_key(|tail| tail.len())
                .map(|tail| {
                    link(
                        CompleteKind::Link,
                        tail,
                        end - start,
                        after_link_open(before, start),
                    )
                })
        }
    }
}

/// The tag completion at the cursor of a tags field (the form's, the `T`
/// editor's, the filter drawer's): the run of
/// non-space, non-comma chars before the cursor, seeding the picker. `None`
/// right after a comma or space, or in an empty field (Tab then moves on).
pub(crate) fn tag_completion(state: &RefCell<EditorState>) -> Option<Completion> {
    let st = state.borrow();
    let full = st.lines.to_string();
    let line = full.split('\n').nth(st.cursor.row).unwrap_or("");
    let before: Vec<char> = line.chars().take(st.cursor.col).collect();
    let mut i = before.len();
    while i > 0 && before[i - 1] != ',' && !before[i - 1].is_whitespace() {
        i -= 1;
    }
    (i < before.len()).then(|| Completion {
        len: before.len() - i,
        seed: before[i..].iter().collect(),
        kind: CompleteKind::Tag,
        in_dest: false,
    })
}

/// Replace the partial tag `replaced` chars before the cursor with `tag`, and
/// leave the cursor past a separator so the next Tab is not another completion
/// (yaks-1a16): `", "` after the tag, or, when a comma or space already
/// follows, the cursor stepped over it.
pub(crate) fn insert_tag(
    handler: &mut EditorEventHandler,
    state: &RefCell<EditorState>,
    tag: &str,
    replaced: usize,
) {
    delete_into(handler, state, replaced);
    insert_into(handler, state, tag);
    let next = {
        let st = state.borrow();
        let full = st.lines.to_string();
        let line = full.split('\n').nth(st.cursor.row).unwrap_or("");
        line.chars().nth(st.cursor.col)
    };
    match next {
        Some(c) if c == ',' || c.is_whitespace() => {
            let k = KeyEvent::new(KeyCode::Right, KeyModifiers::NONE);
            handler.on_key_event(k, &mut state.borrow_mut());
        }
        _ => insert_into(handler, state, ", "),
    }
}

/// Short mode label shown next to a vim editor so the current mode is visible.
pub(crate) fn mode_tag(mode: EditorMode) -> &'static str {
    match mode {
        EditorMode::Normal => "NORMAL",
        EditorMode::Insert => "INSERT",
        EditorMode::Visual => "VISUAL",
        EditorMode::Search => "SEARCH",
    }
}

pub(crate) fn mode_style(mode: EditorMode) -> Style {
    let color = match mode {
        EditorMode::Normal => Color::Green,
        EditorMode::Insert => Color::Yellow,
        EditorMode::Visual => Color::Magenta,
        EditorMode::Search => Color::Cyan,
    };
    Style::new().fg(color).add_modifier(Modifier::BOLD)
}

/// Recompute markdown highlights for a multi-line editor buffer and stash them
/// on the state so edtui paints them at render (Normal *and* Insert), in logical
/// coords so they survive edtui's own wrapping. Our own hand-rolled highlighter
/// — no syntect, no C deps. Cheap enough to redo every frame.
///
/// Syntax markers are dim on the cursor's line and `Modifier::HIDDEN` on every
/// other (yaks-9425): the line you are editing shows its markdown, the rest
/// reads like the rendered pane. Hidden cells keep their width, so the editor's
/// display width still equals its text width (no cursor mapping needed).
pub(crate) fn set_md_highlights(state: &mut EditorState) {
    let cursor_row = state.cursor.row;
    let text = state.lines.to_string();
    let mut hl = markdown::Highlighter::new();
    let mut highlights = Vec::new();
    for (row, line) in text.split('\n').enumerate() {
        for sp in hl.line_with(line, row != cursor_row) {
            if sp.len == 0 {
                continue;
            }
            highlights.push(edtui::Highlight::new(
                edtui::Index2::new(row, sp.start),
                edtui::Index2::new(row, sp.start + sp.len - 1),
                sp.style,
            ));
        }
    }
    state.set_highlights(highlights);
}

/// Theme for embedded editors. The cursor cell is styled per mode so Normal vs
/// Insert is visible even without a real hardware cursor shape: a solid block
/// in Normal/Visual, an underline (bar-like) in Insert.
///
/// `base` is set explicitly to the terminal default: edtui's own default is
/// `bg(BLACK).fg(WHITE)`, which would paint every editor surface pitch black
/// instead of matching the pane/overlay it sits on (yaks-5408).
pub(crate) fn editor_theme(mode: EditorMode) -> EditorTheme<'static> {
    let cursor = match mode {
        EditorMode::Insert => Style::new().add_modifier(Modifier::UNDERLINED),
        _ => Style::new().add_modifier(Modifier::REVERSED),
    };
    EditorTheme::default()
        .hide_status_line()
        .block(Block::default())
        .base(Style::default())
        .cursor_style(cursor)
}

pub(crate) fn render_editor_panel(ed: &Editor, frame: &mut Frame, area: Rect) {
    let [head, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    let mode = ed.state.borrow().mode;
    let label_style = Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);
    // Header: prompt label on the left, a mode tag reserved at the right edge
    // (vim only) so it stays visible even when the label is long.
    let tag = mode_tag(mode);
    let tag_w = (disp_width(tag) + 1) as u16;
    if ed.vim && head.width > tag_w {
        let [label_area, tag_area] =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(tag_w)]).areas(head);
        frame.render_widget(
            Paragraph::new(Span::styled(ed.label.clone(), label_style)),
            label_area,
        );
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::raw(" "),
                Span::styled(tag, mode_style(mode)),
            ])),
            tag_area,
        );
    } else {
        frame.render_widget(
            Paragraph::new(Span::styled(ed.label.clone(), label_style)),
            head,
        );
    }
    let mut state = ed.state.borrow_mut();
    set_md_highlights(&mut state);
    let view = EditorView::new(&mut state).theme(editor_theme(mode));
    frame.render_widget(view, body);
}

/// Render `label` + a single-line edtui field across one row.
pub(crate) fn render_query_line(
    label: &str,
    state: &RefCell<EditorState>,
    frame: &mut Frame,
    area: Rect,
) {
    let label_w = (label.chars().count() as u16).min(area.width);
    let [lab, fld] =
        Layout::horizontal([Constraint::Length(label_w), Constraint::Min(0)]).areas(area);
    frame.render_widget(
        Paragraph::new(Span::styled(
            label.to_string(),
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        lab,
    );
    let mut st = state.borrow_mut();
    let mode = st.mode;
    frame.render_widget(
        // Horizontal scroll, not wrap (yaks-4da6): see `render_text_row`.
        EditorView::new(&mut st)
            .theme(editor_theme(mode))
            .single_line(true)
            .wrap(false),
        fld,
    );
}

pub(crate) fn render_line_editor(ed: &Editor, frame: &mut Frame, area: Rect) {
    let mode = ed.state.borrow().mode;
    // Reserve room at the right for a mode tag (vim only), so a single-line
    // field also shows Normal vs Insert now that Normal mode is reachable there.
    if ed.vim {
        let tag = mode_tag(mode);
        let tag_w = (disp_width(tag) + 1) as u16;
        if area.width > tag_w {
            let [main, tag_area] =
                Layout::horizontal([Constraint::Min(0), Constraint::Length(tag_w)]).areas(area);
            render_query_line(&ed.label, &ed.state, frame, main);
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::raw(" "),
                    Span::styled(tag, mode_style(mode)),
                ])),
                tag_area,
            );
            return;
        }
    }
    render_query_line(&ed.label, &ed.state, frame, area);
}

#[cfg(test)]
mod theme_tests {
    use super::*;
    use crate::tui::handle_key;
    use crate::tui::test_support::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    /// edtui's default `base` is `bg(BLACK)`; editors must paint the pane's
    /// own background instead (yaks-5408).
    #[test]
    fn editor_theme_does_not_paint_a_background() {
        for mode in [EditorMode::Normal, EditorMode::Insert, EditorMode::Visual] {
            assert_eq!(editor_theme(mode).base, Style::default());
        }
    }

    #[test]
    fn comment_overlay_paints_no_black_cells() {
        let mut app = editable();
        enter_key(&mut app);
        handle_key(&mut app, key('M'));
        let mut term = Terminal::new(TestBackend::new(72, 14)).unwrap();
        term.draw(|f| crate::tui::render(&app, f)).unwrap();
        let buf = term.backend().buffer();
        assert!(buf.content().iter().all(|c| c.bg != Color::Rgb(0, 0, 0)));
    }

    const MARKED_UP: [&str; 6] = [
        "# A heading",
        "Some **bold**, *italic* and `code` here",
        "A [link](https://example.com/x) and ~~gone~~",
        "> a quoted line",
        "",
        "plain closing line",
    ];

    /// Open the comment editor on `MARKED_UP` with the cursor on `row` and draw
    /// it into a buffer.
    fn comment_editor_buffer(row: usize, w: u16, h: u16) -> ratatui::buffer::Buffer {
        let mut app = editable();
        app.detail_page = h.saturating_sub(3); // as the live loop sets it
        enter_key(&mut app);
        handle_key(&mut app, key('M'));
        match &app.overlay {
            crate::tui::Overlay::BlockEdit(be) => {
                let mut st = be.editor.state.borrow_mut();
                st.lines = Lines::from(MARKED_UP.join("\n").as_str());
                st.cursor = edtui::Index2::new(row, 0);
            }
            _ => panic!("expected the comment editor"),
        }
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| crate::tui::render(&app, f)).unwrap();
        term.backend().buffer().clone()
    }

    /// Find the first cell of `needle` in the buffer and report its modifier.
    fn modifier_at(buf: &ratatui::buffer::Buffer, needle: &str) -> Modifier {
        let area = buf.area;
        for y in 0..area.height {
            let row: Vec<&str> = (0..area.width).map(|x| buf[(x, y)].symbol()).collect();
            let line = row.concat();
            if let Some(at) = line.find(needle) {
                let x = row.concat()[..at].chars().count() as u16;
                return buf[(x, y)].modifier;
            }
        }
        panic!("{needle:?} not drawn:\n{}", buffer_to_string(buf));
    }

    #[test]
    fn markers_are_dim_on_the_cursor_row_and_hidden_elsewhere() {
        // Cursor on the inline-styles line: its `**` stays visible (dim), the
        // heading's `#` and the link's `](` are hidden.
        let buf = comment_editor_buffer(1, 72, 24);
        let text = buffer_to_string(&buf);
        assert!(text.contains("Some **bold**, *italic*"), "{text}");
        assert_eq!(modifier_at(&buf, "**bold"), Modifier::empty());
        assert!(modifier_at(&buf, "# A heading").contains(Modifier::HIDDEN));
        assert!(modifier_at(&buf, "](https").contains(Modifier::HIDDEN));
        assert!(modifier_at(&buf, "> a quoted").contains(Modifier::HIDDEN));
        // Moving the cursor to the link line swaps which rows hide.
        let buf = comment_editor_buffer(2, 72, 24);
        assert!(!modifier_at(&buf, "](https").contains(Modifier::HIDDEN));
        assert!(modifier_at(&buf, "**bold").contains(Modifier::HIDDEN));
    }

    /// Visual check, not a gate: writes the comment editor with the cursor on
    /// row 1 to `target/editor-markers.svg`, and `editor-markers-raw.svg`.
    /// toque's SVG ignores `Modifier::HIDDEN` (it paints the glyph, dim), so the
    /// first file blanks HIDDEN cells the way a terminal honouring SGR 8 does;
    /// the raw one shows what toque draws unmodified.
    /// `cargo test -p yaks editor_markers_svg -- --ignored`
    #[test]
    #[ignore]
    fn editor_markers_svg() {
        let raw = comment_editor_buffer(1, 72, 24);
        let mut shown = raw.clone();
        for cell in shown.content.iter_mut() {
            if cell.modifier.contains(Modifier::HIDDEN) {
                cell.set_symbol(" ");
            }
        }
        std::fs::create_dir_all("target").unwrap();
        std::fs::write("target/editor-markers.svg", toque::buffer_to_svg(&shown)).unwrap();
        std::fs::write("target/editor-markers-raw.svg", toque::buffer_to_svg(&raw)).unwrap();
    }
}

#[cfg(test)]
mod search_after_edit_repro {
    use super::*;
    use edtui::Index2;

    fn keys(h: &mut EditorEventHandler, st: &RefCell<EditorState>, s: &str) {
        for c in s.chars() {
            let k = KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
            h.on_key_event(k, &mut st.borrow_mut());
        }
    }
    fn esc(h: &mut EditorEventHandler, st: &RefCell<EditorState>) {
        h.on_key_event(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut st.borrow_mut(),
        );
    }
    fn enter(h: &mut EditorEventHandler, st: &RefCell<EditorState>) {
        h.on_key_event(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut st.borrow_mut(),
        );
    }

    /// yaks-76ce: `/foo`, edit so the next hit moves, `n` lands on the moved hit.
    #[test]
    fn n_lands_on_the_moved_hit_after_an_edit() {
        let mut h = make_handler(true);
        let st = RefCell::new(EditorState::new(Lines::from("foo\nbar foo\nbaz foo")));
        keys(&mut h, &st, "/foo");
        enter(&mut h, &st);
        assert_eq!(st.borrow().cursor, Index2::new(0, 0));
        keys(&mut h, &st, "n");
        assert_eq!(st.borrow().cursor, Index2::new(1, 4));
        // Edit: go to line 1 start, insert "XXXX" so its hit moves to col 8.
        keys(&mut h, &st, "0iXXXX");
        esc(&mut h, &st);
        assert_eq!(st.borrow().lines.to_string(), "foo\nXXXXbar foo\nbaz foo");
        // From the top, `n` must land on the moved hit (1, 8), not (1, 4).
        keys(&mut h, &st, "gg");
        keys(&mut h, &st, "n");
        assert_eq!(st.borrow().cursor, Index2::new(1, 8));
        keys(&mut h, &st, "n");
        assert_eq!(st.borrow().cursor, Index2::new(2, 4));
        h.on_key_event(
            KeyEvent::new(KeyCode::Char('N'), KeyModifiers::SHIFT),
            &mut st.borrow_mut(),
        );
        assert_eq!(st.borrow().cursor, Index2::new(1, 8));
    }
}
