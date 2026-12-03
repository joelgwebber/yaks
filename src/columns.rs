//! One row for every kind of document (yaks-60ad, the navigation design's
//! section 5): five columns, built once per row here and drawn by one
//! renderer per surface (the CLI's [`Layout::line`], the TUI's `tui::row`).
//!
//! ```text
//! <key>              <meta>          <title>                  <tags>  <badges>
//! yaks-9033          p3 task     🐑  Poppy protocol core …   #poppy  ⭐
//! voyager-agent-fi…  topic           Agent-first Voyager …    #design
//! ```
//!
//! - **key**: a yak's id; a document's display key ([`display_key`]), cut
//!   in the middle when it is wider than the key column ([`cut_middle`]).
//! - **meta**: a yak's priority, type and status; a document's kind.
//! - **tags**: one style, `#a #b` ([`crate::model::tags_display`]).
//! - **badges**: one ordered list ([`Badge`]); each surface draws each its
//!   own way (the TUI's `⏳`, the CLI's `⚠ needs:human`).

use chrono::{DateTime, Utc};
use unicode_width::UnicodeWidthStr;

use crate::model::{Status, Task};
use crate::store::AgentWhy;
use crate::zone::Zone;

/// The widest a key column grows by default: a view or a setting may pass
/// another (the key width is a parameter of the layout, not this constant).
pub const KEY_W: usize = 24;

/// The narrowest key column.
pub const MIN_KEY_W: usize = 4;

/// The narrowest a title is cut to before the tags give way (both
/// surfaces).
pub const MIN_TITLE: usize = 20;

/// The width of a yak's type in its meta column (`feature `).
pub const TYPE_W: usize = 8;

/// The badge of a pinned row: the one pin glyph, which the TUI's tab, rows
/// and pane header use too.
pub const PIN_BADGE: &str = "\u{1f4cc}";

/// The cut-off mark of a cut key or title.
pub const ELLIPSIS: char = '\u{2026}';

/// How a document's key is written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyForm {
    /// The farm path as is (`doks/design/navigation.md`): what a piped
    /// listing prints, so a script or an agent can act on the row.
    Path,
    /// The path minus the kind's root (`design/navigation`).
    Flat,
    /// In a tree, under its directory: the file name (`navigation`).
    Tree,
}

/// What a row is: the meta column says it.
#[derive(Clone, Debug, PartialEq)]
pub enum Meta {
    Yak {
        priority: u8,
        kind: String,
        status: Status,
    },
    /// A document's kind (`topic`, `source`, `session`), or what another
    /// row is (`attach`, `dir`, `shed`).
    Kind(String),
}

/// One badge. A row's badges are kept in this order ([`Badge::rank`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Badge {
    /// Context the view adds (a shed's part, a find-references relation,
    /// `(context)`).
    Note(String),
    /// Awaiting a human (`needs:`), naming who.
    Needs(String),
    /// Awaiting an agent: answered or requested.
    Agent(AgentWhy),
    /// Its `due:` day, and whether it is past it.
    Due { day: String, overdue: bool },
    /// A shorn recurring yak's next occurrence, the day it regrows
    /// ([`crate::recur::upcoming`]): never overdue.
    Regrows(String),
    /// The yaks it depends on; `waiting` when they are unresolved (a
    /// tangled yak), which the TUI draws as its `*` gutter.
    Deps { ids: Vec<String>, waiting: bool },
    /// Pinned to the working set.
    Pinned,
}

impl Badge {
    fn rank(&self) -> u8 {
        match self {
            Badge::Note(_) => 0,
            Badge::Needs(_) => 1,
            Badge::Agent(_) => 2,
            Badge::Due { .. } | Badge::Regrows(_) => 3,
            Badge::Deps { .. } => 4,
            Badge::Pinned => 5,
        }
    }

    /// The badge as the CLI prints it.
    pub fn text(&self) -> String {
        match self {
            Badge::Note(s) => s.clone(),
            Badge::Needs(who) => format!("\u{26a0} needs:{who}"),
            Badge::Agent(why) => format!("\u{2713} {} (needs:agent)", why.as_str()),
            Badge::Due { day, overdue } => {
                let late = if *overdue { " overdue" } else { "" };
                format!("due {day}{late}")
            }
            Badge::Regrows(day) => format!("regrows {day}"),
            Badge::Deps { ids, waiting } => {
                let what = if *waiting { "waiting on" } else { "deps" };
                format!("{what}: {}", ids.join(", "))
            }
            Badge::Pinned => PIN_BADGE.to_string(),
        }
    }
}

/// One row's columns.
#[derive(Clone, Debug, PartialEq)]
pub struct Columns {
    /// Indent level in a tree (two cells each, inside the key column).
    pub depth: u16,
    /// The key, uncut.
    pub key: String,
    /// A yak's key: never cut (an id is short, and a cut one names nothing).
    pub yak: bool,
    pub meta: Meta,
    pub title: String,
    pub tags: Vec<String>,
    pub badges: Vec<Badge>,
}

impl Columns {
    /// A yak's row at `now`: its id, meta, title, tags, and its badges
    /// (who it needs, its due day, its dependencies).
    pub fn yak(t: &Task, now: DateTime<Utc>, zone: Zone) -> Columns {
        let mut badges = Vec::new();
        match crate::store::agent_why(t) {
            Some(why) => badges.push(Badge::Agent(why)),
            None => badges.extend(t.needs.clone().map(Badge::Needs)),
        }
        if let Some(d) = crate::recur::due(t) {
            badges.push(Badge::Due {
                day: d.day(zone),
                overdue: crate::recur::is_overdue(t, now, zone),
            });
        }
        if !t.depends_on.is_empty() {
            badges.push(Badge::Deps {
                ids: t.depends_on.clone(),
                waiting: false,
            });
        }
        Columns {
            depth: 0,
            key: t.id.clone(),
            yak: true,
            meta: Meta::Yak {
                priority: t.priority,
                kind: t.kind.clone(),
                status: t.status,
            },
            title: t.title.clone(),
            tags: t.tags.clone(),
            badges,
        }
    }

    /// A document's row: the dok, source or session note at farm path
    /// `path`, its key written as `form` says.
    pub fn doc(path: &str, kind: &str, title: &str, tags: &[String], form: KeyForm) -> Columns {
        Columns::other(display_key(path, form), kind, title, tags)
    }

    /// [`Columns::doc`] of a document read from disk: its kind is `kind`'s
    /// name for a source or session note, else its `type:`.
    pub fn dok(d: &crate::doks::Dok, kind: crate::query::Kind, form: KeyForm) -> Columns {
        use crate::query::Kind;
        let word = match kind {
            Kind::Source | Kind::Session => kind.name().to_string(),
            Kind::Yak | Kind::Dok => d.kind(),
        };
        Columns::doc(&d.path, &word, &d.title(), &d.tags(), form)
    }

    /// Any other row: a key as given, a kind word, a title and tags.
    pub fn other(key: String, kind: &str, title: &str, tags: &[String]) -> Columns {
        Columns {
            depth: 0,
            key,
            yak: false,
            meta: Meta::Kind(kind.to_string()),
            title: title.to_string(),
            tags: tags.to_vec(),
            badges: Vec::new(),
        }
    }

    pub fn depth(self, depth: u16) -> Columns {
        Columns { depth, ..self }
    }

    /// Add `b` in its place in the badge order.
    pub fn badge(mut self, b: Badge) -> Columns {
        let at = self
            .badges
            .iter()
            .position(|x| x.rank() > b.rank())
            .unwrap_or(self.badges.len());
        self.badges.insert(at, b);
        self
    }

    /// A shorn recurring yak listed at its next occurrence ([`Badge::Regrows`]),
    /// when `regrows` names this row's yak; its stale `due:` badge goes.
    pub fn regrows(mut self, regrows: &crate::recur::Regrows, zone: Zone) -> Columns {
        let Some(at) = regrows.get(&self.key).filter(|_| self.yak) else {
            return self;
        };
        self.badges.retain(|b| !matches!(b, Badge::Due { .. }));
        self.badge(Badge::Regrows(at.day(zone)))
    }

    /// Pinned when `on`.
    pub fn pinned(self, on: bool) -> Columns {
        if on { self.badge(Badge::Pinned) } else { self }
    }

    /// Its dependencies are unresolved: `ids` are the ones it waits on.
    pub fn waiting_on(mut self, ids: Vec<String>) -> Columns {
        self.badges.retain(|b| !matches!(b, Badge::Deps { .. }));
        self.badge(Badge::Deps { ids, waiting: true })
    }

    /// Whether it waits on an unresolved dependency.
    pub fn waiting(&self) -> bool {
        self.badges
            .iter()
            .any(|b| matches!(b, Badge::Deps { waiting: true, .. }))
    }

    /// How wide its key column wants to be: the indent and the key.
    pub fn key_width(&self) -> usize {
        2 * self.depth as usize + width(&self.key)
    }

    /// The key as it fits in `w` cells after its indent: a yak's whole, a
    /// document's cut in the middle.
    pub fn key_in(&self, w: usize) -> String {
        let room = w.saturating_sub(2 * self.depth as usize);
        if self.yak {
            self.key.clone()
        } else {
            cut_middle(&self.key, room)
        }
    }
}

/// The display width of `s` in a terminal.
pub fn width(s: &str) -> usize {
    UnicodeWidthStr::width(s)
}

/// `s` in at most `w` cells, cut in the middle with `…` when wider
/// (`verna-…overy`); the head keeps the odd cell.
pub fn cut_middle(s: &str, w: usize) -> String {
    if width(s) <= w {
        return s.to_string();
    }
    if w == 0 {
        return String::new();
    }
    let room = w - 1;
    let head = take_width(s.chars(), room - room / 2);
    let tail: String = take_width(s.chars().rev(), room / 2)
        .chars()
        .rev()
        .collect();
    format!("{head}{ELLIPSIS}{tail}")
}

/// `s` in at most `w` cells, cut at the end with `…` when wider.
pub fn cut_end(s: &str, w: usize) -> String {
    if width(s) <= w {
        return s.to_string();
    }
    if w == 0 {
        return String::new();
    }
    format!("{}{ELLIPSIS}", take_width(s.chars(), w - 1))
}

fn take_width(chars: impl Iterator<Item = char>, w: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in chars {
        let cw = unicode_width::UnicodeWidthChar::width(c).unwrap_or(0);
        if used + cw > w {
            break;
        }
        used += cw;
        out.push(c);
    }
    out
}

/// `s` padded with spaces to `w` cells (never cut).
pub fn pad(s: &str, w: usize) -> String {
    format!("{s}{}", " ".repeat(w.saturating_sub(width(s))))
}

/// The key column's width for rows whose keys want `widths` cells: the
/// widest, at least [`MIN_KEY_W`] and at most `cap`. Computed once from a
/// view's whole source, so it does not move while the rows scroll.
pub fn key_width(widths: impl IntoIterator<Item = usize>, cap: usize) -> usize {
    widths
        .into_iter()
        .max()
        .unwrap_or(0)
        .clamp(MIN_KEY_W, cap.max(MIN_KEY_W))
}

/// The display key of the document at farm path `path`.
///
/// - in a tree ([`KeyForm::Tree`]), its file name without `.md`;
/// - flat, the path minus the kind's root: `doks/` (a herd dok keeps its
///   herd: `yaks/doks/x.md` is `yaks/x`), `sources/YYYY/MM/`,
///   `sessions/YYYY/MM/`;
/// - a source drops its `YYYY-MM-DD-<hash>-` prefix when a slug follows.
pub fn display_key(path: &str, form: KeyForm) -> String {
    if form == KeyForm::Path {
        return path.to_string();
    }
    let stem = path.strip_suffix(".md").unwrap_or(path);
    if let Some((name, "")) = crate::sources::split_path(stem) {
        return source_slug(name).to_string();
    }
    if form == KeyForm::Tree {
        return stem.rsplit('/').next().unwrap_or(stem).to_string();
    }
    if let Some(rest) = stem.strip_prefix("sessions/") {
        return match rest.splitn(3, '/').collect::<Vec<_>>().as_slice() {
            [y, m, name] if is_digits(y, 4) && is_digits(m, 2) => name.to_string(),
            _ => rest.to_string(),
        };
    }
    if let Some(rest) = stem.strip_prefix("doks/") {
        return rest.to_string();
    }
    match stem.split_once("/doks/") {
        Some((herd, rest)) if !herd.contains('/') => format!("{herd}/{rest}"),
        _ => stem.to_string(),
    }
}

fn is_digits(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit())
}

/// A source's name without its `YYYY-MM-DD-<hash>-` prefix; the name as
/// is when it has no such prefix or nothing after it.
fn source_slug(name: &str) -> &str {
    let dated = name.len() > 11
        && name.is_char_boundary(11)
        && is_digits(&name[0..4], 4)
        && is_digits(&name[5..7], 2)
        && is_digits(&name[8..10], 2)
        && [4, 7, 10].iter().all(|&i| name.as_bytes()[i] == b'-');
    if !dated {
        return name;
    }
    match name[11..].split_once('-') {
        Some((hash, slug))
            if !slug.is_empty()
                && !hash.is_empty()
                && hash.bytes().all(|c| c.is_ascii_hexdigit()) =>
        {
            slug
        }
        _ => name,
    }
}

/// The CLI's layout of a list of rows: piped, each row its fields joined by
/// two spaces, nothing padded or cut; on a terminal, the key and meta
/// columns padded to fixed widths and the row fitted to the terminal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// The key column (0: unpadded).
    pub key_w: usize,
    /// The meta column (0: unpadded).
    pub meta_w: usize,
    /// The terminal's width; `None` when piped.
    pub width: Option<usize>,
}

impl Layout {
    /// Unpadded, uncut: what a pipe gets.
    pub const PIPED: Layout = Layout {
        key_w: 0,
        meta_w: 0,
        width: None,
    };

    /// Columns aligned across `rows` and fitted to `width`, the key column
    /// at most `cap` wide.
    pub fn fitted(rows: &[Columns], width: usize, cap: usize) -> Layout {
        Layout {
            key_w: key_width(rows.iter().map(Columns::key_width), cap),
            meta_w: rows
                .iter()
                .map(|c| self::width(&meta_text(&c.meta)))
                .max()
                .unwrap_or(0),
            width: Some(width),
        }
    }

    /// One row as a line of text, after two spaces.
    pub fn line(&self, c: &Columns) -> String {
        let indent = "  ".repeat(c.depth as usize);
        let key = match self.width {
            Some(_) => pad(&format!("{indent}{}", c.key_in(self.key_w)), self.key_w),
            None => format!("{indent}{}", c.key),
        };
        let meta = pad(&meta_text(&c.meta), self.meta_w);
        let tags = crate::model::tags_display(&c.tags);
        let badges: Vec<String> = c.badges.iter().map(Badge::text).collect();
        let join = |with_tags: bool| {
            let mut parts = Vec::new();
            if with_tags && !tags.is_empty() {
                parts.push(tags.clone());
            }
            parts.extend(badges.iter().cloned());
            parts.join("  ")
        };
        let mut right = join(true);
        let title = match self.width {
            Some(w) => {
                let fixed = 2 + width(&key) + 2 + width(&meta) + 2;
                let room = |right: &str| {
                    let tail = if right.is_empty() {
                        0
                    } else {
                        2 + width(right)
                    };
                    w.saturating_sub(fixed + tail)
                };
                // The tags give way before the title is cut below a readable
                // width, as in the TUI.
                if room(&right) < MIN_TITLE.min(width(&c.title)) {
                    right = join(false);
                }
                cut_end(&c.title, room(&right).max(MIN_TITLE.min(width(&c.title))))
            }
            None => c.title.clone(),
        };
        let mut fields = vec![key, meta, title, right];
        fields.retain(|f| !f.trim().is_empty());
        let line = format!("  {}", fields.join("  "));
        match self.width {
            Some(w) => cut_end(line.trim_end(), w),
            None => line,
        }
    }
}

/// The meta column as the CLI writes it: `p2 task     [H]` (the type
/// padded to [`TYPE_W`]), or a document's kind.
pub fn meta_text(m: &Meta) -> String {
    match m {
        Meta::Yak {
            priority,
            kind,
            status,
        } => format!("p{priority} {} [{}]", pad(kind, TYPE_W), status.glyph()),
        Meta::Kind(k) => k.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG_SOURCE: &str =
        "sources/2026/11/2026-11-10-30ba3d99-personal-agent-protocol-draft-04-operations-text.md";

    #[test]
    fn a_dok_is_its_path_minus_doks_flat_and_its_name_in_a_tree() {
        let p = "doks/design/navigation.md";
        assert_eq!(display_key(p, KeyForm::Flat), "design/navigation");
        assert_eq!(display_key(p, KeyForm::Tree), "navigation");
        assert_eq!(display_key(p, KeyForm::Path), p);
        // A herd dok keeps its herd, so it does not read as a farm dok.
        let herd = "yaks/doks/tui-layout.md";
        assert_eq!(display_key(herd, KeyForm::Flat), "yaks/tui-layout");
        assert_eq!(display_key(herd, KeyForm::Tree), "tui-layout");
    }

    #[test]
    fn a_source_drops_its_date_and_hash() {
        let want = "personal-agent-protocol-draft-04-operations-text";
        assert_eq!(display_key(LONG_SOURCE, KeyForm::Flat), want);
        assert_eq!(display_key(LONG_SOURCE, KeyForm::Tree), want);
        // Nothing after the hash: the name is all there is.
        let bare = "sources/2026/10/2026-10-22-1a2b3c4d.md";
        assert_eq!(display_key(bare, KeyForm::Flat), "2026-10-22-1a2b3c4d");
        // Not a hash after the date: kept whole.
        let odd = "sources/2026/10/2026-10-22-notes-on-x.md";
        assert_eq!(display_key(odd, KeyForm::Flat), "2026-10-22-notes-on-x");
    }

    #[test]
    fn a_session_drops_its_year_and_month() {
        let p = "sessions/2026/10/herd-2026-10-23-0915-pick-an-index.md";
        let want = "herd-2026-10-23-0915-pick-an-index";
        assert_eq!(display_key(p, KeyForm::Flat), want);
        assert_eq!(display_key(p, KeyForm::Tree), want);
    }

    #[test]
    fn a_long_name_is_cut_in_the_middle() {
        assert_eq!(
            cut_middle("verna-end-of-feature-discovery", 12),
            "verna-…overy"
        );
        assert_eq!(cut_middle("short", 12), "short");
        let cut = cut_middle(&display_key(LONG_SOURCE, KeyForm::Flat), KEY_W);
        assert_eq!(cut, "personal-age…ations-text");
        assert_eq!(width(&cut), KEY_W);
        // Wide characters are counted by cell, and never split.
        assert!(width(&cut_middle("日本語のなまえ", 8)) <= 8);
        assert_eq!(cut_middle("abc", 0), "");
        assert_eq!(cut_end("Alpha task", 6), "Alpha…");
    }

    #[test]
    fn the_key_width_is_the_widest_key_clamped() {
        assert_eq!(key_width([9, 11, 7], KEY_W), 11);
        assert_eq!(key_width([9, 60], KEY_W), KEY_W);
        assert_eq!(key_width([9, 60], 30), 30, "the cap is a parameter");
        assert_eq!(key_width([], KEY_W), MIN_KEY_W);
        let deep = Columns::other("x".into(), "dir", "", &[]).depth(3);
        assert_eq!(deep.key_width(), 7, "the indent is in the key column");
    }

    #[test]
    fn a_yak_key_is_never_cut_and_a_document_key_is() {
        let mut c = Columns::other("verna-end-of-feature-discovery".into(), "topic", "t", &[]);
        assert_eq!(c.key_in(12), "verna-…overy");
        c.yak = true;
        assert_eq!(c.key_in(12), "verna-end-of-feature-discovery");
    }

    fn yak() -> Task {
        let mut t = Task::new("fix-0001", "Alpha task");
        t.tags = vec!["core".into(), "ui".into()];
        t
    }

    #[test]
    fn badges_keep_one_order() {
        let c = Columns::yak(&yak(), Utc::now(), Zone::Machine)
            .pinned(true)
            .badge(Badge::Needs("human".into()))
            .badge(Badge::Note("shaving".into()));
        let ranks: Vec<u8> = c.badges.iter().map(Badge::rank).collect();
        assert_eq!(ranks, vec![0, 1, 5]);
    }

    #[test]
    fn piped_rows_are_unpadded_and_terminal_rows_fit() {
        let mut t = yak();
        t.depends_on = vec!["fix-0002".into()];
        let c = Columns::yak(&t, Utc::now(), Zone::Machine);
        assert_eq!(
            Layout::PIPED.line(&c),
            "  fix-0001  p3 task     [H]  Alpha task  #core #ui  deps: fix-0002"
        );
        let waiting = c.clone().waiting_on(vec!["fix-0002".into()]);
        assert!(
            Layout::PIPED
                .line(&waiting)
                .ends_with("waiting on: fix-0002")
        );
        let d = Columns::doc(
            "doks/a/very-long-name-of-a-design-dok.md",
            "topic",
            "A title",
            &[],
            KeyForm::Flat,
        );
        let rows = [c, d];
        let lay = Layout::fitted(&rows, 80, 16);
        let lines: Vec<String> = rows.iter().map(|r| lay.line(r)).collect();
        assert!(lines.iter().all(|l| width(l) <= 80), "{lines:#?}");
        // Titles start in one column.
        let col = |l: &str, t: &str| width(&l[..l.find(t).unwrap()]);
        assert_eq!(
            col(&lines[0], "Alpha"),
            col(&lines[1], "A title"),
            "{lines:#?}"
        );
        assert!(lines[1].contains("a/very-l…ign-dok"), "{lines:#?}");
        assert!(
            lines[0].ends_with("#core #ui  deps: fix-0002"),
            "{lines:#?}"
        );
    }
}
