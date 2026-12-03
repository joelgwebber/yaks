//! One history of locations (yaks-a2c5, phase 5 of
//! /doks/design/tui-model.md#3-one-history).
//!
//! A [`Location`] is everything needed to be back where you were: the view,
//! its live filter and query, the cursor row (by key, with its index as the
//! fallback), the list's scroll, the focus and the pane's subject and
//! position. [`History`] is two stacks of them, `back` and `fwd`, capped at
//! [`CAP`]; it replaces the three back stacks the TUI had (followed yaks,
//! followed documents, in-page jumps).
//!
//! - **Jumps push, movement doesn't.** A jump is run through [`App::jump`],
//!   which snapshots the location it leaves and pushes it when the jump moved
//!   somewhere else: following a link of any kind (a yak, a document, a
//!   footnote, a `#section`), opening a row in the pane (a yak, a shed or a
//!   dok: yaks-aec7), a view switch and `#`. Moving the cursor or a line,
//!   `J`/`K`, closing the pane and committing a search push nothing: the
//!   current location is read off the live state when it is needed, so
//!   nothing has to be kept in step.
//! - **`o`/`i`** ([`App::history_back`], [`App::history_forward`]) move the
//!   current location to the other stack and [restore](App::restore) the one
//!   they pop, in every focus and view.
//! - **Restore clamps.** A view that is gone falls back to the subject's
//!   status view, else the first; a row that left the list leaves the cursor
//!   at its old index and the notification says `<id> moved` (still a yak, but
//!   not in this list) or `<id> gone`; a document is read from disk again and
//!   its cursor and scroll are clamped to what it holds now.
//!
//! The stacks are not persisted.

use super::linenav::LineNav;
use super::*;

/// Most locations each stack keeps; the oldest are dropped past it.
pub(crate) const CAP: usize = 100;

/// What the pane shows, and where in it: one subject by the same
/// [`tree::Key`] a list row has (a yak's id, a document's link destination,
/// a shed's name), read back on restore through the one resolver
/// ([`App::place_of_dest`], yaks-84fe).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct PaneAt {
    pub(crate) key: tree::Key,
    /// The line cursor (a directory's or a commit's cursor row) and the
    /// scroll; 0 for an image and a shed.
    pub(crate) line: usize,
    pub(crate) scroll: u16,
    /// Where focus goes when an open document closes ([`DocPane::from`]);
    /// the list for a yak and a shed, which close to it.
    pub(crate) from: Focus,
    /// The yak the pane showed under an open document, when that was not
    /// the cursor's row ([`App::pane_yak`]).
    pub(crate) under: Option<String>,
    /// A directory or commit view's open folds; empty for anything else.
    pub(crate) folds: Vec<String>,
}

impl PaneAt {
    /// A yak's or a shed's pane, at `line` and `scroll`.
    fn of(key: tree::Key, line: usize, scroll: u16) -> PaneAt {
        PaneAt {
            key,
            line,
            scroll,
            from: Focus::List,
            under: None,
            folds: Vec::new(),
        }
    }
}

/// Where the user is: see the module docs.
#[derive(Clone, PartialEq)]
pub(crate) struct Location {
    /// The active view, by its stable key (not its index, which reorders).
    pub(crate) view_key: String,
    /// Whether All was widened ([`App::widen`]): its tree arrangement is
    /// part of the place, though the saved view is flat.
    pub(crate) widened: bool,
    /// The live facets, unsaved edits included.
    pub(crate) filter: FilterSpec,
    /// The query (part of a location, decision 1 of the design).
    pub(crate) query: Option<String>,
    /// Whether the query narrows the list or highlights its matches (`z`).
    pub(crate) narrowed: bool,
    /// The cursor's row; `None` on an empty list.
    pub(crate) cursor: Option<tree::Key>,
    /// Its index: where the cursor goes when the row is not found.
    pub(crate) cursor_idx: usize,
    pub(crate) list_offset: usize,
    pub(crate) focus: Focus,
    /// `None` when the list has the focus and no dok is open.
    pub(crate) pane: Option<PaneAt>,
}

impl Location {
    /// The yak this location is about: the pane's, else the cursor's.
    fn yak(&self) -> Option<&str> {
        let pane = self.pane.as_ref().and_then(|p| p.key.yak_id());
        pane.or_else(|| self.cursor.as_ref()?.yak_id())
    }

    /// What the notification calls the place: the pane's subject, else the
    /// cursor's row.
    fn subject(&self) -> Option<&str> {
        let key = self.pane.as_ref().map(|p| &p.key);
        Some(key.or(self.cursor.as_ref())?.label())
    }
}

/// The two stacks.
#[derive(Default)]
pub(crate) struct History {
    pub(crate) back: Vec<Location>,
    pub(crate) fwd: Vec<Location>,
}

fn push_capped(stack: &mut Vec<Location>, loc: Location) {
    stack.push(loc);
    if stack.len() > CAP {
        stack.remove(0);
    }
}

impl History {
    /// A jump left `from`: it is where `o` goes back to, and nothing is
    /// forward of the new place.
    fn push(&mut self, from: Location) {
        // `l`, `h`, `l` on one row leaves the same stop each time: keep one.
        if self.back.last() != Some(&from) {
            push_capped(&mut self.back, from);
        }
        self.fwd.clear();
    }
}

impl App {
    /// Where the user is now, read off the live state.
    pub(crate) fn current_location(&self) -> Location {
        let rows = self.cached_rows();
        let cursor = rows
            .get(self.cursor)
            .map(|r| self.resolve_item(r.loc).key());
        let pane = match &self.doc {
            Some(DocPane { view, from }) => {
                // The cursor row and folds of whichever view it is; an image
                // has neither.
                let (line, scroll, folds) = match view {
                    DocView::Text(v) => (v.nav.line, v.nav.scroll, Vec::new()),
                    DocView::Image(_) => (0, 0, Vec::new()),
                    DocView::Dir(v) => (v.cursor, 0, v.open_folds()),
                    DocView::Commit(v) => (v.cursor(), 0, v.open_folds()),
                };
                self.doc_link(view)
                    .and_then(|l| crate::links::dest(&l))
                    .map(|dest| PaneAt {
                        key: tree::Key::Dest(dest),
                        line,
                        scroll,
                        from: *from,
                        under: self.pane_yak.clone(),
                        folds,
                    })
            }
            None if self.focus == Focus::Detail => {
                if let Some(s) = self.selected_shed() {
                    Some(PaneAt::of(tree::Key::Shed(s.name.clone()), 0, 0))
                } else {
                    self.selected().map(|t| {
                        let key = tree::Item::Yak(t).key();
                        PaneAt::of(key, self.detail.line, self.detail.scroll)
                    })
                }
            }
            None => None,
        };
        Location {
            view_key: self.active_view().key.clone(),
            widened: self.widened.is_some(),
            filter: self.filter.clone(),
            query: self.query.clone(),
            narrowed: self.narrowed,
            cursor,
            cursor_idx: self.cursor,
            list_offset: self.list_offset.get(),
            focus: self.focus,
            pane,
        }
    }

    /// Run `go`, a jump, and remember where it left: the location before is
    /// pushed (the forward stack cleared) unless `go` ended where it began,
    /// as a link to the yak already shown, or one that failed, does.
    pub(crate) fn jump(&mut self, go: impl FnOnce(&mut App)) {
        let before = self.current_location();
        go(self);
        if self.current_location() != before {
            self.history.push(before);
        }
    }

    /// Switch to view `i` as a jump (`Tab`, the picker, a click on a tab).
    pub(crate) fn jump_view(&mut self, i: usize) {
        self.jump(|app| app.set_view(i));
    }

    /// `o`: back to the previous location.
    pub(crate) fn history_back(&mut self) {
        self.history_hop(false);
    }

    /// `i`: forward again after going back.
    pub(crate) fn history_forward(&mut self) {
        self.history_hop(true);
    }

    fn history_hop(&mut self, forward: bool) {
        let here = self.current_location();
        // A stop that is where we already are (a dok opened from a row,
        // then closed) is no move: look past it.
        let to = loop {
            let from = if forward {
                &mut self.history.fwd
            } else {
                &mut self.history.back
            };
            match from.pop() {
                Some(l) if l == here => continue,
                Some(l) => break l,
                None => {
                    self.notification = Some(
                        if forward {
                            "no later location"
                        } else {
                            "no earlier location"
                        }
                        .into(),
                    );
                    return;
                }
            }
        };
        let other = if forward {
            &mut self.history.back
        } else {
            &mut self.history.fwd
        };
        push_capped(other, here);
        let at = self.restore(&to);
        let arrow = if forward { "\u{2192}" } else { "\u{2190}" };
        self.notification = Some(format!("{arrow} {at}"));
    }

    /// Put the app where `loc` was, clamping what has changed since, and say
    /// where that is: `All \u{b7} yaks-1234`, with ` moved` or ` gone` after
    /// a row that is no longer in the list. A view that is gone is named too.
    fn restore(&mut self, loc: &Location) -> String {
        // The pane the dok is in keeps its width through a re-read.
        let doc_width = self.attach().map(|v| v.width.get());
        // What is no longer there: (row or subject, `moved` or `gone`).
        let mut missing: Vec<(String, &'static str)> = Vec::new();
        let mut miss = |id: &str, how: &'static str| {
            if !missing.iter().any(|(m, _)| m == id) {
                missing.push((id.to_string(), how));
            }
        };

        // The view, by key: gone, the subject's status view, else the first.
        let found = self.views.iter().position(|v| v.key == loc.view_key);
        let at = found.unwrap_or_else(|| {
            let status = loc.yak().and_then(|id| self.task(id)).map(|t| t.status);
            status
                .and_then(|st| self.views.iter().position(|v| v.status == Some(st)))
                .unwrap_or(0)
        });
        self.set_view(at);
        if loc.widened && self.views[at].key == view::ALL_KEY {
            self.widened = Some(viewmodel::widened_all(&self.views[at]));
        }
        let view_gone = found.is_none();
        if !view_gone {
            self.filter = loc.filter.clone();
        }
        self.query = loc.query.clone();
        self.narrowed = loc.narrowed;

        // The cursor, by key (at its index first: a row can be listed twice,
        // as a yak under two sheds), else clamped to its index.
        let rows = self.cached_rows();
        let len = rows.len();
        let key_at = |i: usize| self.resolve_item(rows[i].loc).key();
        let on = loc.cursor.as_ref().and_then(|k| {
            if loc.cursor_idx < len && key_at(loc.cursor_idx) == *k {
                Some(loc.cursor_idx)
            } else {
                (0..len).find(|&i| key_at(i) == *k)
            }
        });
        self.cursor = on.unwrap_or(loc.cursor_idx.min(len.saturating_sub(1)));
        if let (None, Some(key)) = (on, &loc.cursor) {
            // Still a yak that is not shown here (another state, a facet, the
            // query), or a document still there: moved. Else gone.
            let there = self.key_exists(key);
            miss(key.label(), if there { "moved" } else { "gone" });
        }
        self.list_offset
            .set(loc.list_offset.min(len.saturating_sub(1)));

        // The pane.
        let mut shown = false;
        if let Some(pane) = &loc.pane {
            let PaneAt {
                key,
                line,
                scroll,
                from,
                under,
                folds,
            } = pane;
            let (line, scroll) = (*line, *scroll);
            match key {
                tree::Key::Group(_) => {}
                tree::Key::Shed(name) => {
                    if self.selected_shed().is_some_and(|s| s.name == *name) {
                        self.detail = LineNav::default();
                        shown = true;
                    }
                }
                tree::Key::Dest(id) if tree::yak_dest(id) => {
                    if self.task(id).is_some() {
                        self.focus = Focus::Detail;
                        self.show_yak_at(id);
                        let last = self.detail_dlines().len().saturating_sub(1);
                        self.detail.line = line.min(last);
                        self.detail.scroll = scroll.min(self.detail_max_scroll());
                        shown = true;
                    }
                }
                tree::Key::Dest(dest) => {
                    if let Ok(mut view) = self.read_place(&self.place_of_dest(dest)) {
                        if let DocView::Dir(d) = &mut view {
                            d.restore(folds, line);
                        }
                        if let DocView::Commit(c) = &view {
                            c.restore_folds(folds);
                            c.restore(line);
                        }
                        if let (DocView::Text(v), Some(w)) = (&mut view, doc_width) {
                            v.width.set(w);
                        }
                        self.doc = Some(DocPane { view, from: *from });
                        self.focus = Focus::Detail;
                        self.pane_yak = under.clone().filter(|id| self.task(id).is_some());
                        self.set_doc_position(line, scroll);
                        shown = true;
                    }
                }
            }
            if !shown {
                miss(key.label(), "gone");
            }
        }
        self.focus = if shown { loc.focus } else { Focus::List };

        // The tab's name without its icon.
        let view = self
            .active_view()
            .name
            .trim_start_matches(|c: char| !c.is_alphanumeric())
            .to_string();
        let subject = loc
            .subject()
            .map(|s| match missing.iter().find(|(m, _)| m == s) {
                Some((_, how)) => format!("{s} {how}"),
                None => s.to_string(),
            })
            .map(|s| format!(" \u{b7} {s}"))
            .unwrap_or_default();
        let others: String = missing
            .iter()
            .filter(|(m, _)| loc.subject() != Some(m.as_str()))
            .map(|(m, how)| format!(" \u{b7} {m} {how}"))
            .collect();
        let gone = if view_gone {
            format!(" (view {} is gone)", loc.view_key)
        } else {
            String::new()
        };
        format!("{view}{subject}{others}{gone}")
    }

    /// Put the open dok's cursor and scroll at `line` and `scroll`, clamped
    /// to the rows it has now (an image has none).
    fn set_doc_position(&mut self, line: usize, scroll: u16) {
        let Some((rows, vp)) = self.attachment_rows() else {
            return;
        };
        if let Some(v) = self.attach_mut() {
            v.nav.line = line.min(rows.len().saturating_sub(1));
            v.nav.scroll = scroll.min(vp.max_scroll(rows.len()) as u16);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::test_support::*;

    fn goto_view(app: &mut App, key: &str) {
        let i = app.views.iter().position(|v| v.key == key).unwrap();
        app.jump_view(i);
    }

    /// Put the cursor on yak `id` of the active list.
    fn cursor_on(app: &mut App, id: &str) {
        app.cursor = app
            .rows()
            .iter()
            .position(|r| r.yak().is_some_and(|t| t.id == id))
            .unwrap();
    }

    /// a0 links to s1 (shaving) and the list has a1 too.
    fn linked_yaks() -> App {
        let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
        a0.body = "filler\n\nsee [s1](s1) here".into();
        App::new(vec![
            a0,
            task("s1", "Shaving one", Status::Shaving, 3, None),
            task("a1", "Root B", Status::Hairy, 3, None),
        ])
    }

    #[test]
    fn a_link_out_of_an_all_search_comes_back_with_the_query_cursor_and_line() {
        let mut app = linked_yaks();
        let recent = app
            .views
            .iter()
            .position(|v| v.key == view::ALL_KEY)
            .unwrap();
        app.set_view(recent);
        app.query = Some("Root".into());
        cursor_on(&mut app, "a1");
        cursor_on(&mut app, "a0");
        let at = app.cursor;
        enter_key(&mut app);
        draw(&app, 100, 20);
        tab_key(&mut app); // the s1 link line
        let (line, scroll) = (app.detail.line, app.detail.scroll);
        assert!(line > 0);
        enter_key(&mut app); // s1 does not match "Root": not in this list
        assert_eq!(app.pane_yak.as_deref(), Some("s1"));
        assert_eq!(app.query.as_deref(), Some("Root"));
        // A view switch, then the query cleared by hand (not a jump): `o`
        // restores s1 under the query, and `o` again the yak it came from.
        app.jump_view(0);
        app.query = None;
        press(&mut app, "o");
        assert_eq!(app.pane_yak.as_deref(), Some("s1"));
        assert_eq!(app.query.as_deref(), Some("Root"));
        press(&mut app, "o");
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert_eq!(app.query.as_deref(), Some("Root"), "the query is restored");
        assert_eq!(app.cursor, at);
        assert_eq!(app.pane_yak, None);
        assert_eq!(app.focus, Focus::Detail);
        assert_eq!(app.selected_id().as_deref(), Some("a0"));
        assert_eq!((app.detail.line, app.detail.scroll), (line, scroll));
        assert_eq!(app.notification.as_deref(), Some("\u{2190} All \u{b7} a0"));
        // `i` goes to s1 again, from outside the list.
        press(&mut app, "i");
        assert_eq!(app.pane_yak.as_deref(), Some("s1"));
        assert_eq!(app.notification.as_deref(), Some("\u{2192} All \u{b7} s1"));
        // The view switch in between is the last stop forward.
        press(&mut app, "i");
        assert_eq!(app.active_view().key, "status:hairy");
        press(&mut app, "i");
        assert_eq!(app.notification.as_deref(), Some("no later location"));
    }

    /// yaks-aec7: open a yak from the All list, follow a link out of it,
    /// and back out: `o` returns to the yak, then to All with the cursor on
    /// its row and the pane closed, and only then to the view before.
    #[test]
    fn backing_out_of_a_detail_returns_to_the_list_it_was_opened_from() {
        let mut app = linked_yaks();
        goto_view(&mut app, view::ALL_KEY);
        cursor_on(&mut app, "a0");
        let row = app.cursor;
        enter_key(&mut app); // open a0 in the pane
        draw(&app, 100, 20);
        tab_key(&mut app);
        enter_key(&mut app); // follow to s1
        assert_eq!(app.selected_id().as_deref(), Some("s1"));
        press(&mut app, "o");
        assert_eq!(app.selected_id().as_deref(), Some("a0"));
        assert_eq!(app.focus, Focus::Detail);
        press(&mut app, "o");
        assert_eq!(
            app.active_view().key,
            view::ALL_KEY,
            "the list it came from"
        );
        assert_eq!(app.focus, Focus::List);
        assert_eq!(app.cursor, row);
        press(&mut app, "o");
        assert_eq!(app.active_view().key, "status:hairy");
        // Opening and closing the same row many times leaves one stop.
        let mut app = linked_yaks();
        let n = app.history.back.len();
        for _ in 0..5 {
            enter_key(&mut app);
            esc_key(&mut app);
        }
        assert_eq!(app.history.back.len(), n + 1);
    }

    #[test]
    fn o_and_i_work_from_the_list_too() {
        let mut app = linked_yaks();
        goto_view(&mut app, view::ALL_KEY);
        assert_eq!(app.focus, Focus::List);
        press(&mut app, "o");
        assert_eq!(app.active_view().key, "status:hairy");
        press(&mut app, "i");
        assert_eq!(app.active_view().key, view::ALL_KEY);
    }

    #[test]
    fn a_view_switch_is_a_jump_and_o_returns_to_the_previous_view() {
        let mut app = sample();
        app.cursor = 1;
        tab_key(&mut app);
        tab_key(&mut app);
        assert_eq!(app.view, 2);
        press(&mut app, "o");
        assert_eq!(app.view, 1);
        press(&mut app, "o");
        assert_eq!(app.view, 0);
        assert_eq!(app.cursor, 1, "the cursor row is where it was left");
        assert_eq!(app.filter.statuses, vec![Status::Hairy]);
        press(&mut app, "o");
        assert_eq!(app.notification.as_deref(), Some("no earlier location"));
        press(&mut app, "ii");
        assert_eq!(app.view, 2);
        // A new jump drops what was forward.
        press(&mut app, "o");
        tab_key(&mut app);
        assert!(app.history.fwd.is_empty());
        // Moving is not a jump.
        let n = app.history.back.len();
        press(&mut app, "jjkk");
        assert_eq!(app.history.back.len(), n);
    }

    #[test]
    fn o_from_a_dok_opened_on_a_doks_row_returns_to_the_row_then_the_view() {
        let (proj, farm) = temp_farm(&[task("yaks-0001", "Search", Status::Hairy, 2, None)]);
        crate::tui::doks_tab::fixture::write(farm.root());
        let mut app = App::with_farm(farm).unwrap();
        goto_view(&mut app, view::DOKS_KEY);
        cursor_to_doc(&mut app, "doks/topics/full-text-search.md");
        let row = app.cursor;
        enter_key(&mut app);
        assert!(app.attach().is_some());
        press(&mut app, "o");
        assert!(app.doc.is_none(), "the dok closes");
        assert_eq!(app.focus, Focus::List);
        assert_eq!(app.active_view().key, view::DOKS_KEY);
        assert_eq!(app.cursor, row, "on the row it was opened from");
        press(&mut app, "o");
        assert_eq!(app.active_view().key, "status:hairy");
        // Esc closing the dok forgets nothing: it is a stop `o` skips.
        goto_view(&mut app, view::DOKS_KEY);
        enter_key(&mut app);
        esc_key(&mut app);
        press(&mut app, "o");
        assert_eq!(
            app.active_view().key,
            "status:hairy",
            "past the dok just closed"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    /// yaks-7c6e (Joel's note): `J`/`K` in a dok opened from the Doks open the
    /// next / previous row's dok in place, as they step yaks in a yak list;
    /// they are not history jumps, and `h` still returns to the list.
    #[test]
    fn j_and_k_in_a_doks_dok_step_through_the_list() {
        let (proj, farm) = temp_farm(&[task("yaks-0001", "Search", Status::Hairy, 2, None)]);
        crate::tui::doks_tab::fixture::write(farm.root());
        let mut app = App::with_farm(farm).unwrap();
        goto_view(&mut app, view::DOKS_KEY);
        let paths: Vec<String> = app
            .rows()
            .iter()
            .filter_map(|r| match r.item {
                tree::Item::Doc(e) => Some(e.path.clone()),
                _ => None,
            })
            .collect();
        assert!(paths.len() >= 2);
        enter_key(&mut app);
        assert_eq!(app.attach().unwrap().target, paths[0]);
        let stops = app.history.back.len();
        press(&mut app, "J");
        assert_eq!(app.attach().unwrap().target, paths[1]);
        assert_eq!(
            app.selected_doc().map(|e| e.path.as_str()),
            Some(paths[1].as_str()),
            "the list cursor moves with it, past the directory between"
        );
        press(&mut app, "K");
        assert_eq!(app.attach().unwrap().target, paths[0]);
        assert_eq!(app.history.back.len(), stops, "not jumps");
        press(&mut app, "K");
        assert_eq!(app.attach().unwrap().target, paths[0], "clamped at the top");
        esc_key(&mut app);
        assert!(app.doc.is_none());
        assert_eq!(app.focus, Focus::List);
        let _ = std::fs::remove_dir_all(proj);
    }

    /// yaks-fe9b: All lists yaks and doks, and the one history keys both by
    /// destination: open a yak's row, then a dok's, and `o`/`i` step back
    /// and forth across them with the cursor on each row.
    #[test]
    fn o_and_i_cross_a_yak_and_a_dok_in_the_all_list() {
        let (proj, farm) = temp_farm(&[task("yaks-0001", "Search", Status::Hairy, 2, None)]);
        crate::tui::doks_tab::fixture::write(farm.root());
        let mut app = App::with_farm(farm).unwrap();
        goto_view(&mut app, view::ALL_KEY);
        assert_eq!(app.selected_id().as_deref(), Some("yaks-0001"));
        enter_key(&mut app); // the yak's pane
        let yak_row = app.cursor;
        esc_key(&mut app);
        press(&mut app, "j"); // the first dok, after the yaks
        let dok = app.selected_doc().unwrap().path.clone();
        enter_key(&mut app);
        assert_eq!(app.attach().unwrap().target, dok);
        press(&mut app, "o"); // the list, on the dok's row
        assert!(app.doc.is_none());
        assert_eq!(
            app.selected_doc().map(|e| e.path.clone()),
            Some(dok.clone())
        );
        press(&mut app, "o"); // the list on the yak's row, where its pane opened
        assert_eq!(app.focus, Focus::List);
        assert_eq!(app.cursor, yak_row);
        let loc = app.current_location();
        assert_eq!(loc.cursor, Some(tree::Key::Dest("yaks-0001".into())));
        press(&mut app, "ii"); // forward to the dok again
        assert_eq!(app.attach().unwrap().target, dok);
        let loc = app.current_location();
        assert_eq!(loc.pane.map(|p| p.key), Some(tree::Key::farm(&dok)));
        assert_eq!(
            loc.cursor,
            Some(tree::Key::farm(&dok)),
            "the row and the pane, one key"
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_dok_is_read_again_and_its_cursor_clamped_on_return() {
        let (proj, farm) = temp_farm(&[task("yaks-0001", "Search", Status::Hairy, 2, None)]);
        crate::tui::doks_tab::fixture::write(farm.root());
        let mut app = App::with_farm(farm).unwrap();
        goto_view(&mut app, view::DOKS_KEY);
        app.detail_page = 20;
        enter_key(&mut app);
        draw(&app, 120, 24);
        let path = app.attach().unwrap().target.clone();
        app.attach_mut().unwrap().nav.line = 6;
        goto_view(&mut app, "status:hairy");
        let file = app.farm.as_ref().unwrap().root().join(&path);
        std::fs::write(&file, "---\ntitle: T\n---\n\nShort.\n").unwrap();
        press(&mut app, "o");
        let v = app.attach().expect("the dok is back");
        assert_eq!(v.target, path);
        assert!(v.text.contains("Short."), "re-read from disk");
        let (rows, _) = app.attachment_rows().unwrap();
        assert!(app.attach().unwrap().nav.line < rows.len());
        // A dok deleted meanwhile is gone, and the list is what is left.
        std::fs::remove_file(&file).unwrap();
        goto_view(&mut app, "status:hairy");
        app.history.back.push(Location {
            pane: Some(PaneAt::of(tree::Key::farm(&path), 0, 0)),
            ..app.current_location()
        });
        press(&mut app, "o");
        assert!(app.doc.is_none());
        assert!(
            app.notification
                .as_deref()
                .unwrap()
                .ends_with(&format!("{path} gone")),
            "{:?}",
            app.notification
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_yak_link_from_a_dok_on_the_doks_tab_shows_the_yak_outside_the_list() {
        let (proj, farm) = temp_farm(&[task("yaks-0001", "Search", Status::Hairy, 2, None)]);
        crate::tui::doks_tab::fixture::write(farm.root());
        let mut app = App::with_farm(farm).unwrap();
        goto_view(&mut app, view::DOKS_KEY);
        enter_key(&mut app);
        draw(&app, 120, 24);
        app.goto_task("yaks-0001");
        assert!(app.doc.is_none());
        assert_eq!(app.active_view().key, view::DOKS_KEY, "the list stays");
        assert_eq!(app.pane_yak.as_deref(), Some("yaks-0001"));
        assert_eq!(app.selected_id().as_deref(), Some("yaks-0001"));
        assert_eq!(app.surface_ctx(), keymap::Ctx::Detail);
        assert_eq!(app.surface_kind(), Some(tree::RowKind::Yak));
        let frame = draw(&app, 120, 24);
        assert!(
            frame.contains("yaks-0001  task     p2  Search  not in this list"),
            "{frame}"
        );
        press(&mut app, "o");
        assert!(app.attach().is_some(), "back to the dok");
        assert_eq!(app.pane_yak, None);
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_yak_slaughtered_meanwhile_is_gone_and_one_that_changed_state_moved() {
        let mut app = linked_yaks();
        let recent = app
            .views
            .iter()
            .position(|v| v.key == view::ALL_KEY)
            .unwrap();
        app.set_view(recent);
        cursor_on(&mut app, "a0");
        enter_key(&mut app);
        draw(&app, 100, 20);
        tab_key(&mut app);
        enter_key(&mut app); // on to s1, in this list
        assert_eq!(app.selected_id().as_deref(), Some("s1"));
        // a0 is deleted from the farm while we are away (All lists a
        // slaughtered yak, dead included, so that would still be there).
        app.all.retain(|t| t.id != "a0");
        app.touch();
        press(&mut app, "o");
        let note = app.notification.clone().unwrap();
        assert!(note.contains("a0 gone"), "{note}");
        assert!(app.cursor < app.row_count(), "the cursor is clamped");

        // In Hairy, a yak that is now shaving is no longer listed: moved.
        let mut app = linked_yaks();
        cursor_on(&mut app, "a0");
        enter_key(&mut app);
        draw(&app, 100, 20);
        tab_key(&mut app);
        enter_key(&mut app); // s1 is not Hairy: the pane's own yak
        assert_eq!(app.pane_yak.as_deref(), Some("s1"));
        app.all.iter_mut().find(|t| t.id == "a0").unwrap().status = Status::Shaving;
        app.touch();
        press(&mut app, "o");
        let note = app.notification.clone().unwrap();
        assert!(note.contains("a0 moved"), "{note}");
    }

    #[test]
    fn a_deleted_view_falls_back_to_the_subjects_status_view() {
        let mut app = linked_yaks();
        goto_view(&mut app, view::ALL_KEY);
        app.save_current_view("Mine".into());
        let mine = app.view;
        cursor_on(&mut app, "s1");
        goto_view(&mut app, "status:hairy");
        app.delete_view(mine);
        app.overlay = Overlay::None; // the picker it was done from
        press(&mut app, "o");
        assert_eq!(app.active_view().status, Some(Status::Shaving));
        let note = app.notification.clone().unwrap();
        assert!(note.contains("is gone"), "{note}");
    }

    #[test]
    fn the_history_keeps_the_last_hundred() {
        let mut app = sample();
        for _ in 0..150 {
            app.switch_tab(1);
        }
        assert_eq!(app.history.back.len(), CAP);
        for _ in 0..CAP {
            press(&mut app, "o");
        }
        assert_eq!(app.history.fwd.len(), CAP);
        assert!(app.history.back.is_empty());
    }

    #[test]
    fn a_link_to_the_yak_already_shown_pushes_nothing() {
        let mut app = linked_yaks();
        enter_key(&mut app); // opening the pane is one stop (yaks-aec7)
        let n = app.history.back.len();
        app.goto_task("a0");
        assert_eq!(app.history.back.len(), n);
        app.goto_task("nope");
        assert_eq!(app.history.back.len(), n);
        assert_eq!(app.notification.as_deref(), Some("nope not found"));
    }

    /// yaks-84fe: a document in the pane is kept by the link destination
    /// that names it, and read back through the one resolver: every kind the
    /// pane shows from the farm (a dok, an attachment, a file in an attached
    /// directory, an image, a directory) comes back as the same view.
    #[test]
    fn every_kind_of_document_round_trips_through_its_destination() {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let root = farm.root().to_path_buf();
        let put = |rel: &str, data: &[u8]| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, data).unwrap();
        };
        put("doks/x.md", b"---\ntitle: X\n---\n\nbody\n");
        put("doks/x/sketches/a.txt", b"a");
        let a = crate::store::artifact_dir(&root, "t0");
        let a = a.strip_prefix(&root).unwrap().to_string_lossy().to_string();
        put(&format!("{a}/my log.txt"), b"log");
        put(&format!("{a}/proj/src/main.rs"), b"fn main() {}");
        let mut png = Vec::new();
        image::DynamicImage::new_rgb8(4, 4)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        put(&format!("{a}/shot.png"), &png);
        crate::entries::fixtures::zip(
            &root.join(&a).join("code.zip"),
            &[("src/lib.rs", b"pub fn f() {}\n"), ("src/deep/n.txt", b"n")],
        );
        let mut app = App::with_farm(farm).unwrap();
        app.detail_page = 20;
        for (dest, want) in [
            ("/doks/x.md", "/doks/x.md"),
            ("/doks/x/sketches/", "/doks/x/sketches/"),
            ("t0/my%20log.txt", "t0/my%20log.txt"),
            ("t0/proj/src/main.rs", "t0/proj/src/main.rs"),
            ("t0/shot.png", "t0/shot.png"),
            ("t0/proj/", &format!("/{a}/proj/")),
            // Archives: the path goes through them (yaks-93ee).
            (
                "t0/code.zip/src/lib.rs",
                &format!("/{a}/code.zip/src/lib.rs"),
            ),
            ("t0/code.zip/src/", &format!("/{a}/code.zip/src/")),
            ("t0/code.zip/", &format!("/{a}/code.zip/")),
        ] {
            app.open_dest(dest);
            let Some(tree::Key::Dest(kept)) = app.current_location().pane.map(|p| p.key) else {
                panic!("{dest}: no document in the pane ({:?})", app.notification);
            };
            assert_eq!(kept, want, "{dest}");
            let view = app.read_place(&app.place_of_dest(&kept)).unwrap();
            let again = app.doc_link(&view).and_then(|l| crate::links::dest(&l));
            assert_eq!(again.as_deref(), Some(want), "{dest} reads back the same");
        }
        let _ = std::fs::remove_dir_all(proj);
    }
}
