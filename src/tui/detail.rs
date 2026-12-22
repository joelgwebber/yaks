//! Structured, navigable detail-pane model. Ported from Python `yaktui.detail`
//! + `yaklib.links`. `build` turns a task into display lines where the parent,
//! dependencies, children, source, and any task-id references in the body carry
//! link targets; `jumplist` flattens those targets in reading order for the
//! Tab/Enter jump navigation. No regex (hand-rolled id/URL scan).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::markdown::MdSpan;
use super::when::Clock;
use super::{content, mdrender, palette};
use crate::model::{Status, Task};
use ratatui::style::Modifier;

/// Where a link points.
#[derive(Clone, PartialEq, Debug)]
pub enum Target {
    Task(String),
    /// One note of a yak (`yaks-1a2b#2026-11-04T22:13:03Z`, yaks-c5bd): opens
    /// the yak with the cursor on that note's header row. `anchor` is the
    /// fragment as [`crate::links::note_anchor`] writes it.
    Note {
        id: String,
        anchor: String,
    },
    Url(String),
    /// A markdown image link `![alt](path)` — an attached artifact, opened
    /// externally (path is relative to the farm's `.yaks/` root).
    Artifact(String),
    /// A link to a repo source file (`../src/foo.rs#L12-L40`, optionally
    /// pinned `../blob/<sha>/…`), see [`super::source`]. `path` is relative
    /// to the repo root; `lines` is 1-based inclusive.
    Source {
        path: String,
        lines: Option<(u32, u32)>,
        rev: Option<String>,
    },
    /// A footnote reference `[n]` (the number it renders as): following it
    /// moves the line cursor to the definition at the end of the same block.
    Footnote(String),
    /// A farm document by its farm-relative path (a dok, a source, any farm
    /// file; yaks-7395), optionally pinned to a farm commit and anchored at a
    /// heading or lines. Opened in the text viewer.
    Farm {
        path: String,
        rev: Option<String>,
        anchor: Option<crate::links::Anchor>,
    },
    /// An anchor in the same document (`#section`, `#L12`).
    Local(crate::links::Anchor),
    /// A commit of the code repository (`commit:<sha>`, a note's `commit:` and
    /// `source:` fields, yaks-3f90): opens the commit view. `sha` is kept as
    /// written (full in a note field); only the display is short.
    Commit {
        sha: String,
    },
}

impl Target {
    /// The link as [`crate::links`] sees it, for `peek` (`None` for a yak id,
    /// a URL, a footnote, or an in-document anchor, which needs its
    /// document: see [`super::handlers::AttachView::peek_link`]).
    pub fn as_link(&self) -> Option<crate::links::Link> {
        use crate::links::{Anchor, Link};
        Some(match self {
            Target::Farm { path, rev, anchor } => Link::Farm {
                path: path.clone(),
                rev: rev.clone(),
                anchor: anchor.clone(),
            },
            Target::Source { path, lines, rev } => Link::Code {
                path: path.clone(),
                rev: rev.clone(),
                anchor: lines.map(|(a, b)| Anchor::Lines(a, b)),
            },
            Target::Artifact(p) => {
                let rel = p.strip_prefix(".yaks/").unwrap_or(p);
                let (id, name) = rel.split_once('/')?;
                Link::Attachment {
                    id: id.to_string(),
                    name: crate::links::percent_decode(name),
                    anchor: None,
                }
            }
            Target::Commit { sha } => Link::Commit { sha: sha.clone() },
            Target::Task(_)
            | Target::Note { .. }
            | Target::Url(_)
            | Target::Footnote(_)
            | Target::Local(_) => {
                return None;
            }
        })
    }
}

/// Styling hint for a detail line.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Field,
    Section,
    /// A field carrying a warning accent (e.g. the `needs` blocker), styled
    /// distinctly from a plain `Field` in `render_dline`.
    Warn,
    Body,
    Empty,
    /// One row of the in-place block editor's region (yaks-597d): the row
    /// model reserves the rows, `render_detail` draws the editor over them.
    Editor,
}

/// One display line plus any link spans it carries (col + len in chars).
#[derive(PartialEq, Debug)]
pub struct DLine {
    pub text: String,
    pub kind: Kind,
    pub links: Vec<(usize, usize, Target)>,
    /// Markdown highlight spans (char col + len) for body lines. Rendered
    /// beneath the link/find layers so a link inside emphasis still wins.
    pub md: Vec<MdSpan>,
    /// True when this line is a wrapped continuation of the previous one (set by
    /// [`wrap`]). Lets yank rejoin a soft-wrapped line back into one logical line.
    pub cont: bool,
    /// For a body row: where it came from, so yank can copy source and `E`
    /// can open the right block at the right line.
    pub src: Option<Src>,
    /// For a row of a no-wrap block (code, table): which block, and the gutter
    /// that stays put when the block scrolls sideways (yaks-c733). Such a row
    /// may be wider than the pane; `render_dline` clips it.
    pub nowrap: Option<mdrender::NoWrap>,
    /// For one of the rows an inline image reserves (yaks-0bf0): which image
    /// and which of its rows this is. The row's text is blank; `render_detail`
    /// draws the image over the whole run of rows.
    pub image: Option<ImageSlot>,
}

/// One row of the block an inline image reserves in the detail pane.
#[derive(Clone, PartialEq, Debug)]
pub struct ImageSlot {
    /// The image file on disk (for a pinned image, where the farm has it
    /// today: its bytes are read at `rev`).
    pub path: PathBuf,
    /// The root of the farm `path` is in (a neighbour's, for its document),
    /// which a pinned image's bytes are read from.
    pub root: PathBuf,
    /// The farm commit the picture is read at, for a pinned image.
    pub rev: Option<String>,
    /// Display columns the picture is indented by: its container's gutter.
    pub x: u16,
    /// The image's size in cells.
    pub cols: u16,
    pub rows: u16,
    /// This row's index within the image's `rows` (0 = its first row).
    pub row: u16,
}

/// What the layout needs to reserve rows for inline images: where the farm
/// is, how a link resolves (`App::resolve`, the one resolver), the terminal's
/// cell size in pixels, and the tallest an image without an explicit size
/// may be. `None` (no farm, or `inline_images: false`) keeps every image a
/// `🖼 alt` link row.
#[derive(Clone, Copy)]
pub struct ImageEnv<'a> {
    pub root: &'a Path,
    pub cell_px: (u16, u16),
    pub max_rows: u16,
    /// The farm commit the document is pinned to (`x.md@sha`): its images,
    /// unless they pin one themselves, are drawn as they were there.
    pub rev: Option<&'a str>,
    /// What a link names, as [`super::App::resolve`] says.
    pub resolve: &'a dyn Fn(crate::links::Link) -> crate::locate::Place,
}

impl DLine {
    /// Identity of the no-wrap block this row belongs to: (content block,
    /// block id within it). Rows sharing a key scroll together.
    pub fn nowrap_key(&self) -> Option<(usize, usize)> {
        Some((self.src?.block, self.nowrap?.id))
    }
}

/// A body row's origin: content block (0 = description, 1.. = comments) and
/// the inclusive 0-based line range within that block's text. A comment's
/// header row has `lines: None`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Src {
    pub block: usize,
    pub lines: Option<(usize, usize)>,
}

/// The widest row (display columns, prefix included) of each no-wrap block,
/// keyed by [`DLine::nowrap_key`]. A block scrolls sideways at most this much
/// minus the pane width.
pub fn nowrap_extents(lines: &[DLine]) -> std::collections::HashMap<(usize, usize), usize> {
    let mut out = std::collections::HashMap::new();
    for l in lines {
        if let Some(key) = l.nowrap_key() {
            let w = l.text.chars().map(char_disp).sum();
            let e: &mut usize = out.entry(key).or_default();
            *e = (*e).max(w);
        }
    }
    out
}

/// A content block being edited in place: its rows in the detail model are
/// replaced by a header and `rows` editor rows (`Kind::Editor`), so scroll,
/// cursor and hit arithmetic see the editor as N ordinary rows.
#[derive(Clone, PartialEq, Debug)]
pub struct EditSlot {
    /// The content block being edited; `None` = a new comment after the last.
    pub block: Option<usize>,
    /// Rows the editor occupies (below the header).
    pub rows: usize,
    /// Header label of a new comment (`you · now`); an existing block keeps
    /// its own.
    pub label: String,
    /// Candidate hints for the header, longest first; the first that fits the
    /// pane is drawn.
    pub hints: Vec<String>,
}

/// A single navigable target, located at a line + starting column.
pub struct Jump {
    pub line: usize,
    pub col: usize,
    pub target: Target,
}

fn is_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

/// A field row whose value is a tag list (`#a #b`), in the tag style: the
/// one every surface shows tags in ([`crate::tui::palette::tag`]).
pub(crate) fn tags_row(label: &str, value: &str) -> DLine {
    let mut row = field(label, value);
    let start = label.chars().count().max(13);
    let len = value.chars().count();
    if value.starts_with('#') && len > 0 {
        row.md.push(MdSpan {
            start,
            len,
            style: crate::tui::palette::tag(),
        });
    }
    row
}

/// Frontmatter fields as field rows, the one renderer behind a document's
/// header and a yak's unmodeled fields: `key:` in the label column, then a
/// scalar, or a list of scalars joined with `, ` (tags in the tag style, as
/// every surface shows them). A value a row can't flatten (a list of maps,
/// a block) shows its YAML lines as written.
pub(crate) fn field_rows(
    fields: &crate::fields::Fields,
    linked: Option<&FieldLinks>,
) -> Vec<DLine> {
    use crate::fields::Value;
    let scalars = |items: &[Value]| {
        items
            .iter()
            .map(|i| i.as_str().map(String::from))
            .collect::<Option<Vec<_>>>()
    };
    let mut out = Vec::new();
    for (key, value) in fields.iter() {
        let label = format!("{key}:");
        if let Some(fl) = linked.filter(|f| f.keys.iter().any(|k| k == key)) {
            if let Some(rows) = linked_rows(&label, value.as_ref(), fl) {
                out.extend(rows);
                continue;
            }
        }
        let flat = value.as_ref().and_then(|v| match v {
            Value::Null => Some(String::new()),
            Value::List(items) if key == "tags" => {
                scalars(items).map(|v| crate::model::tags_display(&v))
            }
            Value::List(items) => scalars(items).map(|v| v.join(", ")),
            Value::Map(_) => None,
            other => other.as_str().map(String::from),
        });
        match flat {
            Some(v) if key == "tags" => out.push(tags_row(&label, &v)),
            Some(v) => out.push(field(&label, &v)),
            None => {
                for l in fields.raw(key).unwrap_or("").split('\n') {
                    let mut row = field("", l.trim_end());
                    row.text = l.trim_end().to_string();
                    out.push(row);
                }
            }
        }
    }
    out
}

/// What draws a document's link-typed frontmatter fields (`sources:`,
/// `part_of:`, `superseded_by:`, a schema's `link` fields) as the titles of
/// what they name ([`field_rows`]).
pub(crate) struct FieldLinks<'a> {
    /// The frontmatter keys that hold links ([`crate::farm::Farm::link_keys`]).
    pub keys: &'a [String],
    /// The yak ids, to tell a yak id from a path.
    pub known: &'a HashSet<&'a str>,
    /// What a link is drawn as ([`crate::farm::Farm::link_title`]).
    pub title: &'a dyn Fn(&crate::links::Link) -> crate::links::Titled,
}

/// A link-typed field, one row per entry: the entry's title as a link the
/// cursor can follow (the stored path shows in the status line, as any
/// link's destination does), the raw text in the broken-link style when it
/// names nothing, and the raw text when it is not a document to read a title
/// from. `None` when the value is not a scalar or a list of scalars (a list
/// of maps keeps its YAML lines), or is empty.
fn linked_rows(
    label: &str,
    value: Option<&crate::fields::Value>,
    fl: &FieldLinks,
) -> Option<Vec<DLine>> {
    use crate::fields::Value;
    use crate::links::{self, Titled};
    let entries: Vec<&str> = match value? {
        Value::List(items) => items.iter().map(|i| i.as_str()).collect::<Option<_>>()?,
        v => vec![v.as_str()?],
    };
    if entries.iter().any(|e| e.trim().is_empty()) || entries.is_empty() {
        return None;
    }
    // The value column: 13, or past a longer label (`superseded_by:`).
    let start = label.chars().count().max(12) + 1;
    let mut out = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        let entry = entry.trim();
        let head = if i == 0 { label } else { "" };
        let link = links::parse(entry, links::From::Cli, |s| fl.known.contains(s));
        let mut row = field("", "");
        let titled = (fl.title)(&link);
        let shown = match &titled {
            Titled::Title(t) => t.split_whitespace().collect::<Vec<_>>().join(" "),
            Titled::Broken | Titled::Plain => entry.to_string(),
        };
        row.text = format!("{head:<start$}{shown}");
        let len = shown.chars().count();
        match titled {
            Titled::Title(_) => {
                row.links.push((
                    start,
                    len,
                    mdrender::link_target(entry, links::From::Cli, fl.known),
                ));
                // A row with a link is not given the label colour by the
                // renderer, so the label carries it.
                if !head.is_empty() {
                    row.md.push(MdSpan {
                        start: 0,
                        len: head.chars().count(),
                        style: palette::marker(),
                    });
                }
            }
            Titled::Broken => row.md.push(MdSpan {
                start,
                len,
                style: palette::broken_link(),
            }),
            Titled::Plain => {}
        }
        out.push(row);
    }
    Some(out)
}

fn field(label: &str, value: &str) -> DLine {
    DLine {
        text: format!("{label:<13}{value}"),
        kind: Kind::Field,
        links: vec![],
        md: vec![],
        cont: false,
        src: None,
        nowrap: None,
        image: None,
    }
}

/// Like [`field`] but flagged [`Kind::Warn`] so the whole line reads as a
/// blocker accent (the `needs` block).
fn warn_field(label: &str, value: &str) -> DLine {
    DLine {
        text: format!("{label:<13}{value}"),
        kind: Kind::Warn,
        links: vec![],
        md: vec![],
        cont: false,
        src: None,
        nowrap: None,
        image: None,
    }
}

fn section(text: &str) -> DLine {
    DLine {
        text: text.into(),
        kind: Kind::Section,
        links: vec![],
        md: vec![],
        cont: false,
        src: None,
        nowrap: None,
        image: None,
    }
}

fn empty() -> DLine {
    DLine {
        text: String::new(),
        kind: Kind::Empty,
        links: vec![],
        md: vec![],
        cont: false,
        src: None,
        nowrap: None,
        image: None,
    }
}

fn status_word(s: Status) -> &'static str {
    match s {
        Status::Hairy => "hairy",
        Status::Shaving => "shaving",
        Status::Shorn => "shorn",
        Status::Dead => "dead",
    }
}

fn opt_date(o: &Option<String>, clock: &Clock) -> String {
    match o {
        Some(s) => clock.format(s),
        None => "-".to_string(),
    }
}

/// A "glyph id  title" reference line whose id is a link target. `glyph` is a
/// status emoji (display width 2 but a single `char`); link offsets below are
/// char indices, which `render_dline` styles as relative span flow, so the
/// wide emoji doesn't skew the id highlight.
fn ref_line(prefix: String, glyph: &str, id: &str, title: &str, exists: bool) -> DLine {
    let head = format!("{prefix}{glyph} ");
    let col = head.chars().count();
    let text = format!("{head}{id}  {title}");
    let links = if exists {
        vec![(col, id.chars().count(), Target::Task(id.to_string()))]
    } else {
        vec![]
    };
    DLine {
        text,
        kind: Kind::Field,
        links,
        md: vec![],
        cont: false,
        src: None,
        nowrap: None,
        image: None,
    }
}

/// The `Code:` rows of a yak's detail: one per commit its notes record
/// (`kind short-sha · when`, the sha a [`Target::Commit`] link), newest first,
/// then one per checkpoint branch. Read without git, so a host commit URL in a
/// note's text is not counted here (it still opens when followed); `yaks land`
/// and `update --commit` also write the `commit:` field, which is.
fn code_rows(task: &Task, clock: &Clock, out: &mut Vec<DLine>) {
    let notes = crate::store::parse_notes(&task.body);
    let commits = crate::yakcommits::collect(&notes, &|l| l);
    let branches = crate::yakcommits::branches(&notes);
    if commits.is_empty() && branches.is_empty() {
        return;
    }
    out.push(empty());
    let mut first = true;
    let mut head = || {
        let h = format!("{:<13}", if first { "Code:" } else { "" });
        first = false;
        h
    };
    for r in commits.iter().rev() {
        let h = head();
        let short: String = r.commit.chars().take(7).collect();
        let lead = format!("{h}{} ", r.kind);
        let col = lead.chars().count();
        let when = clock.format(&r.ts);
        out.push(DLine {
            text: format!("{lead}{short} · {when}"),
            kind: Kind::Field,
            links: vec![(
                col,
                short.chars().count(),
                Target::Commit {
                    sha: r.commit.to_ascii_lowercase(),
                },
            )],
            md: vec![],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        });
    }
    for ((remote, branch), _) in &branches {
        let h = head();
        out.push(field(&h, &format!("branch {remote}/{branch}")));
    }
}

/// [`build_at`] against the pinned test clock (see [`Clock::app_default`]).
#[cfg(test)]
pub fn build(task: &Task, all: &[Task]) -> Vec<DLine> {
    build_at(task, all, &Clock::app_default(), 0, None, None, 0, None)
}

/// `clock` renders the Created/Modified timestamps (relative to its "now", in
/// its timezone). `modified` is the yak file's modified time in seconds (the
/// index's: the last commit that changed it on purpose), `None` until the
/// index has answered.
#[allow(clippy::too_many_arguments)]
pub fn build_at(
    task: &Task,
    all: &[Task],
    clock: &Clock,
    width: usize,
    edit: Option<&EditSlot>,
    images: Option<&ImageEnv>,
    attachments: usize,
    modified: Option<i64>,
) -> Vec<DLine> {
    let by_id: HashMap<&str, &Task> = all.iter().map(|t| (t.id.as_str(), t)).collect();
    let known: HashSet<&str> = by_id.keys().copied().collect();

    let labels = if task.tags.is_empty() {
        "-".to_string()
    } else {
        crate::model::tags_display(&task.tags)
    };
    // Whether the farm spans more than one herd (id prefix). Mirrors the
    // App-level `is_multi_herd` present-prefix rule (a herd is a dashed id
    // prefix), so the Herd field appears exactly when the id colour / create
    // picker do — and stays absent (no noise) on a single-herd farm.
    let multi_herd = {
        let mut prefixes: HashSet<&str> = HashSet::new();
        for t in all {
            if let Some((p, _)) = t.id.split_once('-') {
                prefixes.insert(p);
            }
        }
        prefixes.len() > 1
    };
    // The id is the pane shell's header (`render::yak_header`), fixed above
    // these rows, as a document's path is above its frontmatter.
    let mut out = vec![
        field("Title:", &task.title),
        field(
            "Status:",
            &format!("{} {}", task.status.emoji(), status_word(task.status)),
        ),
    ];
    // A `needs` block is state worth seeing next to Status (mirrors CLI `show`).
    // An open question carries a warning accent (Kind::Warn) so it reads as a
    // blocker; one awaiting an agent (`needs: agent`) is plain: it blocks
    // nothing, and says why (answered or requested).
    if let Some(why) = crate::store::agent_why(task) {
        out.push(field(
            "Needs:",
            &format!("agent ({}, awaiting pickup)", why.as_str()),
        ));
    } else if let Some(n) = &task.needs {
        out.push(warn_field("Needs:", n));
    }
    out.push(field("Type:", &task.kind));
    // On a multi-herd farm, surface the yak's herd (its id prefix) as a field
    // between Type and Priority, so it's visible and the `H` key's effect has
    // somewhere to land (yaks-71d1). A herd is `prefix-tail`; an id without a
    // `-` (test fixtures) names no herd.
    if multi_herd {
        if let Some((prefix, _)) = task.id.split_once('-') {
            out.push(field("Herd:", prefix));
        }
    }
    out.push(field("Priority:", &format!("p{}", task.priority)));
    out.push(field("Created:", &opt_date(&task.created, clock)));
    // When the yak last changed: its file's git modified time (schema 11
    // retired the `updated:` field). A file the index has not seen yet is
    // newer than its last refresh: `-` until it has.
    let modified = modified
        .filter(|s| *s != i64::MAX)
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map(|d| d.format("%Y-%m-%dT%H:%M:%SZ").to_string());
    out.push(field("Modified:", &opt_date(&modified, clock)));
    out.push(tags_row("Tags:", &labels));
    // Due date and recurrence (yaks-2fc5): the yak's own fields, so their own
    // rows; an overdue open yak carries the warning accent.
    let text = |key: &str| {
        task.fields
            .get(key)
            .and_then(|v| v.as_str().map(String::from))
    };
    if let Some(due) = text(crate::recur::DUE) {
        if crate::recur::is_overdue(task, clock.now(), clock.zone()) {
            out.push(warn_field("Due:", &format!("{due} (overdue)")));
        } else {
            out.push(field("Due:", &due));
        }
    }
    if let Some(every) = text(crate::recur::EVERY) {
        out.push(field("Every:", &every));
    }
    if let Some(wake) = text(crate::recur::WAKE) {
        out.push(field("Wakes:", &wake));
    }
    if let Some(regrown) = text(crate::recur::REGROWN) {
        out.push(field("Regrown:", &opt_date(&Some(regrown), clock)));
    }

    if !task.depends_on.is_empty() {
        out.push(empty());
        out.push(section("Depends on:"));
        for d in &task.depends_on {
            let (glyph, title, exists) = match by_id.get(d.as_str()) {
                Some(t) => (t.status.emoji(), t.title.clone(), true),
                None => (" ", "(missing)".into(), false),
            };
            out.push(ref_line("  ".into(), glyph, d, &title, exists));
        }
    }

    // Blocks: reverse dependencies -- tasks that depend on this one.
    let mut blocks: Vec<&Task> = all
        .iter()
        .filter(|t| t.depends_on.iter().any(|d| d.as_str() == task.id.as_str()))
        .collect();
    blocks.sort_by(|a, b| a.id.cmp(&b.id));
    if !blocks.is_empty() {
        out.push(empty());
        out.push(section("Blocks:"));
        for b in blocks {
            out.push(ref_line(
                "  ".into(),
                b.status.emoji(),
                &b.id,
                &b.title,
                true,
            ));
        }
    }

    if let Some(p) = &task.parent {
        let (glyph, title, exists) = match by_id.get(p.as_str()) {
            Some(t) => (t.status.emoji(), t.title.as_str(), true),
            None => (" ", "(missing)", false),
        };
        out.push(empty());
        out.push(section("Parent:"));
        out.push(ref_line("  ".into(), glyph, p, title, exists));
    }

    let mut kids: Vec<&Task> = all
        .iter()
        .filter(|c| c.parent.as_deref() == Some(task.id.as_str()))
        .collect();
    kids.sort_by(|a, b| a.id.cmp(&b.id));
    if !kids.is_empty() {
        out.push(empty());
        out.push(section("Children:"));
        for c in kids {
            out.push(ref_line(
                "  ".into(),
                c.status.emoji(),
                &c.id,
                &c.title,
                true,
            ));
        }
    }

    if let Some(s) = &task.source {
        let head = format!("{:<13}", "Source:");
        let col = head.chars().count();
        let links = if is_url(s) {
            vec![(col, s.chars().count(), Target::Url(s.clone()))]
        } else {
            vec![]
        };
        out.push(empty());
        out.push(DLine {
            text: format!("{head}{s}"),
            kind: Kind::Field,
            links,
            md: vec![],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        });
    }

    // Pull requests (`prs:`): one row each under a `PRs:` label, directly
    // below `Source:` when there is one. URLs are links, like `Source:`. Read
    // only in the TUI: edit them with `yaks update --pr` / `--remove-pr`.
    if !task.prs.is_empty() {
        if task.source.is_none() {
            out.push(empty());
        }
        for (i, p) in task.prs.iter().enumerate() {
            let head = format!("{:<13}", if i == 0 { "PRs:" } else { "" });
            let col = head.chars().count();
            let links = if is_url(p) {
                vec![(col, p.chars().count(), Target::Url(p.clone()))]
            } else {
                vec![]
            };
            out.push(DLine {
                text: format!("{head}{p}"),
                kind: Kind::Field,
                links,
                md: vec![],
                cont: false,
                src: None,
                nowrap: None,
                image: None,
            });
        }
    }

    // The yak's code (yaks-ccb9): the commits and branches its notes name,
    // derived on read like `yaks commits` (the same collection), newest first.
    // Each commit is a link to its commit view; a branch is named.
    code_rows(task, clock, &mut out);

    // The yak's attachment directory, when it holds files: a row that opens
    // the directory view (yaks-3329).
    if attachments > 0 {
        out.push(empty());
        out.push(super::dirview::files_row(
            "Attachments:",
            Target::Artifact(format!("{}/", task.id)),
            attachments,
        ));
    }

    // Unmodeled frontmatter (`Task::extra`) kept verbatim on parse. Surfaced
    // read-only so hand-added/newer keys are visible instead of silently
    // invisible; the raw lines are echoed as-is (they are not label/value
    // pairs we own the formatting of).
    let mut other = task.extra();
    for key in crate::recur::KEYS {
        if text(key).is_some() {
            other.remove(key);
        }
    }
    if !other.is_empty() {
        out.push(empty());
        out.push(section("Other fields:"));
        out.extend(field_rows(&other, None));
    }

    out.extend(body_rows(task, &known, clock, width, edit, images));
    out
}

/// Width the body is laid out at before the first render has measured the
/// pane (`width == 0`).
const FALLBACK_WIDTH: usize = 80;

/// The body, rendered: the description and each comment parsed as its own
/// markdown document (`content::parse` first, so nothing leaks between them),
/// each comment under a header row. Rows are already wrapped to `width` and
/// carry their [`Src`], so [`wrap`] leaves them alone.
fn body_rows(
    task: &Task,
    known: &HashSet<&str>,
    clock: &Clock,
    width: usize,
    edit: Option<&EditSlot>,
    images: Option<&ImageEnv>,
) -> Vec<DLine> {
    let width = if width == 0 { FALLBACK_WIDTH } else { width };
    let mut out = Vec::new();
    let blocks = content::parse(&task.body);
    for (bi, block) in blocks.iter().enumerate() {
        let is_comment = matches!(block.kind, content::BlockKind::Comment { .. });
        let slot = edit.filter(|e| e.block == Some(bi));
        if block.text.trim().is_empty() && !is_comment && slot.is_none() {
            continue;
        }
        out.push(empty());
        if let Some(slot) = slot {
            // The block is being edited: its rendered rows give way to the
            // editor's, under a header (the description gets one too, to
            // carry the hint).
            out.push(header_row(
                &comment_label(&block.kind, clock),
                width,
                bi,
                Some(slot),
            ));
            out.extend(editor_rows(slot.rows));
            continue;
        }
        if is_comment {
            out.push(comment_header(&block.kind, clock, width, bi));
        }
        out.extend(md_rows(
            &block.text,
            width,
            known,
            crate::links::From::Yak,
            bi,
            images,
        ));
    }
    // A new comment: a provisional header and the editor after the last block.
    if let Some(slot) = edit.filter(|e| e.block.is_none()) {
        out.push(empty());
        out.push(header_row(&slot.label, width, blocks.len(), Some(slot)));
        out.extend(editor_rows(slot.rows));
    }
    out
}

/// A document body with a note log as rows: the text before the notes (block
/// 0), then each note under its header row, as [`body_rows`] lays out a yak's
/// (`content::parse` first, so nothing leaks between blocks). `md` lays one
/// block's markdown out as rows of that block index. The document viewer's
/// body when its kind has the notes capability.
pub(crate) fn note_rows(
    body: &str,
    clock: &Clock,
    width: usize,
    md: impl Fn(&str, usize) -> Vec<DLine>,
) -> Vec<DLine> {
    let mut out = Vec::new();
    for (bi, block) in content::parse(body).iter().enumerate() {
        let is_note = matches!(block.kind, content::BlockKind::Comment { .. });
        if block.text.trim().is_empty() && !is_note {
            continue;
        }
        if bi > 0 || !out.is_empty() {
            out.push(empty());
        }
        if is_note {
            out.push(comment_header(&block.kind, clock, width, bi));
        }
        out.extend(md(&block.text, bi));
    }
    out
}

/// One markdown document (`text`, block `block` of its view, its links read as
/// written `from` there) as body rows wrapped to `width`, with the rows an
/// inline image reserves after its paragraph when `images` is on. The one
/// layout the detail pane and the document viewer share (yaks-91d9).
pub(crate) fn md_rows<'k>(
    text: &str,
    width: usize,
    known: &'k HashSet<&'k str>,
    from: crate::links::From<'k>,
    block: usize,
    images: Option<&ImageEnv>,
) -> Vec<DLine> {
    let mut out = Vec::new();
    for row in mdrender::render_in(text, width, known, from) {
        let src = Src {
            block,
            lines: Some(row.lines),
        };
        out.push(DLine {
            text: row.text,
            kind: Kind::Body,
            links: row.links,
            md: row.spans,
            cont: false,
            src: Some(src),
            nowrap: row.nowrap,
            image: None,
        });
        // The images of the text this row ends go right under it, in order,
        // each followed by its caption (yaks-0370), indented to the
        // container's gutter (yaks-bc4a).
        for img in row.images {
            let slot = images.and_then(|env| image_slot(env, &img, width));
            if slot.is_some() || img.caption.is_some() {
                out.extend(image_block(src, slot, img, width));
            }
        }
    }
    out
}

/// The rows under a paragraph for one of its images: the picture's reserved
/// rows, then the caption wrapped to `width`, dim and italic. Each row starts
/// with the container's prefixes (a quote's bar runs down beside the picture
/// and its caption), and the picture and caption are indented past them.
fn image_block(
    src: Src,
    slot: Option<ImageSlot>,
    img: mdrender::MdImage,
    width: usize,
) -> Vec<DLine> {
    let gutter = &img.gutter;
    let mut out: Vec<DLine> = slot
        .map(|s| image_rows(src, s, gutter).collect())
        .unwrap_or_default();
    if let Some(caption) = img.caption {
        let chars: Vec<char> = caption.chars().collect();
        let at = gutter.text.chars().count();
        let avail = width.saturating_sub(gutter.cols()).max(8);
        for (s, e) in wrap_ranges(&chars, avail) {
            let text: String = chars[s..e].iter().collect();
            let mut md = gutter.spans.clone();
            md.push(MdSpan {
                start: at,
                len: e - s,
                style: super::palette::caption(),
            });
            out.push(DLine {
                md,
                text: format!("{}{text}", gutter.text),
                kind: Kind::Body,
                links: vec![],
                cont: false,
                src: Some(src),
                nowrap: None,
                image: None,
            });
        }
    }
    out
}

/// The picture of `img` if it is drawn in place: what it names, resolved as a
/// link is ([`ImageEnv::resolve`]), is an image file of the farm, a yak's
/// attachment or a farm file, today's or pinned to a commit (`@<sha>`, the
/// pin of the document it is in when it has none), whose header an image
/// decoder can read, sized by [`imagesize::cells`] from that header alone (no
/// decode, so laying out a yak never waits on its pictures). The slot is for
/// row 0.
fn image_slot(env: &ImageEnv, img: &mdrender::MdImage, pane_cols: usize) -> Option<ImageSlot> {
    use crate::locate::Place;
    let link = match &img.target {
        Target::Url(u) => crate::links::Link::Url(u.clone()),
        t => t.as_link()?,
    };
    let (rel, rev) = match (env.resolve)(link) {
        Place::Attachment { id, name, .. } => {
            let path = crate::attachments::attachment_path(env.root, &id, &name)?;
            let rel = path.strip_prefix(env.root).ok()?.to_str()?.to_string();
            (rel, env.rev.map(String::from))
        }
        Place::FarmFile { rel, rev, .. } => (
            crate::locate::farm_file_in(env.root, &rel).into_owned(),
            rev.or_else(|| env.rev.map(String::from)),
        ),
        _ => return None,
    };
    if !crate::store::is_image_name(&rel) {
        return None;
    }
    let path = env.root.join(&rel);
    let (w, h) = match &rev {
        None => image_dims(&path)?,
        Some(rev) => pinned_dims(env.root, &rel, rev)?,
    };
    let x = img.gutter.cols();
    let avail = pane_cols.saturating_sub(x).max(1);
    let pane = avail.min(u16::MAX as usize) as u16;
    let (cols, rows) = super::imagesize::cells(img.size, (w, h), env.cell_px, pane, env.max_rows);
    Some(ImageSlot {
        path,
        root: env.root.to_path_buf(),
        rev,
        x: x.min(u16::MAX as usize) as u16,
        cols,
        rows,
        row: 0,
    })
}

thread_local! {
    /// The pixel size of a pinned image, by (farm, path, rev). A commit never
    /// changes, so a layout (every resize, every keypress that rebuilds one)
    /// asks git for it once.
    static PINNED_DIMS: std::cell::RefCell<HashMap<(PathBuf, String, String), Option<(u32, u32)>>> =
        Default::default();
}

/// The pixel size of the image `rel` of the farm at `root` as it was at
/// `rev`, read through git (an LFS file as its content,
/// [`crate::links::read_bytes_at`]), the way the viewer reads it.
fn pinned_dims(root: &Path, rel: &str, rev: &str) -> Option<(u32, u32)> {
    let key = (root.to_path_buf(), rel.to_string(), rev.to_string());
    if let Some(d) = PINNED_DIMS.with(|c| c.borrow().get(&key).copied()) {
        return d;
    }
    let dims = (|| {
        let bytes = crate::links::read_bytes_at(root, rel, Some(rev)).ok()?;
        if bytes.len() as u64 > super::imageview::IMAGE_MAX_BYTES {
            return None;
        }
        bytes_dims(&bytes, rel)
    })();
    PINNED_DIMS.with(|c| c.borrow_mut().insert(key, dims));
    dims
}

/// The pixel size of the image at `path`: from its header for a raster image
/// (no decode, so laying out a yak never waits on its pictures); for an svg,
/// whose size is not in a header, from its rasterization
/// ([`super::imageview::svg_png`], cached by content, so only the first sight
/// of an svg pays for it).
fn image_dims(path: &Path) -> Option<(u32, u32)> {
    let is_svg = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    if !is_svg {
        return image::ImageReader::open(path)
            .ok()?
            .with_guessed_format()
            .ok()?
            .into_dimensions()
            .ok();
    }
    svg_dims(&super::imageview::read_svg(path)?)
}

/// [`image_dims`] for image `name` whose content is `bytes` (a pinned file).
fn bytes_dims(bytes: &[u8], name: &str) -> Option<(u32, u32)> {
    if Path::new(name)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
    {
        return svg_dims(bytes);
    }
    image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()
}

fn svg_dims(svg: &[u8]) -> Option<(u32, u32)> {
    let png = super::imageview::svg_png(svg, super::cache::svg_cache_base().as_deref())?;
    image::ImageReader::new(std::io::Cursor::new(png))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()
}

/// The rows the line cursor can rest on: every row except the blank rows an
/// inline image reserves after its first one. The image is one stop, on the
/// row above its picture (its `🖼 alt` link row), so crossing it takes one
/// step, however tall it is.
pub fn cursor_stops(lines: &[DLine]) -> Vec<usize> {
    (0..lines.len())
        .filter(|&i| lines[i].image.is_none())
        .collect()
}

/// The blank rows an inline image reserves, each tagged with its slot. They
/// are body rows of the image's paragraph (same [`Src`]), so `E`, yank and
/// block navigation treat them as the paragraph they belong to. Inside a
/// container each starts with its prefixes, as a blank row there does.
fn image_rows<'g>(
    src: Src,
    slot: ImageSlot,
    gutter: &'g mdrender::MdGutter,
) -> impl Iterator<Item = DLine> + 'g {
    (0..slot.rows).map(move |row| DLine {
        text: gutter.text.trim_end().to_string(),
        kind: Kind::Body,
        links: vec![],
        md: gutter.spans.clone(),
        cont: false,
        src: Some(src),
        nowrap: None,
        image: Some(ImageSlot {
            row,
            ..slot.clone()
        }),
    })
}

/// The rows an in-place editor reserves.
fn editor_rows(n: usize) -> impl Iterator<Item = DLine> {
    (0..n).map(|_| DLine {
        text: String::new(),
        kind: Kind::Editor,
        links: vec![],
        md: vec![],
        cont: false,
        src: None,
        nowrap: None,
        image: None,
    })
}

/// The label of a comment block: `actor · when`, then its metadata compactly
/// (`· checkpoint · commit 47076b0`: the `kind` first, bare, then each other
/// key as `key value`), or just `when` without an actor. One design for the
/// detail pane's comment headers. A `commit:` or `source:` value that is a
/// hash shows its first 7 characters ([`comment_label_links`] keeps the rest).
pub fn comment_label(kind: &content::BlockKind, clock: &Clock) -> String {
    comment_label_links(kind, clock).0
}

/// [`comment_label`], and the commit links in it as `(char col, len, target)`
/// into the label: a note's `commit:` and `source:` fields hold full hashes,
/// shown short and opening the commit view with the full hash (yaks-3f90).
fn comment_label_links(
    kind: &content::BlockKind,
    clock: &Clock,
) -> (String, Vec<(usize, usize, Target)>) {
    let content::BlockKind::Comment {
        timestamp,
        actor,
        meta,
    } = kind
    else {
        return ("description".into(), vec![]);
    };
    let when = clock.format(timestamp);
    let mut label = match actor {
        Some(a) => format!("{a} \u{b7} {when}"),
        None => when,
    };
    let mut links = Vec::new();
    let kind_first = meta.iter().find(|(k, _)| k == "kind");
    if let Some((_, v)) = kind_first {
        label.push_str(" \u{b7} ");
        label.push_str(v);
    }
    for (k, v) in meta.iter().filter(|(k, _)| k != "kind") {
        label.push_str(&format!(" \u{b7} {k} "));
        let hash = matches!(k.as_str(), "commit" | "source")
            .then(|| {
                match crate::links::parse(&format!("commit:{v}"), crate::links::From::Yak, |_| {
                    false
                }) {
                    crate::links::Link::Commit { sha } => Some(sha),
                    _ => None,
                }
            })
            .flatten();
        match hash {
            Some(sha) => {
                let short = &v[..v.len().min(7)];
                links.push((
                    label.chars().count(),
                    short.chars().count(),
                    Target::Commit { sha },
                ));
                label.push_str(short);
            }
            None => label.push_str(v),
        }
    }
    (label, links)
}

/// A comment's header row in the detail pane: `▸ actor · when ────`.
fn comment_header(kind: &content::BlockKind, clock: &Clock, width: usize, block: usize) -> DLine {
    let (label, links) = comment_label_links(kind, clock);
    let mut row = header_row(&label, width, block, None);
    // The row is `▸ <label> ───`: the label starts after the 2-char marker.
    row.links = links.into_iter().map(|(c, l, t)| (c + 2, l, t)).collect();
    row
}

/// A block header row: `▸ label ────` to the pane width. For the block under
/// the in-place editor (`editing`) the label is bold and the longest hint that
/// fits sits at the right end of the rule: `── editing · Ctrl-S save ──`.
fn header_row(label: &str, width: usize, block: usize, editing: Option<&EditSlot>) -> DLine {
    let head = format!("\u{25b8} {label} ");
    let head_len = head.chars().count();
    let head_w: usize = head.chars().map(char_disp).sum();
    let rule = palette::RULE_CHAR.to_string();
    // Room after the head for `── <hint> ─`: at least two dashes before the
    // hint and one after.
    let hint = editing.and_then(|e| {
        e.hints
            .iter()
            .find(|h| head_w + 2 + 1 + h.chars().map(char_disp).sum::<usize>() + 1 + 1 <= width)
    });
    let mut label_style = palette::comment_header(true);
    if editing.is_some() {
        label_style = label_style.add_modifier(Modifier::BOLD);
    }
    let mut text = head;
    let mut md = vec![MdSpan {
        start: 0,
        len: head_len,
        style: label_style,
    }];
    let push_rule = |text: &mut String, md: &mut Vec<MdSpan>, n: usize| {
        if n > 0 {
            md.push(MdSpan {
                start: text.chars().count(),
                len: n,
                style: palette::rule(),
            });
            text.push_str(&rule.repeat(n));
        }
    };
    match hint {
        Some(h) => {
            let hint_w: usize = h.chars().map(char_disp).sum();
            let dashes = width - head_w - hint_w - 2 - 1;
            push_rule(&mut text, &mut md, dashes);
            text.push(' ');
            md.push(MdSpan {
                start: text.chars().count(),
                len: h.chars().count(),
                style: palette::comment_header(true),
            });
            text.push_str(h);
            text.push(' ');
            push_rule(&mut text, &mut md, 1);
        }
        None => push_rule(&mut text, &mut md, width.saturating_sub(head_w)),
    }
    DLine {
        md,
        text,
        kind: Kind::Body,
        links: vec![],
        cont: false,
        src: Some(Src { block, lines: None }),
        nowrap: None,
        image: None,
    }
}

/// For each display line, the content-block index it belongs to (0 =
/// description, 1.. = comments), or `None` for non-body lines, from the rows'
/// [`Src`]. Lets the detail pane map its line cursor to a content block for
/// block navigation and context-sensitive editing.
pub fn block_index_per_line(lines: &[DLine]) -> Vec<Option<usize>> {
    lines.iter().map(|l| l.src.map(|s| s.block)).collect()
}

/// Display width of a char (wide glyphs like status emoji count as 2).
fn char_disp(c: char) -> usize {
    use unicode_width::UnicodeWidthChar;
    c.width().unwrap_or(0)
}

/// Greedy word-wrap the char slice to `width` display columns, returning the
/// `[start, end)` char ranges of each visual row. Breaks at the last space that
/// fits (consuming it); hard-breaks a single word longer than `width`. Leading
/// whitespace of the first row is preserved.
pub(crate) fn wrap_ranges(chars: &[char], width: usize) -> Vec<(usize, usize)> {
    let n = chars.len();
    let mut rows = Vec::new();
    let mut start = 0;
    while start < n {
        let mut w = 0;
        let mut end = start;
        while end < n {
            let cw = char_disp(chars[end]);
            if w + cw > width && end > start {
                break;
            }
            w += cw;
            end += 1;
        }
        if end >= n {
            rows.push((start, n));
            break;
        }
        // `end` is the first char that didn't fit. Prefer a word break: the
        // rightmost space in (start, end].
        let mut brk = None;
        let mut k = end;
        while k > start {
            if chars[k] == ' ' {
                brk = Some(k);
                break;
            }
            k -= 1;
        }
        match brk {
            Some(sp) => {
                rows.push((start, sp)); // row excludes the break space
                start = sp + 1; // consume it
            }
            None => {
                rows.push((start, end)); // hard break mid-word
                start = end;
            }
        }
    }
    if rows.is_empty() {
        rows.push((0, 0));
    }
    rows
}

/// Soft-wrap detail lines to `width` display columns so that one `DLine` still
/// equals one screen row (the whole line-cursor / jumplist / find / scroll model
/// is row-indexed). Link `(col, len)` spans are remapped to their new per-row
/// columns; continuation rows are marked `cont` so yank can rejoin them.
/// `width == 0` (not yet rendered) is a no-op.
pub fn wrap(lines: Vec<DLine>, width: usize) -> Vec<DLine> {
    if width == 0 {
        return lines;
    }
    let mut out = Vec::new();
    for dl in lines {
        let chars: Vec<char> = dl.text.chars().collect();
        let total: usize = chars.iter().map(|&c| char_disp(c)).sum();
        // Rendered body rows are already laid out (or deliberately unwrapped:
        // code, tables).
        if total <= width || dl.src.is_some() {
            out.push(dl);
            continue;
        }
        let ranges = wrap_ranges(&chars, width);
        for (ri, (s, e)) in ranges.iter().enumerate() {
            let (s, e) = (*s, *e);
            let text: String = chars[s..e].iter().collect();
            // Keep the portion of each link that falls within this row.
            let links = dl
                .links
                .iter()
                .filter_map(|(c, l, t)| {
                    let ls = (*c).max(s);
                    let le = (*c + *l).min(e);
                    (ls < le).then(|| (ls - s, le - ls, t.clone()))
                })
                .collect();
            // Remap markdown spans onto this row the same way.
            let md = dl
                .md
                .iter()
                .filter_map(|sp| {
                    let ls = sp.start.max(s);
                    let le = (sp.start + sp.len).min(e);
                    (ls < le).then(|| MdSpan {
                        start: ls - s,
                        len: le - ls,
                        style: sp.style,
                    })
                })
                .collect();
            out.push(DLine {
                text,
                kind: dl.kind,
                links,
                md,
                cont: ri > 0,
                src: dl.src,
                nowrap: dl.nowrap,
                image: None,
            });
        }
    }
    out
}

#[cfg(test)]
mod detail_tests {
    use super::*;

    fn t(id: &str, parent: Option<&str>, deps: &[&str]) -> Task {
        Task {
            id: id.into(),
            title: format!("title {id}"),
            kind: "task".into(),
            priority: 3,
            status: Status::Hairy,
            created: Some("2025-12-31T19:00:00Z".into()),
            parent: parent.map(String::from),
            tags: vec![],
            depends_on: deps.iter().map(|s| s.to_string()).collect(),
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Default::default(),
        }
    }

    #[test]
    fn header_fields_and_reverse_deps() {
        let all = vec![
            t("yak-0001", None, &[]),
            t("yak-0002", None, &["yak-0001"]), // 0002 depends on 0001
        ];
        let lines = build(&all[0], &all);
        let text: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
        // The id is the pane shell's header, not a row of its own.
        assert_eq!(text[0], "Title:       title yak-0001");
        assert!(text.iter().any(|l| l.starts_with("Status:")));
        assert!(
            text.iter()
                .any(|l| l.starts_with("Created:") && l.contains("Dec 31, 2025 19:00"))
        );
        assert!(text.iter().any(|l| *l == "Blocks:"));
        let jumps = jumplist(&lines);
        assert!(
            jumps
                .iter()
                .any(|j| j.target == Target::Task("yak-0002".into()))
        );
    }

    #[test]
    fn needs_block_renders_after_status_when_set() {
        let mut task = t("yak-0001", None, &[]);
        // Unset: no Needs line.
        let plain: Vec<String> = build(&task, &[task.clone()])
            .iter()
            .map(|l| l.text.clone())
            .collect();
        assert!(!plain.iter().any(|l| l.starts_with("Needs:")));
        // Set: a Needs line appears, immediately after Status.
        task.needs = Some("human".into());
        let lines: Vec<String> = build(&task, &[task.clone()])
            .iter()
            .map(|l| l.text.clone())
            .collect();
        let status_i = lines.iter().position(|l| l.starts_with("Status:")).unwrap();
        let needs_i = lines.iter().position(|l| l.starts_with("Needs:")).unwrap();
        assert_eq!(needs_i, status_i + 1);
        assert!(lines[needs_i].contains("human"));
        // The Needs line carries the warning accent, not a plain field.
        let dlines = build(&task, &[task.clone()]);
        assert_eq!(dlines[needs_i].kind, Kind::Warn);
    }

    #[test]
    fn answered_needs_is_a_plain_field_not_a_warning() {
        let mut task = t("yak-0001", None, &[]);
        task.needs = Some("agent".into());
        let dlines = build(&task, &[task.clone()]);
        let needs = dlines
            .iter()
            .find(|l| l.text.starts_with("Needs:"))
            .unwrap();
        assert!(needs.text.contains("answered"), "{}", needs.text);
        assert_eq!(needs.kind, Kind::Field);
    }

    #[test]
    fn requested_needs_says_requested() {
        let mut task = t("yak-0001", None, &[]);
        task.needs = Some("agent".into());
        task.body = crate::store::append_note(
            "",
            "2026-01-01T00:00:00Z",
            Some("joel"),
            &crate::store::request_text(Some("tidy")),
        );
        let dlines = build(&task, &[task.clone()]);
        let needs = dlines
            .iter()
            .find(|l| l.text.starts_with("Needs:"))
            .unwrap();
        assert!(
            needs.text.contains("agent (requested, awaiting pickup)"),
            "{}",
            needs.text
        );
        assert_eq!(needs.kind, Kind::Field);
    }

    #[test]
    fn herd_line_shows_only_on_a_multi_herd_farm() {
        // Single-herd farm (one dashed prefix): no Herd line — it would just
        // echo the id prefix and add noise (yaks-71d1).
        let solo = vec![t("web-0001", None, &[]), t("web-0002", None, &[])];
        let single: Vec<String> = build(&solo[0], &solo)
            .iter()
            .map(|l| l.text.clone())
            .collect();
        assert!(!single.iter().any(|l| l.starts_with("Herd:")));
        // Multi-herd farm (two prefixes): a Herd line appears, between Type and
        // Priority, naming this yak's prefix.
        let mixed = vec![t("web-0001", None, &[]), t("api-0001", None, &[])];
        let lines: Vec<String> = build(&mixed[0], &mixed)
            .iter()
            .map(|l| l.text.clone())
            .collect();
        let herd_i = lines.iter().position(|l| l.starts_with("Herd:")).unwrap();
        let type_i = lines.iter().position(|l| l.starts_with("Type:")).unwrap();
        let pri_i = lines
            .iter()
            .position(|l| l.starts_with("Priority:"))
            .unwrap();
        assert_eq!(herd_i, type_i + 1);
        assert_eq!(pri_i, herd_i + 1);
        assert!(lines[herd_i].contains("web"));
    }

    #[test]
    fn extra_renders_read_only_other_fields_section() {
        let mut task = t("yak-0001", None, &[]);
        // Empty: no section.
        let plain: Vec<String> = build(&task, &[task.clone()])
            .iter()
            .map(|l| l.text.clone())
            .collect();
        assert!(!plain.iter().any(|l| l == "Other fields:"));
        // Non-empty: the fields as field rows, the renderer a dok's
        // frontmatter uses (yaks-fe9b), under a section header.
        for (k, v) in
            crate::fields::Fields::parse("assignee: alice\nreviewers:\n- bob").raw_entries()
        {
            task.fields.set_raw(k, v);
        }
        let lines = build(&task, &[task.clone()]);
        let text: Vec<String> = lines.iter().map(|l| l.text.clone()).collect();
        let sec = text
            .iter()
            .position(|l| l == "Other fields:")
            .expect("Other fields section present");
        assert_eq!(text[sec + 1], "assignee:    alice");
        assert_eq!(text[sec + 2], "reviewers:   bob");
        assert_eq!(text.len(), sec + 3);
        // The section carries no link targets (read-only).
        assert!(lines[sec + 1].links.is_empty());
    }

    #[test]
    fn created_and_modified_use_the_clock() {
        let mut task = t("a", None, &[]);
        task.created = Some("bogus".into());
        // The modified time is the index's (seconds), shown by the clock.
        let modified = chrono::DateTime::parse_from_rfc3339("2026-09-10T11:00:00Z")
            .unwrap()
            .timestamp();
        let lines: Vec<String> = build_at(
            &task,
            &[task.clone()],
            &Clock::app_default(),
            0,
            None,
            None,
            0,
            Some(modified),
        )
        .iter()
        .map(|l| l.text.clone())
        .collect();
        assert!(
            lines
                .iter()
                .any(|l| l.ends_with("1h ago") && l.contains("Modified:"))
        );
        // No index yet: `-`.
        let lines: Vec<String> = build(&task, &[task.clone()])
            .iter()
            .map(|l| l.text.clone())
            .collect();
        assert!(
            lines
                .iter()
                .any(|l| l.contains("Modified:") && l.ends_with('-'))
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains("Created:") && l.ends_with("bogus"))
        );
    }
}

/// The row of footnote `n`'s definition for a reference on row `from`: the
/// last row of the same content block that starts `[n] ` (definitions sit at
/// the end of their block, so this cannot be mistaken for body text).
pub fn footnote_line(lines: &[DLine], from: usize, n: &str) -> Option<usize> {
    let block = lines.get(from)?.src?.block;
    let head = format!("[{n}] ");
    lines
        .iter()
        .rposition(|l| l.src.is_some_and(|s| s.block == block) && l.text.starts_with(&head))
}

/// Flatten every link across the lines, in reading order.
pub fn jumplist(lines: &[DLine]) -> Vec<Jump> {
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let mut links: Vec<&(usize, usize, Target)> = l.links.iter().collect();
        links.sort_by_key(|(c, _, _)| *c);
        for (col, _len, t) in links {
            out.push(Jump {
                line: i,
                col: *col,
                target: t.clone(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Status;

    fn task(id: &str, parent: Option<&str>, deps: &[&str], body: &str) -> Task {
        Task {
            id: id.into(),
            title: format!("title {id}"),
            kind: "task".into(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            parent: parent.map(String::from),
            tags: vec![],
            depends_on: deps.iter().map(|s| s.to_string()).collect(),
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: crate::document::Document::new("", Default::default(), body),
        }
    }

    #[test]
    fn links_parent_deps_children_and_body_refs() {
        let all = vec![
            task(
                "yak-0001",
                None,
                &["yak-0002"],
                "see [yak-0003](yak-0003) and [yak-0002](/yak/yaks/00/yak-0002.md), not yak-0002",
            ),
            task("yak-0002", None, &[], ""),
            task("yak-0003", Some("yak-0001"), &[], ""), // child of 0001
        ];
        let lines = build(&all[0], &all);
        let jumps = jumplist(&lines);
        let targets: Vec<Target> = jumps.iter().map(|j| j.target.clone()).collect();
        // parent: none; dep yak-0002; child yak-0003; body links yak-0003,
        // yak-0002 (the short form and the stored path). A bare id is plain
        // text (schema 11: no autolinking).
        assert_eq!(
            targets,
            vec![
                Target::Task("yak-0002".into()), // depends on
                Target::Task("yak-0003".into()), // children
                Target::Task("yak-0003".into()), // body ref
                Target::Task("yak-0002".into()), // body ref (path link)
            ]
        );
    }

    #[test]
    fn the_code_rows_list_a_yaks_commits_newest_first_and_its_branches() {
        let body = "#### 2026-01-01T00:00:00Z\n\n*w · kind: checkpoint · commit: abc1234 · branch: wip/x*\n\npushed\n\n#### 2026-01-02T00:00:00Z\n\n*w · kind: landed · commit: def5678 · branch: main*\n\nlanded\n";
        let all = vec![task("yak-0001", None, &[], body)];
        let lines = build(&all[0], &all);
        let at = lines
            .iter()
            .position(|l| l.text.starts_with("Code:"))
            .expect("a Code: row");
        assert!(
            lines[at].text.starts_with("Code:        landed def5678"),
            "{}",
            lines[at].text
        );
        assert!(
            lines[at + 1]
                .text
                .trim_start()
                .starts_with("checkpoint abc1234")
        );
        assert_eq!(lines[at + 2].text.trim_start(), "branch origin/wip/x");
        assert_eq!(
            lines[at].links,
            vec![(
                20,
                7,
                Target::Commit {
                    sha: "def5678".into()
                }
            )]
        );
        // No commits, no row.
        let plain = vec![task("yak-0002", None, &[], "just text")];
        assert!(
            !build(&plain[0], &plain)
                .iter()
                .any(|l| l.text.starts_with("Code:"))
        );
    }

    #[test]
    fn build_attaches_markdown_spans_to_body_lines() {
        let all = vec![task("yak-0001", None, &[], "# Heading\n\nplain line")];
        let lines = build(&all[0], &all);
        let body: Vec<&DLine> = lines.iter().filter(|l| l.kind == Kind::Body).collect();
        // The rendered heading hides its `# ` marker and carries one heading
        // span; the plain line carries none. Each row knows its source line.
        let heading = body.iter().find(|l| l.text == "Heading").unwrap();
        assert_eq!(heading.md.len(), 1);
        assert_eq!((heading.md[0].start, heading.md[0].len), (0, 7));
        assert_eq!(heading.src.unwrap().lines, Some((0, 0)));
        let plain = body.iter().find(|l| l.text == "plain line").unwrap();
        assert!(plain.md.is_empty());
        assert_eq!(plain.src.unwrap().lines, Some((2, 2)));
    }

    #[test]
    fn comment_label_lists_kind_first_then_the_other_keys() {
        let clock = Clock::test_default();
        let label = |actor: Option<&str>, meta: &[(&str, &str)]| {
            comment_label(
                &content::BlockKind::Comment {
                    timestamp: "2026-09-10T11:00:00Z".into(),
                    actor: actor.map(str::to_string),
                    meta: meta
                        .iter()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect(),
                },
                &clock,
            )
        };
        let plain = label(Some("a"), &[]);
        assert_eq!(
            label(Some("a"), &[("commit", "47076b0"), ("kind", "checkpoint")]),
            format!("{plain} \u{b7} checkpoint \u{b7} commit 47076b0")
        );
        assert_eq!(
            label(Some("a"), &[("branch", "x")]),
            format!("{plain} \u{b7} branch x")
        );
        assert!(label(None, &[("kind", "ask")]).ends_with(" \u{b7} ask"));
    }

    #[test]
    fn comments_render_under_a_header_with_their_block_index() {
        let body = crate::store::append_note("Desc.", "2026-09-10T11:00:00Z", Some("joel"), "a\nb");
        let all = vec![task("yak-0001", None, &[], &body)];
        let lines = build(&all[0], &all);
        let body: Vec<&DLine> = lines.iter().filter(|l| l.kind == Kind::Body).collect();
        let texts: Vec<&str> = body.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(texts[0], "Desc.");
        assert!(texts[1].starts_with("\u{25b8} joel · 1h ago "), "{texts:?}");
        // CommonMark: the comment's soft break joins its two lines.
        assert_eq!(texts[2], "a b");
        assert_eq!(
            body.iter()
                .map(|l| l.src.unwrap().block)
                .collect::<Vec<_>>(),
            vec![0, 1, 1]
        );
        // No raw `---` / `▸ <timestamp>` lines leak through.
        assert!(
            !texts
                .iter()
                .any(|t| *t == "---" || t.contains("2026-09-10T"))
        );
    }

    #[test]
    fn wrap_remaps_markdown_spans_onto_rows() {
        let dl = DLine {
            text: "aaaa `code here` bbbb".into(),
            kind: Kind::Body,
            links: vec![],
            md: vec![MdSpan {
                start: 5,
                len: 11,
                style: ratatui::style::Style::new(),
            }],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        };
        // Width 10 splits the line; the code span (cols 5..16) must be clipped to
        // whatever falls on each row and re-based to that row's columns.
        let rows = wrap(vec![dl], 10);
        let covered: usize = rows.iter().flat_map(|r| &r.md).map(|s| s.len).sum();
        assert!(covered > 0 && covered <= 11);
        for r in &rows {
            for s in &r.md {
                assert!(s.start + s.len <= r.text.chars().count());
            }
        }
    }

    #[test]
    fn body_link_span_points_at_the_id() {
        let all = vec![task(
            "yak-0001",
            None,
            &[],
            "x [yak-0001](yak-0001) y yak-0001",
        )];
        let lines = build(&all[0], &all);
        let body = lines.last().unwrap();
        assert_eq!(body.text, "x yak-0001 y yak-0001");
        // The link is a link; the bare id after it is plain text.
        assert_eq!(body.links.len(), 1);
        let (col, len, _) = &body.links[0];
        let slice: String = body.text.chars().skip(*col).take(*len).collect();
        assert_eq!(slice, "yak-0001");
    }

    #[test]
    fn wrap_splits_on_words_and_marks_continuations() {
        let dl = DLine {
            text: "aaaa bbbb cccc dddd".into(),
            kind: Kind::Body,
            links: vec![],
            md: vec![],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        };
        let rows = wrap(vec![dl], 10);
        let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(texts, vec!["aaaa bbbb", "cccc dddd"]);
        assert!(!rows[0].cont);
        assert!(rows[1].cont);
    }

    #[test]
    fn wrap_remaps_link_columns_onto_the_row() {
        let dl = DLine {
            text: "see yak-0001 now".into(),
            kind: Kind::Body,
            links: vec![(4, 8, Target::Task("yak-0001".into()))],
            md: vec![],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        };
        let rows = wrap(vec![dl], 8);
        let link_row = rows.iter().find(|r| !r.links.is_empty()).unwrap();
        assert_eq!(link_row.text, "yak-0001");
        let (col, len, _) = &link_row.links[0];
        assert_eq!((*col, *len), (0, 8));
    }

    #[test]
    fn wrap_preserves_indent_and_hard_breaks_long_words() {
        let dl = DLine {
            text: "  alpha beta gamma".into(),
            kind: Kind::Body,
            links: vec![],
            md: vec![],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        };
        assert_eq!(wrap(vec![dl], 10)[0].text, "  alpha");

        let dl2 = DLine {
            text: "abcdefghij".into(),
            kind: Kind::Body,
            links: vec![],
            md: vec![],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        };
        let texts: Vec<String> = wrap(vec![dl2], 4).iter().map(|r| r.text.clone()).collect();
        assert_eq!(texts, vec!["abcd", "efgh", "ij"]);
    }

    #[test]
    fn wrap_zero_width_is_noop() {
        let dl = DLine {
            text: "long line here".into(),
            kind: Kind::Body,
            links: vec![],
            md: vec![],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        };
        assert_eq!(wrap(vec![dl], 0).len(), 1);
    }

    #[test]
    fn url_in_body_is_a_link() {
        let all = vec![task(
            "yak-0001",
            None,
            &[],
            "docs at https://example.com/x ok",
        )];
        let lines = build(&all[0], &all);
        let jumps = jumplist(&lines);
        assert_eq!(
            jumps.iter().map(|j| j.target.clone()).collect::<Vec<_>>(),
            vec![Target::Url("https://example.com/x".into())]
        );
    }
}
