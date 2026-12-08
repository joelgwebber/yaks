//! The farm's path rules: herds, shards, a yak's one path (`yak_rel_dir`
//! writes it, `yak_path_parts` reads it), listing and loading yak files, and
//! new ids. Split out of `store` (yaks-f734).

use crate::model::{Status, Task};
use anyhow::{Context, Result};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};

/// The directory under a herd's directory that holds its yaks (schema 6):
/// `<root>/<herd>/yaks/`. Its sibling `docs/` (and a farm-wide `<root>/docs/`)
/// is reserved for documents that are not yaks.
pub const YAKS_SUBDIR: &str = "yaks";

/// Names that can never be a herd: a top-level directory with one of these
/// names is not a herd directory, and `create`/`rename-herd` refuse them.
pub const RESERVED_HERD_NAMES: &[&str] = &["docs", "doks", "sources", "schemas", "sessions"];

/// The herd of yak `id`: the id up to its first `-` (the whole id if it has
/// none). Ids are flat and stable; this is only where the file lives.
pub fn herd_of(id: &str) -> &str {
    id.split_once('-').map_or(id, |(h, _)| h)
}

/// The directory holding herd `herd`'s yak files: `<root>/<herd>/yaks/`.
pub fn herd_dir(root: &Path, herd: &str) -> PathBuf {
    root.join(herd).join(YAKS_SUBDIR)
}

/// The shard directories of yak `id` (schema 11, yaks-0f3a): successive pairs
/// of its tail (the id after its herd's `-`, up to the first character that is
/// not a letter or digit, so a legacy dotted id shards with its parent), as
/// many as `floor((L - 2) / 2)` for an `L`-character tail: one for a 4- or
/// 5-digit id, two for 6 or 7. `yaks-1a2b` -> `["1a"]`, `yaks-1a2b3c` ->
/// `["1a", "2b"]`. No shard for an id without a tail.
pub fn shards(id: &str) -> Vec<&str> {
    let tail = id.split_once('-').map_or("", |(_, t)| t);
    let run = tail
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(tail.len());
    let depth = run.saturating_sub(2) / 2;
    (0..depth).map(|i| &tail[2 * i..2 * i + 2]).collect()
}

/// Whether a directory name under `<herd>/yaks/` is a shard ([`shards`]): two
/// letters or digits. An id always has a `-`, so it is never one.
pub fn is_shard_name(name: &str) -> bool {
    name.len() == 2 && name.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Yak `id`'s attachment directory from the farm root, `/`-separated:
/// `<herd>/yaks/<s1>[/<s2>...]/<id>` ([`shards`]). The one place the layout of
/// a yak's paths is written; [`yak_rel`], [`task_path`] and [`artifact_dir`]
/// are built on it, and [`yak_path_parts`] reads it back.
pub fn yak_rel_dir(id: &str) -> String {
    let mut s = format!("{}/{YAKS_SUBDIR}", herd_of(id));
    for shard in shards(id) {
        s.push('/');
        s.push_str(shard);
    }
    s.push('/');
    s.push_str(id);
    s
}

/// Yak `id`'s file from the farm root: `<herd>/yaks/<s1>/<id>.md`.
pub fn yak_rel(id: &str) -> String {
    format!("{}.md", yak_rel_dir(id))
}

/// The one path of yak `id`'s file: `<root>/<herd>/yaks/<s1>/<id>.md` (schema
/// 11, [`yak_rel`]). It never changes, a status move included.
pub fn task_path(root: &Path, id: &str) -> PathBuf {
    root.join(yak_rel(id))
}

/// The directory holding yak `id`'s attachments: `<root>/<herd>/yaks/<s1>/<id>/`,
/// beside its file.
pub fn artifact_dir(root: &Path, id: &str) -> PathBuf {
    root.join(yak_rel_dir(id))
}

/// Where yak `id`'s attachments are in a farm being migrated: its schema-11
/// directory ([`artifact_dir`]) when that exists, else the unsharded one of
/// schemas 6 to 10, `<herd>/yaks/<id>/`. Only the migrations read a farm in
/// the older layout; every other reader is refused one.
pub fn artifact_dir_any(root: &Path, id: &str) -> PathBuf {
    let dir = artifact_dir(root, id);
    if dir.is_dir() {
        return dir;
    }
    let old = herd_dir(root, herd_of(id)).join(id);
    if old.is_dir() { old } else { dir }
}

/// Read a path from the farm root (no leading `/`, `/`-separated) as a yak's
/// own file, `(id, None)`, or a path inside its attachment directory,
/// `(id, Some(rest))` (`rest` as written, possibly ending in `/`). The one
/// classifier of yak paths: [`path_owner`], the link grammar, the merge
/// driver, `sync`, `weight` and the index all read paths through it.
///
/// Accepts the schema-11 path ([`yak_rel`]) and the schema-6-to-10 one with no
/// shard, `<herd>/yaks/<id>.md`, so a link or a commit from before the move
/// still names its yak. The id's herd must be the directory's, and a shard
/// must be the id's own: a lookalike path is not a yak's.
pub fn yak_path_parts(path: &str) -> Option<(&str, Option<&str>)> {
    let (herd, rest) = path.split_once('/')?;
    if herd.is_empty() || herd.starts_with('.') || RESERVED_HERD_NAMES.contains(&herd) {
        return None;
    }
    let rest = rest.strip_prefix(YAKS_SUBDIR)?.strip_prefix('/')?;
    return walk(herd, rest, &mut Vec::new());

    // `rest` is what follows `<herd>/yaks/` and the shards in `seen`. A
    // segment shaped like a shard may also be a (test) id's own directory, so
    // both readings are tried, the shard first; only one whose shards are
    // the id's own ([`owned`]) is accepted.
    fn walk<'a>(
        herd: &str,
        rest: &'a str,
        seen: &mut Vec<&'a str>,
    ) -> Option<(&'a str, Option<&'a str>)> {
        let (seg, tail) = match rest.split_once('/') {
            Some((s, t)) => (s, Some(t)),
            None => (rest, None),
        };
        if seg.is_empty() || seg.starts_with('.') {
            return None;
        }
        let Some(tail) = tail else {
            let id = seg.strip_suffix(".md")?;
            return owned(herd, id, seen).then_some((id, None));
        };
        if is_shard_name(seg) {
            seen.push(seg);
            if let Some(found) = walk(herd, tail, seen) {
                return Some(found);
            }
            seen.pop();
        }
        (!tail.is_empty() && owned(herd, seg, seen)).then_some((seg, Some(tail)))
    }

    // `id` belongs at `<herd>/yaks/<seen...>/`: its herd and its shards, or no
    // shard at all (the path before schema 11).
    fn owned(herd: &str, id: &str, seen: &[&str]) -> bool {
        !id.is_empty() && herd_of(id) == herd && (seen.is_empty() || shards(id) == seen)
    }
}

/// Every herd directory of the farm at `root` that holds yaks: each top-level
/// directory (not a dot-dir, not a reserved name) with a `yaks/` inside, as
/// `(herd, <root>/<herd>/yaks)`, sorted.
pub fn herd_dirs(root: &Path) -> Vec<(String, PathBuf)> {
    let Ok(rd) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out: Vec<(String, PathBuf)> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            if name.starts_with('.') || RESERVED_HERD_NAMES.contains(&name.as_str()) {
                return None;
            }
            let dir = herd_dir(root, &name);
            dir.is_dir().then_some((name, dir))
        })
        .collect();
    out.sort();
    out
}

/// Every yak file of the farm at `root`: each `*.md` in a herd's `yaks/`
/// directory ([`herd_dirs`]) and in its shard directories ([`is_shard_name`]),
/// sorted by path. Attachment directories are never descended into, so this
/// stays one `read_dir` per shard. A file found away from its own path (no
/// shard, or another yak's) is still listed: `doctor` reports it.
pub fn yak_files(root: &Path) -> Vec<PathBuf> {
    // `top`: directly in `<herd>/yaks/`, where every `.md` is listed (an
    // unsharded one is a schema-10 leftover doctor reports). In a shard, only
    // a file that is a yak's own file there ([`yak_path_parts`]): a directory
    // shaped like a shard can be an attachment directory.
    fn walk(root: &Path, dir: &Path, top: bool, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                if e.file_name().to_str().is_some_and(is_shard_name) {
                    walk(root, &p, false, out);
                }
            } else if p.extension().and_then(|e| e.to_str()) == Some("md")
                && p.is_file()
                && (top || matches!(yak_path_parts(&rel_path(root, &p)), Some((_, None))))
            {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    for (_, dir) in herd_dirs(root) {
        walk(root, &dir, true, &mut out);
    }
    out.sort();
    out
}

/// The id of the yak that owns `rel`, a path RELATIVE TO THE FARM ROOT, when
/// it is one of that yak's attachments: `<herd>/yaks/<s1>/<id>/<file...>`
/// ([`yak_path_parts`]). `None` for a yak file or a farm file (`config.yaml`,
/// `.gitignore`, `schema`). Accepts `/` or `\\` separators.
pub fn attachment_owner(rel: &str) -> Option<String> {
    let rel = rel.replace('\\', "/");
    match yak_path_parts(&rel)? {
        (id, Some(_)) => Some(id.to_string()),
        _ => None,
    }
}

/// `repo_path`, a path relative to a farm branch's top (what `git status`,
/// `ls-tree` and `diff-tree` print), made relative to the farm root: after the
/// last `.yaks` component for the `.yaks/` layout, else unchanged (the branch
/// root IS the farm root). Decision (yaks-6ffd): the classifiers that see only
/// a path, with no farm at hand, read both layouts through this one rule
/// instead of threading [`FarmGit::prefix`] through every signature. No farm
/// file has a `.yaks` component in the root layout, so it cannot misread one.
pub fn farm_relative(repo_path: &str) -> &str {
    let mut rest = repo_path;
    let mut at = 0;
    for part in repo_path.split('/') {
        let end = at + part.len();
        if part == ".yaks" && end < repo_path.len() {
            rest = &repo_path[end + 1..];
        }
        at = end + 1;
    }
    rest
}

/// The id of the yak that `rel`, a path RELATIVE TO THE FARM ROOT, belongs
/// to: its own file `<herd>/yaks/<s1>/<id>.md`, or one of its attachments
/// ([`yak_path_parts`]). `None` for a farm file such as `config.yaml`.
pub fn path_owner(rel: &str) -> Option<String> {
    let rel = rel.replace('\\', "/");
    yak_path_parts(&rel).map(|(id, _)| id.to_string())
}

/// Load every task in the given statuses, sorted by id: each
/// `<root>/<herd>/yaks/<id>.md` ([`yak_files`]; status from its `status:` field).
pub fn load(root: &Path, statuses: &[Status]) -> Result<Vec<Task>> {
    load_skipping(root, statuses, &|_| false)
}

/// [`load`] without reading the yak files `skip` names (by farm-relative
/// path): a caller that knows from the index ([`crate::index::lookup`]) that a
/// file cannot matter does not pay to read it.
pub fn load_skipping(
    root: &Path,
    statuses: &[Status],
    skip: &dyn Fn(&str) -> bool,
) -> Result<Vec<Task>> {
    let mut tasks = Vec::new();
    for path in yak_files(root) {
        if skip(&rel_path(root, &path)) {
            continue;
        }
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        if let Some(task) = Task::parse(&text) {
            if statuses.contains(&task.status) {
                tasks.push(task);
            }
        }
    }
    tasks.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(tasks)
}

/// `path` (under `root`) from the farm root, `/`-separated.
pub fn rel_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Split `---\n<frontmatter>\n---\n<body>` into `(frontmatter, body)`; see
/// [`crate::document::split_frontmatter`], where it lives.
pub(crate) use crate::document::split_frontmatter;

/// Every task id present on disk (all statuses, including dead).
pub fn all_ids(root: &Path) -> std::collections::HashSet<String> {
    yak_files(root)
        .iter()
        .filter_map(|p| p.file_stem().and_then(|s| s.to_str()).map(String::from))
        .collect()
}

/// How many hex digits a new id of a herd holding `count` yaks gets (schema
/// 11, design section 4): the smallest `L >= 4` that keeps the herd at most
/// 1/16 full, `count < 16^L / 16`. 4 digits up to 4,095 yaks, 5 up to 65,535,
/// 6 up to about a million. Existing ids never change.
pub fn id_digits(count: usize) -> usize {
    let mut l = 4;
    // 16^(L-1) is 1/16 of the id space.
    while l < 16 && (count as u128) >= 16u128.pow(l as u32 - 1) {
        l += 1;
    }
    l
}

/// Generate a collision-free `{prefix}-{hex}` id, as many digits as
/// [`id_digits`] gives for the herd's size.
pub fn generate_id(root: &Path, prefix: &str) -> Result<String> {
    let existing = all_ids(root);
    let herd = existing.iter().filter(|id| herd_of(id) == prefix).count();
    let digits = id_digits(herd);
    let mask: u64 = if digits >= 16 {
        u64::MAX
    } else {
        (1u64 << (4 * digits)) - 1
    };
    let mut state = rng_seed();
    for _ in 0..1000 {
        let n = xorshift(&mut state) & mask;
        let id = format!("{prefix}-{n:0digits$x}");
        if !existing.contains(&id) {
            return Ok(id);
        }
    }
    anyhow::bail!("could not generate a unique id after 1000 attempts")
}

fn rng_seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let s = nanos ^ ((std::process::id() as u64) << 32) ^ 0x9e37_79b9_7f4a_7c15;
    if s == 0 { 0x1234_5678_9abc_def0 } else { s }
}

fn xorshift(s: &mut u64) -> u64 {
    let mut x = *s;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *s = x;
    x
}

/// Current UTC time as `YYYY-MM-DDTHH:MM:SSZ` (matches Python `now_iso`).
pub fn now_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Every status, in order: what loading "all yaks" means.
pub(crate) const EVERY: [Status; 4] = [Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead];

/// The yak a repository path belongs to: `<herd>/yaks/<id>.md` or an
/// attachment `<herd>/yaks/<id>/...`, at the branch root or under `.yaks/`
/// ([`farm_relative`], then [`path_owner`]).
pub(crate) fn yak_id_of(path: &str) -> Option<String> {
    path_owner(farm_relative(path))
}

/// The farm lock's file name, at the farm root (`farmlock`).
pub(crate) const LOCK_FILE: &str = ".lock";

/// Make sure `.yaks/.gitignore` ignores the lock file, so a committed farm
/// never shows or commits it. Creates the file if missing, appends the line if
/// the file exists without it, and never rewrites anything else in it.
pub(crate) fn ensure_lock_ignored(root: &Path) -> Result<()> {
    let path = root.join(".gitignore");
    let existing = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    if existing.lines().any(|l| l.trim() == LOCK_FILE) {
        return Ok(());
    }
    let mut text = existing;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(LOCK_FILE);
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

// ---- what a path in the farm is (yaks-158b) --------------------------------
//
// One definition of the farm's content as opposed to git's bookkeeping and
// the farm's own, which the watcher, the walkers and later the change-set
// share (design: /doks/design/architecture-boundaries.md, lesson (b)).

/// What a path under the farm root is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PathClass {
    /// Under a `.git` (a directory, or a linked worktree's `.git` file):
    /// git's own files, never the farm's content.
    Vcs(VcsKind),
    /// The farm's own bookkeeping beside its content: the lock file and the
    /// atomic writer's temporary files (`.<name>.<pid>.tmp`).
    FarmMeta,
    /// Anything else: a yak, a dok, a source, an attachment, `config.yaml`.
    Content,
}

/// Which part of git's own files a [`PathClass::Vcs`] path is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VcsKind {
    /// `HEAD`: the checked-out branch may have moved.
    Head,
    /// `refs/`, `packed-refs`, `reftable/`: a ref moved.
    Refs,
    /// `config` (or `config.worktree`).
    Config,
    /// `index`: the staging area.
    Index,
    /// Everything else (`index.lock`, fsmonitor cookies, `objects/`,
    /// `FETCH_HEAD`, ...): what git writes while it works, even on a read.
    Noise,
}

/// What `path` is. It may be absolute or farm-relative: only its components
/// count. A path with a `.git` component is git's (yaks-6959: counting those
/// as the farm's made each reload's own `git status` fire the next one).
pub(crate) fn classify(path: &Path) -> PathClass {
    let parts: Vec<&std::ffi::OsStr> = path.iter().collect();
    if let Some(at) = parts.iter().position(|c| *c == ".git") {
        let next = parts.get(at + 1).and_then(|c| c.to_str());
        // A linked worktree's git dir is `<common>/worktrees/<name>/`, seen
        // here only when the common dir is under the farm (it never is in a
        // farm branch's worktree); its parts classify the same way.
        let kind = match next {
            Some("HEAD") => VcsKind::Head,
            Some("refs" | "packed-refs" | "reftable") => VcsKind::Refs,
            Some("config" | "config.worktree") => VcsKind::Config,
            Some("index") => VcsKind::Index,
            _ => VcsKind::Noise,
        };
        return PathClass::Vcs(kind);
    }
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name == LOCK_FILE || (name.starts_with('.') && name.ends_with(".tmp")) {
        return PathClass::FarmMeta;
    }
    PathClass::Content
}

/// How [`walk_files`] treats a symbolic link it meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Symlinks {
    /// Neither descend into it nor visit it.
    Skip,
    /// Follow it: a link to a directory is descended, anything else visited.
    Follow,
    /// Visit it as a file (its own `lstat` metadata), never descend.
    AsFile,
}

/// How [`walk_files`] walks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Walk {
    /// Skip every entry whose name starts with `.` (dot files and dot
    /// directories, `.git` and `.archive` among them).
    pub skip_dot: bool,
    pub symlinks: Symlinks,
    /// Fail on a directory that cannot be read (else it is skipped).
    pub strict: bool,
}

/// One file [`walk_files`] found.
pub(crate) struct Found<'a> {
    pub path: PathBuf,
    /// Its path under the walk's start, `/`-separated.
    pub rel: &'a str,
    pub name: &'a str,
    /// Its `lstat` metadata; `None` under [`Symlinks::Follow`].
    pub meta: Option<std::fs::Metadata>,
}

/// The one recursive walk over farm files: every non-directory under `dir`,
/// depth first in directory order, by `rule`. Each walker keeps its own
/// filter in `visit`; what this decides is which entries are descended and
/// which are visited at all.
pub(crate) fn walk_files(
    dir: &Path,
    rule: Walk,
    visit: &mut dyn FnMut(Found<'_>),
) -> std::io::Result<()> {
    fn go(
        dir: &Path,
        rel: &str,
        rule: Walk,
        visit: &mut dyn FnMut(Found<'_>),
    ) -> std::io::Result<()> {
        let rd = match std::fs::read_dir(dir) {
            Ok(rd) => rd,
            Err(e) if rule.strict => return Err(e),
            Err(_) => return Ok(()),
        };
        for e in rd {
            let e = match e {
                Ok(e) => e,
                Err(err) if rule.strict => return Err(err),
                Err(_) => continue,
            };
            let name = e.file_name().to_string_lossy().into_owned();
            if rule.skip_dot && name.starts_with('.') {
                continue;
            }
            let path = e.path();
            let child = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            match rule.symlinks {
                Symlinks::Follow => {
                    if path.is_dir() {
                        go(&path, &child, rule, visit)?;
                    } else {
                        visit(Found {
                            path,
                            rel: &child,
                            name: &name,
                            meta: None,
                        });
                    }
                }
                Symlinks::Skip | Symlinks::AsFile => {
                    let Ok(meta) = e.metadata() else { continue };
                    if rule.symlinks == Symlinks::Skip
                        && e.file_type().is_ok_and(|t| t.is_symlink())
                    {
                        continue;
                    }
                    if meta.is_dir() {
                        go(&path, &child, rule, visit)?;
                    } else {
                        visit(Found {
                            path,
                            rel: &child,
                            name: &name,
                            meta: Some(meta),
                        });
                    }
                }
            }
        }
        Ok(())
    }
    go(dir, "", rule, visit)
}

#[cfg(test)]
mod layout_tests {
    //! The flat layout (schema 4), and the refusal of the old one.
    use super::*;
    use crate::model::{Status, Task};
    use crate::store::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    const ALL_STATUSES: [Status; 4] = [Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead];

    fn temp_root(schema: Option<&str>) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "yaks-layout-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        if let Some(v) = schema {
            fs::write(p.join("schema"), v).unwrap();
        }
        p
    }

    fn task(id: &str, status: Status) -> Task {
        Task {
            id: id.into(),
            title: format!("t {id}"),
            kind: "task".into(),
            priority: 3,
            status,
            created: Some("2026-01-01T00:00:00Z".into()),
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: crate::document::Document::new(
                "",
                Default::default(),
                "body\n\n---\n\u{25b8} 2026-01-01T00:00:00Z [a]\nnote",
            ),
        }
    }

    /// An old-layout file: `<root>/<status>/<id>.md`, written the way the old
    /// writer did (no `status:` line).
    fn old_layout_put(root: &Path, t: &Task) {
        let dir = root.join(t.status.as_str());
        fs::create_dir_all(&dir).unwrap();
        let text = t
            .render()
            .replace(&format!("status: {}\n", t.status.as_str()), "");
        fs::write(dir.join(format!("{}.md", t.id)), text).unwrap();
    }

    #[test]
    fn a_yak_round_trips_at_one_flat_path_with_its_status_field() {
        let root = temp_root(Some("4"));
        for (id, st) in [
            ("y-0001", Status::Hairy),
            ("y-0002", Status::Shaving),
            ("y-0003", Status::Shorn),
            ("y-0004", Status::Dead),
        ] {
            let path = write::save(&root, &task(id, st)).unwrap();
            assert_eq!(path, task_path(&root, id));
            let text = fs::read_to_string(&path).unwrap();
            // `status:` comes right after `title:`.
            assert!(
                text.starts_with(&format!(
                    "---\nid: {id}\ntitle: t {id}\nstatus: {}\n",
                    st.as_str()
                )),
                "{text}"
            );
            assert_eq!(find_task_file(&root, id), Some((st, path)));
        }
        let all = load(&root, &ALL_STATUSES).unwrap();
        let got: Vec<(&str, Status)> = all.iter().map(|t| (t.id.as_str(), t.status)).collect();
        assert_eq!(
            got,
            [
                ("y-0001", Status::Hairy),
                ("y-0002", Status::Shaving),
                ("y-0003", Status::Shorn),
                ("y-0004", Status::Dead)
            ]
        );
        // A status filter still filters, without status directories.
        let live = load(&root, &[Status::Shaving]).unwrap();
        assert_eq!(live.len(), 1);
        assert_eq!(all[0], Task::parse(&all[0].render()).unwrap());
        assert!(!old_layout(&root), "no status directory is ever created");
    }

    #[test]
    fn a_missing_status_reads_as_hairy_and_an_invalid_one_keeps_the_fallback() {
        let none = "---\nid: y-0001\ntitle: hand-made\n---\n";
        assert_eq!(Task::parse(none).unwrap().status, Status::Hairy);
        let bad = "---\nid: y-0001\ntitle: x\nstatus: done\n---\n";
        assert_eq!(Task::parse(bad).unwrap().status, Status::Hairy);
        let quoted = "---\nid: y-0001\ntitle: x\nstatus: 'shorn'\n---\n";
        assert_eq!(Task::parse(quoted).unwrap().status, Status::Shorn);
        // The parsed status is written back once, not duplicated as an extra.
        let t = Task::parse(quoted).unwrap();
        assert!(t.extra().is_empty());
        assert_eq!(t.render().matches("status:").count(), 1);
    }

    #[test]
    fn an_old_layout_farm_is_recognised_by_its_marker_or_a_yak_file_in_a_status_dir() {
        // The `schema` marker alone, even with no yak at all.
        assert!(old_layout(&temp_root(Some("3"))));
        // A yak file in a status directory, whatever the marker says.
        let stray = temp_root(Some("4"));
        write::save(&stray, &task("y-0001", Status::Hairy)).unwrap();
        assert!(!old_layout(&stray));
        old_layout_put(&stray, &task("y-0002", Status::Shaving));
        assert!(old_layout(&stray));
        let unmarked = temp_root(None);
        old_layout_put(&unmarked, &task("y-0003", Status::Dead));
        assert!(old_layout(&unmarked));
        // An empty status directory is not a yak file; a flat farm is not old.
        let empty_dir = temp_root(Some("4"));
        fs::create_dir_all(empty_dir.join("hairy")).unwrap();
        assert!(!old_layout(&empty_dir));
        assert!(!old_layout(&temp_root(Some("4"))));
        assert!(!old_layout(&temp_root(None)));
        // The refusal names the farm, the old layout and the release to use.
        let why = old_layout_refusal(&stray).unwrap();
        assert!(
            why.contains(&stray.display().to_string())
                && why.contains("old yak layout (status directories, schema 3)")
                && why.contains("npx -y @j15r/yaks@0.0.16 migrate"),
            "{why}"
        );
        assert_eq!(old_layout_refusal(&temp_root(Some("4"))), None);
    }

    #[test]
    fn the_flat_loader_ignores_status_directories() {
        let root = temp_root(Some("4"));
        write::save(&root, &task("y-0001", Status::Hairy)).unwrap();
        old_layout_put(&root, &task("y-0002", Status::Shaving));
        let ids: Vec<String> = load(&root, &ALL_STATUSES)
            .unwrap()
            .into_iter()
            .map(|t| t.id)
            .collect();
        assert_eq!(ids, ["y-0001"]);
        assert!(find_task_file(&root, "y-0002").is_none());
        assert!(!all_ids(&root).contains("y-0002"));
    }

    #[test]
    fn a_status_move_edits_the_file_in_place() {
        let root = temp_root(Some("4"));
        write::save(&root, &task("y-0001", Status::Hairy)).unwrap();
        assert_eq!(
            move_task(&root, "y-0001", Status::Shorn, Some("me")).unwrap(),
            MoveOutcome::Moved
        );
        let text = fs::read_to_string(task_path(&root, "y-0001")).unwrap();
        assert!(text.contains("\nstatus: shorn\n"), "{text}");
        assert!(text.trim_end().ends_with("moved: hairy -> shorn"), "{text}");
        let entries: Vec<String> = fs::read_dir(herd_dir(&root, "y").join("00"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, ["y-0001.md"], "still the one file, nothing else");
    }

    #[test]
    fn paths_resolve_to_their_owning_yak() {
        // The schema-11 path, and the unsharded one of schemas 6 to 10, which
        // a link or a commit from before the move still names.
        for (path, owner) in [
            ("y/yaks/00/y-0001.md", "y-0001"),
            ("y/yaks/00/y-0001/frame.svg", "y-0001"),
            ("y/yaks/00/y-0001/sub/notes.md", "y-0001"),
            ("y\\yaks\\00\\y-0001.md", "y-0001"),
            ("y/yaks/y-0001.md", "y-0001"),
            ("y/yaks/y-0001/frame.svg", "y-0001"),
            ("w/yaks/1a/2b/w-1a2b3c.md", "w-1a2b3c"),
            ("w/yaks/1a/2b/w-1a2b3c/x.png", "w-1a2b3c"),
            // An id of two characters, no tail (test fixtures): its directory
            // is not a shard.
            ("t0/yaks/t0.md", "t0"),
            ("t0/yaks/t0/proj/src/", "t0"),
        ] {
            assert_eq!(path_owner(path).as_deref(), Some(owner), "{path}");
        }
        for not_a_yak in [
            "config.yaml",
            "schema",
            ".gitignore",
            ".lock",
            "y-0001.md",              // a loose schema-5 file is not loaded
            "y/docs/page.md",         // a herd's docs are not yaks
            "docs/yaks/y-0001.md",    // `docs` is never a herd
            "docs/yaks/00/y-0001.md", // nor sharded
            ".git/yaks/y-0001.md",
            "y/yaks/.hidden.md",
            "y/yaks/00/.hidden.md",
            "y/yaks/11/y-0001.md",   // another id's shard
            "z/yaks/00/y-0001.md",   // another herd
            "w/yaks/1a/w-1a2b3c.md", // one shard short of its own
        ] {
            assert_eq!(path_owner(not_a_yak), None, "{not_a_yak}");
        }
        assert_eq!(attachment_owner("y/yaks/00/y-0001.md"), None);
        assert_eq!(
            attachment_owner("y/yaks/00/y-0001/a.png").as_deref(),
            Some("y-0001")
        );
        assert_eq!(
            task_path(Path::new("/f"), "y-0001"),
            Path::new("/f/y/yaks/00/y-0001.md")
        );
        assert_eq!(
            artifact_dir(Path::new("/f"), "y-0001"),
            Path::new("/f/y/yaks/00/y-0001")
        );
        assert_eq!(herd_of("web-1a2b"), "web");
        assert_eq!(herd_of("odd"), "odd");
    }

    #[test]
    fn shards_cascade_with_the_id_length() {
        assert_eq!(shards("yaks-1a2b"), ["1a"]);
        assert_eq!(shards("yaks-1a2b3"), ["1a"]);
        assert_eq!(shards("yaks-1a2b3c"), ["1a", "2b"]);
        assert_eq!(shards("yaks-1a2b3c4"), ["1a", "2b"]);
        assert_eq!(shards("yaks-1a2b3c4d"), ["1a", "2b", "3c"]);
        // A legacy dotted id shards with its tail's alphanumeric run.
        assert_eq!(shards("yaks-1a2b.1"), ["1a"]);
        assert!(shards("odd").is_empty() && shards("t0").is_empty());
        assert_eq!(yak_rel("yaks-1a2b3c"), "yaks/yaks/1a/2b/yaks-1a2b3c.md");
        assert_eq!(yak_rel("odd"), "odd/yaks/odd.md");
    }

    #[test]
    fn ids_grow_to_keep_the_herd_at_most_a_sixteenth_full() {
        assert_eq!(id_digits(0), 4);
        assert_eq!(id_digits(4095), 4);
        assert_eq!(id_digits(4096), 5);
        assert_eq!(id_digits(65_535), 5);
        assert_eq!(id_digits(65_536), 6);
        assert_eq!(id_digits(1 << 20), 7);
    }

    #[test]
    fn yak_files_walks_the_shards_and_finds_an_unsharded_file_too() {
        let root = temp_root(Some("11"));
        write::save(&root, &task("y-0001", Status::Hairy)).unwrap();
        write::save(&root, &task("y-1a2b3c", Status::Hairy)).unwrap();
        // A schema-10 leftover is found, so doctor can report it.
        fs::write(
            herd_dir(&root, "y").join("y-9999.md"),
            "---\nid: y-9999\n---\n",
        )
        .unwrap();
        // An attachment directory is not walked into.
        fs::create_dir_all(artifact_dir(&root, "y-0001").join("ab")).unwrap();
        fs::write(artifact_dir(&root, "y-0001").join("ab/n.md"), "x").unwrap();
        let rels: Vec<String> = yak_files(&root)
            .iter()
            .map(|p| rel_path(&root, p))
            .collect();
        assert_eq!(
            rels,
            [
                "y/yaks/00/y-0001.md",
                "y/yaks/1a/2b/y-1a2b3c.md",
                "y/yaks/y-9999.md"
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn classify_tells_git_and_the_farm_bookkeeping_from_content() {
        use super::{PathClass::*, VcsKind::*, classify};
        let c = |p: &str| classify(Path::new(p));
        assert_eq!(c("/f/.git/index.lock"), Vcs(Noise));
        assert_eq!(c("/f/.git/fsmonitor--daemon/cookies/1-2"), Vcs(Noise));
        assert_eq!(c("/f/.git/objects/ab/cd"), Vcs(Noise));
        assert_eq!(c("/f/.git/FETCH_HEAD"), Vcs(Noise));
        assert_eq!(c("/f/.git/HEAD"), Vcs(Head));
        assert_eq!(c("/f/.git/refs/heads/yaks"), Vcs(Refs));
        assert_eq!(c("/f/.git/reftable/tables.list"), Vcs(Refs));
        assert_eq!(c("/f/.git/packed-refs"), Vcs(Refs));
        assert_eq!(c("/f/.git/config"), Vcs(Config));
        assert_eq!(c("/f/.git/index"), Vcs(Index));
        // A linked worktree's `.git` is a file.
        assert_eq!(c("/f/.git"), Vcs(Noise));
        assert_eq!(c("/f/.lock"), FarmMeta);
        assert_eq!(c("/f/h/yaks/12/.h-1234.md.4242.tmp"), FarmMeta);
        assert_eq!(c("/f/h/yaks/12/h-1234.md"), Content);
        assert_eq!(c("doks/x.md"), Content);
        assert_eq!(c("config.yaml"), Content);
        assert_eq!(c(".gitignore"), Content);
    }
}
