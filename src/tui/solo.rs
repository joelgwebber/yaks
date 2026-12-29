//! The single-subject view (yaks-c701): `yaks tui --open <link>`.
//!
//! The detail pane, filling the screen: no tab row, no list. It is for the request that is about
//! one yak (answer an ask, read what an agent just did, look at a yak someone linked), and for a
//! host that puts the TUI beside or over something else (a multiplexer pane, a Pi overlay), where
//! a list would only be in the way.
//!
//! It is the ordinary app with its list out of sight, not a second app: following a link, `o`,
//! `#`, the editors and every key of the pane work as they do there. What changes is small and is
//! all here: where `Esc` goes (the pane is the outermost layer, so out of it is out of the app),
//! the one key that brings the rest back (`e`, [`App::solo_expand`]), and the commands that are
//! about the list (they say so and leave it alone).
//!
//! It is not a faster start: the farm is read as for any `yaks tui` (about 200 ms for a farm of
//! a thousand yaks, the same with or without `--open`, measured on a release build). The list is
//! built too, so that `e` has it ready.

use super::keymap::Cmd;
use super::*;
use crate::links::Link;
use crate::locate::Place;

/// The state of the single-subject view while it is up.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Solo {
    /// The view opened on a yak: a document followed from it closes back to it. Opened on a
    /// document there is nothing under it, so closing the document leaves the app.
    pub(crate) under: bool,
}

impl App {
    /// Open on what `link` names, with the list out of sight. The link was checked before the
    /// terminal was taken (`yaks tui` says what is wrong and exits), so a place that still cannot
    /// be opened is a notice, not a crash.
    pub(crate) fn open_solo(&mut self, link: Link) {
        // A yak is a yak wherever it is read from: no farm layout to resolve against.
        let place = match link {
            Link::Yak { id, note } => Place::Yak { id, note },
            other => self.resolve(other),
        };
        let under = matches!(place, Place::Yak { .. });
        // Set first: opening a yak then makes it the pane's own (`App::show_yak_at`).
        self.solo = Some(Solo { under });
        self.open_place(&place);
        // Where it started is not a place to come back to: `o` goes back through what was
        // followed from here, and stops at the subject.
        self.history = history::History::default();
        self.notification = None;
    }

    /// Start on the view `name` (`views::find`: a name, a key, any case, no icon), as if its tab had
    /// been chosen first. The caller has checked it exists; one that does not is left alone.
    pub(crate) fn start_in_view(&mut self, name: &str) {
        if let Some(i) = crate::views::find(&self.views, name) {
            self.set_view(i);
        }
    }

    /// Whether the single-subject view is up.
    pub(crate) fn is_solo(&self) -> bool {
        self.solo.is_some()
    }

    /// `e`: bring the rest of the TUI back around the subject, as if it had been opened from the
    /// list: the tabs, and the list with the cursor on the yak (`open_place` put it there).
    pub(crate) fn solo_expand(&mut self) {
        if self.solo.take().is_none() {
            self.notification = Some("already the full TUI".into());
            return;
        }
        // Listed, the yak is the cursor's again; the pane stays its owner only when the list
        // lacks it (and then says "not in this list").
        if let Some(id) = &self.pane_yak {
            if self.row_yak().is_some_and(|t| &t.id == id) {
                self.pane_yak = None;
            }
        }
    }

    /// The pane's own "close" key (`Esc` in a viewer): close the document, but not when that
    /// would leave the view with nothing in it.
    pub(crate) fn close_doc_by_key(&mut self) {
        match self.solo {
            Some(Solo { under: false }) => self.quit = true,
            _ => self.close_doc(),
        }
    }

    /// Whether `cmd` is about the list, which this view has not got: it says so instead.
    /// Returns true when it did.
    pub(crate) fn solo_refuses(&mut self, cmd: Cmd) -> bool {
        use Cmd::*;
        if self.solo.is_none() {
            return false;
        }
        let list_only = matches!(
            cmd,
            ItemNext
                | ItemPrev
                | ViewNext
                | ViewPrev
                | ViewPick
                | ViewSave
                | ViewRevert
                | FamilyCycle
                | ViewWiden
                | FilterDrawer
                | SearchOpen
                | SearchNarrow
        );
        if list_only {
            let key = self.keymap.first_label(self.surface_ctx(), SoloExpand);
            self.notification = Some(format!("that is about the list: {key} opens the full TUI"));
        }
        list_only
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::test_support::*;

    fn yak(id: &str) -> Link {
        Link::Yak {
            id: id.into(),
            note: None,
        }
    }

    fn opened() -> App {
        let mut app = linked();
        app.open_solo(yak("a0"));
        app
    }

    fn shown(app: &App) -> String {
        app.selected().map(|t| t.id.clone()).unwrap_or_default()
    }

    #[test]
    fn it_opens_on_the_yak_with_no_tab_row_and_no_list() {
        let app = opened();
        assert!(app.is_solo());
        assert_eq!(app.focus, Focus::Detail);
        let out = draw(&app, 70, 12);
        let first = out.lines().next().unwrap();
        assert!(
            first.contains("a0") && first.contains("Root A"),
            "the pane's header is the first row, where the tabs would be:\n{out}"
        );
        assert!(
            !out.contains("Hairy") && !out.contains("Shaving ("),
            "no tab strip:\n{out}"
        );
        assert!(
            !out.contains('\u{25c2}'),
            "no back-chevron: no list behind:\n{out}"
        );
        assert!(
            !out.lines().any(|l| l.starts_with('\u{2502}')),
            "no divider column beside nothing:\n{out}"
        );
        let hint = out.lines().last().unwrap();
        assert!(hint.starts_with("Esc:quit  e:expand"), "{hint}");
        // The same app, not solo, shows the tabs and the list around its pane.
        let mut full = linked();
        full.open_solo(yak("a0"));
        full.solo_expand();
        assert!(draw(&full, 160, 12).contains("Hairy"));
    }

    #[test]
    fn a_yak_the_list_would_not_show_is_not_called_unlisted() {
        // `a2` is shorn: the default Hairy list has no row for it, so the pane owns it.
        let mut app = sample();
        app.open_solo(yak("a2"));
        assert_eq!(app.pane_yak_id(), Some("a2"));
        let out = draw(&app, 80, 10);
        assert!(out.contains("Child A2 done"), "{out}");
        assert!(
            !out.contains("not in this list"),
            "there is no list for it to be missing from:\n{out}"
        );
        // Expanded, there is one, and it says so.
        app.solo_expand();
        assert!(draw(&app, 160, 10).contains("not in this list"));
    }

    #[test]
    fn esc_and_q_leave_the_app_after_peeling() {
        for key in ['q', '\u{1b}'] {
            let mut app = opened();
            if key == 'q' {
                press(&mut app, "q");
            } else {
                esc_key(&mut app);
            }
            assert!(app.quit, "{key:?} leaves");
        }
        // Esc peels a selection first, as everywhere, and only then leaves.
        let mut app = opened();
        press(&mut app, "v");
        assert!(app.detail.anchor.is_some());
        esc_key(&mut app);
        assert!(
            app.detail.anchor.is_none() && !app.quit,
            "the selection goes first"
        );
        esc_key(&mut app);
        assert!(app.quit);
    }

    #[test]
    fn e_brings_the_list_back_and_esc_then_goes_to_it() {
        let mut app = opened();
        press(&mut app, "e");
        assert!(!app.is_solo());
        assert_eq!(shown(&app), "a0", "the pane keeps its yak");
        assert!(
            !draw(&app, 160, 10).contains("not in this list"),
            "a listed yak is its row's again, not the pane's own"
        );
        esc_key(&mut app);
        assert!(!app.quit, "now Esc is the full TUI's: back to the list");
        assert_eq!(app.focus, Focus::List);
        assert_eq!(
            app.selected().map(|t| t.id.as_str()),
            Some("a0"),
            "the cursor is on it"
        );
        assert!(draw(&app, 100, 10).contains("Hairy"), "with the tabs");
    }

    #[test]
    fn e_in_the_full_tui_says_so() {
        let mut app = linked();
        enter_key(&mut app); // a pane has `e`; the bare list has no use for it
        press(&mut app, "e");
        assert_eq!(app.notification.as_deref(), Some("already the full TUI"));
    }

    #[test]
    fn following_a_link_stays_in_the_view_and_o_stops_at_the_subject() {
        let mut app = opened();
        tab_key(&mut app);
        enter_key(&mut app);
        assert_eq!(shown(&app), "a1", "the link was followed");
        assert!(app.is_solo(), "still the single-yak view");
        press(&mut app, "o");
        assert_eq!(shown(&app), "a0", "`o` comes back to the subject");
        press(&mut app, "o");
        assert_eq!(
            shown(&app),
            "a0",
            "and stops there: the list it started from is not a place"
        );
        assert_eq!(
            app.focus,
            Focus::Detail,
            "still in the pane, not at a list nobody sees"
        );
        assert_eq!(app.notification.as_deref(), Some("no earlier location"));
        assert!(app.is_solo() && !app.quit);
    }

    #[test]
    fn what_is_about_the_list_says_so_and_does_nothing() {
        for k in ["J", "K", "f", "s", "}", "{"] {
            let mut app = opened();
            press(&mut app, k);
            assert_eq!(shown(&app), "a0", "{k} moved off the subject");
            assert!(app.is_solo(), "{k} left the view");
            assert_eq!(
                app.notification.as_deref(),
                Some("that is about the list: e opens the full TUI"),
                "{k}"
            );
            assert!(matches!(app.overlay, Overlay::None), "{k} opened something");
        }
    }

    #[test]
    fn a_document_it_opened_on_has_nothing_under_it() {
        let mut app = opened();
        assert!(matches!(app.solo, Some(Solo { under: true })));
        app.close_doc_by_key();
        assert!(
            !app.quit,
            "a yak's view closes a followed document back to the yak"
        );
        app.solo = Some(Solo { under: false });
        app.close_doc_by_key();
        assert!(app.quit, "opened on the document, closing it leaves");
    }

    #[test]
    fn opened_on_a_dok_it_is_the_viewer_with_nothing_under_it() {
        let (proj, farm) = temp_farm(&[task("a0", "Root A", Status::Hairy, 2, None)]);
        std::fs::create_dir_all(proj.join(".yaks/doks")).unwrap();
        std::fs::write(
            proj.join(".yaks/doks/note.md"),
            "---\ntitle: A note\n---\n\n## Findings\n\nthe dok body\n",
        )
        .unwrap();
        let mut app = App::with_farm(farm).unwrap();
        let link =
            crate::links::parse("/doks/note.md#findings", crate::links::From::Cli, |_| false);
        app.open_solo(link);
        assert!(app.doc.is_some(), "the dok is open in the pane");
        assert!(matches!(app.solo, Some(Solo { under: false })));
        let out = draw(&app, 80, 12);
        assert!(out.contains("the dok body"), "{out}");
        assert!(
            !out.contains("Hairy"),
            "no tab strip over a dok either:\n{out}"
        );
        esc_key(&mut app);
        assert!(app.quit, "Esc closes the only thing there is: leave");

        // `e` works from the viewer's keys too.
        app.quit = false;
        press(&mut app, "e");
        assert!(!app.is_solo(), "e in the document viewer expands");
        assert!(draw(&app, 160, 12).contains("Hairy"));
    }

    #[test]
    fn shearing_the_yak_in_it_keeps_the_view_on_the_yak() {
        // Shorn, the yak is no longer in the default (Hairy) list. The full TUI drops back to
        // the list then; here there is no list to drop back to.
        let (_proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        app.open_solo(yak("t0"));
        press(&mut app, "Sn");
        enter_key(&mut app);
        assert_eq!(app.task("t0").unwrap().status, Status::Shorn);
        assert!(app.is_solo() && !app.quit, "still there");
        assert_eq!(app.focus, Focus::Detail);
        let out = draw(&app, 80, 10);
        assert!(
            out.contains("shorn") && out.contains("t0"),
            "the pane shows the change:\n{out}"
        );
    }

    #[test]
    fn a_change_from_outside_does_not_move_the_view_off_its_yak() {
        // Another actor shears it while it is on screen (an agent finishing the yak this pane
        // was opened for): it leaves the Hairy list, and the pane must still be about it.
        let (_proj, farm) = temp_farm(&[
            task("t0", "watched", Status::Hairy, 3, None),
            task("t1", "bystander", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        app.open_solo(yak("t0"));
        app.farm
            .as_ref()
            .unwrap()
            .transition("t0", Status::Shorn, Some("agent"))
            .unwrap();
        app.apply_write(crate::tui::refresh::Keep::Selection);
        assert_eq!(shown(&app), "t0", "the pane did not slide to the bystander");
        let out = draw(&app, 80, 10);
        assert!(out.contains("watched") && out.contains("shorn"), "{out}");
        assert!(!out.contains("bystander"), "{out}");
    }

    #[test]
    fn it_starts_on_the_named_view_and_expands_into_it() {
        // The in-memory app's views are the built-ins: any case, with or without the key's prefix.
        for name in ["shaving", "Shaving", "status:shaving"] {
            let mut app = sample();
            app.start_in_view(name);
            assert_eq!(app.active_view().key, "status:shaving", "{name}");
        }
        let mut app = sample();
        let first = app.active_view().key.clone();
        app.start_in_view("no-such-view");
        assert_eq!(
            app.active_view().key,
            first,
            "an unknown name leaves the first tab"
        );
        // With `--open`: the subject first, and the view is the list `e` brings back.
        let mut app = sample();
        app.start_in_view("shaving");
        app.open_solo(yak("b0"));
        app.solo_expand();
        assert_eq!(app.active_view().key, "status:shaving");
        assert_eq!(app.selected().map(|t| t.id.as_str()), Some("b0"));
        assert!(
            !draw(&app, 160, 10).contains("not in this list"),
            "b0 is listed there"
        );
    }

    #[test]
    fn the_hint_names_the_way_out_and_drops_the_lists_filter() {
        let app = opened();
        let hint = super::super::keymap::help_hint(&app);
        assert!(hint.starts_with("Esc:quit  e:expand  "), "{hint}");
        assert!(!hint.contains(":filter"), "{hint}");
        assert_eq!(hint.matches(":quit").count(), 1, "Esc says it once: {hint}");
        assert!(!super::super::keymap::help_hint(&linked()).contains("e:expand"));
    }
}
