//! Adapter: implement [`toque::HeadlessApp`] for the yaks [`App`], so the TUI
//! can be driven headlessly (agent exploration + snapshot tests). All the
//! generic machinery — the stdin protocol and the plain-text snapshot encoder —
//! lives in the `toque` crate; this file only wires the yaks types into that
//! seam.
//!
//! This adapter lives in a child module of `tui`, so it can reach `App`'s
//! private fields (`page`, `detail_page`, `quit`) and private methods without
//! widening their visibility.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use toque::HeadlessApp;

use super::{App, handle_key, render};

impl HeadlessApp for App {
    fn render(&self, frame: &mut Frame) {
        render(self, frame);
    }

    fn handle_key(&mut self, key: KeyEvent) {
        handle_key(self, key);
    }

    /// A script's `click`, `dclick`, `drag` and `scroll` reach the same
    /// handler the terminal's mouse does (yaks-2e3d).
    fn handle_mouse(&mut self, event: MouseEvent) {
        App::handle_mouse(self, event);
    }

    /// Derive the paging basis from the viewport instead of having the driver
    /// mutate app state (the live loop uses the same arithmetic): the main area
    /// is the height minus the tab + status lines, and the detail viewport also
    /// drops the blank gap line.
    fn on_resize(&mut self, _width: u16, height: u16) {
        self.page = height.saturating_sub(2).max(1);
        self.detail_page = height.saturating_sub(3).max(1);
    }

    fn state_header(&self) -> String {
        App::state_header(self)
    }

    fn should_quit(&self) -> bool {
        self.quit
    }

    /// What an embedded TUI asks of its host: open this link.
    fn host_events(&mut self) -> Vec<toque::HostEvent> {
        std::mem::take(&mut self.host_events)
    }

    /// Wait for a running Sheds-tab scan, so a headless frame shows the
    /// settled state rather than `scanning…` (yaks-98f1), and run a queued
    /// `W`/`U` commit or sync (the live loop does so after drawing
    /// `committing…`/`syncing…`).
    fn settle(&mut self) {
        self.run_pending_farm_op();
        self.settle_sheds(true);
        self.settle_index(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Status, Task};
    use toque::{DriverOpts, Session};

    fn sample_task(id: &str, title: &str) -> Task {
        Task {
            id: id.into(),
            title: title.into(),
            kind: "task".into(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Default::default(),
        }
    }

    fn drive(script: &[&str]) -> String {
        let app = App::new(vec![
            sample_task("a0", "Root A"),
            sample_task("a1", "Child A1"),
        ]);
        let mut s = Session::new(
            app,
            DriverOpts {
                width: 60,
                height: 10,
                diff: false,
                ..Default::default()
            },
        );
        let mut out: Vec<u8> = Vec::new();
        s.emit(&mut out).unwrap();
        for line in script {
            s.step(line, &mut out).unwrap();
        }
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn snapshot_has_header_and_grid() {
        let out = drive(&["key j"]);
        // Two frames (initial + after j); each framed with a state header.
        assert_eq!(out.matches("=== frame ").count(), 2);
        assert!(out.contains("focus=list"));
        assert!(out.contains("cursor=0")); // initial frame
        assert!(out.contains("cursor=1")); // after moving down
        assert!(out.contains("Root A"));
    }

    #[test]
    fn paging_basis_tracks_viewport_height() {
        // on_resize is called by Session::new; the app should have derived its
        // page size from the height (10 - 2 = 8, detail 10 - 3 = 7).
        let app = App::new(vec![sample_task("a0", "Root A")]);
        let s = Session::new(
            app,
            DriverOpts {
                width: 60,
                height: 10,
                diff: false,
                ..Default::default()
            },
        );
        assert_eq!(s.app().page, 8);
        assert_eq!(s.app().detail_page, 7);
    }

    #[test]
    fn diff_mode_full_then_delta() {
        let app = App::new(vec![
            sample_task("a0", "Root A"),
            sample_task("a1", "Child A1"),
        ]);
        let mut s = Session::new(
            app,
            DriverOpts {
                width: 50,
                height: 8,
                diff: true,
                ..Default::default()
            },
        );
        let mut out: Vec<u8> = Vec::new();
        s.emit(&mut out).unwrap(); // frame 0: full
        s.step("key S", &mut out).unwrap(); // opens the state picker -> bottom line changes
        let s = String::from_utf8(out).unwrap();
        assert!(s.contains(" · full · "));
        assert!(s.contains(" · diff · "));
        assert!(s.contains("\nL")); // at least one changed-line label
    }

    #[test]
    fn the_pane_header_stays_while_the_detail_scrolls() {
        // A task whose body overflows a short detail pane: scrolled to the end
        // the frontmatter is off-screen, and the pane's header row is still on
        // top (yaks-fe9b), naming the yak.
        let mut long = sample_task("a0", "Root A with a long body");
        long.body = (1..=40)
            .map(|i| format!("body line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let app = App::new(vec![long, sample_task("a1", "Child A1")]);
        let mut s = Session::new(
            app,
            DriverOpts {
                width: 60,
                height: 10,
                diff: false,
                ..Default::default()
            },
        );
        let mut out: Vec<u8> = Vec::new();
        s.emit(&mut out).unwrap(); // list
        s.step("key Enter", &mut out).unwrap(); // open detail (not scrolled yet)
        s.step("key G", &mut out).unwrap(); // jump to end -> scrolls
        let out = String::from_utf8(out).unwrap();
        assert!(out.contains("focus=detail"));
        let last = out.rsplit("=== frame").next().unwrap();
        assert!(!last.contains("detail_scroll=0"), "{last}");
        assert!(!last.contains("Title:"), "the fields scrolled off: {last}");
        assert!(last.contains("a0") && last.contains("Root A"), "{last}");
    }

    /// `yaks tui --embed`: the host paints the screen and sits at the machine the person is at, so
    /// a link is asked of it (an `open` event after the frame), not opened on this machine.
    #[test]
    fn an_embedded_tui_asks_its_host_to_open_a_link() {
        use crate::tui::handlers::OS_OPENED;
        OS_OPENED.with(|o| o.borrow_mut().clear());

        let mut app = App::new(vec![sample_task("a0", "Root A")]);
        app.set_embedded(true);
        app.os_open("the page", "https://example.com/x");
        assert_eq!(
            HeadlessApp::host_events(&mut app),
            vec![toque::HostEvent::new("open", "https://example.com/x")]
        );
        assert!(HeadlessApp::host_events(&mut app).is_empty(), "taken once");
        assert!(
            OS_OPENED.with(|o| o.borrow().is_empty()),
            "nothing was opened on this machine"
        );

        // A TUI that is not embedded still opens it itself.
        let mut plain = App::new(vec![sample_task("a0", "Root A")]);
        plain.os_open("the page", "https://example.com/y");
        assert!(HeadlessApp::host_events(&mut plain).is_empty());
        assert_eq!(
            OS_OPENED.with(|o| o.borrow().clone()),
            vec!["https://example.com/y"]
        );
    }

    /// The stream a host reads: a handshake, then a styled frame per action. The selected row is
    /// reverse video, so it needs an escape sequence, not just text.
    #[test]
    fn the_embed_stream_carries_styled_frames() {
        let mut app = App::new(vec![
            sample_task("a0", "Root A"),
            sample_task("a1", "Child A1"),
        ]);
        app.set_embedded(true);
        let mut s = Session::new(
            app,
            DriverOpts {
                width: 60,
                height: 10,
                format: toque::Format::Embed,
                ..Default::default()
            },
        );
        let mut out: Vec<u8> = Vec::new();
        s.start(&mut out).unwrap();
        s.step("key j", &mut out).unwrap();
        s.finish(&mut out).unwrap();
        let v: Vec<serde_json::Value> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(v[0]["type"], "hello");
        assert_eq!(v[1]["type"], "frame");
        assert!(v[1]["state"].as_str().unwrap().contains("cursor=0"));
        assert!(v[2]["state"].as_str().unwrap().contains("cursor=1"));
        let rows: Vec<&str> = v[2]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l.as_str().unwrap())
            .collect();
        assert!(rows.iter().any(|r| r.contains("Child A1")));
        assert!(
            rows.iter().any(|r| r.contains("\u{1b}[")),
            "no styling in the frame: {rows:?}"
        );
        assert_eq!(v.last().unwrap()["name"], "exit");
    }
}
