//! Named views: a [`View`] is a named, ordered entry in the tab strip, a
//! saved `FilterSpec` and a [`Lens`] (scope, arrangement, sort, family). The
//! built-in views are the rows of one table ([`default_views`]); the user's
//! are the stored overlay ([`load_views`], [`save_views`]) that the TUI's
//! picker and `yaks view` both read and write, so one file serves both.
//! Activating a view loads its spec into the single live filter, so status
//! is just another (removable) filter axis at runtime.
//!
//! The file is per-user state, `$XDG_CONFIG_HOME/yaks/<hash>/views.json`
//! (default `~/.config`; where it should live is yaks-0ef9): view order,
//! pins, renames and custom views, NOT the rebuildable cache. Built-in views
//! are always defined in code; the stored file is an overlay reconciled
//! against the current built-ins on every load. Reads never panic.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::filter::FilterSpec;
use crate::lens::{
    Arrange, FamilyScope as Family, GroupBy, Inner, Lens, Scope, Sort, SortDir, SortKey,
};
use crate::model::Status;
use crate::query::{Kind, Op, Where};

pub use crate::lens::FamilyScope;

#[derive(Clone, Debug)]
pub struct View {
    pub name: String,
    pub key: String,
    pub status: Option<Status>,
    pub builtin: bool,
    pub pinned: bool,
    /// The filter the view loads into the drawer.
    pub spec: FilterSpec,
    /// Which documents, how arranged, in what order.
    pub lens: Lens,
    pub limit: Option<usize>,
}

pub fn status_key(s: Status) -> &'static str {
    match s {
        Status::Hairy => "hairy",
        Status::Shaving => "shaving",
        Status::Shorn => "shorn",
        Status::Dead => "dead",
    }
}

/// The key of the Due view (yaks-f561).
pub const DUE_KEY: &str = "due";
/// The key of the Sheds tab (yaks-98f1).
pub const SHEDS_KEY: &str = "sheds";
/// The key of the Doks tab (yaks-ebb2).
pub const DOKS_KEY: &str = "doks";
/// The key of the All view (phase 6a of /doks/design/tui-model.md).
pub const ALL_KEY: &str = "all";
/// The key the Recent view had before it merged into All (yaks-7350): a
/// saved views file that names it keeps its place and pin as All's.
pub const RECENT_KEY: &str = "recent";

/// The built-in views, in tab order: one row each of key, name, pinned,
/// filter and lens (/doks/design/navigation.md \u{a7}3). The row builder
/// ([`crate::tui::App::view_rows`]) reads the lens; nothing else in the TUI
/// asks which view it is.
///
/// - Hairy / Shaving / Shorn: the yaks of that status as a tree, the status
///   order then priority then created (Shorn: newest change first), each
///   family placed by its best match.
/// - All: every yak (dead included), dok, source and session note, flat,
///   newest change first.
/// - Inbox: yaks with a `needs`, grouped awaiting a human, then an agent,
///   newest change first in each. Not pinned (the tab strip is narrow).
/// - Due: open yaks with a `due:`, soonest first. Not pinned.
/// - Pinned: the working set: yaks, documents, places, each in pin order.
/// - Doks: doks, sources and session notes as a tree by directory, by kind
///   then path.
/// - Sheds: the yaks each actor touched, grouped by actor (a header per
///   shed, attention first), each group a tree whose family scope starts
///   lone, shaving first then newest change first.
pub fn default_views() -> Vec<View> {
    use Arrange::{Flat, Tree};
    let of = |statuses: &[Status]| FilterSpec {
        statuses: statuses.to_vec(),
        ..Default::default()
    };
    let newest = Sort::by(SortKey::Modified);
    let table: [(&str, &str, bool, FilterSpec, Lens); 9] = [
        (
            "status:hairy",
            "\u{1f9ac} Hairy",
            true,
            of(&[Status::Hairy]),
            Lens::new(Scope::Yaks, Tree, Sort::TREE),
        ),
        (
            "status:shaving",
            "\u{1fa92} Shaving",
            true,
            of(&[Status::Shaving]),
            Lens::new(Scope::Yaks, Tree, Sort::TREE),
        ),
        (
            "status:shorn",
            "\u{1f411} Shorn",
            true,
            of(&[Status::Shorn]),
            Lens::new(Scope::Yaks, Tree, newest),
        ),
        (
            ALL_KEY,
            "\u{1f9fa} All",
            true,
            of(&[Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead]),
            Lens::new(Scope::All, Flat, newest),
        ),
        (
            "inbox",
            "\u{1f4e5} Inbox",
            false,
            FilterSpec {
                needs_only: true,
                ..Default::default()
            },
            Lens::new(
                Scope::Yaks,
                Arrange::Group(GroupBy::Needs, Inner::Flat),
                newest,
            ),
        ),
        (
            DUE_KEY,
            "\u{23f0} Due",
            false,
            FilterSpec {
                due_only: true,
                ..Default::default()
            },
            Lens::new(Scope::Yaks, Flat, Sort::of(SortKey::Due, SortDir::Asc)),
        ),
        (
            "working-set",
            "\u{1f4cc} Pinned",
            true,
            FilterSpec::default(),
            Lens::new(Scope::Starred, Flat, Sort::by(SortKey::Star)),
        ),
        (
            DOKS_KEY,
            "\u{1f4d6} Doks",
            true,
            FilterSpec::default(),
            Lens::new(Scope::Docs, Tree, Sort::by(SortKey::Key)).with_family(Family::All),
        ),
        (
            SHEDS_KEY,
            "\u{1f6d6} Sheds",
            true,
            of(&[Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead]),
            Lens::new(
                Scope::Sheds,
                Arrange::Group(GroupBy::Actor, Inner::Tree),
                Sort {
                    status_first: true,
                    ..newest
                },
            )
            .with_family(Family::Lone),
        ),
    ];
    table
        .into_iter()
        .map(|(key, name, pinned, spec, lens)| View {
            name: name.into(),
            key: key.into(),
            status: match spec.statuses[..] {
                [s] => Some(s),
                _ => None,
            },
            builtin: true,
            pinned,
            spec,
            lens,
            limit: None,
        })
        .collect()
}

/// A user-created view with a stable generated key. Pinned by default so it
/// lands on the tab bar; not built-in, so the picker can rename or delete it.
pub fn custom_view(
    name: String,
    spec: FilterSpec,
    lens: Lens,
    limit: Option<usize>,
    key_seed: &str,
) -> View {
    View {
        name,
        key: format!("view:{}", short_hash(key_seed)),
        status: None,
        builtin: false,
        pinned: true,
        spec,
        lens,
        limit,
    }
}

/// FNV-1a → 8 hex chars, for custom-view keys.
pub fn short_hash(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")[..8].to_string()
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

// -- by name -----------------------------------------------------------------

/// A view's name as people type it: lowercase, without the built-ins' leading
/// icon (`\u{1f9ac} Hairy` is `hairy`).
fn plain_name(name: &str) -> String {
    name.trim_start_matches(|c: char| !c.is_alphanumeric())
        .trim()
        .to_lowercase()
}

/// The view `name` names: its name or key, ignoring case and a built-in's
/// icon (`hairy`, `Hairy` and `status:hairy` are one view); a user's own
/// name before a built-in's.
pub fn find(views: &[View], name: &str) -> Option<usize> {
    let want = name.trim().to_lowercase();
    if plain_name(&want).is_empty() {
        return None;
    }
    let by = |f: &dyn Fn(&View) -> bool| views.iter().position(f);
    by(&|v| !v.builtin && plain_name(&v.name) == plain_name(&want))
        .or_else(|| by(&|v| v.builtin && plain_name(&v.name) == plain_name(&want)))
        .or_else(|| by(&|v| v.key.to_lowercase() == want))
}

/// Save `spec` and `lens` as the view `name`: a new one at the end, or the
/// user's view of that name replaced in place (its key, place and tab kept).
/// `pin` gives it a tab. A built-in's name is refused: a view is its own
/// thing, never a built-in's overlay. Returns the view's index.
pub fn upsert(
    views: &mut Vec<View>,
    name: &str,
    spec: FilterSpec,
    lens: Lens,
    pin: bool,
) -> Result<usize, String> {
    let name = name.trim();
    if plain_name(name).is_empty() {
        return Err("a view needs a name".into());
    }
    match find(views, name) {
        Some(i) if views[i].builtin => Err(format!(
            "{:?} is a built-in view; pick another name",
            views[i].name
        )),
        Some(i) => {
            let v = &mut views[i];
            v.name = name.to_string();
            v.spec = spec;
            v.lens = lens;
            v.limit = None;
            v.pinned |= pin;
            Ok(i)
        }
        None => {
            let seed = custom_key_seed(name, views);
            let mut v = custom_view(name.to_string(), spec, lens, None, &seed);
            v.pinned = pin;
            views.push(v);
            Ok(views.len() - 1)
        }
    }
}

/// Remove the user's view `name`; a built-in is refused.
pub fn remove(views: &mut Vec<View>, name: &str) -> Result<View, String> {
    let i = find(views, name).ok_or_else(|| format!("no such view: {name}"))?;
    if views[i].builtin {
        return Err(format!(
            "{:?} is a built-in view; it cannot be removed",
            views[i].name
        ));
    }
    Ok(views.remove(i))
}

// -- where the file is --------------------------------------------------------

fn slug(root: &Path) -> String {
    let abs = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in abs.to_string_lossy().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")[..12].to_string()
}

pub(crate) fn config_home() -> PathBuf {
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

/// The per-user state dir of the farm at `root`: its saved views, working
/// set and drafts.
pub(crate) fn config_dir(root: &Path) -> PathBuf {
    config_home().join("yaks").join(slug(root))
}

pub fn views_path(root: &Path) -> PathBuf {
    config_dir(root).join("views.json")
}

/// The farm root the per-user state was keyed by before the farm moved to the
/// branch root (yaks-6ffd): `<root>/.yaks`. `None` when `root` is itself a
/// `.yaks/` directory, whose key never changed.
pub(crate) fn legacy_root(root: &Path) -> Option<PathBuf> {
    if root.file_name().is_some_and(|n| n == ".yaks") {
        return None;
    }
    Some(
        fs::canonicalize(root)
            .unwrap_or_else(|_| root.to_path_buf())
            .join(".yaks"),
    )
}

/// Copy the per-user config kept under the pre-move key to this root's key:
/// saved views, the working set and drafts. Run before the views are read
/// or written (the TUI at start-up, `yaks view`), so a views file started
/// under the new key never hides the old one. A file already there is kept
/// (never overwritten), and the old files are left for an older yaks.
pub fn adopt_legacy_config(root: &Path) {
    if let Some(old) = legacy_root(root) {
        copy_missing(&config_dir(&old), &config_dir(root));
    }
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

// -- (de)serialization -------------------------------------------------------

/// The file's version, shared with the working set's.
pub(crate) const VERSION: u64 = 2;

fn status_from_key(k: &str) -> Option<Status> {
    Some(match k {
        "hairy" => Status::Hairy,
        "shaving" => Status::Shaving,
        "shorn" => Status::Shorn,
        "dead" => Status::Dead,
        _ => return None,
    })
}

const OPS: [(Op, &str); 9] = [
    (Op::Eq, "eq"),
    (Op::Ne, "ne"),
    (Op::Contains, "contains"),
    (Op::Lt, "lt"),
    (Op::Le, "le"),
    (Op::Gt, "gt"),
    (Op::Ge, "ge"),
    (Op::Empty, "empty"),
    (Op::Prefix, "prefix"),
];

fn where_to_json(w: &Where) -> Value {
    let op = OPS
        .iter()
        .find(|(o, _)| *o == w.op)
        .map_or("eq", |(_, n)| n);
    json!({"key": w.key, "op": op, "value": w.value})
}

fn where_from_json(d: &Value) -> Option<Where> {
    let s = |k: &str| d.get(k).and_then(|x| x.as_str());
    let op = OPS.iter().find(|(_, n)| Some(*n) == s("op"))?.0;
    Some(Where::new(s("key")?, op, s("value")?))
}

fn spec_to_json(s: &FilterSpec) -> Value {
    let mut statuses: Vec<&str> = s.statuses.iter().map(|&st| status_key(st)).collect();
    statuses.sort_unstable();
    let mut types = s.types.clone();
    types.sort();
    let mut priorities = s.priorities.clone();
    priorities.sort_unstable();
    json!({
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
        "run_on": s.run_on,
        "parent": s.parent,
        "source": s.source,
        "wheres": s.wheres.iter().map(where_to_json).collect::<Vec<_>>(),
        "paths": s.paths,
    })
}

pub(crate) fn str_vec(v: Option<&Value>) -> Vec<String> {
    v.and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|e| e.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

fn spec_from_json(d: Option<&Value>) -> FilterSpec {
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
    let flag = |k: &str| d.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
    FilterSpec {
        statuses,
        types: str_vec(d.get("types")),
        priorities,
        // `labels` is the key views were saved under before schema 7.
        tags: str_vec(d.get("tags").or_else(|| d.get("labels"))),
        herds: str_vec(d.get("herds")),
        // `source`, `wheres`, `paths` and `run_on` are what a view saved from
        // the CLI adds; a file from before reads them as unset.
        source: opt_str("source"),
        wheres: d
            .get("wheres")
            .and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(where_from_json).collect())
            .unwrap_or_default(),
        paths: str_vec(d.get("paths")),
        search: opt_str("search"),
        ready_only: flag("ready_only"),
        tangled_only: flag("tangled_only"),
        needs_only: flag("needs_only"),
        due_only: flag("due_only"),
        run_on: flag("run_on"),
        parent: opt_str("parent"),
    }
}

fn dir_name(d: SortDir) -> &'static str {
    match d {
        SortDir::Asc => "asc",
        SortDir::Desc => "desc",
    }
}

fn view_to_json(v: &View) -> Value {
    json!({
        "key": v.key,
        "name": v.name,
        "status": v.status.map(status_key),
        "builtin": v.builtin,
        "pinned": v.pinned,
        "spec": spec_to_json(&v.spec),
        "scope": v.lens.scope.as_str(),
        "arrange": v.lens.arrange.name(),
        "family": v.lens.family.as_str(),
        "sort_by": v.lens.sort.key.as_str(),
        "sort_dir": dir_name(v.lens.sort.dir),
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
            "wiki" => DOKS_KEY,
            RECENT_KEY => ALL_KEY,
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

/// The views of the farm at `root`: the stored order and customs over the
/// built-ins (all of them when there is no file, or it cannot be read).
pub fn load_views(root: &Path) -> Vec<View> {
    load_views_at(&views_path(root))
}

fn load_views_at(path: &Path) -> Vec<View> {
    let defaults = default_views();
    let Ok(text) = fs::read_to_string(path) else {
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

/// Write the view list, replacing the file whole through a temp file so a
/// reader never sees half of it. The TUI ignores a failure (best-effort);
/// `yaks view` reports it.
pub fn save_views(root: &Path, views: &[View]) -> std::io::Result<()> {
    save_views_at(&views_path(root), views)
}

fn save_views_at(path: &Path, views: &[View]) -> std::io::Result<()> {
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
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&tmp, payload.to_string())?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

// -- as flags ----------------------------------------------------------------

/// The kinds a scope lists, as `list --kind` names them; none for the
/// working set, which no list selects.
pub fn kinds_of(scope: Scope) -> Vec<Kind> {
    match scope {
        Scope::Yaks | Scope::Sheds => vec![Kind::Yak],
        Scope::All => Kind::ALL.to_vec(),
        Scope::Docs => vec![Kind::Dok, Kind::Session, Kind::Source],
        Scope::Starred => Vec::new(),
    }
}

/// The scope that lists exactly `kinds`: yaks, every kind, or the documents
/// (dok, session, source). A view stores a scope, not a kind list, so any
/// other set (`dok` alone, yaks and doks) is none.
pub fn scope_of(kinds: &[Kind]) -> Option<Scope> {
    let mut k = kinds.to_vec();
    k.sort();
    [Scope::Yaks, Scope::All, Scope::Docs]
        .into_iter()
        .find(|&s| kinds_of(s) == k)
}

/// Whether the filter names every status: no narrowing, but dead yaks
/// included (the All and Sheds views): `--all`, in the flags.
pub fn every_status(s: &FilterSpec) -> bool {
    Status::ALL.iter().all(|st| s.statuses.contains(st))
}

/// `s` as one shell word, quoted only when it needs it.
fn shell_word(s: &str) -> String {
    let plain = !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-:=+@%,~<>".contains(c));
    if plain {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

/// A view as the flags of `yaks list` and `yaks view save` that make it, and
/// the notes for what no flag can say (the working set, the status order, a
/// direction against the key's usual).
pub fn as_flags(v: &View) -> (String, Vec<String>) {
    let mut words: Vec<String> = Vec::new();
    let mut notes = Vec::new();
    let s = &v.spec;
    let mut valued = |flag: &str, value: &str| {
        words.push(flag.to_string());
        words.push(shell_word(value));
    };
    if !every_status(s) {
        for st in &s.statuses {
            valued("--status", status_key(*st));
        }
    }
    for t in &s.types {
        valued("--type", t);
    }
    for p in &s.priorities {
        valued("--priority", &p.to_string());
    }
    for t in &s.tags {
        valued("--tag", t);
    }
    for h in &s.herds {
        valued("--herd", h);
    }
    for p in &s.paths {
        valued("--path", p);
    }
    if let Some(q) = &s.search {
        valued("--search", q);
    }
    for w in &s.wheres {
        let op = match w.op {
            Op::Ne => "!",
            Op::Contains => "~",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
            Op::Eq | Op::Empty | Op::Prefix => "",
        };
        valued("--where", &format!("{}={op}{}", w.key, w.value));
    }
    if let Some(u) = &s.source {
        valued("--source", u);
    }
    if let Some(p) = &s.parent {
        valued("--parent-of", p);
    }
    let kinds = kinds_of(v.lens.scope);
    if kinds.is_empty() {
        notes.push("the pinned working set, which no list flag selects".to_string());
    } else if kinds != [Kind::Yak] {
        for k in &kinds {
            valued("--kind", k.name());
        }
    }
    for (on, flag) in [
        (s.ready_only, "--ready"),
        (s.tangled_only, "--tangled"),
        (s.needs_only, "--needs"),
        (s.due_only, "--due"),
        (s.run_on, "--run-on"),
    ] {
        if on {
            words.push(flag.to_string());
        }
    }
    if every_status(s) {
        words.push("--all".into());
    }
    let arrange = &v.lens.arrange;
    if arrange.is_tree() {
        words.push("--tree".into());
    }
    if let Arrange::Group(by, _) = arrange {
        words.extend(["--group".into(), by.as_str().into()]);
    }
    if arrange.is_tree() && v.lens.family != FamilyScope::DEFAULT {
        words.extend(["--family".into(), v.lens.family.as_str().into()]);
    }
    let sort = v.lens.sort;
    // `--due` is its own order, and the list order is no flag.
    let own = s.due_only && sort == Sort::of(SortKey::Due, SortDir::Asc);
    // The working set's star order is no `--sort` key; its note says so.
    if sort != Sort::LIST && !own && sort.key != SortKey::Star {
        words.extend(["--sort".into(), sort.key.as_str().into()]);
        if sort.status_first {
            notes.push("rows lead with the status order (shaving, hairy, shorn, dead)".into());
        }
        if sort.dir != sort.key.default_dir() {
            notes.push(format!(
                "{} runs against its usual direction",
                sort.key.as_str()
            ));
        }
    }
    if v.lens.scope == Scope::Sheds {
        notes.push("the Sheds tab's yaks, as a list".into());
    }
    (words.join(" "), notes)
}

/// A view as `yaks view show --json` prints it: the lens's four parts, the
/// filter, and the flags that make it.
pub fn describe(v: &View) -> Value {
    let (flags, notes) = as_flags(v);
    json!({
        "name": v.name,
        "key": v.key,
        "builtin": v.builtin,
        "pinned": v.pinned,
        "scope": v.lens.scope.as_str(),
        "arrange": v.lens.arrange.name(),
        "family": v.lens.family.as_str(),
        "sort": {
            "by": v.lens.sort.key.as_str(),
            "dir": dir_name(v.lens.sort.dir),
            "status_first": v.lens.sort.status_first,
        },
        "filter": spec_to_json(&v.spec),
        "flags": flags,
        "notes": notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lens::Arrange::{Flat, Tree};

    /// Each built-in view's lens, one row per row of the table
    /// (/doks/design/navigation.md \u{a7}3).
    #[test]
    fn each_built_in_view_is_one_lens() {
        let tree = Sort::TREE;
        let newest = Sort::of(SortKey::Modified, SortDir::Desc);
        let want = [
            ("status:hairy", Scope::Yaks, Tree, tree, true),
            ("status:shaving", Scope::Yaks, Tree, tree, true),
            ("status:shorn", Scope::Yaks, Tree, newest, true),
            (ALL_KEY, Scope::All, Flat, newest, true),
            (
                "inbox",
                Scope::Yaks,
                Arrange::Group(GroupBy::Needs, Inner::Flat),
                newest,
                false,
            ),
            (
                DUE_KEY,
                Scope::Yaks,
                Flat,
                Sort::of(SortKey::Due, SortDir::Asc),
                false,
            ),
            (
                "working-set",
                Scope::Starred,
                Flat,
                Sort::of(SortKey::Star, SortDir::Asc),
                true,
            ),
            (
                DOKS_KEY,
                Scope::Docs,
                Tree,
                Sort::of(SortKey::Key, SortDir::Asc),
                true,
            ),
            (
                SHEDS_KEY,
                Scope::Sheds,
                Arrange::Group(GroupBy::Actor, Inner::Tree),
                Sort {
                    status_first: true,
                    ..newest
                },
                true,
            ),
        ];
        let views = default_views();
        assert_eq!(views.len(), want.len());
        for (v, (key, scope, arrange, sort, pinned)) in views.iter().zip(want) {
            assert_eq!(v.key, key);
            let family = match key {
                SHEDS_KEY => Family::Lone,
                DOKS_KEY => Family::All,
                _ => Family::DEFAULT,
            };
            assert_eq!(
                v.lens,
                Lens::new(scope, arrange, sort).with_family(family),
                "{key}"
            );
            assert_eq!(v.pinned, pinned, "{key}");
            assert!(v.builtin);
        }
        // Only the status views carry a status; every tree takes a family
        // scope, the Doks and the Sheds' included.
        let status: Vec<_> = views.iter().filter_map(|v| v.status).collect();
        assert_eq!(status, [Status::Hairy, Status::Shaving, Status::Shorn]);
        let family: Vec<_> = views
            .iter()
            .filter(|v| v.lens.takes_family())
            .map(|v| v.key.as_str())
            .collect();
        assert_eq!(
            family,
            [
                "status:hairy",
                "status:shaving",
                "status:shorn",
                DOKS_KEY,
                SHEDS_KEY
            ]
        );
    }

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
            let v = custom_view("p".into(), Default::default(), lens.clone(), None, "p");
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

    /// Every facet of a filter survives the file: the TUI's, and the CLI's
    /// (`--where`, `--path`, `--source`, `--run-on`).
    #[test]
    fn a_spec_keeps_every_facet_through_the_file() {
        let spec = FilterSpec {
            statuses: vec![Status::Hairy, Status::Shaving],
            types: vec!["bug".into()],
            priorities: vec![1, 2],
            tags: vec!["cli".into()],
            herds: vec!["yaks".into()],
            search: Some("lens -wip".into()),
            source: Some("https://example.com/X-1".into()),
            wheres: vec![
                Where::parse("owner=~joel").unwrap(),
                Where::parse("due=<2026-12-31").unwrap(),
                Where::parse("note=").unwrap(),
            ],
            paths: vec!["doks/design".into()],
            ready_only: true,
            tangled_only: true,
            needs_only: true,
            due_only: true,
            run_on: true,
            parent: Some("yaks-fe9e".into()),
        };
        assert_eq!(spec_from_json(Some(&spec_to_json(&spec))), spec);
    }

    /// Saving a name again replaces that view in place (key, place and tab
    /// kept); a built-in's name and an empty one are refused; `remove`
    /// refuses a built-in and takes out a saved view.
    #[test]
    fn views_are_saved_replaced_found_and_removed_by_name() {
        let mut all = default_views();
        let n = all.len();
        let flat = Lens::new(Scope::Yaks, Arrange::Flat, Sort::by(SortKey::Priority));
        let at = upsert(&mut all, "Mine", Default::default(), flat.clone(), false).unwrap();
        assert_eq!((at, all.len(), all[at].pinned), (n, n + 1, false));
        let key = all[at].key.clone();
        // Case and a built-in's icon do not matter; a key names a view too.
        assert_eq!(find(&all, "mine"), Some(at));
        assert_eq!(find(&all, &key), Some(at));
        assert_eq!(find(&all, "hairy"), Some(0));
        assert_eq!(find(&all, "status:hairy"), Some(0));
        assert_eq!(find(&all, "  "), None);
        // Again: in place, and `pin` gives it a tab that a later save keeps.
        let tree = Lens::new(Scope::Yaks, Arrange::Tree, Sort::TREE);
        let again = upsert(&mut all, "mine", Default::default(), tree.clone(), true).unwrap();
        assert_eq!((again, all.len()), (at, n + 1));
        assert_eq!(all[at].key, key);
        assert!(all[at].pinned && all[at].lens == tree);
        upsert(&mut all, "mine", Default::default(), flat, false).unwrap();
        assert!(all[at].pinned);
        assert!(upsert(&mut all, "Hairy", Default::default(), tree.clone(), true).is_err());
        assert!(upsert(&mut all, " ", Default::default(), tree, true).is_err());
        assert!(remove(&mut all, "hairy").unwrap_err().contains("built-in"));
        assert_eq!(all.len(), n + 1);
        assert_eq!(remove(&mut all, "MINE").unwrap().key, key);
        assert_eq!(all.len(), n);
        assert!(
            remove(&mut all, "mine")
                .unwrap_err()
                .contains("no such view")
        );
    }

    /// Writing the file and reading it back gives the same views: a custom
    /// view with CLI-only facets and a pin is among them, and a built-in
    /// that was never renamed is stored without a name.
    #[test]
    fn the_file_round_trips_through_the_store() {
        let dir = std::env::temp_dir().join(format!("yaks-views-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let file = dir.join("yaks/abc/views.json");
        let mut all = load_views_at(&file);
        assert_eq!(all.len(), default_views().len(), "no file: the built-ins");
        let spec = FilterSpec {
            wheres: vec![Where::parse("owner=~joel").unwrap()],
            paths: vec!["doks".into()],
            ..Default::default()
        };
        let lens = Lens::new(Scope::Docs, Arrange::Tree, Sort::by(SortKey::Key))
            .with_family(FamilyScope::Lone);
        upsert(&mut all, "docs of joel", spec.clone(), lens.clone(), true).unwrap();
        save_views_at(&file, &all).unwrap();
        let text = fs::read_to_string(&file).unwrap();
        let back = load_views_at(&file);
        let _ = fs::remove_dir_all(&dir);
        let mine = &back[find(&back, "docs of joel").unwrap()];
        assert_eq!((&mine.spec, &mine.lens, mine.pinned), (&spec, &lens, true));
        assert_eq!(back.len(), all.len());
        assert!(text.contains(r#""name":null"#), "{text}");
    }

    /// `as_flags` is what `view show` prints and `list`/`view save` take
    /// back: each facet, the kinds, the arrangement, the family, the sort.
    #[test]
    fn a_view_reads_as_the_flags_that_make_it() {
        let by = |key: &str| {
            let all = default_views();
            as_flags(&all[find(&all, key).unwrap()])
        };
        assert_eq!(by("hairy").0, "--status hairy --tree --sort priority");
        let (flags, notes) = by("all");
        assert_eq!(
            flags,
            "--kind yak --kind dok --kind session --kind source --all --sort modified"
        );
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(by("due").0, "--due");
        assert_eq!(by("inbox").0, "--needs --group needs --sort modified");
        assert_eq!(
            by("doks").0,
            "--kind dok --kind session --kind source --tree --family all --sort key"
        );
        let (flags, notes) = by("pinned");
        assert_eq!(flags, "");
        assert!(notes[0].contains("working set"));
        let spec = FilterSpec {
            tags: vec!["two words".into()],
            wheres: vec![Where::parse("due=<2026-12-31").unwrap()],
            ..Default::default()
        };
        let lens = Lens::new(Scope::Yaks, Arrange::Flat, Sort::by(SortKey::Title));
        let v = custom_view("v".into(), spec, lens, None, "v");
        assert_eq!(
            as_flags(&v).0,
            "--tag 'two words' --where due=<2026-12-31 --sort title"
        );
    }

    #[test]
    fn a_scope_is_the_kinds_it_lists() {
        for s in [Scope::Yaks, Scope::All, Scope::Docs] {
            assert_eq!(scope_of(&kinds_of(s)), Some(s));
        }
        assert_eq!(scope_of(&[Kind::Dok]), None);
        assert_eq!(scope_of(&[Kind::Yak, Kind::Dok]), None);
    }
}
