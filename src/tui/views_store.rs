//! Persistent, per-user view list + working set — ported from Python
//! `yaktui.views_store`. Durable user intent (view order, pins, renames, custom
//! views, and the starred working set) lives under `$XDG_CONFIG_HOME/yaks/
//! <slug>/` (default `~/.config`), NOT the rebuildable cache. Built-in views
//! are always defined in code; the stored file is an overlay reconciled against
//! the current built-ins on every load. Reads never panic; writes are best-effort.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::filter::FilterSpec;
use crate::model::Status;

use super::view::{self, View, default_views, short_hash};
use crate::lens::{Arrange, FamilyScope, Lens, Scope, Sort, SortDir, SortKey};

const VERSION: u64 = 2;

fn slug(root: &Path) -> String {
    let abs = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in abs.to_string_lossy().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")[..12].to_string()
}

pub(super) fn config_home() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config");
    }
    std::env::temp_dir()
}

pub(super) fn config_dir(root: &Path) -> PathBuf {
    config_home().join("yaks").join(slug(root))
}

/// Copy the per-user state kept under the pre-move key (`<root>/.yaks`,
/// yaks-6ffd) to this root's key: saved views, the working set, drafts and the
/// UI-state cache. Run once at start-up, before anything is loaded. A file
/// already there is kept (never overwritten, so a conflict keeps what the new
/// key has), and the old files are left in place for an older yaks.
pub fn adopt_legacy_state(root: &Path) {
    if let Some(old) = super::cache::legacy_root(root) {
        copy_missing(&config_dir(&old), &config_dir(root));
    }
    super::cache::adopt_legacy(root);
}

/// Copy every file under `old` to the same relative place under `new`
/// unless that file exists there.
fn copy_missing(old: &Path, new: &Path) {
    if old == new {
        return;
    }
    let Ok(entries) = fs::read_dir(old) else {
        return;
    };
    for e in entries.flatten() {
        let (from, to) = (e.path(), new.join(e.file_name()));
        if from.is_dir() {
            copy_missing(&from, &to);
        } else if !to.exists() {
            let _ = fs::create_dir_all(new);
            let _ = fs::copy(&from, &to);
        }
    }
}

pub fn views_path(root: &Path) -> PathBuf {
    config_dir(root).join("views.json")
}

pub fn working_set_path(root: &Path) -> PathBuf {
    config_dir(root).join("working_set.json")
}

// -- (de)serialization -------------------------------------------------------

fn status_from_key(k: &str) -> Option<Status> {
    Some(match k {
        "hairy" => Status::Hairy,
        "shaving" => Status::Shaving,
        "shorn" => Status::Shorn,
        "dead" => Status::Dead,
        _ => return None,
    })
}

pub(crate) fn spec_to_json(s: &FilterSpec) -> Value {
    let mut statuses: Vec<&str> = s.statuses.iter().map(|&st| view::status_key(st)).collect();
    statuses.sort_unstable();
    let mut types = s.types.clone();
    types.sort();
    let mut priorities = s.priorities.clone();
    priorities.sort_unstable();
    let spec = json!({
        "statuses": statuses,
        "types": types,
        "priorities": priorities,
        "tags": s.tags,
        "herds": s.herds,
        "search": s.search,
        "ready_only": s.ready_only,
        "tangled_only": s.tangled_only,
        "needs_only": s.needs_only,
        "due_only": s.due_only,
        "parent": s.parent,
    });
    spec
}

fn str_vec(v: Option<&Value>) -> Vec<String> {
    v.and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|e| e.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn spec_from_json(d: Option<&Value>) -> FilterSpec {
    let Some(d) = d else {
        return FilterSpec::default();
    };
    let statuses = str_vec(d.get("statuses"))
        .iter()
        .filter_map(|s| status_from_key(s))
        .collect();
    let priorities = d
        .get("priorities")
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|e| e.as_u64().map(|n| n as u8))
                .collect()
        })
        .unwrap_or_default();
    let opt_str = |k: &str| {
        d.get(k)
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    FilterSpec {
        statuses,
        types: str_vec(d.get("types")),
        priorities,
        // `labels` is the key views were saved under before schema 7.
        tags: str_vec(d.get("tags").or_else(|| d.get("labels"))),
        herds: str_vec(d.get("herds")),
        // CLI-only (yaks-bdae): saved views never carry it.
        source: None,
        // CLI-only, like `source`.
        wheres: Vec::new(),
        paths: Vec::new(),
        search: opt_str("search"),
        ready_only: d
            .get("ready_only")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        tangled_only: d
            .get("tangled_only")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        needs_only: d
            .get("needs_only")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        due_only: d.get("due_only").and_then(|x| x.as_bool()).unwrap_or(false),
        // CLI-only (yaks-ef3b): saved views never carry it.
        run_on: false,
        parent: opt_str("parent"),
    }
}

fn view_to_json(v: &View) -> Value {
    json!({
        "key": v.key,
        "name": v.name,
        "status": v.status.map(view::status_key),
        "builtin": v.builtin,
        "pinned": v.pinned,
        "spec": spec_to_json(&v.spec),
        "scope": v.lens.scope.as_str(),
        "arrange": v.lens.arrange.name(),
        "family": v.lens.family.as_str(),
        "sort_by": v.lens.sort.key.as_str(),
        "sort_dir": match v.lens.sort.dir { SortDir::Asc => "asc", SortDir::Desc => "desc" },
        "sort_status": v.lens.sort.status_first,
        "limit": v.limit,
    })
}

/// A saved view's lens. A file from before the lens has only `sort_by` and
/// `sort_dir`: a sort meant flat, none a tree in the status views' order.
fn lens_from_json(d: &Value) -> Lens {
    let s = |k: &str| d.get(k).and_then(|x| x.as_str());
    let key = s("sort_by").and_then(SortKey::parse);
    let arrange = match s("arrange").and_then(Arrange::parse) {
        Some(a) => a,
        None if key.is_some() => Arrange::Flat,
        None => Arrange::Tree,
    };
    let Some(key) = key else {
        return Lens::default();
    };
    let dir = match s("sort_dir") {
        Some("asc") => SortDir::Asc,
        _ => SortDir::Desc,
    };
    Lens::new(
        s("scope").and_then(Scope::parse).unwrap_or(Scope::Yaks),
        arrange,
        Sort {
            status_first: d
                .get("sort_status")
                .and_then(|x| x.as_bool())
                .unwrap_or(false),
            ..Sort::of(key, dir)
        },
    )
    .with_family(
        s("family")
            .and_then(FamilyScope::parse)
            .unwrap_or(FamilyScope::DEFAULT),
    )
}

fn view_from_json(d: &Value) -> Option<View> {
    let name = d.get("name")?.as_str()?.to_string();
    let key = d
        .get("key")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    Some(View {
        name,
        key,
        status: d
            .get("status")
            .and_then(|x| x.as_str())
            .and_then(status_from_key),
        builtin: d.get("builtin").and_then(|x| x.as_bool()).unwrap_or(false),
        pinned: d.get("pinned").and_then(|x| x.as_bool()).unwrap_or(true),
        spec: spec_from_json(d.get("spec")),
        lens: lens_from_json(d),
        limit: d.get("limit").and_then(|x| x.as_u64()).map(|n| n as usize),
    })
}

// -- reconcile / load / save -------------------------------------------------

/// Merge a stored overlay with the code-defined default views: order follows
/// the overlay; built-in structure comes from code (only name/pinned overlaid);
/// an omitted built-in (one added since the overlay was saved, like the Doks
/// tab) goes just before the first built-in that follows it in the defaults
/// and is present, else at the end; custom views are rebuilt; unknown
/// built-in keys are dropped. Mirrors Python `reconcile`.
pub fn reconcile(entries: &[Value], defaults: Vec<View>) -> Vec<View> {
    let mut out: Vec<View> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for e in entries {
        let Some(key) = e.get("key").and_then(|x| x.as_str()) else {
            continue;
        };
        // The Wiki tab became the Doks tab (schema 8), and Recent merged
        // into All (yaks-7350): each keeps its saved place, name and pin.
        let key = match key {
            "wiki" => view::DOKS_KEY,
            view::RECENT_KEY => view::ALL_KEY,
            k => k,
        };
        if key.is_empty() || seen.iter().any(|k| k == key) {
            continue;
        }
        seen.push(key.to_string());
        if let Some(base) = defaults.iter().find(|v| v.key == key) {
            // Built-in: canonical structure; name follows code unless renamed
            // (un-renamed built-ins store a null name); pin from the overlay.
            let mut v = base.clone();
            if let Some(n) = e.get("name").and_then(|x| x.as_str()) {
                v.name = n.to_string();
            }
            v.pinned = e
                .get("pinned")
                .and_then(|x| x.as_bool())
                .unwrap_or(base.pinned);
            out.push(v);
        } else if !e.get("builtin").and_then(|x| x.as_bool()).unwrap_or(false) {
            if let Some(v) = view_from_json(e) {
                out.push(v);
            }
        }
        // else: a built-in key we no longer ship -> drop it.
    }
    for (i, v) in defaults.iter().enumerate() {
        if seen.iter().any(|k| *k == v.key) {
            continue;
        }
        let at = defaults[i + 1..]
            .iter()
            .find_map(|n| out.iter().position(|o| o.key == n.key))
            .unwrap_or(out.len());
        out.insert(at, v.clone());
    }
    out
}

pub fn load_views(root: &Path) -> Vec<View> {
    let defaults = default_views();
    let Ok(text) = fs::read_to_string(views_path(root)) else {
        return defaults;
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return defaults;
    };
    match data.get("views").and_then(|x| x.as_array()) {
        Some(entries) => reconcile(entries, defaults),
        None => defaults,
    }
}

pub fn save_views(root: &Path, views: &[View]) {
    let defaults = default_views();
    let entries: Vec<Value> = views
        .iter()
        .map(|v| {
            let mut d = view_to_json(v);
            // Un-renamed built-in: store a null name so it tracks the code label.
            if v.builtin {
                if let Some(base) = defaults.iter().find(|b| b.key == v.key) {
                    if base.name == v.name {
                        d["name"] = Value::Null;
                    }
                }
            }
            d
        })
        .collect();
    let payload = json!({ "v": VERSION, "views": entries });
    let path = views_path(root);
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(path, payload.to_string());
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

    /// A saved view keeps its whole lens; a views file from before the lens
    /// (only `sort_by`/`sort_dir`) reads a sort as flat and none as a tree.
    #[test]
    fn a_saved_view_keeps_its_lens_and_old_files_still_read() {
        use crate::lens::{GroupBy, Inner};
        for (arrange, family) in [
            (
                Arrange::Group(GroupBy::Needs, Inner::Flat),
                FamilyScope::DEFAULT,
            ),
            (
                Arrange::Group(GroupBy::Field("tags".into()), Inner::Tree),
                FamilyScope::Lone,
            ),
            (
                Arrange::Group(GroupBy::Actor, Inner::Tree),
                FamilyScope::All,
            ),
        ] {
            let lens = Lens::new(
                Scope::All,
                arrange,
                Sort::of(SortKey::Priority, SortDir::Desc),
            )
            .with_family(family);
            let v = view::custom_view("p".into(), Default::default(), lens.clone(), None, "p");
            assert_eq!(view_from_json(&view_to_json(&v)).unwrap().lens, lens);
        }
        let old = |extra: Value| {
            let mut d = json!({"name": "x", "key": "view:1"});
            d.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            view_from_json(&d).unwrap().lens
        };
        assert_eq!(
            old(json!({"sort_by": "updated", "sort_dir": "desc"})),
            Lens::new(
                Scope::Yaks,
                Arrange::Flat,
                Sort::of(SortKey::Modified, SortDir::Desc)
            )
        );
        assert_eq!(old(json!({"sort_by": null})), Lens::default());
    }

    /// yaks-6ffd: the per-user state dir of the pre-move key is copied (drafts
    /// included) to the new one; a file the new key has is never overwritten.
    #[test]
    fn legacy_state_is_copied_without_overwriting() {
        let base = std::env::temp_dir().join(format!("yaks-vs-adopt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let (old, new) = (base.join("old"), base.join("new"));
        fs::create_dir_all(old.join("drafts")).unwrap();
        fs::create_dir_all(&new).unwrap();
        fs::write(old.join("views.json"), "old views").unwrap();
        fs::write(old.join("working_set.json"), "old set").unwrap();
        fs::write(old.join("drafts/d1.json"), "draft").unwrap();
        fs::write(new.join("views.json"), "new views").unwrap();
        copy_missing(&old, &new);
        assert_eq!(
            fs::read_to_string(new.join("views.json")).unwrap(),
            "new views"
        );
        assert_eq!(
            fs::read_to_string(new.join("working_set.json")).unwrap(),
            "old set"
        );
        assert_eq!(
            fs::read_to_string(new.join("drafts/d1.json")).unwrap(),
            "draft"
        );
        assert!(old.join("drafts/d1.json").is_file(), "old files stay");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn reconcile_appends_missing_builtins_and_keeps_custom() {
        // Overlay mentions only Hairy (unpinned, renamed) + a custom view.
        let entries = vec![
            json!({"key": "status:hairy", "name": "H!", "pinned": false}),
            json!({"key": "view:abcd1234", "name": "Mine", "builtin": false,
                   "spec": {"types": ["bug"]}, "pinned": true}),
        ];
        let out = reconcile(&entries, default_views());
        // Hairy first (overlaid), then the custom, then the remaining built-ins.
        assert_eq!(out[0].key, "status:hairy");
        assert_eq!(out[0].name, "H!");
        assert!(!out[0].pinned);
        assert_eq!(out[1].key, "view:abcd1234");
        assert_eq!(out[1].spec.types, vec!["bug".to_string()]);
        // Every built-in still present.
        for key in [
            "status:shaving",
            "status:shorn",
            "all",
            "inbox",
            "working-set",
        ] {
            assert!(out.iter().any(|v| v.key == key), "missing {key}");
        }
    }

    #[test]
    fn a_new_builtin_lands_beside_its_neighbour_in_a_saved_order() {
        // A views file saved before the Doks tab existed, with Sheds moved
        // first: Doks goes just before Sheds, not to the end.
        let entries: Vec<Value> = ["sheds", "status:hairy", "working-set"]
            .iter()
            .map(|k| json!({"key": k, "name": null, "pinned": true}))
            .collect();
        let out = reconcile(&entries, default_views());
        let keys: Vec<&str> = out.iter().map(|v| v.key.as_str()).collect();
        assert_eq!(
            keys,
            vec![
                "doks",
                "sheds",
                "status:hairy",
                "status:shaving",
                "status:shorn",
                "all",
                "inbox",
                "due",
                "working-set",
            ]
        );
        assert_eq!(out.len(), default_views().len());
    }

    #[test]
    fn a_saved_wiki_tab_keeps_its_place_as_the_doks_tab() {
        // A views file written before schema 8 names the tab `wiki`, pinned
        // or not, in the position the user gave it.
        let entries: Vec<Value> = ["sheds", "wiki", "working-set"]
            .iter()
            .map(|k| json!({"key": k, "name": null, "pinned": *k != "wiki"}))
            .collect();
        let out = reconcile(&entries, default_views());
        let keys: Vec<&str> = out.iter().map(|v| v.key.as_str()).collect();
        // Built-ins the file never listed land before their neighbours, so
        // the saved order is `sheds`, the Doks tab, then the rest.
        assert_eq!(&keys[..2], ["sheds", "doks"], "{keys:?}");
        assert!(!out[1].pinned, "its pin follows");
        assert_eq!(out.iter().filter(|v| v.key == "doks").count(), 1);
    }

    /// yaks-7350: Recent merged into All. A views file that lists `recent`
    /// gives its place, its pin and any rename to All, and an `all` entry it
    /// also lists (unpinned, from before the merge) does not add a second.
    #[test]
    fn a_saved_recent_view_becomes_all_in_its_place() {
        let entries = vec![
            json!({"key": "status:hairy", "name": null, "pinned": true}),
            json!({"key": "recent", "name": "Latest", "pinned": true}),
            json!({"key": "all", "name": null, "pinned": false}),
        ];
        let out = reconcile(&entries, default_views());
        let keys: Vec<&str> = out.iter().map(|v| v.key.as_str()).collect();
        // Shaving and Shorn, unlisted, land before All, their neighbour.
        assert_eq!(
            &keys[..4],
            ["status:hairy", "status:shaving", "status:shorn", "all"]
        );
        assert_eq!(out[3].name, "Latest");
        assert!(out[3].pinned);
        assert_eq!(out.iter().filter(|v| v.key == "all").count(), 1);
        assert!(!out.iter().any(|v| v.key == "recent"));
    }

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

/// Stable key seed for a new custom view (name + a disambiguating suffix).
pub fn custom_key_seed(name: &str, existing: &[View]) -> String {
    let mut seed = format!("{name}-{}", existing.len());
    // Ensure uniqueness against existing custom keys.
    while existing
        .iter()
        .any(|v| v.key == format!("view:{}", short_hash(&seed)))
    {
        seed.push('x');
    }
    seed
}
