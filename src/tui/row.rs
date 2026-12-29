//! The list's one row renderer (yaks-60ad): every yak, document, directory
//! and starred place row of every view, and the `#` picker's rows, are a
//! [`Columns`] (the library's column model, the CLI's too) drawn by [`line`].
//! A group's header and a shed are group headers and draw themselves.
//!
//! The key and meta columns are as wide as the view's widest (the key
//! capped at [`crate::columns::KEY_W`]), measured over the view's rows before
//! any subtree is collapsed ([`App::column_widths`]), so they do not move
//! while the rows scroll or a subtree opens.

use std::collections::HashSet;

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use super::render::{herd_color, priority_style};
use super::{App, palette, tree};
use crate::columns::{self, Badge, Columns, KeyForm, Meta, cut_end, pad, width};

/// What every row of one list shares: its column widths and how it reads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    pub key_w: usize,
    pub meta_w: usize,
    /// The list's width.
    pub width: usize,
    /// Tint a yak id's herd prefix.
    pub multi_herd: bool,
}

/// What a row is beyond its columns: marks the list adds.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Marks {
    /// Marked for a bulk action (the `●` gutter).
    pub selected: bool,
    /// Context, not a match: dimmed.
    pub ghost: bool,
    /// The rows hidden under it when it is collapsed.
    pub hidden: usize,
    /// The title is context (a starred place's whereabouts): dim.
    pub quiet_title: bool,
    /// It matches the query the list highlights (`/`, not narrowed): its
    /// title in the pane's match colour.
    pub matched: bool,
}

/// The widest a meta column grows (a long document kind is cut).
const META_W: usize = 16;

/// A list narrower than this (a pane beside something else, or the list of a split terminal)
/// spends its width on the title: see [`Frame::fitted`].
pub(crate) const NARROW: usize = 72;
/// Narrower than this the key column goes too: an id says less than a title does.
const NO_KEY: usize = 46;
/// The meta column of a narrow list: `p2 🦬`, the priority and the status.
const NARROW_META_W: usize = 6;
/// A document's kind in a narrow list of documents (`session` is 7).
const NARROW_DOC_KIND_W: usize = 8;
/// The narrowest a narrow list's key column gets (a yak's id is about 9 cells).
const NARROW_KEY_MIN: usize = 10;

impl Frame {
    /// The frame a list of this width can afford. Wide lists are as measured. A narrow one has
    /// the chrome before the title cut down (it was `key 24 + meta 14 + gaps` = about 43 cells,
    /// which left 15 for the title in a 60-wide pane): the key capped to a fifth of the width,
    /// the meta without the type, and below [`NO_KEY`] no key at all.
    pub(crate) fn fitted(self) -> Frame {
        if self.width >= NARROW {
            return self;
        }
        // A list with a yak in it measured its meta for `p2 task 🦬` (14); one of documents only is
        // narrower. Yak rows are drawn without the type; a document's kind keeps what room is left.
        let has_yaks = self.meta_w >= NARROW_META_W + 4;
        let key_w = if self.width < NO_KEY {
            0
        } else {
            // A yak's id is about 9 cells; a document's file name is what names it.
            let share = if has_yaks {
                self.width / 5
            } else {
                self.width / 3
            };
            self.key_w.min(share.max(NARROW_KEY_MIN))
        };
        let meta_w = if has_yaks {
            NARROW_META_W
        } else {
            self.meta_w.min(NARROW_DOC_KIND_W)
        };
        Frame {
            key_w,
            meta_w,
            ..self
        }
    }

    /// Whether this frame drops the type from a yak's meta.
    fn narrow(&self) -> bool {
        self.width < NARROW
    }
}

/// How the view writes a document's key: its file name in a tree, else
/// its path minus its kind's root.
pub(crate) fn key_form(tree: bool) -> KeyForm {
    if tree { KeyForm::Tree } else { KeyForm::Flat }
}

/// The key a row's key column holds, for measuring; `None` for a row with
/// no key column (a header, a shed).
pub(crate) fn key_of(app: &App, item: tree::Item<'_>, form: KeyForm) -> Option<String> {
    Some(match item {
        tree::Item::Yak(t) => t.id.clone(),
        tree::Item::Doc(e) => columns::display_key(&e.path, form),
        tree::Item::Dir(p) => dir_key(p),
        tree::Item::Place(d) => app.place_label(d).name,
        tree::Item::Shed(_) | tree::Item::Header(_) => return None,
    })
}

/// The meta column's width for a row, for measuring.
pub(crate) fn meta_width_of(item: tree::Item<'_>) -> usize {
    match item {
        tree::Item::Yak(t) => meta_width(&yak_meta(t)),
        tree::Item::Doc(e) => width(&e.kind),
        tree::Item::Place(_) => 2,
        _ => 0,
    }
}

fn yak_meta(t: &crate::model::Task) -> Meta {
    Meta::Yak {
        priority: t.priority,
        kind: t.kind.clone(),
        status: t.status,
    }
}

/// A directory's key: its name and a `/`.
fn dir_key(path: &str) -> String {
    let p = path.trim_end_matches('/');
    format!("{}/", p.rsplit('/').next().unwrap_or(p))
}

/// The key and meta column widths of `rows`, capped at `cap` and
/// [`META_W`].
pub(crate) fn widths<'a>(
    app: &App,
    rows: impl IntoIterator<Item = &'a tree::Row<'a>>,
    form: KeyForm,
    cap: usize,
) -> (usize, usize) {
    let mut keys = Vec::new();
    let mut meta = 0;
    for r in rows {
        if let Some(k) = key_of(app, r.item, form) {
            keys.push(2 * r.depth as usize + width(&k));
            meta = meta.max(meta_width_of(r.item));
        }
    }
    (columns::key_width(keys, cap), meta.min(META_W))
}

/// The columns of list row `r`; `None` for a header or a shed.
pub(crate) fn columns_of(
    app: &App,
    r: &tree::Row<'_>,
    form: KeyForm,
    blocked: &HashSet<String>,
) -> Option<Columns> {
    let c = match r.item {
        tree::Item::Yak(t) => {
            let c =
                Columns::yak(t, app.clock.now(), app.clock.zone()).pinned(app.is_starred(&t.id));
            if blocked.contains(&t.id) {
                c.waiting_on(t.depends_on.clone())
            } else {
                c
            }
        }
        tree::Item::Doc(e) => {
            Columns::doc(&e.path, &e.kind, &e.title, &e.tags, form).pinned(app.is_starred(&e.path))
        }
        tree::Item::Dir(p) => Columns::other(dir_key(p), "", "", &[]),
        tree::Item::Place(d) => {
            let l = app.place_label(d);
            Columns::other(l.name, l.icon, &l.whence, &[]).pinned(true)
        }
        tree::Item::Shed(_) | tree::Item::Header(_) => return None,
    };
    Some(c.depth(r.depth))
}

/// The meta column's width for `cols` (capped at [`META_W`]).
pub(crate) fn meta_w(cols: &[Columns]) -> usize {
    cols.iter()
        .map(|c| meta_width(&c.meta))
        .max()
        .unwrap_or(0)
        .min(META_W)
}

/// The meta column's cells: a yak's `p3 task     🦬`, a document's kind.
fn meta_width(m: &Meta) -> usize {
    match m {
        Meta::Yak { .. } => 3 + columns::TYPE_W + 1 + 2,
        Meta::Kind(k) => width(k),
    }
}

/// One row: the gutter (`●` marked, `*` waiting on a dependency), the key,
/// the meta, the title, then the tags and badges at the right edge and,
/// collapsed, the count of the rows under it. Padded to the full width.
pub(crate) fn line(c: &Columns, f: Frame, m: Marks) -> Line<'static> {
    let dim = |st: Style| {
        if m.ghost {
            st.add_modifier(Modifier::DIM)
        } else {
            st
        }
    };
    let (lead, lead_style) = if m.selected {
        (
            "\u{25cf}",
            Style::new().fg(Color::Green).add_modifier(Modifier::BOLD),
        )
    } else if c.waiting() {
        (
            "*",
            Style::new().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        )
    } else {
        (" ", Style::new())
    };
    let f = f.fitted();
    let mut spans = vec![Span::styled(lead, lead_style)];
    if f.key_w > 0 {
        spans.extend(key_spans(c, f, dim));
        spans.push(Span::raw("  "));
    }
    spans.extend(meta_spans(&c.meta, f.meta_w, f.narrow(), dim));
    spans.push(Span::raw("  "));
    if f.key_w == 0 {
        // With no key column the indent that shows the tree is the title's.
        spans.push(Span::raw("  ".repeat(c.depth as usize)));
    }
    let left: usize = spans.iter().map(|s| width(&s.content)).sum();

    let collapse = if m.hidden > 0 {
        format!(" \u{25b6} {} ", m.hidden)
    } else {
        String::new()
    };
    let tags = cut_end(
        &crate::model::tags_display(&c.tags),
        (f.width / 4).clamp(8, 30),
    );
    // A note (the view's context) only where the whole title still fits.
    let fits = |right: &[Span]| {
        let rw: usize = right.iter().map(|s| width(&s.content)).sum();
        left + width(&c.title) + 1 + rw + width(&collapse) <= f.width
    };
    let mut right = right_spans(c, &tags, true, dim);
    if !fits(&right) {
        right = right_spans(c, &tags, false, dim);
    }
    // The tags give way before the title is cut below a readable width.
    let room_with = |right: &[Span]| {
        let rw: usize = right.iter().map(|s| width(&s.content)).sum();
        f.width.saturating_sub(left + rw + width(&collapse) + 1)
    };
    if !tags.is_empty() && room_with(&right) < columns::MIN_TITLE.min(width(&c.title)) {
        right = right_spans(c, "", false, dim);
    }
    let rw: usize = right.iter().map(|s| width(&s.content)).sum::<usize>() + width(&collapse);
    let room = f.width.saturating_sub(left + rw + usize::from(rw > 0));
    let title = cut_end(&c.title, room);
    let title_style = if m.matched {
        palette::list_match()
    } else if m.quiet_title {
        Style::new().add_modifier(Modifier::DIM)
    } else {
        Style::new()
    };
    let pad_w = f.width.saturating_sub(left + width(&title) + rw);
    spans.push(Span::styled(title, dim(title_style)));
    if pad_w > 0 {
        spans.push(Span::raw(" ".repeat(pad_w)));
    }
    spans.extend(right);
    if !collapse.is_empty() {
        spans.push(Span::styled(
            collapse,
            dim(Style::new().fg(Color::DarkGray)),
        ));
    }
    Line::from(spans)
}

/// The key column: indent, the key (a document's cut in the middle), in
/// blue; a yak's herd prefix tinted in a farm of several herds; a
/// directory bold.
fn key_spans(c: &Columns, f: Frame, dim: impl Fn(Style) -> Style) -> Vec<Span<'static>> {
    let indent = "  ".repeat(c.depth as usize);
    let key = c.key_in(f.key_w);
    let fill = " ".repeat(f.key_w.saturating_sub(width(&indent) + width(&key)));
    let blue = Style::new().fg(Color::Blue);
    let style = if c.key.ends_with('/') && c.meta == Meta::Kind(String::new()) {
        blue.add_modifier(Modifier::BOLD)
    } else {
        blue
    };
    match c.key.split_once('-').filter(|_| c.yak && f.multi_herd) {
        Some((herd, rest)) => vec![
            Span::raw(indent),
            Span::styled(herd.to_string(), dim(Style::new().fg(herd_color(herd)))),
            Span::styled(format!("-{rest}{fill}"), dim(blue)),
        ],
        None => vec![
            Span::raw(indent),
            Span::styled(format!("{key}{fill}"), dim(style)),
        ],
    }
}

/// The meta column, `w` cells: a yak's priority (its colour), type (cyan)
/// and status emoji; a document's kind, coloured by kind.
fn meta_spans(
    m: &Meta,
    w: usize,
    narrow: bool,
    dim: impl Fn(Style) -> Style,
) -> Vec<Span<'static>> {
    match m {
        // A narrow list: the priority and the status, no type.
        Meta::Yak {
            priority, status, ..
        } if narrow => {
            let mut spans = vec![
                Span::styled(format!("p{priority} "), dim(priority_style(*priority))),
                Span::styled(status.emoji().to_string(), dim(Style::new())),
            ];
            let used = 3 + 2;
            if w > used {
                spans.push(Span::raw(" ".repeat(w - used)));
            }
            spans
        }
        Meta::Yak {
            priority,
            kind,
            status,
        } => {
            let mut spans = vec![
                Span::styled(format!("p{priority} "), dim(priority_style(*priority))),
                Span::styled(
                    format!("{} ", pad(&cut_end(kind, columns::TYPE_W), columns::TYPE_W)),
                    dim(Style::new().fg(Color::Cyan)),
                ),
                Span::styled(status.emoji().to_string(), dim(Style::new())),
            ];
            let used = 3 + columns::TYPE_W + 1 + 2;
            if w > used {
                spans.push(Span::raw(" ".repeat(w - used)));
            }
            spans
        }
        Meta::Kind(k) => {
            let color = match k.as_str() {
                "source" | "attach" => Color::Magenta,
                "session" | "dir" => Color::Green,
                "shed" => Color::Yellow,
                _ => Color::Cyan,
            };
            vec![Span::styled(
                pad(&cut_end(k, w), w),
                dim(Style::new().fg(color)),
            )]
        }
    }
}

/// Tags then badges, a space between each, as the TUI draws them; `note`
/// says whether the view's note is kept.
fn right_spans(
    c: &Columns,
    tags: &str,
    note: bool,
    dim: impl Fn(Style) -> Style,
) -> Vec<Span<'static>> {
    let mut parts: Vec<Span<'static>> = Vec::new();
    for b in &c.badges {
        let span = match b {
            Badge::Note(s) if note => {
                Span::styled(s.clone(), dim(Style::new().add_modifier(Modifier::DIM)))
            }
            Badge::Note(_) => continue,
            Badge::Needs(_) => Span::styled(
                "\u{23f3}",
                dim(Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            ),
            Badge::Agent(_) => Span::raw("\u{2705}"),
            Badge::Due { day, overdue } => {
                let style = if *overdue {
                    Style::new().fg(Color::Red).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::DarkGray)
                };
                Span::styled(day.clone(), dim(style))
            }
            Badge::Regrows(day) => Span::styled(
                format!("regrows {day}"),
                dim(Style::new().fg(Color::DarkGray)),
            ),
            // The `*` gutter says it.
            Badge::Deps { .. } => continue,
            Badge::Pinned => Span::raw(columns::PIN_BADGE),
        };
        parts.push(span);
    }
    if !tags.is_empty() {
        // Tags lead, before every badge but the note.
        let at = usize::from(note && matches!(c.badges.first(), Some(Badge::Note(_))));
        parts.insert(at, Span::styled(tags.to_string(), dim(palette::tag())));
    }
    let mut out = Vec::new();
    for (i, s) in parts.into_iter().enumerate() {
        if i > 0 {
            out.push(Span::raw(" "));
        }
        out.push(s);
    }
    out
}

#[cfg(test)]
mod narrow_tests {
    use super::*;
    use crate::model::Status;
    use crate::tui::test_support::{draw, task};

    fn frame(width: usize) -> Frame {
        // What a list with a yak in it measures: a 24-wide key, the 14-wide `p2 task 🦬`.
        Frame {
            key_w: 24,
            meta_w: 14,
            width,
            multi_herd: false,
        }
    }

    #[test]
    fn a_wide_list_is_as_measured_and_a_narrow_one_gives_its_width_to_the_title() {
        let wide = frame(NARROW).fitted();
        assert_eq!((wide.key_w, wide.meta_w), (24, 14), "72 and up: untouched");
        let pane = frame(60).fitted();
        assert_eq!(pane.key_w, 12, "a fifth of the width");
        assert_eq!(pane.meta_w, NARROW_META_W);
        let tight = frame(46).fitted();
        assert_eq!(
            tight.key_w, NARROW_KEY_MIN,
            "never under 10 while there is a key"
        );
        let tiny = frame(45).fitted();
        assert_eq!(
            tiny.key_w, 0,
            "an id says less than a title: no key under 46"
        );
    }

    #[test]
    fn a_list_of_documents_keeps_more_of_its_file_names() {
        // No yak in it: the meta is the kind's width (7, `session`).
        let docs = Frame {
            key_w: 24,
            meta_w: 7,
            width: 51,
            multi_herd: false,
        }
        .fitted();
        assert_eq!(docs.key_w, 17, "a third: `full-text-search` is 16");
        assert_eq!(docs.meta_w, 7, "the kind is not cut");
    }

    fn narrow_app() -> crate::tui::App {
        crate::tui::App::new(vec![
            task(
                "a0",
                "A title long enough to need the room the id and the type used to take",
                Status::Hairy,
                2,
                None,
            ),
            task("a1", "A child", Status::Hairy, 3, Some("a0")),
        ])
    }

    #[test]
    fn a_60_column_list_shows_a_title_and_not_the_type() {
        let app = narrow_app();
        let out = draw(&app, 60, 6);
        let row = out.lines().nth(2).unwrap();
        assert!(
            row.contains("A title long enough to need the room"),
            "the title has the width: {row:?}\n{out}"
        );
        assert!(
            !row.contains("task"),
            "no type column in a narrow list: {row:?}"
        );
        assert!(row.contains("p2"), "{row:?}");
        // The same list at 100 columns still shows the type.
        assert!(draw(&app, 100, 6).lines().nth(2).unwrap().contains("task"));
    }

    #[test]
    fn with_no_key_column_a_tree_still_shows_its_depth() {
        let app = narrow_app();
        let out = draw(&app, 40, 6);
        let (root, child) = (out.lines().nth(2).unwrap(), out.lines().nth(3).unwrap());
        let indent = |s: &str| s.find(|c: char| c.is_alphabetic() && c != 'p').unwrap_or(0);
        assert!(
            indent(child) > indent(root),
            "the child is indented under its parent:\n{out}"
        );
        assert!(!root.contains("a0"), "no key at 40: {root:?}");
    }

    #[test]
    fn tabs_that_do_not_fit_shrink_to_icons_from_the_far_end_and_the_active_one_keeps_its_name() {
        let app = narrow_app();
        let tabs = |w: u16| draw(&app, w, 3).lines().next().unwrap().to_string();
        let full = tabs(200);
        assert!(
            full.contains("Shaving (") && full.contains("Sheds ("),
            "all named when they fit: {full}"
        );
        let mid = tabs(70);
        assert!(
            mid.contains("Hairy ("),
            "the active tab keeps its name: {mid}"
        );
        assert!(
            mid.contains('\u{1f6d6}'),
            "and every tab is still there: {mid}"
        );
        assert!(!mid.contains("Sheds ("), "the far end shrank first: {mid}");
        let tiny = tabs(40);
        assert!(tiny.contains("Hairy ("), "{tiny}");
    }
}
