//! Persistent, per-user view list + working set — ported from Python
//! `yaktui.views_store`. Durable user intent (view order, pins, renames, custom
//! views, and the starred working set) lives under `$XDG_CONFIG_HOME/yaks/
//! <slug>/` (default `~/.config`), NOT the rebuildable cache. Built-in views
//! are always defined in code; the stored file is an overlay reconciled against
//! the current built-ins on every load. Reads never panic; writes are best-effort.

//! The TUI's per-user state beside the saved views ([`crate::views`], which
//! the CLI shares): the starred working set and the picker's list
//! mutations. Durable user intent lives under `$XDG_CONFIG_HOME/yaks/<slug>/`
//! (default `~/.config`), NOT the rebuildable cache. Reads never panic;
//! writes are best-effort.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

#[cfg(test)]
use crate::views::default_views;
use crate::views::{VERSION, View, config_dir, str_vec};

/// Copy the per-user state kept under the pre-move key (`<root>/.yaks`,
/// yaks-6ffd) to this root's key: the config ([`crate::views::adopt_legacy_config`])
/// and the UI-state cache. Run once at start-up, before anything is loaded.
pub fn adopt_legacy_state(root: &Path) {
    crate::views::adopt_legacy_config(root);
    super::cache::adopt_legacy(root);
}

pub fn working_set_path(root: &Path) -> PathBuf {
    config_dir(root).join("working_set.json")
}

// -- pure list mutations (used by the picker) --------------------------------

/// Swap view `i` with its neighbor in `dir` (-1 up / +1 down); returns the new
/// index (unchanged at the ends). (Consumed by the slice 6b-ii view picker.)
#[allow(dead_code)]
pub fn move_view(views: &mut [View], i: usize, dir: i32) -> usize {
    let j = i as i32 + dir;
    if j >= 0 && (j as usize) < views.len() && i < views.len() {
        views.swap(i, j as usize);
        return j as usize;
    }
    i
}

/// A view may be unpinned unless it is the last pinned one (the tab bar must
/// keep at least one tab). (Consumed by the slice 6b-ii view picker.)
#[allow(dead_code)]
pub fn can_unpin(views: &[View], i: usize) -> bool {
    if !views[i].pinned {
        return true;
    }
    views.iter().filter(|v| v.pinned).count() > 1
}

// -- working set -------------------------------------------------------------

/// A star's one name: its canonical link destination (yaks-4381). A yak is
/// its bare id; anything else is what [`crate::links::dest`] writes for it
/// (`/doks/x.md`, `t0/proj/src/a.rs`, `code:src/a.rs@<sha>`, `commit:<sha>`),
/// so the legacy `doks/x.md` entry and a new `/doks/x.md` are one star.
/// `is_yak` says which tokens are yak ids. A bare token (no `/`, no `:`) is
/// kept as written: a yak id that is gone stays the id it was.
pub fn star_key(star: &str, is_yak: impl Fn(&str) -> bool) -> String {
    if !star.contains(['/', ':']) {
        return star.to_string();
    }
    let link = crate::links::parse(star, crate::links::From::Cli, is_yak);
    crate::links::dest(&link).unwrap_or_else(|| star.to_string())
}

/// The working set as stored; the app reads it through
/// `App::set_working_set`, which makes each entry canonical ([`star_key`]).
pub fn load_working_set(root: &Path) -> Vec<String> {
    load_working_set_at(&working_set_path(root))
}

/// Under `cargo test` nothing is written: a test that stars on a farm-backed
/// app must not leave a file in the developer's config dir (the file's round
/// trip is tested through [`save_working_set_at`]).
pub fn save_working_set(root: &Path, ids: &[String]) {
    #[cfg(not(test))]
    save_working_set_at(&working_set_path(root), ids);
    #[cfg(test)]
    let _ = (root, ids);
}

/// `stars`, each as [`star_key`] names it, without repeats.
pub fn canonical_set(stars: Vec<String>, is_yak: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(stars.len());
    for s in stars {
        let key = star_key(&s, &is_yak);
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out
}

/// The working set's file holds yak ids and link destinations (`/doks/x.md`,
/// `t0/a.png`, ...) in one list; an old file's `doks/x.md` paths are read as
/// the same destinations ([`star_key`]), so the file needs no migration.
fn load_working_set_at(path: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(path) else {
        return vec![];
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return vec![];
    };
    str_vec(data.get("ids"))
}

fn save_working_set_at(path: &Path, ids: &[String]) {
    let payload = json!({ "v": VERSION, "ids": ids });
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(path, payload.to_string());
}

/// Remove `tid` if present, else append it (new stars go to the bottom).
pub fn toggle_working_set(ids: &[String], tid: &str) -> Vec<String> {
    if ids.iter().any(|i| i == tid) {
        ids.iter().filter(|i| *i != tid).cloned().collect()
    } else {
        let mut v = ids.to_vec();
        v.push(tid.to_string());
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_working_set_file_round_trips_yak_ids_and_dok_paths() {
        let dir = std::env::temp_dir().join(format!("yaks-ws-{}", std::process::id()));
        let file = dir.join("working_set.json");
        let ids: Vec<String> = [
            "yaks-0001",
            "doks/topics/a.md",
            "yaks-0002",
            "yak/doks/b.md",
        ]
        .map(String::from)
        .to_vec();
        save_working_set_at(&file, &ids);
        assert_eq!(load_working_set_at(&file), ids);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_legacy_dok_path_and_its_destination_are_one_star() {
        let is_yak = |s: &str| s == "yaks-0001";
        assert_eq!(star_key("doks/x.md", is_yak), "/doks/x.md");
        assert_eq!(star_key("/doks/x.md", is_yak), "/doks/x.md");
        assert_eq!(star_key("yak/doks/b.md", is_yak), "/yak/doks/b.md");
        assert_eq!(star_key("yaks-0001", is_yak), "yaks-0001");
        // A yak that is gone keeps its id; the herd-file form is the yak.
        assert_eq!(star_key("yaks-9999", is_yak), "yaks-9999");
        assert_eq!(star_key("/yaks/yaks/yaks-0001.md", is_yak), "yaks-0001");
        assert_eq!(
            star_key("yaks-0001/proj/a.rs", is_yak),
            "yaks-0001/proj/a.rs"
        );
        assert_eq!(star_key("code:src/a.rs", is_yak), "code:src/a.rs");
        let set = canonical_set(
            ["doks/x.md", "yaks-0001", "/doks/x.md"]
                .map(String::from)
                .to_vec(),
            is_yak,
        );
        assert_eq!(set, ["/doks/x.md", "yaks-0001"]);
    }

    #[test]
    fn toggle_working_set_adds_then_removes() {
        let ids = vec!["a".to_string()];
        let with_b = toggle_working_set(&ids, "b");
        assert_eq!(with_b, vec!["a".to_string(), "b".to_string()]);
        let without_a = toggle_working_set(&with_b, "a");
        assert_eq!(without_a, vec!["b".to_string()]);
    }

    #[test]
    fn can_unpin_keeps_last_tab() {
        let mut views = default_views(); // all pinned
        // Unpin all but one; the last pinned can't be unpinned.
        for v in views.iter_mut().skip(1) {
            v.pinned = false;
        }
        assert!(!can_unpin(&views, 0)); // sole pinned
        assert!(can_unpin(&views, 1)); // already unpinned
    }

    #[test]
    fn move_view_swaps_within_bounds() {
        let mut views = default_views();
        let (k0, k1) = (views[0].key.clone(), views[1].key.clone());
        assert_eq!(move_view(&mut views, 0, 1), 1);
        assert_eq!(views[0].key, k1);
        assert_eq!(views[1].key, k0);
        assert_eq!(move_view(&mut views, 0, -1), 0); // at the top, no move
    }
}
