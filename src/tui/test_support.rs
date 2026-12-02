//! Shared test helpers for the tui module and its submodules.
//!
//! As `tui.rs` is split into submodules (yaks-b1cc), each submodule's
//! `#[cfg(test)] mod tests` reuses these via `use crate::tui::test_support::*`.
//! Kept `pub(crate)` and compiled only under `cfg(test)` (the `mod test_support`
//! declaration in `tui.rs` is `#[cfg(test)]`), so nothing ships in release.

use super::{App, handle_key, render, tree};
use crate::farm::Farm;
use crate::model::{Status, Task};
use crate::store::{self, SCHEMA};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) fn task(
    id: &str,
    title: &str,
    status: Status,
    priority: u8,
    parent: Option<&str>,
) -> Task {
    Task {
        id: id.into(),
        title: title.into(),
        kind: "task".into(),
        priority,
        status,
        created: None,
        parent: parent.map(String::from),
        tags: vec![],
        depends_on: vec![],
        source: None,
        prs: Vec::new(),
        needs: None,
        verify: None,
        doc: Default::default(),
    }
}

pub(crate) fn buffer_to_string(buf: &ratatui::buffer::Buffer) -> String {
    let area = buf.area;
    let mut s = String::new();
    for y in 0..area.height {
        let mut line = String::new();
        for x in 0..area.width {
            line.push_str(buf[(x, y)].symbol());
        }
        s.push_str(line.trim_end());
        s.push('\n');
    }
    s
}

pub(crate) fn draw(app: &App, w: u16, h: u16) -> String {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| render(app, f)).unwrap();
    buffer_to_string(term.backend().buffer())
}

pub(crate) fn key(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
}

/// Ctrl-R: refresh (the table's `list.refresh`).
pub(crate) fn ctrl_r(app: &mut App) {
    handle_key(
        app,
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL),
    );
}

pub(crate) fn enter_key(app: &mut App) {
    handle_key(app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
}

pub(crate) fn esc_key(app: &mut App) {
    handle_key(app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
}

pub(crate) fn down_key(app: &mut App) {
    handle_key(app, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
}

pub(crate) fn tab_key(app: &mut App) {
    handle_key(app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
}

pub(crate) fn sample() -> App {
    // root-a (hairy) with children a1 (hairy) + a2 (shorn, ghost in Hairy tab);
    // root-b (shaving, not in Hairy universe).
    App::new(vec![
        task("a0", "Root A", Status::Hairy, 2, None),
        task("a1", "Child A1", Status::Hairy, 3, Some("a0")),
        task("a2", "Child A2 done", Status::Shorn, 3, Some("a0")),
        task("b0", "Root B shaving", Status::Shaving, 1, None),
    ])
}

pub(crate) fn editable() -> App {
    let mut t = task("e0", "Editable", Status::Hairy, 3, None);
    t.tags = vec!["rust".into(), "tui".into()];
    t.body = "First line.\nSecond line.".into();
    App::new(vec![t])
}

pub(crate) fn linked() -> App {
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "follow [a1](a1) then [a2](a2)".into();
    App::new(vec![
        a0,
        task("a1", "Child A1", Status::Hairy, 3, Some("a0")),
        task("a2", "Child A2", Status::Hairy, 3, Some("a0")),
    ])
}

static SEQ: AtomicU64 = AtomicU64::new(0);

/// A temp project dir containing a `.yaks/` farm seeded with `tasks`.
pub(crate) fn temp_farm(tasks: &[Task]) -> (PathBuf, Farm) {
    let mut proj = std::env::temp_dir();
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    proj.push(format!("yaksrs-tui-{}-{}", std::process::id(), n));
    let root = proj.join(".yaks");
    std::fs::create_dir_all(&root).unwrap();
    fs::write(root.join("schema"), SCHEMA.to_string()).unwrap();
    // A default herd, so TUI creates have somewhere to go (`create` errors
    // rather than fall back to an implicit `yak-`; yaks-b47b).
    fs::write(root.join("config.yaml"), "herd: yak\n").unwrap();
    for t in tasks {
        store::write::save(&root, t).unwrap();
    }
    let farm = match Farm::at(&root) {
        Ok(h) => h,
        Err(_) => panic!("failed to open temp farm"),
    };
    (proj, farm)
}

pub(crate) fn press(app: &mut App, chars: &str) {
    for c in chars.chars() {
        handle_key(app, key(c));
    }
}

/// Put the list cursor on the document row at `path` (the Doks is a tree:
/// directory rows sit between documents).
pub(crate) fn cursor_to_doc(app: &mut App, path: &str) {
    app.cursor = app
        .rows()
        .iter()
        .position(|r| matches!(r.item, tree::Item::Doc(e) if e.path == path))
        .unwrap_or_else(|| panic!("no document row {path}"));
}
