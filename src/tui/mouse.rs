//! Mouse support (yaks-97a2): scroll wheel + left-click, as an `impl App` block
//! like the other submodules. `use super::*` inherits `tui.rs`'s scope.
//!
//! Hit-testing never recomputes layout: `render` records the rects it actually
//! laid out into [`HitMap`] (`App.hits`), and the handler reads them back. The
//! map is reset at the top of every frame, so a pane that isn't drawn (e.g. the
//! detail pane while the list has focus) can't be hit.
//!
//! Mouse back/forward (buttons 8/9) aren't reachable: crossterm 0.29's SGR
//! parser rejects any button beyond left/middle/right + the wheel ("We do not
//! support other buttons"), so they never arrive as events. `o`/`i` remain the
//! history keys.

use super::*;
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

/// Detail-pane lines scrolled per wheel notch.
const WHEEL_LINES: i32 = 3;

/// Screen regions from the last render, for mouse hit-testing.
#[derive(Default, Clone, Debug)]
pub(crate) struct HitMap {
    /// The list/tree area; row `y - list.y` shows `rows()[list_offset + ..]`.
    pub(crate) list: Option<Rect>,
    /// The list's scroll offset as ratatui resolved it this frame.
    pub(crate) list_offset: usize,
    /// The detail content area (below the pane's header row); row `y - detail.y`
    /// shows detail line `detail.scroll + ..`.
    pub(crate) detail: Option<Rect>,
    /// The open document's page area (the text viewer, below its header and
    /// above any peek pane); row `y - doc.y` shows row `nav.scroll + ..`.
    pub(crate) doc: Option<Rect>,
    /// Each drawn tab's rect and the view index it activates.
    pub(crate) tabs: Vec<(Rect, usize)>,
    /// The query chip's `N in All`: a click widens the search ([`App::widen`]).
    pub(crate) widen: Option<Rect>,
    /// The create/edit form's rows: each row's rect and its `CreateForm::row`.
    pub(crate) form_rows: Vec<(Rect, usize)>,
    /// The form's chips: each chip's rect, its row and its index in the row.
    pub(crate) form_chips: Vec<(Rect, usize, usize)>,
    /// Where the in-place block editor's text sits on screen.
    pub(crate) block_editor: Option<EditorHit>,
}

/// The in-place block editor on screen. It is drawn into a scratch buffer
/// (full height, left edge at the pane's) and its visible rows copied over,
/// so edtui's idea of its own area is in scratch coordinates; a click is
/// translated into them before it is forwarded.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EditorHit {
    /// The part of the screen the editor's rows may show in (the pane).
    pub(crate) clip: Rect,
    /// The screen row of the scratch buffer's row 0; negative when scrolled
    /// partly off the top.
    pub(crate) top: i32,
}

impl EditorHit {
    /// Screen `(col, row)` in the editor's scratch coordinates, or `None`
    /// outside the pane.
    fn to_scratch(self, col: u16, row: u16) -> Option<(u16, u16)> {
        if !self.clip.contains(Position::new(col, row)) {
            return None;
        }
        let y = u16::try_from(row as i32 - self.top).ok()?;
        Some((col - self.clip.x, y))
    }
}

fn hit(r: Option<Rect>, col: u16, row: u16) -> Option<Rect> {
    r.filter(|r| r.contains(Position::new(col, row)))
}

impl App {
    /// Dispatch one mouse event. The create/edit form and the in-place block
    /// editor take the left button; the other overlays (pickers, drawer, help)
    /// own their input, so the mouse is ignored while one is open.
    pub(crate) fn handle_mouse(&mut self, m: MouseEvent) {
        // A notification lasts until the next key, click or scroll. Not a
        // bare pointer move: mouse capture reports every motion, which would
        // wipe a toast before it could be read.
        if !matches!(m.kind, MouseEventKind::Moved) {
            self.notification = None;
        }
        self.handle_mouse_inner(m);
        self.drop_stale_hscroll();
    }

    fn handle_mouse_inner(&mut self, m: MouseEvent) {
        // The `?` popup owns the next key; the pointer waits.
        if self.keys_popup {
            return;
        }
        // The form and the in-place editor take the left button; every other
        // overlay owns its input.
        match &self.overlay {
            Overlay::None => {}
            Overlay::Create(_) => return self.mouse_form(m),
            Overlay::BlockEdit(_) => return self.mouse_block_editor(m),
            Overlay::Edit(ed) if !ed.single_line => return self.mouse_editor(m),
            _ => return,
        }
        let hits = self.hits.borrow().clone();
        let (col, row) = (m.column, m.row);
        match m.kind {
            MouseEventKind::ScrollDown | MouseEventKind::ScrollUp => {
                let dir = if m.kind == MouseEventKind::ScrollDown {
                    1
                } else {
                    -1
                };
                if hit(hits.detail, col, row)
                    .or(hit(hits.doc, col, row))
                    .is_some()
                {
                    self.scroll_page(dir * WHEEL_LINES);
                } else if hit(hits.list, col, row).is_some() {
                    // The wheel scrolls the list's viewport, as it scrolls the
                    // detail; the cursor only follows to stay on screen
                    // (yaks-000b). With the detail open it still steps yaks.
                    if self.focus == Focus::Detail && self.doc.is_none() {
                        self.detail_next_task(dir);
                    } else {
                        self.scroll_list(dir * WHEEL_LINES, hits.list.map_or(1, |r| r.height));
                    }
                }
            }
            // A horizontal wheel (a trackpad swipe, a tilt wheel) scrolls the
            // code block or table under the pointer sideways (yaks-000b): the
            // line cursor goes to that row first, as a click would, since a
            // block's offset belongs to the row the cursor is on.
            MouseEventKind::ScrollLeft | MouseEventKind::ScrollRight => {
                let dir = if m.kind == MouseEventKind::ScrollRight {
                    1
                } else {
                    -1
                };
                if let Some(r) = hit(hits.detail, col, row).or(hit(hits.doc, col, row)) {
                    let Some(page) = self.page() else { return };
                    let focus_detail = self.doc.is_none();
                    let Some(nav) = self.page_nav_mut() else {
                        return;
                    };
                    let i = nav.scroll as usize + (row - r.y) as usize;
                    if i < page.lines.len() {
                        nav.line = i;
                        nav.scroll_block(&page.lines, page.width, dir);
                        if focus_detail {
                            self.focus = Focus::Detail;
                        }
                    }
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(&(_, i)) = hits
                    .tabs
                    .iter()
                    .find(|(r, _)| r.contains(Position::new(col, row)))
                {
                    if i != self.view {
                        self.jump_view(i);
                    }
                } else if hit(hits.widen, col, row).is_some() {
                    self.widen();
                } else if let Some(r) = hit(hits.list, col, row) {
                    self.click_list_row(hits.list_offset + (row - r.y) as usize);
                } else if let Some(r) = hit(hits.detail, col, row) {
                    self.click_detail_line(self.detail.scroll as usize + (row - r.y) as usize);
                } else if let Some(r) = hit(hits.doc, col, row) {
                    self.click_doc_row((row - r.y) as usize);
                }
            }
            _ => {}
        }
    }

    /// The create/edit form: a click on a row focuses it (as Tab-ing there
    /// does); on a chip it also selects that chip. Once a text row is focused,
    /// a click (or drag) inside its field is forwarded to the editor, which
    /// puts the text cursor there: edtui learns where its field is from the
    /// last render, so the click that focuses a row only focuses it.
    fn mouse_form(&mut self, m: MouseEvent) {
        let (pos, down) = match m.kind {
            MouseEventKind::Down(MouseButton::Left) => (Position::new(m.column, m.row), true),
            MouseEventKind::Up(MouseButton::Left) | MouseEventKind::Drag(MouseButton::Left) => {
                (Position::new(m.column, m.row), false)
            }
            _ => return,
        };
        let hits = self.hits.borrow().clone();
        let Overlay::Create(f) = &mut self.overlay else {
            return;
        };
        if down {
            if let Some(&(_, row, idx)) = hits.form_chips.iter().find(|(r, ..)| r.contains(pos)) {
                f.row = row;
                f.set_chip(idx);
                return;
            }
            let Some(&(_, row)) = hits.form_rows.iter().find(|(r, _)| r.contains(pos)) else {
                return;
            };
            if f.row != row {
                f.row = row;
                return;
            }
        }
        if let Some(editor) = f.description_editor().or_else(|| f.line_editor()) {
            edtui::events::MouseEventHandler::on_event(m, &mut editor.borrow_mut());
        }
    }

    /// The full-file dok editor (`Overlay::Edit`, not a one-line prompt): the
    /// left button and the wheel go to edtui's `MouseEventHandler`, as in the
    /// form. It is drawn straight onto the frame, so edtui's own idea of its
    /// area is the screen's and the event needs no translating.
    fn mouse_editor(&mut self, m: MouseEvent) {
        if !matches!(
            m.kind,
            MouseEventKind::Down(MouseButton::Left)
                | MouseEventKind::Up(MouseButton::Left)
                | MouseEventKind::Drag(MouseButton::Left)
                | MouseEventKind::ScrollDown
                | MouseEventKind::ScrollUp
        ) {
            return;
        }
        if let Overlay::Edit(ed) = &self.overlay {
            edtui::events::MouseEventHandler::on_event(m, &mut ed.state.borrow_mut());
        }
    }

    /// The in-place block editor: the left button goes to edtui's
    /// `MouseEventHandler` (a click puts the text cursor there, a drag
    /// selects), with the position translated into the editor's own area.
    fn mouse_block_editor(&mut self, m: MouseEvent) {
        if !matches!(
            m.kind,
            MouseEventKind::Down(MouseButton::Left)
                | MouseEventKind::Up(MouseButton::Left)
                | MouseEventKind::Drag(MouseButton::Left)
        ) {
            return;
        }
        let Some(at) = self.hits.borrow().block_editor else {
            return;
        };
        let Some((column, row)) = at.to_scratch(m.column, m.row) else {
            return;
        };
        if let Overlay::BlockEdit(be) = &self.overlay {
            let m = MouseEvent { column, row, ..m };
            edtui::events::MouseEventHandler::on_event(m, &mut be.editor.state.borrow_mut());
        }
    }

    /// Click on list row `i`: select it and focus the list; clicking the row
    /// that is already selected opens it in the detail pane (like Enter). With
    /// the detail already open, a click shows that row's yak in the detail and
    /// keeps it open (like `J`/`K`).
    fn click_list_row(&mut self, i: usize) {
        if i >= self.rows().len() {
            return;
        }
        // With a dok open the row replaces it: select the row, close the
        // dok and land where it was opened from.
        if self.doc.is_some() {
            self.close_doc();
            if self.focus == Focus::Detail {
                self.detail_next_task(i as i32 - self.cursor as i32);
            } else {
                self.cursor = i;
            }
            return;
        }
        if self.focus == Focus::Detail {
            self.detail_next_task(i as i32 - self.cursor as i32);
        } else if i == self.cursor && self.selected_doc().is_some() {
            // A document has no detail pane: the second click opens it.
            self.open_doks_entry();
        } else if i == self.cursor && self.selected_place().is_some() {
            self.open_selected_place();
        } else if i == self.cursor {
            self.open_detail_pane();
        } else {
            self.cursor = i;
        }
    }

    /// Click on detail line `i`: move the line cursor there (focusing the
    /// detail); clicking the line already under the cursor follows its link.
    fn click_detail_line(&mut self, i: usize) {
        let lines = self.detail_dlines();
        if i >= lines.len() {
            return;
        }
        self.focus = Focus::Detail;
        if self.detail.click(&lines, i) {
            self.follow_link();
        }
    }

    /// Click on row `y` of an open document's page: the text viewer moves its
    /// line cursor there and a second click follows the link, as in the
    /// detail; the directory and commit views put their own cursor on the row
    /// and a second click is their `Enter`.
    fn click_doc_row(&mut self, y: usize) {
        if let Some(v) = self.dir_mut() {
            if v.click(y) {
                self.dir_enter();
            }
            return;
        }
        if let Some(v) = self.commit_view() {
            if v.click(y) {
                self.commit_enter();
            }
            return;
        }
        let Some(page) = self.page() else { return };
        let Some(nav) = self.page_nav_mut() else {
            return;
        };
        let i = nav.scroll as usize + y;
        if i < page.lines.len() && nav.click(&page.lines, i) {
            self.follow_attachment_link(&page.lines, page.vp);
        }
    }

    /// Wheel over the list: scroll its viewport by `delta` rows (clamped so
    /// the last row stays at the bottom of the `height`-row area), then drag
    /// the cursor along so it stays on screen.
    fn scroll_list(&mut self, delta: i32, height: u16) {
        let n = self.row_count();
        if n == 0 {
            return;
        }
        let h = (height as usize).max(1);
        let max = n.saturating_sub(h) as i32;
        let top = (self.list_offset.get() as i32 + delta).clamp(0, max) as usize;
        self.list_offset.set(top);
        self.cursor = self.cursor.clamp(top, (top + h - 1).min(n - 1));
    }

    /// Wheel over the pane's page: the directory and commit views move their
    /// cursor; any other page scrolls its viewport (not the cursor) and drags
    /// the line cursor along ([`LineNav::wheel`]).
    fn scroll_page(&mut self, delta: i32) {
        if self.dir().is_some() {
            return self.scroll_dir(delta);
        }
        if self.commit_view().is_some() {
            return self.scroll_commit(delta);
        }
        let Some(page) = self.page() else { return };
        if let Some(nav) = self.page_nav_mut() {
            nav.wheel(page.lines.len(), page.vp, delta);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::test_support::*;
    use ratatui::crossterm::event::KeyModifiers;

    fn mouse(app: &mut App, kind: MouseEventKind, column: u16, row: u16) {
        app.handle_mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });
    }

    fn click(app: &mut App, column: u16, row: u16) {
        mouse(app, MouseEventKind::Down(MouseButton::Left), column, row);
    }

    /// Screen row (y) whose text contains `needle`.
    fn row_of(frame: &str, needle: &str) -> u16 {
        frame
            .lines()
            .position(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("{needle} not on screen:\n{frame}")) as u16
    }

    fn many(n: usize) -> App {
        App::new(
            (0..n)
                .map(|i| {
                    task(
                        &format!("t{i:02}"),
                        &format!("Task {i}"),
                        Status::Hairy,
                        3,
                        None,
                    )
                })
                .collect(),
        )
    }

    #[test]
    fn click_selects_list_row_then_opens_detail() {
        let mut app = sample();
        let before = draw(&app, 60, 10);
        let before_state = app.state_header();
        let y = row_of(&before, "Child A1");
        click(&mut app, 3, y);
        assert_eq!(app.selected_id().as_deref(), Some("a1"));
        assert_eq!(app.focus, Focus::List);
        let after = draw(&app, 60, 10);
        println!(
            "--- before click (x=3,y={y}) ---\n{before_state}\n{before}--- after ---\n{}\n{after}",
            app.state_header()
        );
        // A second click on the selected row opens it in the detail pane.
        click(&mut app, 3, y);
        assert_eq!(app.focus, Focus::Detail);
        // With the detail open (wide enough that the list shows beside it),
        // clicking another row shows that yak in the detail and keeps it open.
        let frame = draw(&app, 160, 10);
        let y0 = row_of(&frame, "Root A");
        click(&mut app, 3, y0);
        assert_eq!(app.focus, Focus::Detail);
        assert_eq!(app.selected_id().as_deref(), Some("a0"));
        println!(
            "--- detail open, clicked another row ---\n{}",
            draw(&app, 160, 10)
        );
        // Clicking past the last row is a no-op.
        let mut app2 = sample();
        draw(&app2, 60, 10);
        click(&mut app2, 3, 8);
        assert_eq!(app2.cursor, 0);
    }

    #[test]
    fn click_list_row_respects_scroll_offset() {
        let mut app = many(30);
        app.cursor = 25; // forces the list to scroll
        let frame = draw(&app, 60, 10);
        let y = row_of(&frame, "t22");
        click(&mut app, 3, y);
        assert_eq!(app.selected_id().as_deref(), Some("t22"));
    }

    /// yaks-000b: the wheel scrolls the list's viewport (3 rows a notch), like
    /// the detail pane; the cursor stays put until it would leave the screen,
    /// then is dragged along at the edge.
    #[test]
    fn wheel_scrolls_the_list_and_drags_the_cursor() {
        let mut app = many(30);
        app.cursor = 4;
        let frame = draw(&app, 60, 10);
        let top = |app: &App| app.hits.borrow().list_offset;
        assert_eq!(top(&app), 0);
        mouse(&mut app, MouseEventKind::ScrollDown, 5, 4);
        draw(&app, 60, 10);
        assert_eq!(top(&app), 3, "the view moved");
        assert_eq!(
            app.selected_id().as_deref(),
            Some("t04"),
            "the cursor did not"
        );
        for _ in 0..3 {
            mouse(&mut app, MouseEventKind::ScrollDown, 5, 4);
            draw(&app, 60, 10);
        }
        assert_eq!(top(&app), 12);
        assert_eq!(
            app.selected_id().as_deref(),
            Some("t12"),
            "dragged to the top row"
        );
        println!(
            "--- before ---\n{frame}--- after 4 notches ---\n{}",
            draw(&app, 60, 10)
        );
        // Far past the end: the last row stays at the bottom.
        for _ in 0..20 {
            mouse(&mut app, MouseEventKind::ScrollDown, 5, 4);
            draw(&app, 60, 10);
        }
        let h = app.hits.borrow().list.unwrap().height as usize;
        assert_eq!(top(&app), 30 - h);
        // Wheel outside any pane (the help bar) does nothing.
        let at = app.cursor;
        mouse(&mut app, MouseEventKind::ScrollUp, 5, 9);
        assert_eq!(app.cursor, at);
    }

    /// yaks-000b: a horizontal wheel over a table scrolls that block sideways,
    /// with the line cursor moved to the row under the pointer.
    #[test]
    fn horizontal_wheel_scrolls_the_block_under_the_pointer() {
        let mut t = task("w0", "Wide", Status::Hairy, 3, None);
        let wide = "x".repeat(200);
        t.body = format!("```\n{wide}\n```");
        let mut app = App::new(vec![t]);
        enter_key(&mut app);
        let frame = draw(&app, 80, 20);
        let y = row_of(&frame, "xxxxxxxx");
        let rect = app.hits.borrow().detail.unwrap();
        mouse(&mut app, MouseEventKind::ScrollRight, rect.x + 4, y);
        let key = app.detail_dlines()[app.detail.line].nowrap_key();
        assert!(key.is_some(), "the cursor is on the code row");
        assert!(matches!(app.detail.hscroll, Some((k, off)) if Some(k) == key && off > 0));
        mouse(&mut app, MouseEventKind::ScrollLeft, rect.x + 4, y);
        assert!(matches!(app.detail.hscroll, Some((_, 0))));
    }

    #[test]
    fn wheel_scrolls_detail_and_click_moves_line_cursor() {
        let mut t = task("d0", "Long", Status::Hairy, 3, None);
        t.body = (0..40)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut app = App::new(vec![t]);
        app.detail_page = 9;
        enter_key(&mut app);
        let before = draw(&app, 60, 12);
        // Wheel over the detail pane (right side) scrolls it.
        mouse(&mut app, MouseEventKind::ScrollDown, 40, 4);
        mouse(&mut app, MouseEventKind::ScrollDown, 40, 4);
        assert_eq!(app.detail.scroll, 6);
        assert!(app.detail.line >= 6, "cursor dragged into view");
        let after = draw(&app, 60, 12);
        println!("--- detail before 2x wheel-down ---\n{before}--- after ---\n{after}");
        mouse(&mut app, MouseEventKind::ScrollUp, 40, 4);
        assert_eq!(app.detail.scroll, 3);
        // Click a detail line: the line cursor lands on the clicked line.
        let frame = draw(&app, 60, 12);
        let y = row_of(&frame, "Tags:");
        click(&mut app, 40, y);
        assert_eq!(app.focus, Focus::Detail);
        let dl = app.detail_dlines();
        assert!(dl[app.detail.line].text.contains("Tags:"));
    }

    #[test]
    fn click_tab_switches_view() {
        let mut app = sample();
        let frame = draw(&app, 100, 10);
        let tabs = app.hits.borrow().tabs.clone();
        let (r, i) = tabs.iter().find(|(_, i)| *i != app.view).copied().unwrap();
        click(&mut app, r.x + 1, r.y);
        assert_eq!(app.view, i, "{frame}");
    }

    #[test]
    fn a_click_in_the_list_closes_an_open_dok_and_selects_the_row() {
        let (proj, farm) = temp_farm(&[
            task("t0", "first", Status::Hairy, 3, None),
            task("t1", "second", Status::Hairy, 3, None),
        ]);
        farm.attach("t0", "notes.md", b"# Notes\n").unwrap();
        let mut app = App::with_farm(farm).unwrap();
        enter_key(&mut app);
        draw(&app, 140, 20);
        tab_key(&mut app); // the `Attachments:` row
        tab_key(&mut app); // the body's link
        enter_key(&mut app);
        assert!(app.attach().is_some());
        let frame = draw(&app, 140, 20);
        click(&mut app, 3, row_of(&frame, "second"));
        assert!(app.doc.is_none(), "the dok closed");
        assert_eq!(app.selected_id().as_deref(), Some("t1"));
        // It was opened from the yak detail, so the detail shows the new row.
        assert_eq!(app.focus, Focus::Detail);
        let _ = std::fs::remove_dir_all(proj);
    }

    /// Screen `(x, y)` of the first occurrence of `needle` (x in columns).
    fn find_text(frame: &str, needle: &str) -> (u16, u16) {
        for (y, line) in frame.lines().enumerate() {
            if let Some(b) = line.find(needle) {
                return (line[..b].chars().count() as u16, y as u16);
            }
        }
        panic!("{needle} not on screen:\n{frame}")
    }

    fn form_row(app: &App) -> usize {
        match &app.overlay {
            Overlay::Create(f) => f.row,
            _ => panic!("expected the form"),
        }
    }

    /// yaks-000b: a left click on a form row focuses it, as Tab-ing there does.
    #[test]
    fn a_click_on_a_form_row_focuses_it() {
        let mut app = editable();
        press(&mut app, "E");
        assert_eq!(form_row(&app), 0);
        let frame = draw(&app, 100, 24);
        for (label, row) in [
            ("tags", 3),
            ("every", 6),
            ("description", 8),
            ("priority", 2),
        ] {
            let (x, y) = find_text(&frame, label);
            click(&mut app, x, y);
            assert_eq!(form_row(&app), row, "click on {label}\n{frame}");
            draw(&app, 100, 24);
        }
        // A click outside the form's rows (the help bar) changes nothing.
        click(&mut app, 3, 23);
        assert_eq!(form_row(&app), 2);
    }

    /// A click on a chip selects it, as the keys do on that row.
    #[test]
    fn a_click_on_a_chip_selects_it() {
        let mut app = editable();
        press(&mut app, "E");
        let frame = draw(&app, 100, 24);
        let (x, y) = find_text(&frame, "bug");
        click(&mut app, x + 1, y);
        let Overlay::Create(f) = &app.overlay else {
            panic!("form")
        };
        assert_eq!((f.row, f.kind_idx), (1, 1), "type: bug");
        let frame = draw(&app, 100, 24);
        let (x, y) = find_text(&frame, "p1");
        click(&mut app, x, y);
        let Overlay::Create(f) = &app.overlay else {
            panic!("form")
        };
        assert_eq!((f.row, f.pri_idx), (2, 0), "priority: p1\n{frame}");
        // The label is not a chip: the row is focused, the value kept.
        let (x, y) = find_text(&frame, "wakes");
        click(&mut app, x, y);
        let Overlay::Create(f) = &app.overlay else {
            panic!("form")
        };
        assert_eq!((f.row, f.wake_idx), (7, 0));
        println!(
            "--- after clicking bug, p1, wakes ---\n{}",
            draw(&app, 100, 24)
        );
    }

    /// Once a text row is focused, a click inside it puts the text cursor there.
    #[test]
    fn a_click_in_the_focused_form_field_moves_its_text_cursor() {
        let mut app = editable();
        press(&mut app, "E");
        let frame = draw(&app, 100, 24);
        let (x, y) = find_text(&frame, "Editable");
        click(&mut app, x + 4, y);
        let Overlay::Create(f) = &app.overlay else {
            panic!("form")
        };
        assert_eq!(f.title.borrow().cursor, edtui::Index2::new(0, 4));
        // The description: focus it, then click into its second line.
        let (x, y) = find_text(&frame, "description");
        click(&mut app, x, y);
        let frame = draw(&app, 100, 24);
        let (x, y) = find_text(&frame, "Second line.");
        click(&mut app, x + 3, y);
        let Overlay::Create(f) = &app.overlay else {
            panic!("form")
        };
        assert_eq!(f.description.borrow().cursor, edtui::Index2::new(1, 3));
    }

    fn block_editor_app() -> App {
        let mut t = task("b0", "Block", Status::Hairy, 3, None);
        t.body = "alpha beta\ngamma delta\nepsilon".into();
        let mut app = App::new(vec![t]);
        enter_key(&mut app);
        draw(&app, 100, 24);
        app.open_block_edit(Some(0));
        app
    }

    fn editor_cursor(app: &App) -> edtui::Index2 {
        app.block_edit().unwrap().editor.state.borrow().cursor
    }

    /// yaks-000b: a click inside the in-place editor moves its text cursor to
    /// that spot, by forwarding to edtui's `MouseEventHandler`.
    #[test]
    fn a_click_in_the_block_editor_moves_the_text_cursor() {
        let mut app = block_editor_app();
        let frame = draw(&app, 100, 24);
        assert_eq!(editor_cursor(&app), edtui::Index2::new(0, 0));
        let (x, y) = find_text(&frame, "gamma delta");
        click(&mut app, x + 6, y);
        assert_eq!(editor_cursor(&app), edtui::Index2::new(1, 6), "{frame}");
        let (x, y) = find_text(&frame, "epsilon");
        click(&mut app, x + 2, y);
        assert_eq!(editor_cursor(&app), edtui::Index2::new(2, 2));
        // Past the end of a line: the cursor lands on its last character.
        let (x, y) = find_text(&frame, "alpha beta");
        click(&mut app, x + 40, y);
        assert_eq!(editor_cursor(&app).row, 0);
        assert!(editor_cursor(&app).col >= 9);
        // The editor stays open; the rest of the pane is not clicked through.
        assert!(app.block_edit().is_some());
        println!("--- block editor after clicks ---\n{}", draw(&app, 100, 24));
    }

    /// Dragging selects text (edtui's Visual mode), as far as edtui supports it.
    #[test]
    fn a_drag_in_the_block_editor_selects() {
        let mut app = block_editor_app();
        let frame = draw(&app, 100, 24);
        let (x, y) = find_text(&frame, "gamma delta");
        click(&mut app, x, y);
        mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), x + 4, y);
        mouse(&mut app, MouseEventKind::Up(MouseButton::Left), x + 4, y);
        let be = app.block_edit().unwrap();
        let st = be.editor.state.borrow();
        assert_eq!(st.mode, edtui::EditorMode::Visual);
        assert_eq!(st.cursor, edtui::Index2::new(1, 4));
        println!("--- dragged selection ---\n{}", {
            drop(st);
            draw(&app, 100, 24)
        });
    }

    /// The gutter bar and the rows above the editor are not the editor.
    #[test]
    fn a_click_outside_the_block_editor_text_leaves_the_cursor() {
        let mut app = block_editor_app();
        let frame = draw(&app, 100, 24);
        let (x, y) = find_text(&frame, "gamma delta");
        click(&mut app, x + 3, y);
        let before = editor_cursor(&app);
        let rect = app.hits.borrow().detail.unwrap();
        click(&mut app, rect.x, y); // the gutter bar
        click(&mut app, x + 3, rect.y); // a row above the editor
        click(&mut app, 3, 23); // the help bar
        assert_eq!(editor_cursor(&app), before);
    }

    #[test]
    fn mouse_ignored_while_overlay_open() {
        let mut app = sample();
        let frame = draw(&app, 60, 10);
        press(&mut app, "?");
        click(&mut app, 3, row_of(&frame, "Child A1"));
        assert_eq!(app.cursor, 0);
    }

    /// An app on a temp farm holding the doks fixture, with the vector-search
    /// dok open in the viewer.
    fn viewing_a_dok() -> (std::path::PathBuf, App) {
        let (proj, farm) = temp_farm(&[task("yaks-0001", "Search", Status::Hairy, 2, None)]);
        crate::tui::doks_tab::fixture::write(farm.root());
        let mut app = App::with_farm(farm).unwrap();
        let i = app
            .views
            .iter()
            .position(|v| v.key == crate::tui::view::DOKS_KEY)
            .unwrap();
        app.set_view(i);
        cursor_to_doc(&mut app, "doks/topics/vector-search.md");
        enter_key(&mut app);
        assert_eq!(app.attach().unwrap().target, "doks/topics/vector-search.md");
        (proj, app)
    }

    fn viewer_line(app: &App) -> String {
        let (rows, _) = app.attachment_rows().unwrap();
        rows[app.attach().unwrap().nav.line].text.clone()
    }

    /// yaks-4d40: a click in the text viewer puts the line cursor on the
    /// clicked row, as in a yak's detail, and a second click follows the
    /// link on it.
    #[test]
    fn a_click_in_the_viewer_moves_the_cursor_and_a_second_follows_the_link() {
        let (proj, mut app) = viewing_a_dok();
        let frame = draw(&app, 100, 30);
        let y = row_of(&frame, "HNSW: fast queries");
        click(&mut app, 70, y);
        assert!(viewer_line(&app).contains("HNSW: fast queries"));
        assert_eq!(app.attach().unwrap().target, "doks/topics/vector-search.md");
        // The row with a link: the first click moves, the second follows.
        let y = row_of(&frame, "See full-text search");
        click(&mut app, 70, y);
        assert!(viewer_line(&app).contains("See full-text search"));
        assert_eq!(
            app.attach().unwrap().target,
            "doks/topics/vector-search.md",
            "one click only moves the cursor"
        );
        click(&mut app, 70, y);
        assert_eq!(
            app.attach().unwrap().target,
            "doks/topics/full-text-search.md"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    /// A click ends a selection; one below the last row changes nothing.
    #[test]
    fn a_click_in_the_viewer_ends_a_selection() {
        let (proj, mut app) = viewing_a_dok();
        let frame = draw(&app, 100, 30);
        press(&mut app, "v");
        assert!(app.attach().unwrap().nav.anchor.is_some());
        click(&mut app, 70, row_of(&frame, "IVFFlat"));
        assert!(app.attach().unwrap().nav.anchor.is_none());
        // A click below the last row changes nothing.
        let at = app.attach().unwrap().nav.line;
        click(&mut app, 70, 28);
        assert_eq!(app.attach().unwrap().nav.line, at);
        let _ = std::fs::remove_dir_all(proj);
    }

    /// A click in the full-file dok editor puts the text cursor on the
    /// clicked line.
    #[test]
    fn a_click_in_the_dok_editor_moves_its_text_cursor() {
        let (proj, mut app) = viewing_a_dok();
        press(&mut app, "E");
        assert!(matches!(&app.overlay, Overlay::Edit(ed) if !ed.single_line));
        let frame = draw(&app, 100, 30);
        let y = row_of(&frame, "## Indexes");
        let row_now = |app: &App| match &app.overlay {
            Overlay::Edit(ed) => ed.state.borrow().cursor.row,
            _ => panic!("the editor closed"),
        };
        assert_eq!(row_now(&app), 0);
        click(&mut app, 70, y);
        let text = match &app.overlay {
            Overlay::Edit(ed) => ed.text(),
            _ => unreachable!(),
        };
        assert_eq!(text.lines().nth(row_now(&app)), Some("## Indexes"));
        let _ = std::fs::remove_dir_all(proj);
    }

    /// The directory view takes the same clicks through its own cursor: one
    /// moves it to the row, a second opens the row.
    #[test]
    fn a_click_in_a_directory_view_moves_its_cursor_and_a_second_opens_the_row() {
        let (proj, mut app) = viewing_a_dok();
        app.open_dir("doks/topics");
        let frame = draw(&app, 100, 30);
        let y = row_of(&frame, "vector-search.md");
        assert_eq!(app.dir().unwrap().cursor, 0);
        click(&mut app, 70, y);
        let d = app.dir().unwrap();
        assert_eq!(d.selected().unwrap().name, "vector-search.md");
        click(&mut app, 70, y);
        assert_eq!(
            app.attach().expect("the file opens").target,
            "doks/topics/vector-search.md"
        );
        let _ = std::fs::remove_dir_all(proj);
    }
}
