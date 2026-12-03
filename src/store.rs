//! Filesystem discovery, frontmatter parsing, and task serialization.
//!
//! The on-disk layout (schema 5): a `.yaks/` directory holding one file per
//! yak at a stable path, `<id>.md` ([`task_path`]), with `---`-delimited YAML
//! frontmatter (its `status:` field is the yak's status) followed by a
//! markdown body, and the yak's attachments beside it in `<id>/`
//! ([`artifact_dir`]).
//!
//! The old layout (schema 3) kept each file in a `hairy/ shaving/ shorn/
//! dead/` subdirectory and implied the status from it. This yaks does not read
//! it: [`old_layout`] recognises such a farm so it can be refused (see
//! [`OLD_LAYOUT_FIX`]); yaks 0.0.16 is the last release that migrates one.
//! Schema 4 (flat, but the older comment-header and attachment-link shapes)
//! is migrated by this yaks: `yaks migrate` (see `crate::migrate`).
//!
//! A yak file is a [`crate::document::Document`] read through the typed view
//! [`Task`] (`Task::parse`, `Task::render`); the frontmatter is
//! [`crate::fields::Fields`], the one parser and writer every farm file uses.
//! This module finds the files and writes them atomically ([`write`]).

use crate::model::{Status, Task};
use anyhow::{Context, Result};
use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, TimeZone, Utc};
use std::fs;
use std::path::{Path, PathBuf};

/// A resolved farm: its `.yaks/` root, plus this repository's default herd
/// (`git config yaks.herd`), if set.
pub struct Discovered {
    pub root: PathBuf,
    /// `git config yaks.herd` of the repository discovery started in. Becomes
    /// this repo's default herd for `create`: below an explicit `--herd`,
    /// above the farm's config default.
    pub prefix: Option<String>,
}

/// Find the farm the CLI/TUI should operate on, from `start` (the cwd).
///
/// Every farm lives on a **farm branch** (an orphan branch holding only
/// `.yaks/`, checked out in its own worktree; yaks-73f4). Nothing in a code
/// checkout's tree is read (yaks-a99f):
///
/// 1. `$YAKS_DIR`, when set and non-empty, wins outright: a farm directory
///    (see [`discover_with`]).
/// 2. `git config yaks.farm <checkout>`: the farm is that OTHER repository's
///    farm branch (several repos sharing one farm).
/// 3. Otherwise the repository's own farm branch: the worktree of the
///    repository (its host, for a Delta clone) where it is checked out
///    ([`farm_branch_worktree`]).
///
/// Both settings are read from the host repository too, so a Delta clone sees
/// its human's configuration with no setup.
pub fn discover(start: &Path) -> Result<Discovered> {
    let env = std::env::var("YAKS_DIR").ok();
    if std::env::var_os(NO_BOOTSTRAP_ENV).is_some_and(|v| !v.is_empty()) {
        return discover_with(start, env.as_deref());
    }
    discover_bootstrapping(start, env.as_deref(), farm_home, |line| eprintln!("{line}"))
}

/// Set (non-empty) to make [`discover`] fail with the "no worktree" error
/// instead of creating the farm worktree (CI that should not touch the data
/// dir).
pub const NO_BOOTSTRAP_ENV: &str = "YAKS_NO_BOOTSTRAP";

/// [`discover_with`], except that a repository whose farm branch exists
/// (locally, or as `origin/<branch>` after a clone) but has no worktree gets
/// one at `home(checkout)` ([`crate::branchfarm::bootstrap`], yaks-a260),
/// reported through `say`, and discovery then runs again. Only the commands
/// that open the farm for the checkout they run in come here: the read-only
/// walks over OTHER checkouts ([`discover_with`]) never create anything.
pub fn discover_bootstrapping(
    start: &Path,
    yaks_dir: Option<&str>,
    home: impl FnOnce(&Path) -> PathBuf,
    say: impl FnOnce(&str),
) -> Result<Discovered> {
    let err = match discover_with(start, yaks_dir) {
        Err(e) => e,
        ok => return ok,
    };
    let Some(missing) = err.downcast_ref::<MissingFarmWorktree>() else {
        return Err(err);
    };
    let wt = crate::branchfarm::bootstrap(&missing.top, &missing.branch, home)?;
    say(&format!(
        "yaks: created the farm worktree for the branch `{}` at {}",
        missing.branch,
        wt.display()
    ));
    discover_with(start, yaks_dir)
}

/// A repository whose farm is the branch `branch` (it exists, locally or as
/// `origin/<branch>`) but that no worktree has checked out. `top` is the git
/// top-level where discovery stopped. [`discover_bootstrapping`] fixes it;
/// otherwise this is the error.
#[derive(Debug)]
pub struct MissingFarmWorktree {
    pub top: PathBuf,
    pub branch: String,
}

impl std::fmt::Display for MissingFarmWorktree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (top, branch) = (self.top.display(), &self.branch);
        write!(
            f,
            "this repository's farm is the branch `{branch}`, but no worktree has it checked out. \
             Create one (it holds only .yaks/): `git -C {top} worktree add <path> {branch}`, e.g. \
             `git -C {top} worktree add ../$(basename {top})-yaks {branch}`; or set YAKS_DIR to the farm"
        )
    }
}

impl std::error::Error for MissingFarmWorktree {}

/// [`discover`] with `$YAKS_DIR` passed in, so tests need not touch the process
/// environment. `yaks_dir` may name the `.yaks/` dir itself or a directory
/// containing one (`~/`-relative, or relative to `start`); an empty value
/// counts as unset, and a value that names no farm is an error rather than a
/// fall-through.
pub fn discover_with(start: &Path, yaks_dir: Option<&str>) -> Result<Discovered> {
    if let Some(v) = yaks_dir.filter(|v| !v.is_empty()) {
        return from_yaks_dir(start, v);
    }
    let Some(top) = git_line(start, &["rev-parse", "--show-toplevel"]).map(PathBuf::from) else {
        anyhow::bail!(
            "{} is not inside a git repository. A yaks farm lives on a branch of one: \
             run yaks from a checkout, or set YAKS_DIR to a farm",
            start.display()
        );
    };
    let prefix = repo_config(&top, "yaks.herd");
    let found = match farm_repo(&top)? {
        Some(other) => farm_branch_worktree(&other)?.with_context(|| {
            format!(
                "`git config yaks.farm` names {}, which has no farm branch. \
                 Run `yaks init` there first",
                other.display()
            )
        })?,
        None => farm_branch_worktree(&top)?.with_context(|| {
            format!(
                "no yaks farm for the repository at {top}. Start one with `yaks init`, \
                 share another repo's with `yaks init --farm <checkout>`, or set YAKS_DIR",
                top = top.display()
            )
        })?,
    };
    Ok(Discovered {
        root: found,
        prefix,
    })
}

/// A git config value for the repository containing `dir`: its host's
/// (a Delta clone sees its human's setting), else its own.
pub(crate) fn repo_config(dir: &Path, key: &str) -> Option<String> {
    // A host that is not another repository (no `alternates`) is the
    // checkout's own: one lookup there is the whole answer, and it also sees
    // a linked worktree's own config, which the host's git dir does not.
    match crate::gitrepo::host_dir(dir) {
        Some((g, true)) => git_line(&g, &["config", "--get", key])
            .or_else(|| git_line(dir, &["config", "--get", key])),
        _ => git_line(dir, &["config", "--get", key]),
    }
}

/// The git config key naming another repository whose farm this one uses.
pub const FARM_REPO_KEY: &str = "yaks.farm";

/// `git config yaks.farm` for the repository at `top`, resolved to that
/// other repository's top-level (`~/` expanded, relative to `top`). An error
/// when it names no git checkout.
pub(crate) fn farm_repo(top: &Path) -> Result<Option<PathBuf>> {
    let Some(value) = repo_config(top, FARM_REPO_KEY) else {
        return Ok(None);
    };
    let dir = expand_path(top, &value);
    let other = git_line(&dir, &["rev-parse", "--show-toplevel"])
        .map(PathBuf::from)
        .with_context(|| {
            format!(
                "`git config {FARM_REPO_KEY}` is {value}, which is not a git checkout. \
                 Fix it with `git config {FARM_REPO_KEY} <checkout>`, or remove it with \
                 `git config --unset {FARM_REPO_KEY}`"
            )
        })?;
    Ok(Some(other))
}

/// A stable 64-bit FNV-1a hash of `s`: the same on every run and platform
/// (what names a farm home).
pub fn stable_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The default name of the farm branch (yaks-73f4); `git config yaks.branch`
/// in the repository overrides it.
pub const FARM_BRANCH: &str = "yaks";

/// Where a farm branch's worktree lives by default, outside every checkout:
/// `$XDG_DATA_HOME/yaks/farms/<repo>-<8 hex>`, else
/// `$HOME/.local/share/yaks/farms/...` (on every platform, as the TUI's
/// views pick `$XDG_CONFIG_HOME`/`~/.config`), else
/// `%LOCALAPPDATA%\yaks\farms\...` when `HOME` is unset.
///
/// A repository with an `origin` remote is named by it ([`origin_identity`]):
/// `<repo>` is the URL's last segment and the hex a stable hash of the whole
/// normalized URL, so unrelated git dirs holding one repository (the human's
/// checkout and Delta's managed bare repo, yaks-35b5) agree on one home and
/// share its worktree ([`farm_worktree`]). Without one, `<repo>` is the
/// directory name of the repository's main checkout (its host's, from a Delta
/// clone) and the hex a stable hash of the host's canonical git dir
/// ([`crate::gitrepo::host`]). Either way every checkout of one repository on
/// a machine agrees and two repos with the same name do not collide.
pub fn farm_home(repo: &Path) -> PathBuf {
    farm_home_with(repo, |k| std::env::var(k).ok())
}

/// [`farm_home`] with the environment passed in, so tests need not touch the
/// process environment or the real data dir.
pub fn farm_home_with(repo: &Path, env: impl Fn(&str) -> Option<String>) -> PathBuf {
    let set = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = set("XDG_DATA_HOME")
        .or_else(|| set("HOME").map(|h| h.join(".local").join("share")))
        .or_else(|| set("LOCALAPPDATA"))
        .unwrap_or_else(std::env::temp_dir);
    let farms = base.join("yaks").join("farms");
    let named = |name: &str, key: &str| {
        let h = stable_hash(key);
        farms.join(format!("{name}-{}", &format!("{h:016x}")[..8]))
    };
    if let Some(id) = origin_identity(repo) {
        let name = id.rsplit(['/', ':']).next().unwrap_or("repo");
        return named(if name.is_empty() { "repo" } else { name }, &id);
    }
    let host = crate::gitrepo::host(repo);
    let git_dir = host.as_ref().map_or_else(
        || fs::canonicalize(repo).unwrap_or_else(|_| repo.to_path_buf()),
        |h| h.git_dir.clone(),
    );
    let checkout = host.as_ref().and_then(crate::gitrepo::host_checkout);
    let name = checkout
        .as_deref()
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .or_else(|| {
            // A bare host: `<name>.git`, or `<name>/.git`.
            let n = git_dir.file_name()?.to_string_lossy().into_owned();
            match n.strip_suffix(".git") {
                Some("") => Some(
                    git_dir
                        .parent()?
                        .file_name()?
                        .to_string_lossy()
                        .into_owned(),
                ),
                Some(s) => Some(s.to_string()),
                None => Some(n),
            }
        })
        .unwrap_or_else(|| "repo".to_string());
    named(&name, &git_dir.to_string_lossy())
}

/// The repository at `dir` named the same way from every git dir that holds
/// it: its `origin` URL (the host's, from a Delta clone), normalized by
/// [`normalize_remote_url`]. `None` without an `origin`.
pub(crate) fn origin_identity(dir: &Path) -> Option<String> {
    normalize_remote_url(&repo_config(dir, "remote.origin.url")?)
}

/// A remote URL reduced to `host/path`, whatever its spelling: no scheme, no
/// `user@`, no trailing `/` or `.git`, the host lowercased. The scp form
/// (`git@github.com:org/repo.git`) and `https://github.com/org/repo` both
/// give `github.com/org/repo`. A local path (`/src/repo/.git`,
/// `file:///src/repo`) is kept as a path, without its `.git`.
pub(crate) fn normalize_remote_url(url: &str) -> Option<String> {
    let url = url.trim();
    let (rest, scheme) = match url.split_once("://") {
        Some((s, r)) => (r, Some(s)),
        None => (url, None),
    };
    let local = scheme == Some("file")
        || (scheme.is_none() && (rest.starts_with(['/', '.', '~']) || !rest.contains(':')));
    let mut out = if local {
        rest.to_string()
    } else {
        // `[user@]host[:port]/path` (a URL) or `[user@]host:path` (scp).
        let (authority, path) = match scheme {
            Some(_) => rest.split_once('/').unwrap_or((rest, "")),
            None => rest.split_once(':').unwrap_or((rest, "")),
        };
        let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
        let host = host.split(':').next().unwrap_or(host);
        format!("{}/{}", host.to_lowercase(), path.trim_start_matches('/'))
    };
    loop {
        let before = out.len();
        out = out.trim_end_matches('/').to_string();
        if let Some(s) = out.strip_suffix(".git") {
            out = s.to_string();
        }
        if out.len() == before {
            break;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The worktree where `branch` is checked out for the repository containing
/// `dir`: one its host has registered ([`crate::gitrepo::worktree_of_branch`]),
/// else the one another git dir holding the same repository made at the
/// shared farm home ([`shared_farm_worktree`]). One worktree per repository on
/// a machine, so writes from the human's checkout and from Delta's clones meet
/// at once, with no `yaks sync` between them (yaks-35b5).
pub(crate) fn farm_worktree(dir: &Path, branch: &str) -> Option<PathBuf> {
    crate::gitrepo::worktree_of_branch(dir, branch)
        .filter(|w| w.is_dir())
        .or_else(|| shared_farm_worktree(dir, branch, &farm_home(dir)))
}

/// The farm root inside the farm branch's worktree `wt`: where the farm
/// lives on the branch, which is one of two layouts.
///
/// - **Root layout:** the branch root IS the farm root (`config.yaml`,
///   `schema`, `<herd>/yaks/` at the top, no `.yaks/` directory).
/// - **`.yaks/` layout:** the farm sits in a `.yaks/` directory (every farm
///   before the layout move; `yaks init` no longer writes it, yaks-cae0).
///
/// Decision (yaks-6ffd), made here and nowhere else: a `config.yaml` at the
/// worktree top means the root layout, and wins over a `.yaks/` directory
/// beside it (the migration may leave a stub `.yaks/schema` so old binaries
/// refuse instead of misreading); else a `.yaks/` directory means the old
/// layout; else a bare `schema` at the top (a hand-made root farm without a
/// config). `None` when the worktree holds no farm at all.
pub(crate) fn farm_root_in(wt: &Path) -> Option<PathBuf> {
    if wt.join("config.yaml").is_file() {
        return Some(wt.to_path_buf());
    }
    let nested = wt.join(".yaks");
    if nested.is_dir() {
        return Some(nested);
    }
    wt.join("schema").is_file().then(|| wt.to_path_buf())
}

/// `home`, when it is a worktree with `branch` checked out and a farm in it
/// ([`farm_root_in`]), belonging to a repository with the same
/// [`origin_identity`] as `dir`'s.
/// `None` for a repository without an `origin`: nothing names it across git
/// dirs.
pub(crate) fn shared_farm_worktree(dir: &Path, branch: &str, home: &Path) -> Option<PathBuf> {
    let id = origin_identity(dir)?;
    farm_root_in(home)?;
    let home = crate::gitrepo::canonical(home);
    let top = git_line(&home, &["rev-parse", "--show-toplevel"])?;
    let on_branch = git_line(&home, &["symbolic-ref", "--short", "-q", "HEAD"]);
    (crate::gitrepo::canonical(Path::new(&top)) == home
        && on_branch.as_deref() == Some(branch)
        && origin_identity(&home).as_deref() == Some(id.as_str()))
    .then_some(home)
}

fn git_line(dir: &Path, args: &[&str]) -> Option<String> {
    std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}

/// The farm branch name configured for the repository containing `dir`
/// (`git config yaks.branch`, read in the host repository so a Delta clone
/// sees its human's setting), else [`FARM_BRANCH`].
pub fn configured_farm_branch(dir: &Path) -> String {
    repo_config(dir, "yaks.branch").unwrap_or_else(|| FARM_BRANCH.to_string())
}

/// The farm root ([`farm_root_in`]) of the worktree of the repository
/// containing `dir` (its host, for a Delta clone) where the farm branch
/// ([`configured_farm_branch`]) is checked out. `Ok(None)` when the
/// repository has no such branch at all; an error naming the fix when the
/// branch exists (locally or as `origin/<branch>`) but no worktree has it
/// ([`MissingFarmWorktree`], which [`discover_bootstrapping`] fixes), or that
/// worktree holds no farm.
fn farm_branch_worktree(dir: &Path) -> Result<Option<PathBuf>> {
    let branch = configured_farm_branch(dir);
    // A registered worktree whose directory is gone (deleted by hand) is no
    // worktree: bootstrap prunes the record and adds a fresh one.
    if let Some(wt) = farm_worktree(dir, &branch) {
        let Some(root) = farm_root_in(&wt) else {
            anyhow::bail!(
                "the farm branch `{branch}` is checked out at {wt} but holds no farm there \
                 (no config.yaml, schema or .yaks/); restore it (`git -C {wt} checkout -- .`) \
                 or set YAKS_DIR to the farm",
                wt = wt.display()
            );
        };
        return Ok(Some(root));
    }
    let local = git_line(
        dir,
        &[
            "rev-parse",
            "--verify",
            "-q",
            &format!("refs/heads/{branch}"),
        ],
    );
    let remote = git_line(
        dir,
        &[
            "rev-parse",
            "--verify",
            "-q",
            &format!("refs/remotes/origin/{branch}"),
        ],
    );
    // A clone of a BARE host (a Delta cloud runner) may have no farm ref of
    // its own while the host has one; bootstrap then works in the host.
    let in_bare_host = || {
        crate::gitrepo::host(dir)
            .filter(|h| h.via_alternates && h.bare)
            .is_some_and(|h| {
                ["heads", "remotes/origin"].iter().any(|r| {
                    git_line(
                        &h.git_dir,
                        &["rev-parse", "--verify", "-q", &format!("refs/{r}/{branch}")],
                    )
                    .is_some()
                })
            })
    };
    if local.is_none() && remote.is_none() && !in_bare_host() {
        return Ok(None);
    }
    Err(MissingFarmWorktree {
        top: dir.to_path_buf(),
        branch,
    }
    .into())
}

/// The farm branch `root` is a dedicated worktree of, if any: the configured
/// farm branch, when `root`'s checkout has it as HEAD (yaks-73f4). `None` for
/// a farm reached only through `$YAKS_DIR`. `brief`, `commit` and source
/// links use this to know the farm is not where the code is.
pub fn farm_branch(root: &Path) -> Option<String> {
    farm_git(root).map(|g| g.branch)
}

/// What git says about a farm that is a farm branch's worktree (see
/// [`farm_git`]).
#[derive(Debug, Clone)]
pub(crate) struct FarmGit {
    /// The farm branch checked out in the worktree.
    pub branch: String,
    /// The worktree's top level (canonical): the root of every path git reports.
    pub top: PathBuf,
    /// The worktree's own git dir: where `HEAD`, `MERGE_HEAD` and the like live.
    pub git_dir: PathBuf,
    /// Where the farm root sits under [`top`](Self::top), as a repo-relative
    /// prefix: `""` when the branch root is the farm root, `".yaks/"` for the
    /// `.yaks/` layout. The one source of truth for turning a farm-relative
    /// path into a repository-relative one ([`FarmGit::repo_path`]).
    pub prefix: String,
}

impl FarmGit {
    /// The repository-relative path of `farm_rel`, a path relative to the
    /// farm root.
    pub fn repo_path(&self, farm_rel: &str) -> String {
        format!("{}{farm_rel}", self.prefix)
    }
}

/// The facts git gives about a worktree that never change under a running
/// process: its top level, its git dir and the configured farm branch. Found
/// once per root (three git calls) and kept, so a TUI save does not ask again
/// on every reload and write. Only a positive answer is kept. `HEAD` is not:
/// [`farm_git`] reads it from the file each time.
struct WorktreeFacts {
    top: PathBuf,
    git_dir: PathBuf,
    configured: String,
}

static WORKTREE_FACTS: std::sync::Mutex<Option<std::collections::HashMap<PathBuf, WorktreeFacts>>> =
    std::sync::Mutex::new(None);

/// Forget what [`farm_git`] kept: for a test that changes `yaks.branch`
/// under a running process.
#[cfg(test)]
pub(crate) fn forget_worktree_facts() {
    if let Ok(mut m) = WORKTREE_FACTS.lock() {
        *m = None;
    }
}

fn worktree_facts(dir: &Path) -> Option<(PathBuf, PathBuf, String)> {
    if let Some(f) = WORKTREE_FACTS
        .lock()
        .ok()?
        .as_ref()
        .and_then(|m| m.get(dir))
    {
        return Some((f.top.clone(), f.git_dir.clone(), f.configured.clone()));
    }
    // One call for both paths, absolute whatever the cwd, so a linked
    // worktree's `.git` file needs no reading.
    let out = git_line(
        dir,
        &[
            "rev-parse",
            "--path-format=absolute",
            "--show-toplevel",
            "--git-dir",
        ],
    )?;
    let mut lines = out.lines();
    let top = PathBuf::from(lines.next()?);
    let git_dir = PathBuf::from(lines.next()?);
    let configured = configured_farm_branch(dir);
    let facts = (top.clone(), git_dir.clone(), configured.clone());
    WORKTREE_FACTS
        .lock()
        .ok()?
        .get_or_insert_with(Default::default)
        .insert(
            dir.to_path_buf(),
            WorktreeFacts {
                top,
                git_dir,
                configured,
            },
        );
    Some(facts)
}

/// The farm branch `root` is a dedicated worktree of ([`farm_branch`]) with
/// the git facts a per-change commit needs, or `None`. The checked-out branch
/// is read from the worktree's `HEAD` file on every call, so a farm moved to
/// another branch under a running TUI stops being a farm at once.
pub(crate) fn farm_git(root: &Path) -> Option<FarmGit> {
    // Git runs in the farm root itself: its top level is the root (the root
    // layout) or the root's parent (the `.yaks/` layout).
    let (top, git_dir, configured) = worktree_facts(root)?;
    // A `HEAD` file that is not a plain branch ref (a detached HEAD; the
    // reftable format's placeholder) is for git to say.
    let branch = match fs::read_to_string(git_dir.join("HEAD"))
        .ok()
        .and_then(|h| h.trim().strip_prefix("ref: refs/heads/").map(String::from))
        .filter(|b| b != ".invalid")
    {
        Some(b) => b,
        None => git_line(root, &["symbolic-ref", "--short", "-q", "HEAD"])?,
    };
    let canon = |p: &Path| p.canonicalize().ok();
    let prefix = if canon(&top) == canon(root) {
        String::new()
    } else if canon(&top) == root.parent().and_then(canon) {
        format!("{}/", root.file_name()?.to_string_lossy())
    } else {
        return None;
    };
    (branch == configured).then_some(FarmGit {
        branch,
        top,
        git_dir,
        prefix,
    })
}

/// Resolve `$YAKS_DIR`: a farm dir, or a directory containing `.yaks`.
fn from_yaks_dir(start: &Path, value: &str) -> Result<Discovered> {
    let target = expand_path(start, value);
    if let Some(parent) = schema_stub_parent(&target) {
        anyhow::bail!(
            "YAKS_DIR={value} is not a farm root: it holds only a schema stub kept for \
             older yaks, and its number says nothing about the farm. The farm is {}: \
             set YAKS_DIR to that, or unset it (`yaks path` prints what discovery finds)",
            parent.display()
        );
    }
    let root = resolve_farm_root(&target)
        .with_context(|| format!("YAKS_DIR={value} is not a .yaks/ farm"))?;
    Ok(Discovered { root, prefix: None })
}

/// The farm root `dir` is the stub of: `dir` holds a `schema` file and nothing
/// else but a `README.md` (what `yaks migrate` leaves at `<root>/.yaks/` for an
/// older yaks, [`crate::migrate`]), no `config.yaml`, no herd or `doks/`
/// directories, and its parent holds a `schema` file. `None` for anything
/// else, so the schema check never sees a stub as a farm.
fn schema_stub_parent(dir: &Path) -> Option<PathBuf> {
    if !dir.join("schema").is_file() || dir.join("config.yaml").exists() {
        return None;
    }
    let only_stub_files = fs::read_dir(dir).ok()?.all(|e| {
        e.is_ok_and(|e| {
            e.file_type().is_ok_and(|t| t.is_file())
                && matches!(
                    e.file_name().to_str(),
                    Some("schema" | "README.md" | ".lock")
                )
        })
    });
    if !only_stub_files {
        return None;
    }
    let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let parent = dir.parent()?;
    parent
        .join("schema")
        .is_file()
        .then(|| parent.to_path_buf())
}

/// Expand `~/…` and anchor a relative `path` at `base`.
pub(crate) fn expand_path(base: &Path, path: &str) -> PathBuf {
    let expanded = match path.strip_prefix("~/") {
        Some(rest) => match std::env::var("HOME") {
            Ok(home) if !home.is_empty() => PathBuf::from(home).join(rest),
            _ => PathBuf::from(path),
        },
        None => PathBuf::from(path),
    };
    if expanded.is_absolute() {
        expanded
    } else {
        base.join(expanded)
    }
}

/// Accept the `.yaks/` dir itself or a directory containing one.
pub(crate) fn resolve_farm_root(dir: &Path) -> Result<PathBuf> {
    let is_farm =
        |d: &Path| d.join("config.yaml").is_file() || d.join("schema").is_file() || old_layout(d);
    if is_farm(dir) {
        return Ok(dir.to_path_buf());
    }
    let nested = dir.join(".yaks");
    if is_farm(&nested) {
        return Ok(nested);
    }
    anyhow::bail!("{} is not a .yaks/ farm", dir.display())
}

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

/// Persistence: a task's file written to a temp file and renamed into place.
/// The text is [`Task::render`].
pub mod write {
    use super::*;

    /// Write a task to its one path, `root/<herd>/yaks/<id>.md` ([`task_path`]),
    /// atomically (temp + rename).
    pub fn save(root: &Path, t: &Task) -> Result<PathBuf> {
        let path = task_path(root, &t.id);
        let dir = path.parent().unwrap_or(root);
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        atomic_write(&path, &t.render())?;
        Ok(path)
    }

    pub fn atomic_write(path: &Path, text: &str) -> Result<()> {
        let dir = path.parent().context("path has no parent directory")?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .context("path has no file name")?;
        let tmp = dir.join(format!(".{}.{}.tmp", name, std::process::id()));
        fs::write(&tmp, text).with_context(|| format!("writing {}", tmp.display()))?;
        fs::rename(&tmp, path).with_context(|| format!("renaming into {}", path.display()))?;
        Ok(())
    }
}

/// Per-herd config overrides within a farm. A field left `None`/empty inherits
/// the farm-global value (a single-level global -> herd cascade).
#[derive(Clone, Default)]
pub struct HerdConfig {
    pub default_type: Option<String>,
    pub default_priority: Option<u8>,
    /// Verify commands for this herd, keyed by label (plus `default`); cascades
    /// over the global `verify` map per lookup key.
    pub verify: std::collections::HashMap<String, String>,
}

/// Config read from `.yaks/config.yaml` (only the keys we use).
#[derive(Clone)]
pub struct Config {
    pub prefix: String,
    /// True only when `config.yaml` actually names a default herd (`herd:` or
    /// the legacy `prefix:`). `prefix` alone can't say: it holds the built-in
    /// "yak" when config is silent, which is indistinguishable from an explicit
    /// `herd: yak`. `create` needs the difference (yaks-b47b).
    pub prefix_declared: bool,
    pub default_type: String,
    pub default_priority: u8,
    /// When true, embedded editors use vim keybindings; otherwise emacs.
    pub vim_mode: bool,
    /// When true (the default), the TUI draws the images of a top-level
    /// body paragraph in place under it (yaks-0bf0, yaks-0370); false keeps it a `🖼 alt` link row.
    /// For a terminal whose image protocol misbehaves.
    pub inline_images: bool,
    /// Optional default verification commands, keyed by label (plus a `default`
    /// key). A yak with no explicit `verify:` field resolves its command here by
    /// label. The project's levers, named once (see `resolve_verify`).
    pub verify: std::collections::HashMap<String, String>,
    /// Declared herds (id prefixes) within this farm and their overrides. Keys
    /// are the *known-herd set* used by the UI pickers; each value overrides the
    /// farm globals for yaks in that herd. Empty means a single implicit herd
    /// equal to `prefix` (back-compat).
    pub herds: std::collections::HashMap<String, HerdConfig>,
    /// How often the TUI syncs the farm in the background (`sync_interval:`);
    /// `None` when switched off (`0` / `off`). Farm-wide: not per herd.
    pub sync_interval: Option<std::time::Duration>,
    /// The oldest yaks this farm asks for (`min_version:`, e.g. `0.0.31`); an
    /// older binary warns on every command and in the TUI, but still runs
    /// ([`min_version_notice`]). Set before a schema bump, so every machine
    /// upgrades before `yaks migrate` makes old binaries refuse the farm.
    pub min_version: Option<String>,
    /// The farm's time zone as `timezone:` names it (an IANA name, yaks-ac6a).
    /// Farm-wide: not per herd. Read it through [`Config::zone`].
    pub timezone: Option<String>,
}

/// The TUI's background sync interval when `config.yaml` is silent.
pub const DEFAULT_SYNC_INTERVAL: std::time::Duration = std::time::Duration::from_secs(300);

/// Parse a `sync_interval:` value: seconds (`90`) or a number with a unit
/// (`30s`, `5m`, `2h`). `0` and `off` (or `false`, which is what YAML makes of
/// an unquoted `off`) switch it off: `Some(None)`. `None` for anything else, so
/// a typo keeps the default rather than silently turning syncing off.
pub fn parse_sync_interval(s: &str) -> Option<Option<std::time::Duration>> {
    let s = s.trim().to_ascii_lowercase();
    if matches!(s.as_str(), "off" | "false") {
        return Some(None);
    }
    let (digits, unit) = match s.char_indices().find(|(_, c)| !c.is_ascii_digit()) {
        Some((i, _)) => s.split_at(i),
        None => (s.as_str(), "s"),
    };
    let n: u64 = digits.parse().ok()?;
    let secs = n.checked_mul(match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        _ => return None,
    })?;
    Some((secs > 0).then(|| std::time::Duration::from_secs(secs)))
}

impl Config {
    /// The known-herd set: the declared `herds` keys (sorted), or just `prefix`
    /// when none are declared. Powers the create/TUI herd picker (consumed by
    /// yaks-3290).
    #[allow(dead_code)]
    pub fn known_herds(&self) -> Vec<String> {
        if self.herds.is_empty() {
            return vec![self.prefix.clone()];
        }
        let mut v: Vec<String> = self.herds.keys().cloned().collect();
        v.sort();
        v
    }

    /// The farm's clock for calendar dates: `timezone:`, else the machine's
    /// zone. A name the tz database does not know also falls back to the
    /// machine's zone; [`Config::timezone_problem`] says so.
    pub fn zone(&self) -> crate::zone::Zone {
        self.timezone
            .as_deref()
            .and_then(crate::zone::Zone::parse)
            .unwrap_or_default()
    }

    /// Why `timezone:` is not in force, when it names a zone the tz database
    /// does not know (the farm then keeps the machine's zone).
    pub fn timezone_problem(&self) -> Option<String> {
        let name = self.timezone.as_deref()?;
        crate::zone::Zone::parse(name).is_none().then(|| {
            format!(
                "timezone: {name:?} in config.yaml is not an IANA zone name (like America/New_York); using this machine's zone"
            )
        })
    }

    /// Default type for a new yak in `herd`: the herd override, else the global.
    pub fn default_type_for(&self, herd: &str) -> String {
        self.herds
            .get(herd)
            .and_then(|h| h.default_type.clone())
            .unwrap_or_else(|| self.default_type.clone())
    }

    /// Default priority for a new yak in `herd`: the herd override, else global.
    pub fn default_priority_for(&self, herd: &str) -> u8 {
        self.herds
            .get(herd)
            .and_then(|h| h.default_priority)
            .unwrap_or(self.default_priority)
    }

    /// Resolve a default verify command for a yak's labels, cascading each
    /// lookup key herd -> global: the first of `labels` with an entry (label
    /// order), else the `default` entry, else none. `herd` is the yak's herd
    /// (its id prefix); pass `None` to consult only the globals. The yak's own
    /// explicit `verify:` field always wins over this.
    pub fn resolve_verify(&self, tags: &[String], herd: Option<&str>) -> Option<String> {
        let hc = herd.and_then(|h| self.herds.get(h));
        let get = |k: &str| {
            hc.and_then(|h| h.verify.get(k))
                .or_else(|| self.verify.get(k))
                .cloned()
        };
        tags.iter().find_map(|l| get(l)).or_else(|| get("default"))
    }
}

/// Read `.yaks/config.yaml`; missing file/keys fall back to the built-in
/// defaults (prefix "yak", type "task", priority 3).
pub fn read_config(root: &Path) -> Config {
    let mut c = Config {
        prefix: "yak".to_string(),
        prefix_declared: false,
        default_type: "task".to_string(),
        default_priority: 3,
        vim_mode: true,
        inline_images: true,
        verify: std::collections::HashMap::new(),
        herds: std::collections::HashMap::new(),
        sync_interval: Some(DEFAULT_SYNC_INTERVAL),
        min_version: None,
        timezone: None,
    };
    if let Ok(text) = fs::read_to_string(root.join("config.yaml")) {
        // A tiny indent-aware pass over the small YAML subset we emit: top-level
        // scalars, a nested `verify:` map, and a `herds:` map of per-herd blocks
        // (each with its own scalars + `verify:`). Canonical nesting is 2 spaces
        // per level: herd name at 2, herd fields at 4, herd verify labels at 6.
        #[derive(PartialEq)]
        enum Sec {
            Top,
            GlobalVerify,
            Herds,
        }
        let mut sec = Sec::Top;
        let mut cur_herd: Option<String> = None;
        let mut herd_verify = false;
        for line in text.lines() {
            let bare = line.trim();
            // Skip blanks and comments anywhere. Comments have no `:` (or a
            // stray one inside prose), so without this they'd fall through to
            // the no-colon `else` below and reset an open block — silently
            // dropping every `verify:`/`herds:` entry after an inline comment
            // (yaks-451d).
            if bare.is_empty() || bare.starts_with('#') {
                continue;
            }
            let indent = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
            let Some((k, v)) = line.split_once(':') else {
                sec = Sec::Top;
                herd_verify = false;
                cur_herd = None;
                continue;
            };
            let key = k.trim().to_string();
            let val = crate::fields::scalar_text(v);

            if sec == Sec::GlobalVerify && indent > 0 {
                if !val.is_empty() {
                    c.verify.insert(key, val);
                }
                continue;
            }
            if sec == Sec::Herds && indent > 0 {
                if indent <= 2 {
                    // A new herd entry; its scalars/verify follow, indented more.
                    herd_verify = false;
                    cur_herd = Some(key.clone());
                    c.herds.entry(key).or_default();
                } else if let Some(h) = cur_herd.clone() {
                    let hc = c.herds.entry(h).or_default();
                    if herd_verify && indent >= 6 {
                        if !val.is_empty() {
                            hc.verify.insert(key, val);
                        }
                    } else {
                        match key.as_str() {
                            "default_type" if !val.is_empty() => {
                                hc.default_type = Some(val);
                                herd_verify = false;
                            }
                            "default_priority" => {
                                if let Ok(n) = val.parse() {
                                    hc.default_priority = Some(n);
                                }
                                herd_verify = false;
                            }
                            "verify" if val.is_empty() => herd_verify = true,
                            _ => herd_verify = false,
                        }
                    }
                }
                continue;
            }

            // A top-level key ends any open block.
            sec = Sec::Top;
            herd_verify = false;
            cur_herd = None;
            match key.as_str() {
                // `herd:` is the current name for the default id prefix;
                // `prefix:` is the legacy alias kept for on-disk farms.
                "herd" | "prefix" if !val.is_empty() => {
                    c.prefix = val;
                    c.prefix_declared = true;
                }
                "default_type" if !val.is_empty() => c.default_type = val,
                "default_priority" => {
                    if let Ok(n) = val.parse() {
                        c.default_priority = n;
                    }
                }
                "vim_mode" => c.vim_mode = matches!(val.as_str(), "true" | "True" | "yes" | "1"),
                "inline_images" => {
                    c.inline_images = matches!(val.as_str(), "true" | "True" | "yes" | "1")
                }
                "sync_interval" => {
                    if let Some(i) = parse_sync_interval(&val) {
                        c.sync_interval = i;
                    }
                }
                "timezone" if !val.is_empty() => c.timezone = Some(val),
                "min_version" if !val.is_empty() => {
                    c.min_version = Some(val.trim_start_matches('v').to_string())
                }
                "verify" if val.is_empty() => sec = Sec::GlobalVerify,
                "herds" if val.is_empty() => sec = Sec::Herds,
                _ => {}
            }
        }
    }
    c
}

/// Rewrite the farm's default-herd line of `config.yaml` to `new`, leaving
/// every other line untouched (appending a `herd:` line if none exists, and
/// creating the file if missing). Used by the herd-rename migration so the
/// config and the on-disk ids agree afterwards. Matches both the current
/// `herd:` key and the legacy `prefix:` alias, and always writes `herd:` — so
/// a migration also upgrades a legacy `prefix:` line in place.
pub fn set_config_prefix(root: &Path, new: &str) -> Result<()> {
    let path = root.join("config.yaml");
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    let mut replaced = false;
    for line in existing.lines() {
        let is_herd = line
            .split_once(':')
            .map(|(k, _)| matches!(k.trim(), "herd" | "prefix"))
            .unwrap_or(false);
        if is_herd {
            lines.push(format!("herd: {new}"));
            replaced = true;
        } else {
            lines.push(line.to_string());
        }
    }
    if !replaced {
        lines.push(format!("herd: {new}"));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    fs::write(&path, out).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// Declare `new_herds` in `config.yaml`'s `herds:` map, so merged-in herds join
/// the *known-herd set* the UI pickers offer (yaks-095a). Returns the herds
/// actually added (sorted); already-declared ones are skipped, so this is
/// idempotent.
///
/// Only ever **adds** bare `  <herd>:` entries — existing entries, their
/// per-herd overrides, comments, and key order are left byte-for-byte alone. If
/// the farm has no `herds:` block yet it is appended, seeded with the farm's
/// *current* known herds as well: materializing the block makes it
/// authoritative, so omitting them would drop the destination's own herds from
/// the picker.
pub fn declare_herds(root: &Path, new_herds: &[String]) -> Result<Vec<String>> {
    let cfg = read_config(root);
    // Skip herds already declared, and de-duplicate the request.
    let mut adding: Vec<String> = Vec::new();
    for h in new_herds {
        if !cfg.herds.contains_key(h) && !adding.contains(h) {
            adding.push(h.clone());
        }
    }
    if adding.is_empty() {
        return Ok(Vec::new());
    }
    adding.sort();

    let path = root.join("config.yaml");
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let had_block = !cfg.herds.is_empty();
    let mut out: Vec<String> = Vec::new();

    if had_block {
        // Insert after the last line of the existing `herds:` block, so the new
        // entries land inside it rather than after an unrelated trailing key.
        let lines: Vec<&str> = existing.lines().collect();
        let start = lines.iter().position(|l| {
            l.split_once(':')
                .is_some_and(|(k, v)| k.trim() == "herds" && v.trim().is_empty())
        });
        // The block ends at the first later non-blank, non-comment line that
        // isn't indented (a new top-level key).
        let end = start.map(|s| {
            lines
                .iter()
                .enumerate()
                .skip(s + 1)
                .find(|(_, l)| {
                    let t = l.trim();
                    !t.is_empty()
                        && !t.starts_with('#')
                        && !l.starts_with(' ')
                        && !l.starts_with('\t')
                })
                .map(|(i, _)| i)
                .unwrap_or(lines.len())
        });
        match end {
            Some(e) => {
                out.extend(lines[..e].iter().map(|s| s.to_string()));
                out.extend(adding.iter().map(|h| format!("  {h}:")));
                out.extend(lines[e..].iter().map(|s| s.to_string()));
            }
            // `herds` parsed non-empty but no block line found (shouldn't
            // happen); fall back to appending a fresh block.
            None => {
                out.extend(lines.iter().map(|s| s.to_string()));
                out.push("herds:".to_string());
                out.extend(adding.iter().map(|h| format!("  {h}:")));
            }
        }
    } else {
        out.extend(existing.lines().map(|s| s.to_string()));
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push("herds:".to_string());
        // Seed with the farm's current known herds (its configured default
        // herd + any prefix already present on disk) so materializing the block
        // doesn't shrink the known-herd set.
        let mut all: Vec<String> = adding.clone();
        for h in cfg.known_herds() {
            if !all.contains(&h) {
                all.push(h);
            }
        }
        for id in all_ids(root) {
            if let Some((p, _)) = id.split_once('-') {
                if !all.iter().any(|h| h == p) {
                    all.push(p.to_string());
                }
            }
        }
        all.sort();
        out.extend(all.iter().map(|h| format!("  {h}:")));
    }

    let mut text = out.join("\n");
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    Ok(adding)
}

/// The values [`init`] seeds a new farm's `config.yaml` with. The `Default`
/// impl mirrors the built-in fallbacks in [`read_config`] (prefix "yak",
/// type "task", priority 3, vim keybindings).
pub struct InitConfig {
    pub prefix: String,
    pub default_type: String,
    pub default_priority: u8,
    pub vim_mode: bool,
}

impl Default for InitConfig {
    fn default() -> Self {
        InitConfig {
            prefix: "yak".to_string(),
            default_type: "task".to_string(),
            default_priority: 3,
            vim_mode: true,
        }
    }
}

/// Result of [`init`].
pub enum InitOutcome {
    /// A fresh farm was written at the root.
    Created,
    /// A farm already existed at the root; nothing was written.
    AlreadyExists,
}

/// Create a fresh farm at `root` (a `.yaks/` directory, or a branch root):
/// a `config.yaml` seeded from `cfg` and the `schema` marker for this build.
/// Yak files go directly in `root` as they are created. Refuses to touch an
/// existing farm: the caller gets [`InitOutcome::AlreadyExists`] and nothing
/// is written. A farm exists when `config.yaml` or `schema` does, or when
/// `root` is a `.yaks/` directory that already exists (whatever it holds). A
/// branch root always exists, so the markers are what count there.
pub fn init(root: &Path, cfg: &InitConfig) -> Result<InitOutcome> {
    let legacy_dir = root.file_name().is_some_and(|n| n == ".yaks") && root.exists();
    if legacy_dir || root.join("config.yaml").exists() || root.join("schema").exists() {
        return Ok(InitOutcome::AlreadyExists);
    }
    fs::create_dir_all(root).with_context(|| format!("creating {}", root.display()))?;
    let config = format!(
        "herd: {}\ndefault_type: {}\ndefault_priority: {}\nvim_mode: {}\n",
        cfg.prefix, cfg.default_type, cfg.default_priority, cfg.vim_mode,
    );
    let config_path = root.join("config.yaml");
    fs::write(&config_path, config)
        .with_context(|| format!("writing {}", config_path.display()))?;
    let schema_path = root.join("schema");
    fs::write(&schema_path, format!("{SCHEMA}\n"))
        .with_context(|| format!("writing {}", schema_path.display()))?;
    ensure_lock_ignored(root)?;
    Ok(InitOutcome::Created)
}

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

/// Name of the farm-wide lock file inside `.yaks/` (see [`lock`]).
const LOCK_FILE: &str = ".lock";

/// Held while a read-modify-write runs; releases the farm lock on drop.
#[must_use = "the lock is released as soon as the guard is dropped"]
pub struct FarmLock {
    _file: fs::File,
    /// The farm's dirty files when the lock was taken; on release, what
    /// changed since is committed (per-change commits, yaks-a838).
    snap: Option<crate::autocommit::Snapshot>,
}

impl Drop for FarmLock {
    /// Commit the operation's change while the lock is still held (the
    /// file is closed, releasing it, only after this runs).
    fn drop(&mut self) {
        if let Some(s) = self.snap.take() {
            crate::autocommit::finish(s);
        }
    }
}

/// Take the farm-wide exclusive lock, blocking until it is free. Every
/// mutation (load -> edit -> save) holds it for its whole duration, so two
/// processes can no longer read the same version of a yak and have one's edit
/// silently overwrite the other's. Writes stay atomic (temp + rename) either
/// way; the lock only orders whole operations. Readers never take it.
///
/// The lock is an OS advisory lock (`flock` / `LockFileEx`) on `.yaks/.lock`,
/// released by the OS if the process dies. It is not re-entrant: a process
/// that locks twice deadlocks itself, so take it once per outermost operation.
pub fn lock(root: &Path) -> Result<FarmLock> {
    let mut l = lock_uncommitted(root)?;
    // Checked under the lock, per write: a long-lived process (the TUI) opened
    // the farm before a pull could bring in a newer schema (yaks-9786).
    if let Some(why) = newer_schema_refusal(root) {
        anyhow::bail!(why);
    }
    l.snap = crate::autocommit::snapshot(root);
    // Under the lock, so concurrent first writers can't interleave the
    // append; after the snapshot, so a new `.gitignore` line is committed
    // with this operation.
    ensure_lock_ignored(root)?;
    Ok(l)
}

/// [`lock`] without the per-change commit: for operations that move the farm
/// branch themselves (`yaks sync`, `yaks commit`).
pub fn lock_uncommitted(root: &Path) -> Result<FarmLock> {
    let path = root.join(LOCK_FILE);
    let file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&path)
        .with_context(|| format!("opening {}", path.display()))?;
    file.lock()
        .with_context(|| format!("locking {}", path.display()))?;
    Ok(FarmLock {
        _file: file,
        snap: None,
    })
}

/// The lock `yaks commit` holds while it reads the farm's changes and stages
/// them, so a writer's per-change commit cannot land in between and leave
/// `git commit` nothing to take (yaks-879e). Only a farm branch commits per
/// change, so only there is there anything to wait for; any other farm is
/// not locked, as taking the lock would leave an untracked `.lock` in a tree
/// whose `.gitignore` never named it.
pub fn lock_for_commit(root: &Path) -> Result<Option<FarmLock>> {
    farm_git(root).map(|_| lock_uncommitted(root)).transpose()
}

/// Make sure `.yaks/.gitignore` ignores the lock file, so a committed farm
/// never shows or commits it. Creates the file if missing, appends the line if
/// the file exists without it, and never rewrites anything else in it.
fn ensure_lock_ignored(root: &Path) -> Result<()> {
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

/// Result of a status move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveOutcome {
    Moved,
    AlreadyThere,
    NotFound,
}

/// Locate a task's file by id, with its status: the flat `<root>/<id>.md`
/// (status read from its frontmatter).
pub fn find_task_file(root: &Path, id: &str) -> Option<(Status, PathBuf)> {
    let p = task_path(root, id);
    if !p.is_file() {
        return None;
    }
    let status = fs::read_to_string(&p)
        .ok()
        .and_then(|text| Task::parse(&text))
        .map_or(Status::Hairy, |t| t.status);
    Some((status, p))
}

/// Move a task to `dest`: set its `status:` field and rewrite it in place
/// with a bumped `updated`; the file does not move. A no-op when the task is
/// already at `dest`.
///
/// Every real move also appends a transition entry to the body, in the note
/// shape (`▸ <ts> [<actor>]` or `#### <ts>`) + `moved: <from> -> <to>` (see
/// [`transition_text`]), so the file alone says who moved the yak and when;
/// `actor` is resolved by the caller (see `actor::resolve`). The caller holds
/// the farm lock.
pub fn move_task(root: &Path, id: &str, dest: Status, actor: Option<&str>) -> Result<MoveOutcome> {
    move_task_with(root, id, dest, actor, &[])
}

/// [`move_task`], with `extra` metadata on its entry after `kind`/`from`/`to`
/// (`child: <id>` on a parent that `shave` moved for its child, yaks-cfa6).
pub fn move_task_with(
    root: &Path,
    id: &str,
    dest: Status,
    actor: Option<&str>,
    extra: &[(&str, &str)],
) -> Result<MoveOutcome> {
    let Some((status, path)) = find_task_file(root, id) else {
        return Ok(MoveOutcome::NotFound);
    };
    if status == dest {
        return Ok(MoveOutcome::AlreadyThere);
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut task =
        Task::parse(&text).with_context(|| format!("parsing {} before move", path.display()))?;
    let now = now_iso();
    // The harness's thread id, when there is one, ties the move to the thread
    // that made it, whatever name it used (yaks-5d1c).
    let thread = crate::actor::harness_thread();
    let mut meta = vec![
        ("kind", "move"),
        ("from", status.as_str()),
        ("to", dest.as_str()),
    ];
    meta.extend_from_slice(extra);
    if let Some(t) = thread.as_deref() {
        meta.push(("thread", t));
    }
    task.body = append_note_meta_in(
        NoteShape::of_farm(root),
        &task.body,
        &now,
        actor,
        &meta,
        &transition_text(status, dest),
    );
    task.status = dest;
    write::save(root, &task)?;
    Ok(MoveOutcome::Moved)
}

/// The text of a transition entry: `moved: <from> -> <to>`, one line that
/// tells a status move from a free-form note in `yaks log` and the detail view.
pub fn transition_text(from: Status, to: Status) -> String {
    format!("moved: {} -> {}", from.as_str(), to.as_str())
}

/// True iff `text` is exactly a transition entry (`moved: <status> -> <status>`),
/// as written by [`transition_text`]. Strict doctor uses it so that the move
/// into `shorn` does not count as the evidence note that shearing requires.
pub fn is_transition_text(text: &str) -> bool {
    let Some((from, to)) = text
        .strip_prefix("moved: ")
        .and_then(|r| r.split_once(" -> "))
    else {
        return false;
    };
    let status = |s: &str| matches!(s, "hairy" | "shaving" | "shorn" | "dead");
    status(from) && status(to)
}

/// The `needs` metadata value of an `answer` note that leaves the yak with no
/// `needs` (`answer --done`, or a yak that had none).
pub const NEEDS_NONE: &str = "none";

/// Prefix of the first line of an `ask` note: `asked: needs <who>`. It marks
/// which note raised the question, so the reply detection can tell the asker's
/// own note from a later one by someone else. The question (if any) follows
/// after a blank line.
const ASK_PREFIX: &str = "asked: needs ";

/// The text `ask` records: the marker line, then the question if there is one.
pub fn ask_text(needs: &str, question: Option<&str>) -> String {
    match question {
        Some(q) => format!("{ASK_PREFIX}{needs}\n\n{q}"),
        None => format!("{ASK_PREFIX}{needs}"),
    }
}

/// True iff `text` is an `ask` note written by [`ask_text`].
pub fn is_ask_text(text: &str) -> bool {
    text.lines()
        .next()
        .is_some_and(|l| l.starts_with(ASK_PREFIX))
}

/// Prefix of the first line of a `request` note: `requested: needs agent`. It
/// marks a hand-off to an agent that no question preceded, so the inbox can
/// tell a request from an answer. The request text (if any) follows after a
/// blank line.
const REQUEST_LINE: &str = "requested: needs agent";

/// The text `request` records: the marker line, then the request if there is one.
pub fn request_text(request: Option<&str>) -> String {
    match request {
        Some(r) => format!("{REQUEST_LINE}\n\n{r}"),
        None => REQUEST_LINE.to_string(),
    }
}

/// A canned request (`request --kind`, `bulk --request`): a chore whose whole
/// instruction is written into the request note, so the agent reading the
/// inbox needs no skill to know what to do. The texts live only here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum RequestKind {
    /// Reshape the body so it renders as CommonMark and scans easily,
    /// keeping what it says.
    Tidy,
    /// Append one summary note.
    Summarize,
}

impl RequestKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RequestKind::Tidy => "tidy",
            RequestKind::Summarize => "summarize",
        }
    }

    /// The instruction recorded for yak `id`. Its first line names the kind,
    /// so a human scanning the yak or the inbox sees which chore it is.
    pub fn instruction(self, id: &str) -> String {
        match self {
            RequestKind::Tidy => format!(
                "Tidy request: reshape this yak's description and every note so each renders as intended under CommonMark and scans easily, keeping what it says.\n\n\
                 Put a blank line between blocks and make run-on facts a list. \
                 Add missing code formatting: fence commands, code and pasted output as a block with a language (```` ```sh ````), and put inline commands, paths, flags, ids and symbols in backticks. \
                 Where a paragraph enumerates inline (`(1) ... (2) ...`, or `X, or Y, or Z` strung across clauses) or packs several separate points, split it into a lead-in and a list. \
                 Change only the connecting words that needs (a colon, a dropped `and`/`or`, a capital): never a fact, a name, a note header (`#### <ts>` and the italic line under it, or `▸ <ts> [actor]` in an older farm) or the frontmatter. \
                 Edit the file at `yaks path {id}` directly: `update --description` replaces the whole body, notes included. \
                 Then `yaks pickup {id} --drop-request`, which removes this request note, so no new note is left behind."
            ),
            RequestKind::Summarize => format!(
                "Summarize request: append one note summarizing this yak: its current state, the decisions made, and what is left.\n\n\
                 Change nothing else. \
                 Add it with `yaks update {id} --note -`, then `yaks pickup {id} --drop-request`, which removes this request note."
            ),
        }
    }
}

/// The request a `request` records under its marker line: the kind's
/// instruction (if any), then the extra note (if any) after a blank line.
/// `None` when both are absent.
pub fn compose_request(id: &str, kind: Option<RequestKind>, extra: Option<&str>) -> Option<String> {
    match (kind.map(|k| k.instruction(id)), extra) {
        (Some(k), Some(e)) => Some(format!("{k}\n\n{e}")),
        (Some(k), None) => Some(k),
        (None, e) => e.map(str::to_string),
    }
}

/// True iff `text` is a `request` note written by [`request_text`].
pub fn is_request_text(text: &str) -> bool {
    text.lines().next() == Some(REQUEST_LINE)
}

/// Why a yak is awaiting an agent (`needs: agent`). Derived, never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentWhy {
    /// A human answered a question (`answer`).
    Answered,
    /// A human handed the yak over with no prior question (`request`).
    Requested,
}

impl AgentWhy {
    pub fn as_str(self) -> &'static str {
        match self {
            AgentWhy::Answered => "answered",
            AgentWhy::Requested => "requested",
        }
    }
}

/// Derived, never stored: why a `needs: agent` yak awaits an agent. The
/// latest `ask`/`request` marker note decides: a `request` marker means
/// `Requested`; anything else (an ask then an answer, or a hand-set value with
/// no marker) is `Answered`. `None` for a yak not awaiting an agent.
pub fn agent_why(task: &Task) -> Option<AgentWhy> {
    if !task.awaiting_agent() {
        return None;
    }
    let notes = parse_notes(&task.body);
    let latest = notes
        .iter()
        .rfind(|n| is_ask_text(&n.text) || is_request_text(&n.text));
    Some(match latest {
        Some(n) if is_request_text(&n.text) => AgentWhy::Requested,
        _ => AgentWhy::Answered,
    })
}

/// The first line of a `pickup` note.
const PICKUP_LINE: &str = "picked up";

/// The text `pickup` records: `picked up`, then the note if there is one.
pub fn pickup_text(note: Option<&str>) -> String {
    match note {
        Some(n) => format!("{PICKUP_LINE}\n\n{n}"),
        None => PICKUP_LINE.to_string(),
    }
}

fn is_pickup_text(text: &str) -> bool {
    text.lines().next() == Some(PICKUP_LINE)
}

/// `body` without its latest `request` note block (its header and text), the
/// rest unchanged; `None` if it has no request note. What
/// `pickup --drop-request` writes once the request is done (yaks-092f).
pub fn drop_latest_request(body: &str) -> Option<String> {
    let lines: Vec<&str> = body.lines().collect();
    let (shape, starts) = scan_notes(&lines);
    let shape = shape?;
    let end_of = |k: usize| starts.get(k + 1).copied().unwrap_or(lines.len());
    // The text starts after the header: the marker and its metadata block, or
    // the heading and its italic line.
    let text_from = |k: usize| parse_note_head(&lines, shape, starts[k], end_of(k)).after;
    let k = (0..starts.len()).rev().find(|&k| {
        is_request_text(
            lines[text_from(k).min(end_of(k))..end_of(k)]
                .join("\n")
                .trim(),
        )
    })?;
    let before = lines[..starts[k]].join("\n");
    let before = before.trim_end();
    let after = lines[end_of(k)..].join("\n");
    Some(match (before.is_empty(), after.is_empty()) {
        (_, true) => before.to_string(),
        (true, false) => after,
        (false, false) => format!("{before}\n\n{after}"),
    })
}

/// Derived, never stored: has someone other than the asker written a plain
/// note since the question was raised? True for a yak that is awaiting a human
/// whose latest note after its latest `ask` note is by a different actor than
/// the asker (a reply that did not use `answer`). Transition (`moved:`) and
/// `pickup` entries are not replies. A yak with no `ask` note (a hand-set or
/// pre-marker `needs:`) has no known asker and is never `replied`.
pub fn is_replied(task: &Task) -> bool {
    if !task.awaiting_human() {
        return false;
    }
    let notes = parse_notes(&task.body);
    let Some(ask_at) = notes.iter().rposition(|n| is_ask_text(&n.text)) else {
        return false;
    };
    let asker = &notes[ask_at].actor;
    notes[ask_at + 1..]
        .iter()
        .rfind(|n| !is_transition_text(&n.text) && !is_pickup_text(&n.text))
        .is_some_and(|n| &n.actor != asker)
}

/// Load a single task by id (see [`find_task_file`]).
pub fn load_task_by_id(root: &Path, id: &str) -> Result<Option<Task>> {
    let Some((_, path)) = find_task_file(root, id) else {
        return Ok(None);
    };
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(Task::parse(&text))
}

/// The two on-disk shapes of a note.
///
/// - [`NoteShape::Old`] (schema 8 and earlier): `---`, `▸ <ts> [<actor>]`,
///   optional `key: value` lines closed by `---`, then the text.
/// - [`NoteShape::New`] (schema 9, [`NEW_NOTES_SCHEMA`]): a `#### <ts>` heading
///   (an anchor on GitHub: `2026-11-04t221303z`), an italic line
///   `*actor · key: value*` when the note has an actor or metadata, then the
///   text. See the design dok `/doks/design/note-format.md`.
///
/// Readers accept both, per body ([`scan_notes`]); writers write one, never
/// mixing: the shape of the notes the body already has, else the farm's
/// ([`NoteShape::of_farm`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoteShape {
    #[default]
    Old,
    New,
}

/// The first schema whose notes are written in [`NoteShape::New`]. A farm
/// below it must stay readable by the yaks that wrote it, so it keeps writing
/// [`NoteShape::Old`] until `yaks migrate` converts it.
pub const NEW_NOTES_SCHEMA: u32 = 9;

impl NoteShape {
    /// The shape a farm at schema `v` writes.
    pub fn of_schema(v: u32) -> NoteShape {
        if v >= NEW_NOTES_SCHEMA {
            NoteShape::New
        } else {
            NoteShape::Old
        }
    }

    /// The shape the farm at `root` writes, from its `schema` marker. A missing
    /// or unreadable marker is the old shape, as it is for [`schema_status`].
    pub fn of_farm(root: &Path) -> NoteShape {
        fs::read_to_string(root.join("schema"))
            .ok()
            .and_then(|raw| raw.trim().parse::<u32>().ok())
            .map_or(NoteShape::Old, NoteShape::of_schema)
    }
}

/// The shape of the notes in `body`, `None` for a body with none.
pub fn body_shape(body: &str) -> Option<NoteShape> {
    scan_notes(&body.lines().collect::<Vec<_>>()).0
}

/// Append a timestamped note block to a body in the old shape
/// (`<body>\n\n---\n\u{25b8} <ts>\n\n<note>`; no leading blank line when empty),
/// or in the shape of the notes the body already has. Production code that
/// knows its farm calls [`append_note_meta_in`] instead.
///
/// The blank line after the marker makes it a paragraph of its own in any
/// CommonMark viewer (schema 5; schema 4 wrote the note right under it, and
/// every reader still accepts that shape).
/// An optional actor is stamped onto the marker line as `\u{25b8} <ts> [<actor>]`;
/// an absent or empty actor writes the bare `\u{25b8} <ts>` form, so this is
/// byte-for-byte compatible with pre-actor notes and needs no migration.
#[cfg_attr(not(test), allow(dead_code))] // the commands all write metadata now
pub fn append_note(body: &str, ts: &str, actor: Option<&str>, note: &str) -> String {
    append_note_meta(body, ts, actor, &[], note)
}

/// [`append_note_meta_in`] for a farm that writes the old shape: what the
/// tests and fixtures use. A command that knows its farm calls the `_in` form.
#[cfg_attr(not(test), allow(dead_code))]
pub fn append_note_meta(
    body: &str,
    ts: &str,
    actor: Option<&str>,
    meta: &[(&str, &str)],
    note: &str,
) -> String {
    append_note_meta_in(NoteShape::Old, body, ts, actor, meta, note)
}

/// Append a note with note metadata (yaks-6a11). Written in the shape of the
/// notes `body` already has, else in `shape` (the farm's, from
/// [`NoteShape::of_farm`]), so a body never mixes shapes. Old shape:
///
/// ```text
/// ---
/// ▸ <ts> [<actor>]
/// kind: checkpoint
/// commit: 47076b0
/// ---
///
/// <note>
/// ```
///
/// New shape:
///
/// ```text
/// #### <ts>
///
/// *<actor> · kind: checkpoint · commit: 47076b0*
///
/// <note>
/// ```
///
/// Empty `meta` and no actor writes exactly what [`append_note`] always wrote
/// (old) or just the heading (new). Values are single-line scalars, quoted like
/// frontmatter values when YAML would misread them; a line break in a value
/// becomes a space.
pub fn append_note_meta_in(
    shape: NoteShape,
    body: &str,
    ts: &str,
    actor: Option<&str>,
    meta: &[(&str, &str)],
    note: &str,
) -> String {
    let shape = body_shape(body).unwrap_or(shape);
    let desc = body.trim_end();
    let sep = if desc.is_empty() { "" } else { "\n\n" };
    format!("{desc}{sep}{}", format_note(shape, ts, actor, meta, note))
}

/// One note block in `shape`, with no separator before it. The single source
/// of both shapes, shared with the TUI's comment assembly and the converter.
pub fn format_note(
    shape: NoteShape,
    ts: &str,
    actor: Option<&str>,
    meta: &[(&str, &str)],
    note: &str,
) -> String {
    match shape {
        NoteShape::Old => format!(
            "---\n\u{25b8} {}\n{}\n{note}",
            note_head(ts, actor),
            meta_block(meta)
        ),
        NoteShape::New => {
            // The heading and the italic line end the header; the text starts
            // at its first non-blank line.
            let note = note.trim_start_matches(['\n', '\r']).trim_end();
            let line = match italic_line(actor, meta) {
                Some(l) => format!("{l}\n\n"),
                // No actor and no metadata means no line, unless the text's own
                // first line would read as one (`*emphasis*`): then `*-*` says
                // the line is there and empty.
                None if note
                    .lines()
                    .next()
                    .is_some_and(|l| parse_italic_line(l).is_some()) =>
                {
                    "*-*\n\n".to_string()
                }
                None => String::new(),
            };
            format!("#### {ts}\n\n{line}{note}")
        }
    }
}

/// The new shape's second line, `*actor · key: value*`; `None` for a note with
/// neither actor nor metadata.
fn italic_line(actor: Option<&str>, meta: &[(&str, &str)]) -> Option<String> {
    let actor = actor.map(str::trim).filter(|a| !a.is_empty());
    if actor.is_none() && meta.is_empty() {
        return None;
    }
    let mut items: Vec<String> = Vec::new();
    if let Some(a) = actor {
        let q = item_scalar(a);
        // `foo:` would read as a key with an empty value, `-` as no actor.
        let q = if !q.starts_with('\'') && (meta_line(&q).is_some() || q == "-") {
            format!("'{}'", q.replace('\'', "''"))
        } else {
            q
        };
        items.push(q);
    }
    for (k, v) in meta {
        let v = v.replace(['\r', '\n'], " ");
        items.push(format!("{k}: {}", item_scalar(&v)));
    }
    Some(format!("*{}*", items.join(ITEM_SEP)))
}

/// Separates the actor and the metadata items on the italic line.
const ITEM_SEP: &str = " \u{b7} ";

/// [`crate::fields::quote_str`], and always quoted when the item holds the separator or
/// touches a `·` at an end (`k: · x` would split after the colon).
fn item_scalar(s: &str) -> String {
    let q = crate::fields::quote_str(s);
    let edge = q.starts_with('\u{b7}') || q.ends_with('\u{b7}');
    if q.starts_with('\'') || !(edge || q.contains(ITEM_SEP)) {
        q
    } else {
        format!("'{}'", q.replace('\'', "''"))
    }
}

/// Append a parsed note back onto a body, metadata included: the inverse of
/// one [`parse_notes`] entry. Old shape for a body with no notes yet.
#[allow(dead_code)] // the tests; the merge driver calls `append_entry_in`
pub fn append_entry(body: &str, n: &NoteEntry) -> String {
    append_entry_in(NoteShape::Old, body, n)
}

/// [`append_entry`] in `shape` for a body with no notes yet (the merge driver
/// rebuilds bodies with it).
pub fn append_entry_in(shape: NoteShape, body: &str, n: &NoteEntry) -> String {
    let meta: Vec<(&str, &str)> = n
        .meta
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    append_note_meta_in(shape, body, &n.ts, n.actor.as_deref(), &meta, &n.text)
}

/// The old shape's metadata lines plus their closing `---`, or `""` for no
/// metadata. The old shape's source, shared with [`format_note`].
pub fn meta_block(meta: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (k, v) in meta {
        let v = v.replace(['\r', '\n'], " ");
        out.push_str(&format!("{k}: {}\n", crate::fields::quote_str(&v)));
    }
    if !out.is_empty() {
        out.push_str("---\n");
    }
    out
}

/// Whether `key` may name a metadata field: `[A-Za-z_][A-Za-z0-9_-]*`.
pub fn is_meta_key(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// One metadata line, `key: value` (or `key:` with an empty value).
fn meta_line(line: &str) -> Option<(String, String)> {
    let (k, v) = match line.split_once(": ") {
        Some((k, v)) => (k, v),
        None => (line.strip_suffix(':')?, ""),
    };
    is_meta_key(k).then(|| (k.to_string(), crate::fields::scalar_text(v)))
}

/// The metadata under a note's marker line, which is `lines[marker]`: a run of
/// `key: value` lines closed by a `---` line, with no blank line between.
/// Returns the pairs and the index of the first line after the closing `---`;
/// `None` (a plain note) when the lines there are anything else.
pub fn parse_meta(lines: &[&str], marker: usize) -> Option<(Vec<(String, String)>, usize)> {
    let mut meta = Vec::new();
    let mut j = marker + 1;
    while let Some(line) = lines.get(j) {
        if line.trim_end() == "---" {
            return (!meta.is_empty()).then_some((meta, j + 1));
        }
        meta.push(meta_line(line.trim_end())?);
        j += 1;
    }
    None
}

/// File extensions (lowercase) that count as images: an attachment of one is
/// linked as `![stem](<id>/<file>)`, any other as `[stem](<id>/<file>)`.
const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "svg"];

/// Whether attachment `name` is an image (by extension, case-insensitive).
pub fn is_image_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTS.iter().any(|i| i.eq_ignore_ascii_case(e)))
}

/// The markdown link to a directory attached beside `link_dir` (the yak's id,
/// or a document's directory name): `[<dir>/](<link_dir>/<dir>/)`, one link for
/// the whole tree.
pub fn attachment_dir_link(link_dir: &str, dir: &str) -> String {
    format!(
        "[{}/]({link_dir}/{}/)",
        dir.replace(['[', ']'], ""),
        crate::links::percent_encode_path(dir)
    )
}

/// The markdown link to yak `id`'s attachment `name`, relative to the yak's own
/// file: `![stem](<id>/<name>)` for an image, `[stem](<id>/<name>)` otherwise
/// (what GitHub and every CommonMark viewer expect), the name percent-encoded
/// where a link cannot hold it bare (`my%20shot.png`, yaks-fd7a), with an
/// optional markdown title, `![stem](<id>/<name> "Caption")`:
/// what the TUI draws as the image's caption and other viewers show as a
/// tooltip (yaks-0370). Backslashes and quotes in the caption are escaped and
/// line breaks become spaces; an empty caption is none.
pub fn attachment_link_titled(id: &str, name: &str, caption: Option<&str>) -> String {
    let stem = Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name);
    let bang = if is_image_name(name) { "!" } else { "" };
    let stem = stem.replace(['[', ']'], "");
    let title = caption
        .map(|c| c.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|c| !c.is_empty())
        .map(|c| format!(" \"{}\"", c.replace('\\', "\\\\").replace('"', "\\\"")))
        .unwrap_or_default();
    format!(
        "{bang}[{stem}]({id}/{}{title})",
        crate::links::percent_encode_path(name)
    )
}

/// Format a note marker line's payload: `<ts>` or `<ts> [<actor>]`. The single
/// source of truth for the marker shape, shared by the log writer and the TUI's
/// comment (re)assembly so the two can't drift.
pub fn note_head(ts: &str, actor: Option<&str>) -> String {
    match actor {
        Some(a) if !a.trim().is_empty() => format!("{ts} [{}]", a.trim()),
        _ => ts.to_string(),
    }
}

/// A single timestamped note parsed back out of a task body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteEntry {
    pub ts: String,
    /// The actor that wrote the note, if the marker line carried a `[actor]`
    /// suffix. `None` for bare (pre-actor) notes.
    pub actor: Option<String>,
    /// The note's metadata (yaks-6a11), in file order; empty for a plain note.
    /// Unknown keys are kept, so a rewrite never drops them.
    pub meta: Vec<(String, String)>,
    pub text: String,
}

// Readers arrive with the metadata commands (yaks-6a11 surface, yaks-da23).
#[allow(dead_code)]
impl NoteEntry {
    /// The value of metadata `key`, if the note has it.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.meta
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The note's `kind:` metadata, if any.
    pub fn kind(&self) -> Option<&str> {
        self.get("kind")
    }
}

/// Split a note marker line's payload into its timestamp and optional trailing
/// `[actor]`. Timestamps never contain `" ["`, so a line ending in `]` with an
/// earlier `" ["` is unambiguously `<ts> [<actor>]`; anything else is a bare ts.
/// Public so the TUI's comment parser reuses the exact same split.
pub fn split_note_head(head: &str) -> (String, Option<String>) {
    if head.ends_with(']') {
        if let Some(idx) = head.rfind(" [") {
            let ts = head[..idx].trim().to_string();
            let actor = head[idx + 2..head.len() - 1].to_string();
            return (ts, Some(actor));
        }
    }
    (head.to_string(), None)
}

/// Parse the timestamped note blocks written by `append_note` out of a body,
/// in either [`NoteShape`]. A block begins at a note start ([`scan_notes`]) and
/// its text runs to the next one or the end. Plain description prose is
/// skipped, so this is safe to run over a whole body.
pub fn parse_notes(body: &str) -> Vec<NoteEntry> {
    let lines: Vec<&str> = body.lines().collect();
    let (shape, starts) = scan_notes(&lines);
    let Some(shape) = shape else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (n, &i) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(lines.len());
        let head = parse_note_head(&lines, shape, i, end);
        let text = lines[head.after.min(end)..end]
            .join("\n")
            .trim()
            .to_string();
        out.push(NoteEntry {
            ts: head.ts,
            actor: head.actor,
            meta: head.meta,
            text,
        });
    }
    out
}

const NOTE_MARK: &str = "\u{25b8} ";

/// A note's header, parsed: what comes before its text.
pub(crate) struct NoteHead {
    pub ts: String,
    pub actor: Option<String>,
    pub meta: Vec<(String, String)>,
    /// The index of the first line after the header (a blank line may follow).
    pub after: usize,
}

/// The header of the note that starts at `lines[i]` and ends before `lines[end]`.
pub(crate) fn parse_note_head(lines: &[&str], shape: NoteShape, i: usize, end: usize) -> NoteHead {
    match shape {
        NoteShape::Old => {
            let (ts, actor) = split_note_head(lines[i + 1][NOTE_MARK.len()..].trim());
            let (meta, after) = parse_meta(&lines[..end], i + 1).unwrap_or((Vec::new(), i + 2));
            NoteHead {
                ts,
                actor,
                meta,
                after,
            }
        }
        NoteShape::New => {
            let ts = heading_ts(lines[i]).unwrap_or_default().to_string();
            let next = (i + 1..end).find(|&j| !lines[j].trim().is_empty());
            match next.and_then(|j| Some((j, parse_italic_line(lines[j])?))) {
                Some((j, (actor, meta))) => NoteHead {
                    ts,
                    actor,
                    meta,
                    after: j + 1,
                },
                None => NoteHead {
                    ts,
                    actor: None,
                    meta: Vec::new(),
                    after: i + 1,
                },
            }
        }
    }
}

/// The timestamp of a new-shape note heading `#### <RFC 3339 timestamp>`; a
/// `####` line with any other text is an ordinary heading.
pub(crate) fn heading_ts(line: &str) -> Option<&str> {
    let ts = line.strip_prefix("#### ")?.trim_end();
    chrono::DateTime::parse_from_rfc3339(ts).ok()?;
    Some(ts)
}

/// Whether `text` (a note block as appended by [`append_note_meta_in`], any
/// shape) opens with a note header.
pub(crate) fn starts_with_note(text: &str) -> bool {
    text.starts_with("---\n\u{25b8} ")
        || text.lines().next().is_some_and(|l| heading_ts(l).is_some())
}

/// Split the italic line's inner text on ` · ` outside quotes. A quote opens
/// at the start of an item or after a `: `, and closes at its twin (`''` is an
/// escaped single quote).
fn split_items(s: &str) -> Vec<&str> {
    let mut items = Vec::new();
    let (mut start, mut i) = (0, 0);
    let mut quote: Option<char> = None;
    while i < s.len() {
        let c = s[i..].chars().next().unwrap_or(' ');
        match quote {
            Some(q) if c == q => {
                if q == '\'' && s[i + 1..].starts_with('\'') {
                    i += 1; // `''`
                } else {
                    quote = None;
                }
            }
            Some(_) => {}
            None if (c == '\'' || c == '"') && (i == start || s[..i].ends_with(": ")) => {
                quote = Some(c);
            }
            None if s[i..].starts_with(ITEM_SEP) => {
                items.push(&s[start..i]);
                i += ITEM_SEP.len();
                start = i;
                continue;
            }
            None => {}
        }
        i += c.len_utf8();
    }
    items.push(&s[start..]);
    items
}

/// A new-shape note's italic line, `*actor · key: value · ...*`, as actor and
/// metadata; `None` when `line` is not one (every item after the actor must be
/// `key: value`). A first item that is itself `key: value` is a note with no
/// actor; an unquoted `-` is the written form of "no actor" for a note whose
/// text starts with an italic line of its own.
pub(crate) fn parse_italic_line(line: &str) -> Option<(Option<String>, Vec<(String, String)>)> {
    let line = line.trim_end();
    if line.len() < 3 {
        return None;
    }
    let inner = line.strip_prefix('*')?.strip_suffix('*')?;
    let mut items = split_items(inner).into_iter().peekable();
    let first = *items.peek()?;
    let actor = if first == "-" {
        items.next();
        None
    } else if meta_line(first).is_some() {
        None
    } else {
        items.next();
        Some(crate::fields::scalar_text(first))
    };
    let meta = items.map(meta_line).collect::<Option<Vec<_>>>()?;
    Some((actor, meta))
}

/// Line `i` opens an old-shape note block: a `---` line followed by a marker
/// line. The raw shape only: it does not know about code fences, so callers
/// scanning a body use [`note_starts`].
pub(crate) fn is_note_delim(lines: &[&str], i: usize) -> bool {
    lines[i].trim_end() == "---" && lines.get(i + 1).is_some_and(|l| l.starts_with(NOTE_MARK))
}

/// The shape of a body and the indices of the lines that open its notes,
/// skipping any inside a fenced code block (yaks-4cd7), so a note can show an
/// example of the note format. A fence counts only once it closes: an unclosed
/// fence in one note must not swallow every note after it.
///
/// A body is read in one shape: the old one when it has any old-shape note (a
/// `#### <timestamp>` heading in one is then ordinary text), else the new one.
/// `(None, [])` for a body with no notes.
pub fn scan_notes(lines: &[&str]) -> (Option<NoteShape>, Vec<usize>) {
    let fenced = fenced_lines(lines);
    let old: Vec<usize> = (0..lines.len())
        .filter(|&i| !fenced[i] && is_note_delim(lines, i))
        .collect();
    if !old.is_empty() {
        return (Some(NoteShape::Old), old);
    }
    let new: Vec<usize> = (0..lines.len())
        .filter(|&i| !fenced[i] && heading_ts(lines[i]).is_some())
        .collect();
    if new.is_empty() {
        (None, new)
    } else {
        (Some(NoteShape::New), new)
    }
}

/// The indices of the lines that open a note block, in either shape
/// ([`scan_notes`]).
pub fn note_starts(lines: &[&str]) -> Vec<usize> {
    scan_notes(lines).1
}

/// Convert every note of an old-shape `body` to the new shape (the schema-9
/// migration). Returns the body and the number of notes converted. Pure and
/// idempotent: a body with no old-shape notes comes back unchanged with 0.
///
/// A body is also left alone (0) when converting would change what it parses
/// to: a `#### <timestamp>` line outside a code fence (it would become a note
/// of its own) or a note whose timestamp is not RFC 3339 (the new heading
/// could not carry it). The reader still reads such a body in the old shape.
/// Description and note texts are carried over byte for byte (a note's text
/// trimmed, as [`parse_notes`] reads it).
pub fn convert_notes(body: &str) -> (String, usize) {
    let lines: Vec<&str> = body.split('\n').collect();
    let (shape, starts) = scan_notes(&lines);
    if shape != Some(NoteShape::Old) {
        return (body.to_string(), 0);
    }
    let fenced = fenced_lines(&lines);
    if (0..lines.len()).any(|i| !fenced[i] && heading_ts(lines[i]).is_some()) {
        return (body.to_string(), 0);
    }
    let mut blocks = Vec::with_capacity(starts.len());
    for (n, &i) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(lines.len());
        let head = parse_note_head(&lines, NoteShape::Old, i, end);
        if chrono::DateTime::parse_from_rfc3339(&head.ts).is_err() {
            return (body.to_string(), 0);
        }
        let text = lines[head.after.min(end)..end].join("\n");
        let meta: Vec<(&str, &str)> = head
            .meta
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        blocks.push(format_note(
            NoteShape::New,
            &head.ts,
            head.actor.as_deref(),
            &meta,
            &text,
        ));
    }
    let desc = lines[..starts[0]].join("\n");
    let desc = desc.trim_end();
    let sep = if desc.is_empty() { "" } else { "\n\n" };
    (format!("{desc}{sep}{}", blocks.join("\n\n")), starts.len())
}

/// A CommonMark fence opener: up to three spaces, then three or more backticks
/// or tildes (a backtick fence's info string may not contain a backtick).
fn fence_open(line: &str) -> Option<(char, usize)> {
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() > 3 {
        return None;
    }
    let c = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = t.chars().take_while(|x| *x == c).count();
    if n < 3 || (c == '`' && t[n..].contains('`')) {
        return None;
    }
    Some((c, n))
}

/// Whether `line` closes a fence opened with `n` of `c`.
fn fence_closes(line: &str, c: char, n: usize) -> bool {
    let t = line.trim_start_matches(' ');
    line.len() - t.len() <= 3
        && t.chars().take_while(|x| *x == c).count() >= n
        && t.trim_start_matches(c).trim().is_empty()
}

/// For each line, whether it is part of a closed fenced code block.
pub(crate) fn fenced_lines(lines: &[&str]) -> Vec<bool> {
    let mut out = vec![false; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        if let Some((c, n)) = fence_open(lines[i])
            && let Some(end) = (i + 1..lines.len()).find(|&j| fence_closes(lines[j], c, n))
        {
            out[i..=end].iter_mut().for_each(|f| *f = true);
            i = end + 1;
            continue;
        }
        i += 1;
    }
    out
}

/// A body's description: the text before its first note block, trimmed (all of
/// it for a body with no notes). What [`parse_notes`] skips.
pub fn description(body: &str) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let end = note_starts(&lines).first().copied().unwrap_or(lines.len());
    lines[..end].join("\n").trim().to_string()
}

/// `body` with its description (the text before the first note block, see
/// [`description`]) replaced by `new`; the note blocks are carried over byte
/// for byte, set off by one blank line. The body to hand [`TaskEdit::description`]
/// to change a description and nothing else.
///
/// [`TaskEdit::description`]: crate::farm::TaskEdit::description
pub fn with_description(body: &str, new: &str) -> String {
    let lines: Vec<&str> = body.split('\n').collect();
    let new = new.trim_end();
    match note_starts(&lines).first() {
        None => new.to_string(),
        Some(&i) if new.is_empty() => lines[i..].join("\n"),
        Some(&i) => format!("{new}\n\n{}", lines[i..].join("\n")),
    }
}

/// Whether `new` is an edited version of `old`, the same yak: any frontmatter
/// field changed, or its description. The one definition of "edited", used by
/// `yaks status` (a file against its version at HEAD). Deliberately NOT edits:
/// `updated:` (every mutation re-stamps it), the status (a directory move is its
/// own change), `needs:` (reported as such) and the note entries (appended
/// notes are their own change).
pub fn edited(old: &Task, new: &Task) -> bool {
    old.title != new.title
        || old.kind != new.kind
        || old.priority != new.priority
        || old.created != new.created
        || old.parent != new.parent
        || old.tags != new.tags
        || old.depends_on != new.depends_on
        || old.source != new.source
        || old.prs != new.prs
        || old.verify != new.verify
        // A stamp of a file from before schema 11, which writers no longer
        // keep: moving it is not an edit.
        || old.extra().without(&["updated"]) != new.extra().without(&["updated"])
        || description(&old.body) != description(&new.body)
}

/// Parse a canonical timestamp (as written by `now_iso`) to a UTC instant.
pub fn parse_ts(s: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

/// Resolve a `--since` spec to an absolute UTC instant, relative to `now`.
/// Accepts a relative duration (an integer then `s`/`m`/`h`/`d`/`w`, e.g. `2h`,
/// `3d`, `1w`), an `YYYY-MM-DD` date (midnight UTC), a naive
/// `YYYY-MM-DDTHH:MM:SS` datetime (UTC), or a full RFC3339 timestamp.
pub fn parse_since(spec: &str, now: DateTime<Utc>) -> Result<DateTime<Utc>> {
    let s = spec.trim();
    if let Some(dt) = parse_relative(s, now) {
        return Ok(dt);
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S") {
        return Ok(Utc.from_utc_datetime(&dt));
    }
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Ok(Utc.from_utc_datetime(&d.and_hms_opt(0, 0, 0).unwrap()));
    }
    anyhow::bail!(
        "could not parse --since '{spec}'; use a duration like 2h/3d/1w, a date (YYYY-MM-DD), or an RFC3339 timestamp"
    )
}

/// A relative duration spec (`<int><unit>`), resolved against `now`. Returns
/// `None` when `spec` is not a number-then-unit token so callers fall back to
/// absolute parsing.
fn parse_relative(spec: &str, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    Some(now - parse_duration(spec)?)
}

/// A duration spec: an integer then `s`/`m`/`h`/`d`/`w` (`30s`, `2h`, `1w`).
/// The one grammar `log --since` (relative form) and `wait --timeout` share.
/// `None` when `spec` is not a number-then-unit token.
pub fn parse_duration(spec: &str) -> Option<Duration> {
    let spec = spec.trim();
    let idx = spec.find(|c: char| c.is_ascii_alphabetic())?;
    if idx == 0 {
        return None;
    }
    let (num, unit) = spec.split_at(idx);
    let n: i64 = num.trim().parse().ok()?;
    Some(match unit {
        "s" => Duration::seconds(n),
        "m" => Duration::minutes(n),
        "h" => Duration::hours(n),
        "d" => Duration::days(n),
        "w" => Duration::weeks(n),
        _ => return None,
    })
}

#[cfg(test)]
mod log_parse_tests {
    use super::*;
    use chrono::TimeZone;

    /// `drop_latest_request` cuts only the latest request block, wherever it
    /// sits, and leaves a body that re-parses to the same other notes.
    #[test]
    fn drop_latest_request_cuts_only_the_latest_request_block() {
        let req = |t| request_text(Some(t));
        let a = append_note("Desc.", "t1", Some("x"), &req("old"));
        let b = append_note(&a, "t2", Some("x"), "middle");
        let c = append_note(&b, "t3", Some("j"), &req("new"));
        // Last block: back to `b`, the older request kept.
        assert_eq!(drop_latest_request(&c).as_deref(), Some(b.as_str()));
        // Not last: the following note keeps its header and text.
        let d = append_note(&c, "t4", Some("x"), "after");
        let out = drop_latest_request(&d).unwrap();
        assert_eq!(out, append_note(&b, "t4", Some("x"), "after"));
        // First note on an empty description: the rest stays parseable.
        // A request note with metadata (what `request` writes now) drops too.
        let m = append_note_meta("D.", "t1", Some("x"), &[("kind", "request")], &req("meta"));
        let m = append_note(&m, "t2", Some("x"), "kept");
        assert_eq!(
            drop_latest_request(&m).unwrap(),
            append_note("D.", "t2", Some("x"), "kept")
        );

        let e = append_note("", "t1", None, &req("only"));
        let e = append_note(&e, "t2", None, "kept");
        let out = drop_latest_request(&e).unwrap();
        assert_eq!(description(&out), "");
        assert_eq!(parse_notes(&out).len(), 1);
        assert_eq!(parse_notes(&out)[0].text, "kept");
        // No request: None.
        assert_eq!(drop_latest_request(&b.replace("requested: ", "x")), None);
    }

    #[test]
    fn parse_notes_splits_timestamped_blocks() {
        let body = append_note("Description.", "2026-01-01T00:00:00Z", None, "first note");
        let body = append_note(&body, "2026-01-02T00:00:00Z", None, "second\nspans lines");
        let notes = parse_notes(&body);
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].ts, "2026-01-01T00:00:00Z");
        assert_eq!(notes[0].text, "first note");
        assert_eq!(notes[1].ts, "2026-01-02T00:00:00Z");
        assert_eq!(notes[1].text, "second\nspans lines");
        // Bare notes (no `--as`) carry no actor.
        assert_eq!(notes[0].actor, None);
        assert_eq!(notes[1].actor, None);
    }

    #[test]
    fn append_note_round_trips_actor_and_stays_back_compatible() {
        // An actor is stamped as `[actor]` and parses back out...
        let with = append_note("", "2026-01-01T00:00:00Z", Some("opus@joel"), "did a thing");
        assert!(with.contains("\u{25b8} 2026-01-01T00:00:00Z [opus@joel]"));
        // ...alongside a bare note in the same body, which stays actor-less.
        let body = append_note(&with, "2026-01-02T00:00:00Z", None, "bare");
        let notes = parse_notes(&body);
        assert_eq!(notes[0].actor.as_deref(), Some("opus@joel"));
        assert_eq!(notes[0].ts, "2026-01-01T00:00:00Z");
        assert_eq!(notes[0].text, "did a thing");
        assert_eq!(notes[1].actor, None);
        assert_eq!(notes[1].ts, "2026-01-02T00:00:00Z");
        // An empty/whitespace actor writes the bare form (no empty `[]`).
        let blank = append_note("", "2026-01-03T00:00:00Z", Some("  "), "x");
        assert_eq!(parse_notes(&blank)[0].actor, None);
    }

    #[test]
    fn note_metadata_round_trips_and_plain_notes_are_unchanged() {
        let plain = append_note("D.", "2026-01-01T00:00:00Z", Some("a"), "hi");
        assert_eq!(
            append_note_meta("D.", "2026-01-01T00:00:00Z", Some("a"), &[], "hi"),
            plain
        );
        let body = append_note_meta(
            &plain,
            "2026-01-02T00:00:00Z",
            Some("tex-1"),
            &[
                ("kind", "checkpoint"),
                ("commit", "47076b0"),
                ("note", "a: b"),
            ],
            "Atlas done.\n\n---\n\nA rule inside the text.",
        );
        assert!(body.contains(
            "\u{25b8} 2026-01-02T00:00:00Z [tex-1]\nkind: checkpoint\ncommit: 47076b0\nnote: 'a: b'\n---\n\nAtlas done."
        ));
        let notes = parse_notes(&body);
        assert_eq!(notes.len(), 2);
        assert!(notes[0].meta.is_empty());
        assert_eq!(notes[0].text, "hi");
        assert_eq!(notes[1].kind(), Some("checkpoint"));
        assert_eq!(notes[1].get("commit"), Some("47076b0"));
        assert_eq!(notes[1].get("note"), Some("a: b"));
        assert_eq!(
            notes[1].text,
            "Atlas done.\n\n---\n\nA rule inside the text."
        );
        // append_entry is the inverse of one parsed entry.
        let rebuilt = notes
            .iter()
            .fold("D.".to_string(), |b, n| append_entry(&b, n));
        assert_eq!(rebuilt, body);
    }

    #[test]
    fn lines_under_the_marker_that_are_not_metadata_stay_text() {
        // Schema-4 shape (text right under the marker), no closing `---`.
        let body = "---\n\u{25b8} 2026-01-01T00:00:00Z\nnote: no rule after\nmore";
        let n = &parse_notes(body)[0];
        assert!(n.meta.is_empty());
        assert_eq!(n.text, "note: no rule after\nmore");
        // Not `key: value` before the `---`: also text.
        let body = "---\n\u{25b8} 2026-01-01T00:00:00Z\nnot a key line\n---\n\nx";
        let n = &parse_notes(body)[0];
        assert!(n.meta.is_empty());
        assert!(n.text.starts_with("not a key line"));
    }

    #[test]
    fn a_fenced_example_of_a_note_is_not_a_note() {
        let text = "Example:\n\n```text\n---\n\u{25b8} 2026-01-09T00:00:00Z [fake]\n\nhi\n```\n\n~~~~\n---\n\u{25b8} 2026-01-09T00:00:00Z [fake2]\n~~~~\n\nend";
        let body = append_note("Desc.", "2026-01-01T00:00:00Z", Some("a"), text);
        let body = append_note(&body, "2026-01-02T00:00:00Z", Some("b"), "next");
        let notes = parse_notes(&body);
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert_eq!(notes[0].text, text);
        assert_eq!(notes[1].actor.as_deref(), Some("b"));
        // A fence in the description is skipped the same way.
        let body = append_note(
            "```\n---\n\u{25b8} 2026-01-09T00:00:00Z\n```",
            "2026-01-01T00:00:00Z",
            None,
            "n",
        );
        assert!(description(&body).ends_with("```"));
        assert_eq!(parse_notes(&body).len(), 1);
    }

    #[test]
    fn an_unclosed_fence_does_not_swallow_later_notes() {
        let body = append_note("D.", "2026-01-01T00:00:00Z", None, "```\nunclosed");
        let body = append_note(&body, "2026-01-02T00:00:00Z", None, "second");
        assert_eq!(parse_notes(&body).len(), 2);
    }

    #[test]
    fn parse_notes_ignores_prose_without_the_marker() {
        let body = "Just a description.\n\nWith a --- rule but no marker line.";
        assert!(parse_notes(body).is_empty());
    }

    #[test]
    fn parse_since_relative_and_absolute() {
        let now = Utc.with_ymd_and_hms(2026, 1, 10, 12, 0, 0).unwrap();
        assert_eq!(
            parse_since("2h", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 10, 10, 0, 0).unwrap()
        );
        assert_eq!(
            parse_since("3d", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 7, 12, 0, 0).unwrap()
        );
        assert_eq!(
            parse_since("1w", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 3, 12, 0, 0).unwrap()
        );
        assert_eq!(
            parse_since("2026-01-05", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 5, 0, 0, 0).unwrap()
        );
        assert_eq!(
            parse_since("2026-01-05T06:30:00Z", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 5, 6, 30, 0).unwrap()
        );
        assert!(parse_since("banana", now).is_err());
    }
}

/// Outcome of a dependency edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepOutcome {
    Added,
    AlreadyDep,
    Removed,
    NotDep,
    TaskNotFound,
    DepNotFound,
}

/// Add `dep` to `id`'s depends_on (dep must exist; no-op if already present).
pub fn add_dep(root: &Path, id: &str, dep: &str) -> Result<DepOutcome> {
    let Some(mut task) = load_task_by_id(root, id)? else {
        return Ok(DepOutcome::TaskNotFound);
    };
    if find_task_file(root, dep).is_none() {
        return Ok(DepOutcome::DepNotFound);
    }
    if task.depends_on.iter().any(|d| d == dep) {
        return Ok(DepOutcome::AlreadyDep);
    }
    task.depends_on.push(dep.to_string());
    write::save(root, &task)?;
    Ok(DepOutcome::Added)
}

/// Remove `dep` from `id`'s depends_on (no existence check on dep, per Python).
pub fn remove_dep(root: &Path, id: &str, dep: &str) -> Result<DepOutcome> {
    let Some(mut task) = load_task_by_id(root, id)? else {
        return Ok(DepOutcome::TaskNotFound);
    };
    if !task.depends_on.iter().any(|d| d == dep) {
        return Ok(DepOutcome::NotDep);
    }
    task.depends_on.retain(|d| d != dep);
    write::save(root, &task)?;
    Ok(DepOutcome::Removed)
}

/// Outcome of a reparent attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reparent {
    Done { new_parent: Option<String> },
    Error(String),
}

/// Repoint `id` under `new_parent` (None promotes to top-level). Mirrors
/// yaklib.reparent: guards self/missing/descendant/no-op cases.
pub fn reparent(root: &Path, id: &str, new_parent: Option<String>) -> Result<Reparent> {
    let all = load(
        root,
        &[Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead],
    )?;
    let Some(task) = all.iter().find(|t| t.id == id) else {
        return Ok(Reparent::Error(format!("task {id} not found")));
    };
    let old_parent = task.parent.clone();
    if let Some(np) = &new_parent {
        if np == id {
            return Ok(Reparent::Error(
                "cannot reparent a task under itself".into(),
            ));
        }
        if !all.iter().any(|t| &t.id == np) {
            return Ok(Reparent::Error(format!("parent task {np} not found")));
        }
        if crate::filter::descendant_ids(&all, id, true).contains(np.as_str()) {
            return Ok(Reparent::Error(
                "cannot reparent under own descendant".into(),
            ));
        }
        if old_parent.as_deref() == Some(np.as_str()) {
            return Ok(Reparent::Error(format!("{id} is already a child of {np}")));
        }
    } else if old_parent.is_none() {
        return Ok(Reparent::Error(format!("{id} is already a top-level task")));
    }
    let mut t = task.clone();
    t.parent = new_parent.clone();
    write::save(root, &t)?;
    Ok(Reparent::Done { new_parent })
}

/// On-disk schema version this build writes: one file per yak with a
/// `status:` field at `<herd>/yaks/<id>.md`, attachments beside it in
/// `<herd>/yaks/<id>/`, a blank line after a comment's `\u{25b8}` header, and
/// non-image attachments linked as `[stem](<id>/<file>)`. Schema 5 (the same,
/// every yak at the farm root) and 4 (5 minus the last two) are read and
/// migrated by `yaks migrate` (see [`migration_refusal`]); 3, the old layout,
/// is refused outright (see [`old_layout`]). Schema 8 renames the wiki to doks
/// (`doks/`, `<herd>/doks/`, `/doks/...` links, `type: Dok Type`); schema 7 is
/// read and migrated like the older ones. Schema 9 makes the farm browsable on
/// a markdown host: a farm branch holds the farm at its root (no `.yaks/`),
/// links to a yak and its attachments are paths from that root, notes are
/// `#### <timestamp>` headings ([`NEW_NOTES_SCHEMA`]), and a source directory
/// carries a readable slug. Schema 8 is read and migrated like the older ones.
/// Schema 10 makes a source one file, `sources/<name>.md` (its provenance
/// and its text), with its original or its tree in the directory beside it
/// (yaks-e83f, [`crate::migrate10`]). Schema 11 (yaks-48b6,
/// [`crate::migrate11`]) shards the yak files by id
/// (`<herd>/yaks/<s1>/<id>.md`, [`yak_rel`]), stores every yak mention and
/// `sources:` entry as a link, retires the `updated:` field and writes every
/// frontmatter through the one writer once. Schema 12 (yaks-adb5,
/// [`crate::migrate12`]) files each source by the month of its id,
/// `sources/YYYY/MM/<id>-<slug>.md` ([`crate::sources::stem_for`]), and
/// writes every link to one at that path.
pub const SCHEMA: u32 = 12;

/// The first schema with the flat layout. Older farms are the old layout.
pub const FLAT_SCHEMA: u32 = 4;

/// What to do about an old-layout farm: the one remedy, shared by every
/// refusal that names it.
pub const OLD_LAYOUT_FIX: &str = "migrate it once with yaks 0.0.16 \
     (npx -y @j15r/yaks@0.0.16 migrate), commit, then use this yaks again";

/// The farm at `root` is on the old layout (schema 3): its `schema` marker
/// says so, or a yak file sits in a `hairy/ shaving/ shorn/ dead/` directory.
/// This yaks reads only the flat layout, so such a farm must never be read as
/// if it were an empty one.
pub fn old_layout(root: &Path) -> bool {
    matches!(schema_status(root), SchemaStatus::Older(v) if v < FLAT_SCHEMA)
        || ["hairy", "shaving", "shorn", "dead"].iter().any(|d| {
            fs::read_dir(root.join(d)).is_ok_and(|rd| {
                rd.flatten()
                    .any(|e| e.path().extension().and_then(|x| x.to_str()) == Some("md"))
            })
        })
}

/// The refusal for an old-layout farm at `root`, `None` for any other farm.
pub fn old_layout_refusal(root: &Path) -> Option<String> {
    old_layout(root).then(|| {
        format!(
            "{} uses the old yak layout (status directories, schema 3), which this yaks no \
             longer reads: {OLD_LAYOUT_FIX}",
            root.display()
        )
    })
}

/// The refusal for a flat farm at `root` that is behind [`SCHEMA`] (schema 4),
/// `None` for any other farm. Every command but `yaks migrate` stops here, so
/// a farm never ends up half old shape, half new.
///
/// A farm branch's worktree whose upstream (as last fetched) is already on a
/// newer schema is only behind: another machine migrated it. The refusal then
/// says to fast-forward, never to migrate a second time over stale history
/// (yaks-8a92). Otherwise it adds a reminder to fetch before migrating.
pub fn migration_refusal(root: &Path) -> Option<String> {
    let SchemaStatus::Older(v) = schema_status(root) else {
        return None;
    };
    if v < FLAT_SCHEMA || old_layout(root) {
        return None;
    }
    let migrate = format!(
        "{} is on schema {v}, this yaks writes schema {SCHEMA}: run `yaks migrate` \
         (`--dry-run` shows what changes), commit the result, then use this yaks again",
        root.display()
    );
    let Some(fg) = farm_git(root) else {
        return Some(migrate);
    };
    let top = fg.top.display();
    let upstream = format!("{}@{{upstream}}", fg.branch);
    let Some(name) = git_line(&fg.top, &["rev-parse", "--abbrev-ref", &upstream]) else {
        return Some(migrate);
    };
    // The upstream may be either layout: the marker is `schema` at its root,
    // else `.yaks/schema`.
    let theirs = ["schema", ".yaks/schema"].iter().find_map(|file| {
        git_line(&fg.top, &["show", &format!("{upstream}:{file}")])
            .and_then(|s| s.trim().parse::<u32>().ok())
    });
    Some(match theirs {
        Some(r) if r > v => format!(
            "{} is on schema {v}, but `{name}` is already on schema {r}: this checkout of the \
             farm is behind, not unmigrated, so don't migrate it. Run `yaks sync` to catch it \
             up (it fast-forwards; if this checkout has commits of its own on the old schema \
             it says so and touches nothing), then use this yaks again",
            root.display()
        ),
        _ => format!(
            "{migrate}. First run `yaks sync`: if another machine already migrated the farm, \
             it catches this checkout up instead (the upstream {top} last fetched is on the \
             same schema)"
        ),
    })
}

/// How to get the current yaks: named by every message that says to upgrade.
pub const UPGRADE_HINT: &str =
    "npm i -g @j15r/yaks@latest (or run it as npx -y @j15r/yaks@latest <cmd>)";

/// The refusal for a farm at `root` on a NEWER schema than this yaks writes,
/// `None` for any other farm. [`Farm::open`](crate::farm::Farm::open) stops
/// here, and so does every write ([`lock`]): a long-running `yaks tui` can pull
/// a farm another machine migrated, and must not keep writing the old shape
/// into it.
pub fn newer_schema_refusal(root: &Path) -> Option<String> {
    let SchemaStatus::Newer(v) = schema_status(root) else {
        return None;
    };
    Some(format!(
        "{} is on schema {v}, newer than this yaks ({}, schema {SCHEMA}) supports: \
         upgrade yaks with {UPGRADE_HINT}, then restart any running yaks tui",
        root.display(),
        crate::skills::version()
    ))
}

/// The warning for a farm whose `config.yaml` names a `min_version:` newer than
/// this yaks, `None` otherwise. Advice only: the command still runs.
pub fn min_version_notice(root: &Path) -> Option<String> {
    let min = read_config(root).min_version?;
    let have = crate::skills::version();
    crate::skills::version_gt(&min, have).then(|| {
        format!(
            "this farm asks for yaks {min} or newer (this is {have}): upgrade with {UPGRADE_HINT}"
        )
    })
}

/// The warning for a farm whose `config.yaml` names a `timezone:` the tz
/// database does not know, `None` otherwise. Advice only: the command still
/// runs, on the machine's zone.
pub fn timezone_notice(root: &Path) -> Option<String> {
    read_config(root).timezone_problem()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaStatus {
    Compatible,
    Older(u32),
    Newer(u32),
}

/// Compare the farm's `.yaks/schema` marker against `SCHEMA`. A missing or
/// unparseable marker is treated as compatible (don't block hand-made farms).
pub fn schema_status(root: &Path) -> SchemaStatus {
    let Ok(raw) = fs::read_to_string(root.join("schema")) else {
        return SchemaStatus::Compatible;
    };
    let Ok(v) = raw.trim().parse::<u32>() else {
        return SchemaStatus::Compatible;
    };
    if v > SCHEMA {
        SchemaStatus::Newer(v)
    } else if v < SCHEMA {
        SchemaStatus::Older(v)
    } else {
        SchemaStatus::Compatible
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn farm_relative_reads_both_layouts() {
        use super::farm_relative as rel;
        assert_eq!(rel(".yaks/h/yaks/h-1.md"), "h/yaks/h-1.md");
        assert_eq!(rel("sub/.yaks/h/yaks/h-1.md"), "h/yaks/h-1.md");
        assert_eq!(rel("h/yaks/h-1.md"), "h/yaks/h-1.md");
        assert_eq!(rel("config.yaml"), "config.yaml");
        assert_eq!(rel(".yaks"), ".yaks");
        assert_eq!(rel(".yaks/"), "");
        assert_eq!(rel(".gitattributes"), ".gitattributes");
    }

    /// yaks-0370: `attach --caption` writes the markdown title; a plain link
    /// is unchanged, and a caption cannot break out of its quotes.
    #[test]
    fn attachment_link_titled_writes_an_escaped_title() {
        use super::attachment_link_titled as link;
        assert_eq!(link("y-1", "a.png", None), "![a](y-1/a.png)");
        assert_eq!(link("y-1", "a.png", Some("  ")), "![a](y-1/a.png)");
        assert_eq!(
            link("y-1", "my shot.png", Some("The login page\non mobile")),
            "![my shot](y-1/my%20shot.png \"The login page on mobile\")"
        );
        assert_eq!(
            link("y-1", "log.txt", Some("say \"hi\" \\ now")),
            "[log](y-1/log.txt \"say \\\"hi\\\" \\\\ now\")"
        );
    }

    /// yaks-c69d: `min_version:` warns an older binary (and only an older one).
    #[test]
    fn min_version_warns_only_an_older_yaks() {
        use super::{min_version_notice, read_config};
        let dir = std::env::temp_dir().join(format!("yaks-minver-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let with = |text: &str| {
            std::fs::write(dir.join("config.yaml"), text).unwrap();
            min_version_notice(&dir)
        };
        assert_eq!(with("herd: t\n"), None, "no floor, no warning");
        assert_eq!(with("min_version: 0.0.1\n"), None, "older floor");
        let have = crate::skills::version();
        assert_eq!(with(&format!("min_version: {have}\n")), None, "equal floor");
        let msg = with("min_version: \"v999.0.0\"\n").expect("a newer floor warns");
        assert!(msg.contains("999.0.0 or newer"), "{msg}");
        assert!(msg.contains(&format!("(this is {have})")), "{msg}");
        assert!(msg.contains("npm i -g @j15r/yaks@latest"), "{msg}");
        assert_eq!(read_config(&dir).min_version.as_deref(), Some("999.0.0"));
    }

    #[test]
    fn sync_interval_parses_seconds_and_units_and_off() {
        use super::{DEFAULT_SYNC_INTERVAL, parse_sync_interval, read_config};
        use std::time::Duration;
        let secs = |n| Some(Some(Duration::from_secs(n)));
        assert_eq!(parse_sync_interval("90"), secs(90));
        assert_eq!(parse_sync_interval("30s"), secs(30));
        assert_eq!(parse_sync_interval(" 5m "), secs(300));
        assert_eq!(parse_sync_interval("2H"), secs(7200));
        for off in ["0", "0m", "off", "OFF", "false"] {
            assert_eq!(parse_sync_interval(off), Some(None), "{off}");
        }
        for bad in ["", "soon", "-5", "5x", "m", "1.5m"] {
            assert_eq!(parse_sync_interval(bad), None, "{bad}");
        }
        // Through the config: absent -> 5m; set; off; a typo keeps the default.
        let dir = std::env::temp_dir().join(format!("yaks-syncint-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let read = |text: &str| {
            std::fs::write(dir.join("config.yaml"), text).unwrap();
            read_config(&dir).sync_interval
        };
        assert_eq!(read("herd: t\n"), Some(DEFAULT_SYNC_INTERVAL));
        assert_eq!(DEFAULT_SYNC_INTERVAL, Duration::from_secs(300));
        assert_eq!(read("sync_interval: 30s\n"), Some(Duration::from_secs(30)));
        assert_eq!(read("sync_interval: off\n"), None);
        assert_eq!(read("sync_interval: 0\n"), None);
        assert_eq!(
            read("sync_interval: \"5m\" # why\n"),
            Some(Duration::from_secs(300))
        );
        assert_eq!(read("sync_interval: soon\n"), Some(DEFAULT_SYNC_INTERVAL));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn timezone_is_a_farm_wide_iana_name_and_a_bad_one_falls_back_with_a_warning() {
        use super::{read_config, timezone_notice};
        use crate::zone::Zone;
        let dir = std::env::temp_dir().join(format!("yaks-tz-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let read = |text: &str| {
            std::fs::write(dir.join("config.yaml"), text).unwrap();
            read_config(&dir)
        };
        // Absent: the machine's zone, no warning.
        let c = read("herd: t\n");
        assert_eq!((c.timezone.clone(), c.zone()), (None, Zone::Machine));
        assert_eq!(timezone_notice(&dir), None);
        // Named: the compiled-in database's zone; quotes are fine.
        let c = read("timezone: \"America/New_York\"\n");
        assert_eq!(c.zone(), Zone::parse("America/New_York").unwrap());
        assert_eq!(timezone_notice(&dir), None);
        // Farm-wide: a herd block's `timezone:` is not read.
        let c = read("herds:\n  web:\n    timezone: Asia/Tokyo\n");
        assert_eq!((c.timezone.clone(), c.zone()), (None, Zone::Machine));
        // Unknown: the machine's zone, and a warning that names the value.
        let c = read("timezone: Mars/Olympus\n");
        assert_eq!(c.zone(), Zone::Machine);
        let msg = timezone_notice(&dir).expect("an unknown zone warns");
        assert!(
            msg.contains("Mars/Olympus") && msg.contains("machine"),
            "{msg}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::*;
    use crate::model::Status;

    fn sample() -> Task {
        Task {
            id: "yaksrs-6b8c".into(),
            title: "Task model: full fields + serialize (round-trip)".into(),
            kind: "task".into(),
            priority: 2,
            status: Status::Shaving,
            created: Some("2026-08-19T00:00:00Z".into()),
            parent: Some("yaksrs-6e21".into()),
            tags: vec!["rust".into()],
            depends_on: vec!["yaksrs-aaaa".into(), "yaksrs-bbbb".into()],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: crate::document::Document::new(
                "",
                Default::default(),
                "First line.\n\n---\n\u{25b8} 2026-08-19T02:00:00Z\nA note with an apostrophe: don't panic.",
            ),
        }
    }

    #[test]
    fn round_trip_preserves_all_fields() {
        let t = sample();
        let text = t.render();
        let parsed = Task::parse(&text).expect("should parse");
        assert_eq!(parsed, t);
    }

    #[test]
    fn prs_round_trip_as_a_block_list_after_source_and_parse_inline() {
        let mut t = sample();
        t.source = Some("https://example.com/PROJ-1".into());
        t.prs = vec![
            "https://github.com/o/r/pull/1".into(),
            "https://github.com/o/r/pull/2".into(),
        ];
        let text = t.render();
        assert!(
            text.contains(
                "source: https://example.com/PROJ-1\nprs:\n- https://github.com/o/r/pull/1\n\
                 - https://github.com/o/r/pull/2\n"
            ),
            "{text}"
        );
        assert_eq!(Task::parse(&text).unwrap(), t);

        // Inline form parses to the same list; an empty list is omitted.
        let inline = text.replace(
            "prs:\n- https://github.com/o/r/pull/1\n- https://github.com/o/r/pull/2\n",
            "prs: [https://github.com/o/r/pull/1, 'https://github.com/o/r/pull/2']\n",
        );
        assert_eq!(Task::parse(&inline).unwrap().prs, t.prs);
        t.prs.clear();
        assert!(!t.render().contains("prs:"));
    }

    /// Every yak file under `$YAKS_ROUNDTRIP_DIR` (a farm, or several) parses
    /// and every other markdown file as a [`crate::document::Document`] (a
    /// dok, session note, source, schema, attachment), and writes it back
    /// **in place** through the same writers the commands use. Run it on a
    /// copy of a farm that is a git checkout; `git diff --stat` there must
    /// be empty (yaks-8fb0's zero-diff gate):
    ///
    /// ```sh
    /// cp -R "$(yaks path)/." /tmp/rt && \
    ///   YAKS_ROUNDTRIP_DIR=/tmp/rt cargo test real_farms_round_trip -- --ignored \
    ///   && git -C /tmp/rt diff --stat
    /// ```
    ///
    /// It also checks that each yak re-parses equal and that a one-field edit
    /// changes only that key's lines. Ignored: run by hand.
    #[test]
    #[ignore]
    fn real_farms_round_trip() {
        let Ok(dir) = std::env::var("YAKS_ROUNDTRIP_DIR") else {
            return;
        };
        let mut stack = vec![PathBuf::from(dir)];
        let (mut yaks, mut docs, mut bad) = (0, 0, Vec::new());
        while let Some(d) = stack.pop() {
            for e in fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.file_name().is_some_and(|n| n == ".git") {
                    continue;
                }
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                if p.extension() != Some("md".as_ref()) {
                    continue;
                }
                let Ok(text) = fs::read_to_string(&p) else {
                    continue;
                };
                let in_yaks = p.parent().and_then(|x| x.file_name()) == Some("yaks".as_ref());
                if let Some(t) = Task::parse(&text).filter(|_| in_yaks) {
                    yaks += 1;
                    let again = Task::parse(&t.render()).unwrap();
                    if again != t {
                        bad.push(format!("{}: re-parse differs", p.display()));
                    }
                    // An edit of one field changes only that key's lines.
                    let mut edited = t.clone();
                    edited.priority = if t.priority == 1 { 2 } else { 1 };
                    let changed: Vec<String> = diff_lines(&text, &edited.render());
                    if !(changed.len() == 2
                        && changed.iter().all(|l| l[1..].starts_with("priority: "))
                        || changed.len() == 1 && changed[0].starts_with("+priority: "))
                    {
                        bad.push(format!(
                            "{}: a priority edit changed {changed:?}",
                            p.display()
                        ));
                    }
                    // Saved the way every command saves a yak, at its own path.
                    write::atomic_write(&p, &t.render()).unwrap();
                } else {
                    docs += 1;
                    let rel = p.to_string_lossy().to_string();
                    let dok = crate::doks::Dok::parse(&rel, &text);
                    write::atomic_write(&p, &dok.render()).unwrap();
                }
            }
        }
        eprintln!("{yaks} yaks and {docs} other documents loaded and saved in place");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// The lines of `a` and `b` that differ, `-` and `+` prefixed (a
    /// multiset difference: enough to say which lines an edit touched).
    fn diff_lines(a: &str, b: &str) -> Vec<String> {
        let mut left: Vec<&str> = a.lines().collect();
        let mut out = Vec::new();
        for l in b.lines() {
            match left.iter().position(|x| *x == l) {
                Some(i) => {
                    left.remove(i);
                }
                None => out.push(format!("+{l}")),
            }
        }
        out.extend(left.into_iter().map(|l| format!("-{l}")));
        out
    }

    #[test]
    fn nested_keys_of_an_unknown_field_never_shadow_built_in_ones() {
        let text = "---\nid: t-1\ntitle: real\nstatus: hairy\ntype: task\npriority: 3\nsources:\n  - id: file\n    title: nested\n    status: shorn\n---\n";
        let t = Task::parse(text).unwrap();
        assert_eq!(
            (t.id.as_str(), t.title.as_str(), t.status),
            ("t-1", "real", Status::Hairy)
        );
        assert_eq!(
            t.fields.get("sources").unwrap().to_json(),
            serde_json::json!([{"id": "file", "title": "nested", "status": "shorn"}])
        );
        assert_eq!(t.render(), text);
    }

    #[test]
    fn prs_do_not_disturb_unknown_frontmatter() {
        let text = "---\nid: t-1\ntitle: x\ntype: task\npriority: 3\nprs:\n- https://g/pull/1\n\
            assignee: alice\nreviewers:\n- bob\n---\n\nbody\n";
        let t = Task::parse(text).unwrap();
        assert_eq!(t.prs, ["https://g/pull/1"]);
        assert_eq!(
            t.extra().lines().collect::<Vec<_>>(),
            ["assignee: alice", "reviewers:", "- bob"]
        );
        let again = Task::parse(&t.render()).unwrap();
        assert_eq!(again, t);
    }

    #[test]
    fn verify_field_round_trips() {
        let mut t = sample();
        // A ': ' and apostrophes force YAML quoting; the round-trip must be exact.
        t.verify = Some("cargo test -- --ignored && echo 'ok: done'".into());
        let text = t.render();
        let parsed = Task::parse(&text).expect("should parse");
        assert_eq!(parsed.verify, t.verify);
        assert_eq!(parsed, t);
    }

    #[test]
    fn unknown_frontmatter_survives_a_round_trip() {
        // A farm written by a newer/other tool: fields this binary doesn't model,
        // both scalar and block-style, plus a real note. None may be dropped.
        let text = "---\n\
            id: yaksrs-9f0a\n\
            title: forward compat\n\
            type: task\n\
            priority: 3\n\
            assignee: alice\n\
            reviewers:\n\
            - bob\n\
            - carol\n\
            ---\n\
            Body.\n";
        let parsed = Task::parse(text).expect("should parse");
        // Unknown keys are captured verbatim, not lost to the `_ =>` arm.
        assert_eq!(
            parsed.extra().lines().collect::<Vec<_>>(),
            vec!["assignee: alice", "reviewers:", "- bob", "- carol"]
        );
        // ...and a re-render keeps them (after the known fields) and re-parses equal.
        let rendered = parsed.render();
        assert!(rendered.contains("assignee: alice"), "{rendered}");
        assert!(
            rendered.contains("reviewers:\n- bob\n- carol\n"),
            "{rendered}"
        );
        assert_eq!(Task::parse(&rendered).unwrap(), parsed);
    }

    #[test]
    fn timestamps_quoted_priority_plain_id_plain() {
        let text = sample().render();
        assert!(
            text.contains("\ncreated: '2026-08-19T00:00:00Z'\n"),
            "{text}"
        );
        assert!(text.contains("\npriority: 2\n"), "{text}");
        assert!(text.contains("\nid: yaksrs-6b8c\n"), "{text}");
        // Title has ": " so it must be single-quoted.
        assert!(text.contains("\ntitle: 'Task model: full fields"), "{text}");
        // Block list at column 0.
        assert!(
            text.contains("\ndepends_on:\n- yaksrs-aaaa\n- yaksrs-bbbb\n"),
            "{text}"
        );
    }

    #[test]
    fn quoting_escapes_apostrophes_and_round_trips() {
        // ": " forces single-quoting; the inner apostrophe must be doubled ('').
        let mut t = sample();
        t.title = "it's: a tricky one".into();
        let text = t.render();
        assert!(text.contains("title: 'it''s: a tricky one'"), "{text}");
        let parsed = Task::parse(&text).unwrap();
        assert_eq!(parsed.title, "it's: a tricky one");
    }

    #[test]
    fn plain_when_safe() {
        // Punctuation that does NOT require quoting stays plain and round-trips.
        let mut t = sample();
        t.title = "don't \"stop\" now".into();
        let text = t.render();
        assert!(text.contains("title: don't \"stop\" now\n"), "{text}");
        let parsed = Task::parse(&text).unwrap();
        assert_eq!(parsed.title, "don't \"stop\" now");
    }
}

#[cfg(test)]
mod move_tests {
    use super::*;
    use crate::model::Status;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root() -> PathBuf {
        let mut p = std::env::temp_dir();
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        p.push(format!("yaksrs-test-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn task(id: &str, status: Status) -> Task {
        Task {
            id: id.into(),
            title: "move me".into(),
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
            doc: Default::default(),
        }
    }

    #[test]
    fn config_parses_verify_map_and_block_closes() {
        let root = temp_root();
        // A key AFTER the nested verify block (vim_mode) must still parse — i.e.
        // the non-indented line closes the block.
        fs::write(
            root.join("config.yaml"),
            "prefix: yaks\nverify:\n  ui: cargo test docshots\n  cli: cargo test -p yaks\n  default: cargo test --workspace\nvim_mode: false\n",
        )
        .unwrap();
        let c = read_config(&root);
        assert_eq!(c.prefix, "yaks");
        assert!(!c.vim_mode, "vim_mode after the verify block still parsed");
        assert_eq!(
            c.verify.get("ui").map(String::as_str),
            Some("cargo test docshots")
        );
        assert_eq!(
            c.verify.get("cli").map(String::as_str),
            Some("cargo test -p yaks")
        );
        assert_eq!(
            c.verify.get("default").map(String::as_str),
            Some("cargo test --workspace")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn declare_herds_inserts_in_block_and_preserves_overrides() {
        // yaks-095a: adding a herd to an existing `herds:` block must land
        // INSIDE the block and leave comments + per-herd overrides intact.
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "herd: core\nverify:\n  default: cargo test\n\n# declared herds\nherds:\n  core:\n    default_priority: 1\n    verify:\n      default: make check\nvim_mode: true\n",
        )
        .unwrap();
        let added = declare_herds(&root, &["web".to_string(), "core".to_string()]).unwrap();
        assert_eq!(added, vec!["web".to_string()], "only the new herd is added");
        let text = fs::read_to_string(root.join("config.yaml")).unwrap();
        // Landed inside the block: before the next top-level key.
        let web_i = text.lines().position(|l| l.trim() == "web:").unwrap();
        let vim_i = text
            .lines()
            .position(|l| l.starts_with("vim_mode"))
            .unwrap();
        assert!(web_i < vim_i, "herd entry inside the block:\n{text}");
        // Comments and the per-herd override survive, and both herds resolve.
        assert!(text.contains("# declared herds"));
        let c = read_config(&root);
        assert_eq!(c.known_herds(), vec!["core".to_string(), "web".to_string()]);
        assert_eq!(c.default_priority_for("core"), 1);
        assert_eq!(
            c.resolve_verify(&[], Some("core")),
            Some("make check".to_string())
        );
        // Still the global lever for the new herd (cascade intact).
        assert_eq!(
            c.resolve_verify(&[], Some("web")),
            Some("cargo test".to_string())
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn declare_herds_seeds_a_new_block_with_existing_herds() {
        // With no `herds:` block, materializing one must also list the farm's
        // current herds (its default herd + prefixes on disk), or the pickers
        // would suddenly see only the merged-in herd.
        let root = temp_root();
        fs::write(root.join("config.yaml"), "herd: core\nvim_mode: true\n").unwrap();
        write::save(
            &root,
            &crate::model::Task {
                id: "ops-0001".into(),
                title: "t".into(),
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
            },
        )
        .unwrap();
        let added = declare_herds(&root, &["web".to_string()]).unwrap();
        assert_eq!(added, vec!["web".to_string()]);
        let known = read_config(&root).known_herds();
        assert_eq!(
            known,
            vec!["core".to_string(), "ops".to_string(), "web".to_string()],
            "new block keeps the config herd and on-disk prefixes"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn config_ignores_comments_inside_blocks() {
        // Regression (yaks-451d): an inline `#` comment inside the verify: (or
        // herds:) block must NOT terminate the block. Before the fix, the
        // comment line — having no `key: value` — reset the parser to Top, so
        // every entry after it (here cli/default) was silently dropped and
        // `yaks verify` failed to resolve a lever.
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "herd: yaks\n# a top-level comment\nverify:\n  # ui is the gate\n  ui: cargo test -p yaks\n  cli: cargo test -p yaks\n  default: cargo test --workspace\nherds:\n  # the real herd\n  yaks:\n  test:\n    # per-herd lever\n    verify:\n      default: echo test-lever\n",
        )
        .unwrap();
        let c = read_config(&root);
        assert_eq!(c.prefix, "yaks");
        // Every verify entry survives the interleaved comments.
        assert_eq!(
            c.verify.get("ui").map(String::as_str),
            Some("cargo test -p yaks")
        );
        assert_eq!(
            c.verify.get("cli").map(String::as_str),
            Some("cargo test -p yaks")
        );
        assert_eq!(
            c.verify.get("default").map(String::as_str),
            Some("cargo test --workspace")
        );
        // The herds: block and its per-herd verify also survive.
        assert_eq!(
            c.known_herds(),
            vec!["test".to_string(), "yaks".to_string()]
        );
        assert_eq!(
            c.resolve_verify(&[], Some("test")),
            Some("echo test-lever".to_string())
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn config_resolve_verify_precedence() {
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "verify:\n  ui: UI\n  cli: CLI\n  default: DEF\n",
        )
        .unwrap();
        let c = read_config(&root);
        // First of the yak's labels with an entry wins (label order, not config order).
        assert_eq!(
            c.resolve_verify(&["cli".into(), "ui".into()], None)
                .as_deref(),
            Some("CLI")
        );
        // No matching label -> the `default` entry.
        assert_eq!(
            c.resolve_verify(&["docs".into()], None).as_deref(),
            Some("DEF")
        );
        assert_eq!(c.resolve_verify(&[], None).as_deref(), Some("DEF"));
        let _ = fs::remove_dir_all(&root);

        // With no `default`, an unmatched label resolves to nothing.
        let root2 = temp_root();
        fs::write(root2.join("config.yaml"), "verify:\n  ui: UI\n").unwrap();
        let c2 = read_config(&root2);
        assert_eq!(c2.resolve_verify(&["docs".into()], None), None);
        assert_eq!(
            c2.resolve_verify(&["ui".into()], None).as_deref(),
            Some("UI")
        );
        let _ = fs::remove_dir_all(&root2);
    }

    #[test]
    fn config_parses_herds_and_cascades_global_to_herd() {
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "prefix: core\ndefault_type: task\ndefault_priority: 3\nverify:\n  default: cargo test\nherds:\n  core:\n    default_priority: 1\n    verify:\n      default: cargo test --workspace\n  web:\n    default_type: feature\n",
        )
        .unwrap();
        let c = read_config(&root);
        assert_eq!(c.known_herds(), vec!["core".to_string(), "web".to_string()]);
        // Scalars cascade global -> herd.
        assert_eq!(c.default_priority_for("core"), 1); // herd override
        assert_eq!(c.default_priority_for("web"), 3); // inherits global
        assert_eq!(c.default_type_for("web"), "feature"); // herd override
        assert_eq!(c.default_type_for("core"), "task"); // inherits global
        // verify cascades per lookup key: herd default, else global default.
        assert_eq!(
            c.resolve_verify(&[], Some("core")).as_deref(),
            Some("cargo test --workspace")
        );
        assert_eq!(
            c.resolve_verify(&[], Some("web")).as_deref(),
            Some("cargo test")
        );
        assert_eq!(c.resolve_verify(&[], None).as_deref(), Some("cargo test"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn move_edits_status_in_place_and_bumps_updated() {
        let root = temp_root();
        write::save(&root, &task("yaksrs-mv01", Status::Hairy)).unwrap();
        let path = task_path(&root, "yaksrs-mv01");
        assert!(path.is_file());

        assert_eq!(
            move_task(&root, "yaksrs-mv01", Status::Shaving, None).unwrap(),
            MoveOutcome::Moved
        );
        // The file stays put; only its `status:` changes (no `updated:`
        // stamp since schema 11).
        assert!(path.is_file());
        assert!(!root.join("shaving").exists() && !root.join("hairy").exists());

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("\nstatus: shaving\n"), "{text}");
        // The parser takes the status from the file, not the fallback.
        let moved = Task::parse(&text).unwrap();
        assert_eq!(moved.status, Status::Shaving);
        assert!(!text.contains("updated:"), "{text}");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn move_is_noop_when_already_there_and_reports_missing() {
        let root = temp_root();
        write::save(&root, &task("yaksrs-mv02", Status::Shorn)).unwrap();
        assert_eq!(
            move_task(&root, "yaksrs-mv02", Status::Shorn, None).unwrap(),
            MoveOutcome::AlreadyThere
        );
        assert_eq!(
            move_task(&root, "does-not-exist", Status::Hairy, None).unwrap(),
            MoveOutcome::NotFound
        );
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod note_tests {
    use super::append_note;

    #[test]
    fn with_description_replaces_the_description_and_keeps_the_notes_verbatim() {
        let notes = "---\n\u{25b8} 2026-01-01T00:00:00Z [joel]\n\nfirst   \n\n\n---\n\u{25b8} 2026-01-02T00:00:00Z\n\nsecond";
        // Empty description gains one; the notes are untouched.
        assert_eq!(
            crate::store::with_description(notes, "new"),
            format!("new\n\n{notes}")
        );
        // A description is replaced, a bare `---` rule inside it is not a note.
        let body = format!("old\n\n---\nrule\n\n{notes}");
        assert_eq!(
            crate::store::with_description(&body, "new\n"),
            format!("new\n\n{notes}")
        );
        // Emptied: only the notes remain.
        assert_eq!(crate::store::with_description(&body, "  \n"), notes);
        // No notes: the new description is the whole body.
        assert_eq!(crate::store::with_description("old", "new  "), "new");
        assert_eq!(crate::store::with_description("", "new"), "new");
    }

    #[test]
    fn append_note_on_empty_body_has_no_leading_blank() {
        assert_eq!(
            append_note("", "2026-01-01T00:00:00Z", None, "hi"),
            "---\n\u{25b8} 2026-01-01T00:00:00Z\n\nhi"
        );
    }

    #[test]
    fn append_note_separates_from_existing_body() {
        let out = append_note("Existing.\n", "2026-01-01T00:00:00Z", None, "second");
        assert_eq!(
            out,
            "Existing.\n\n---\n\u{25b8} 2026-01-01T00:00:00Z\n\nsecond"
        );
    }
}

#[cfg(test)]
mod graph_tests {
    use super::*;
    use crate::model::Status;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root() -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "yaksrs-graph-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn mk(root: &Path, id: &str, parent: Option<&str>) {
        let t = Task {
            id: id.into(),
            title: id.into(),
            kind: "task".into(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            parent: parent.map(String::from),
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Default::default(),
        };
        write::save(root, &t).unwrap();
    }

    #[test]
    fn dep_add_remove_lifecycle() {
        let root = temp_root();
        mk(&root, "yaksrs-a", None);
        mk(&root, "yaksrs-b", None);
        assert_eq!(
            add_dep(&root, "yaksrs-a", "yaksrs-b").unwrap(),
            DepOutcome::Added
        );
        assert_eq!(
            add_dep(&root, "yaksrs-a", "yaksrs-b").unwrap(),
            DepOutcome::AlreadyDep
        );
        assert_eq!(
            add_dep(&root, "yaksrs-a", "ghost").unwrap(),
            DepOutcome::DepNotFound
        );
        assert_eq!(
            add_dep(&root, "ghost", "yaksrs-b").unwrap(),
            DepOutcome::TaskNotFound
        );
        assert_eq!(
            load_task_by_id(&root, "yaksrs-a")
                .unwrap()
                .unwrap()
                .depends_on,
            vec!["yaksrs-b".to_string()]
        );
        assert_eq!(
            remove_dep(&root, "yaksrs-a", "yaksrs-b").unwrap(),
            DepOutcome::Removed
        );
        assert_eq!(
            remove_dep(&root, "yaksrs-a", "yaksrs-b").unwrap(),
            DepOutcome::NotDep
        );
        assert!(
            load_task_by_id(&root, "yaksrs-a")
                .unwrap()
                .unwrap()
                .depends_on
                .is_empty()
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reparent_rules() {
        let root = temp_root();
        mk(&root, "yaksrs-p", None);
        mk(&root, "yaksrs-c", None);
        mk(&root, "yaksrs-g", Some("yaksrs-c")); // g is a child of c
        assert!(matches!(
            reparent(&root, "yaksrs-c", Some("yaksrs-c".into())).unwrap(),
            Reparent::Error(_)
        ));
        assert!(matches!(
            reparent(&root, "yaksrs-c", Some("ghost".into())).unwrap(),
            Reparent::Error(_)
        ));
        assert!(matches!(
            reparent(&root, "yaksrs-c", Some("yaksrs-g".into())).unwrap(),
            Reparent::Error(_)
        ));
        assert_eq!(
            reparent(&root, "yaksrs-c", Some("yaksrs-p".into())).unwrap(),
            Reparent::Done {
                new_parent: Some("yaksrs-p".into())
            }
        );
        assert_eq!(
            load_task_by_id(&root, "yaksrs-c")
                .unwrap()
                .unwrap()
                .parent
                .as_deref(),
            Some("yaksrs-p")
        );
        assert!(matches!(
            reparent(&root, "yaksrs-c", Some("yaksrs-p".into())).unwrap(),
            Reparent::Error(_)
        ));
        assert_eq!(
            reparent(&root, "yaksrs-c", None).unwrap(),
            Reparent::Done { new_parent: None }
        );
        assert!(matches!(
            reparent(&root, "yaksrs-c", None).unwrap(),
            Reparent::Error(_)
        ));
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod schema_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root(schema: Option<&str>) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "yaksrs-schema-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        if let Some(v) = schema {
            fs::write(p.join("schema"), v).unwrap();
        }
        p
    }

    #[test]
    fn schema_gate() {
        assert_eq!(
            schema_status(&temp_root(Some("12"))),
            SchemaStatus::Compatible
        );
        assert_eq!(
            schema_status(&temp_root(Some("11"))),
            SchemaStatus::Older(11)
        );
        assert_eq!(
            schema_status(&temp_root(Some("10"))),
            SchemaStatus::Older(10)
        );
        assert_eq!(schema_status(&temp_root(Some("9"))), SchemaStatus::Older(9));
        assert_eq!(schema_status(&temp_root(Some("8"))), SchemaStatus::Older(8));
        assert_eq!(
            schema_status(&temp_root(Some("13\n"))),
            SchemaStatus::Newer(13)
        );
        assert_eq!(schema_status(&temp_root(Some("7"))), SchemaStatus::Older(7));
        assert_eq!(schema_status(&temp_root(Some("6"))), SchemaStatus::Older(6));
        assert_eq!(schema_status(&temp_root(Some("5"))), SchemaStatus::Older(5));
        assert_eq!(schema_status(&temp_root(Some("4"))), SchemaStatus::Older(4));
        assert_eq!(schema_status(&temp_root(Some("3"))), SchemaStatus::Older(3));
        // Schema 3 is the old layout (refused outright); schema 4 is the flat
        // layout one `yaks migrate` behind (refused with that remedy).
        assert!(old_layout(&temp_root(Some("3"))));
        assert!(!old_layout(&temp_root(Some("4"))));
        assert!(migration_refusal(&temp_root(Some("3"))).is_none());
        assert!(
            migration_refusal(&temp_root(Some("4")))
                .unwrap()
                .contains("yaks migrate")
        );
        assert!(
            migration_refusal(&temp_root(Some("5")))
                .unwrap()
                .contains("yaks migrate")
        );
        assert!(
            migration_refusal(&temp_root(Some("6")))
                .unwrap()
                .contains("yaks migrate")
        );
        assert!(
            migration_refusal(&temp_root(Some("7")))
                .unwrap()
                .contains("yaks migrate")
        );
        // Schema 8 is one `yaks migrate` behind now; the current schema is not.
        assert!(
            migration_refusal(&temp_root(Some("8")))
                .unwrap()
                .contains("yaks migrate")
        );
        // Schema 9 is one `yaks migrate` behind now too (sources: one file each).
        assert!(
            migration_refusal(&temp_root(Some("9")))
                .unwrap()
                .contains("yaks migrate")
        );
        // And 10 (schema 11: shards, links, `updated:` retired).
        assert!(
            migration_refusal(&temp_root(Some("10")))
                .unwrap()
                .contains("yaks migrate")
        );
        // And 11 (schema 12: sources filed by month).
        assert!(
            migration_refusal(&temp_root(Some("11")))
                .unwrap()
                .contains("yaks migrate")
        );
        assert!(migration_refusal(&temp_root(Some("12"))).is_none());
        assert!(migration_refusal(&temp_root(None)).is_none());
        assert_eq!(schema_status(&temp_root(None)), SchemaStatus::Compatible);
        assert_eq!(
            schema_status(&temp_root(Some("garbage"))),
            SchemaStatus::Compatible
        );
    }
}

#[cfg(test)]
mod init_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_dir() -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "yaksrs-init-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        p
    }

    #[test]
    fn init_creates_dirs_config_and_schema() {
        let base = temp_dir();
        let root = base.join(".yaks");
        let cfg = InitConfig {
            prefix: "acme".into(),
            default_type: "chore".into(),
            default_priority: 1,
            vim_mode: false,
        };
        assert!(matches!(init(&root, &cfg).unwrap(), InitOutcome::Created));

        // Flat layout: no status directories; yak files go in the root.
        for sub in ["hairy", "shaving", "shorn", "dead"] {
            assert!(!root.join(sub).exists(), "unexpected {sub}/");
        }
        assert_eq!(
            fs::read_to_string(root.join("schema")).unwrap(),
            format!("{SCHEMA}\n")
        );

        // The seeded config round-trips through the reader.
        let read = read_config(&root);
        assert_eq!(read.prefix, "acme");
        assert_eq!(read.default_type, "chore");
        assert_eq!(read.default_priority, 1);
        assert!(!read.vim_mode);

        // A fresh farm opens through YAKS_DIR and is empty.
        assert_eq!(
            discover_with(&base, Some(&root.display().to_string()))
                .unwrap()
                .root,
            root
        );
        assert!(load(&root, &[Status::Hairy]).unwrap().is_empty());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn init_refuses_to_clobber_existing_farm() {
        let base = temp_dir();
        let root = base.join(".yaks");
        assert!(matches!(
            init(&root, &InitConfig::default()).unwrap(),
            InitOutcome::Created
        ));
        // Drop a marker file, then re-init: it must be left untouched.
        fs::write(root.join("keep.md"), "x").unwrap();
        assert!(matches!(
            init(&root, &InitConfig::default()).unwrap(),
            InitOutcome::AlreadyExists
        ));
        assert_eq!(fs::read_to_string(root.join("keep.md")).unwrap(), "x");

        let _ = fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod discover_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    /// A fresh scratch dir. Under the system temp dir, outside any git repo.
    fn scratch() -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "yaksrs-discover-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn farm_at(dir: &Path) -> PathBuf {
        let root = dir.join(".yaks");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("config.yaml"), "herd: yak\n").unwrap();
        root
    }

    fn git(dir: &Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    fn canon(p: &Path) -> PathBuf {
        p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
    }

    #[test]
    fn outside_git_only_yaks_dir_finds_a_farm() {
        let base = scratch();
        let root = farm_at(&base);
        let msg = format!("{:#}", discover_with(&base, None).err().unwrap());
        assert!(msg.contains("not inside a git repository"), "{msg}");
        assert!(msg.contains("YAKS_DIR"), "{msg}");
        // The `.yaks` dir itself, the directory containing it, and relative.
        let abs = root.display().to_string();
        assert_eq!(discover_with(&base, Some(&abs)).unwrap().root, root);
        let parent = base.display().to_string();
        assert_eq!(discover_with(&base, Some(&parent)).unwrap().root, root);
        assert_eq!(
            canon(&discover_with(&base, Some(".yaks")).unwrap().root),
            canon(&root)
        );
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn yaks_dir_empty_is_unset_and_a_bad_value_or_a_file_is_an_error() {
        let base = scratch();
        assert!(discover_with(&base, Some("")).is_err());
        let bad = base.join("nope").display().to_string();
        let msg = format!("{:#}", discover_with(&base, Some(&bad)).err().unwrap());
        assert!(msg.contains("YAKS_DIR"), "{msg}");
        // Pointer files are gone (yaks-a99f): a file is not a farm.
        let farm = farm_at(&base.join("f"));
        let ptr = base.join("ptr");
        fs::write(&ptr, format!("path: {}\n", farm.display())).unwrap();
        assert!(discover_with(&base, Some(&ptr.display().to_string())).is_err());
        let _ = fs::remove_dir_all(&base);
    }

    // -- the farm is a branch (yaks-73f4) ------------------------------------

    /// A code repo on `main` with NO `.yaks/`, plus an orphan `yaks` branch
    /// holding only a farm, checked out (when `worktree`) beside it:
    /// `(base, code, Some(farm worktree))`.
    fn branch_repo(worktree: bool) -> (PathBuf, PathBuf, Option<PathBuf>) {
        let base = scratch();
        let code = base.join("code");
        fs::create_dir_all(code.join("src")).unwrap();
        fs::write(code.join("src/m.rs"), "fn main() {}\n").unwrap();
        git(&code, &["init", "-q", "-b", "main"]);
        git(&code, &["add", "."]);
        git(&code, &["commit", "-q", "-m", "code"]);
        let wt = base.join("farm");
        git(
            &code,
            &[
                "worktree",
                "add",
                "-q",
                "--orphan",
                "-b",
                "yaks",
                &wt.display().to_string(),
            ],
        );
        farm_at(&wt);
        git(&wt, &["add", ".yaks"]);
        git(&wt, &["commit", "-q", "-m", "yaks: seed"]);
        if !worktree {
            git(
                &code,
                &["worktree", "remove", "--force", &wt.display().to_string()],
            );
            return (base, code, None);
        }
        (base, code, Some(wt))
    }

    #[test]
    fn a_checkout_with_no_farm_finds_the_farm_branch_worktree() {
        let (base, code, wt) = branch_repo(true);
        let farm = canon(&wt.unwrap().join(".yaks"));
        assert!(!code.join(".yaks").exists(), "main carries no farm");
        assert_eq!(canon(&discover_with(&code, None).unwrap().root), farm);
        assert_eq!(
            canon(&discover_with(&code.join("src"), None).unwrap().root),
            farm
        );
        // A plain worktree of main, and a --shared clone (a Delta clone's shape).
        let side = base.join("side");
        git(
            &code,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "topic",
                &side.display().to_string(),
                "main",
            ],
        );
        assert_eq!(canon(&discover_with(&side, None).unwrap().root), farm);
        git(
            &base,
            &[
                "clone",
                "-q",
                "--shared",
                &code.display().to_string(),
                "clone",
            ],
        );
        assert_eq!(
            canon(&discover_with(&base.join("clone"), None).unwrap().root),
            farm
        );
        // The farm worktree itself resolves to its own .yaks/, and knows it is
        // a dedicated farm.
        let farm_wt = farm.parent().unwrap().to_path_buf();
        assert_eq!(canon(&discover_with(&farm_wt, None).unwrap().root), farm);
        assert_eq!(farm_branch(&farm).as_deref(), Some("yaks"));
        // A configured name wins over the default.
        git(&code, &["branch", "-q", "-m", "yaks", "yaks/team-a"]);
        git(&code, &["config", "yaks.branch", "yaks/team-a"]);
        // The configured name is read once per process (`farm_git`).
        forget_worktree_facts();
        assert_eq!(canon(&discover_with(&code, None).unwrap().root), farm);
        assert_eq!(farm_branch(&farm).as_deref(), Some("yaks/team-a"));
        let _ = fs::remove_dir_all(&base);
    }

    /// yaks-a99f: nothing in a checkout's tree is read. An in-tree `.yaks/`
    /// (an old committed farm, or leftovers) neither is the farm nor hides it.
    #[test]
    fn an_in_tree_dot_yaks_is_never_read() {
        let (base, code, wt) = branch_repo(true);
        let farm = canon(&wt.unwrap().join(".yaks"));
        let stale = farm_at(&code);
        fs::write(stale.join("y-0001.md"), "---\nid: y-0001\ntitle: t\n---\n").unwrap();
        assert_eq!(canon(&discover_with(&code, None).unwrap().root), farm);
        assert_eq!(
            canon(&discover_with(&code.join(".yaks"), None).unwrap().root),
            farm
        );
        // A `.yaks` FILE (a retired pointer) is ignored the same way.
        fs::remove_dir_all(&stale).unwrap();
        fs::write(code.join(".yaks"), "path: /nowhere\n").unwrap();
        assert_eq!(canon(&discover_with(&code, None).unwrap().root), farm);
        // With no farm branch, an in-tree farm is still not a farm.
        let (base2, code2, _) = branch_repo(false);
        git(&code2, &["branch", "-q", "-D", "yaks"]);
        farm_at(&code2);
        assert!(discover_with(&code2, None).is_err());
        let _ = fs::remove_dir_all(&base);
        let _ = fs::remove_dir_all(&base2);
    }

    /// `git config yaks.farm <checkout>`: this repository uses another
    /// repository's farm branch, and `yaks.herd` is its default herd.
    #[test]
    fn yaks_farm_names_another_repositorys_farm_branch() {
        let (base, owner, wt) = branch_repo(true);
        let farm = canon(&wt.unwrap().join(".yaks"));
        let other = base.join("other");
        fs::create_dir_all(&other).unwrap();
        git(&other, &["init", "-q", "-b", "main"]);
        git(&other, &["commit", "-q", "--allow-empty", "-m", "c"]);
        // Unset: this repo has no farm.
        assert!(discover_with(&other, None).is_err());
        // Any checkout of the owner works, relative paths included.
        git(&other, &["config", "yaks.farm", "../code/src"]);
        let d = discover_with(&other, None).unwrap();
        assert_eq!(canon(&d.root), farm);
        assert_eq!(d.prefix, None);
        git(&other, &["config", "yaks.herd", "web"]);
        assert_eq!(
            discover_with(&other, None).unwrap().prefix.as_deref(),
            Some("web")
        );
        // A git worktree of `other` and a --shared clone see the setting too.
        git(
            &base,
            &[
                "clone",
                "-q",
                "--shared",
                &other.display().to_string(),
                "oc",
            ],
        );
        let d = discover_with(&base.join("oc"), None).unwrap();
        assert_eq!(canon(&d.root), farm);
        assert_eq!(d.prefix.as_deref(), Some("web"));
        // YAKS_DIR still wins.
        let own = farm_at(&base.join("own"));
        assert_eq!(
            discover_with(&other, Some(&own.display().to_string()))
                .unwrap()
                .root,
            own
        );
        // A bad value names the fix; a repo with no farm branch says so.
        git(&other, &["config", "yaks.farm", "/nowhere/at/all"]);
        let msg = format!("{:#}", discover_with(&other, None).err().unwrap());
        assert!(
            msg.contains("yaks.farm") && msg.contains("not a git checkout"),
            "{msg}"
        );
        git(
            &other,
            &["config", "yaks.farm", &other.display().to_string()],
        );
        let msg = format!("{:#}", discover_with(&other, None).err().unwrap());
        assert!(
            msg.contains("no farm branch") && msg.contains("yaks init"),
            "{msg}"
        );
        let _ = owner;
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_farm_branch_without_a_worktree_is_an_error_naming_the_fix() {
        let (base, code, _) = branch_repo(false);
        let msg = format!(
            "{:#}",
            discover_with(&code, None).err().expect("no worktree")
        );
        assert!(msg.contains("the branch `yaks`"), "{msg}");
        assert!(msg.contains("worktree add"), "{msg}");
        assert!(msg.contains("YAKS_DIR"), "{msg}");
        // Only on origin (a fresh clone): same error.
        git(
            &base,
            &["clone", "-q", &code.display().to_string(), "fresh"],
        );
        let fresh = base.join("fresh");
        let msg = format!("{:#}", discover_with(&fresh, None).err().unwrap());
        assert!(msg.contains("the branch `yaks`"), "{msg}");
        // No farm branch at all: the old "no farm" error.
        git(&code, &["branch", "-q", "-D", "yaks"]);
        let msg = format!("{:#}", discover_with(&code, None).err().unwrap());
        assert!(msg.contains("yaks init"), "{msg}");
        // A checkout whose farm is its own .yaks/ is not a farm branch.
        let own = farm_at(&code);
        assert_eq!(farm_branch(&own), None);
        let _ = fs::remove_dir_all(&base);
    }

    fn bootstrap_home(base: &Path) -> impl Fn(&Path) -> PathBuf + '_ {
        move |_| base.join("data/farms/code-1234")
    }

    #[test]
    fn a_fresh_clone_gets_the_farm_worktree_on_first_use() {
        let (base, code, _) = branch_repo(false);
        git(
            &base,
            &["clone", "-q", &code.display().to_string(), "fresh"],
        );
        let fresh = base.join("fresh");
        // The read-only walk still only reports.
        assert!(discover_with(&fresh, None).is_err());
        assert!(!base.join("data").exists());
        let mut said = Vec::new();
        let d = discover_bootstrapping(&fresh.join("src"), None, bootstrap_home(&base), |l| {
            said.push(l.to_string())
        })
        .unwrap();
        let wt = canon(&base.join("data/farms/code-1234"));
        assert_eq!(canon(&d.root), wt.join(".yaks"));
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].contains("`yaks`") && said[0].contains("code-1234"),
            "{said:?}"
        );
        // The local branch tracks origin, so pull/push work with no setup.
        let up = std::process::Command::new("git")
            .arg("-C")
            .arg(&wt)
            .args(["rev-parse", "--abbrev-ref", "yaks@{upstream}"])
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&up.stdout).trim(), "origin/yaks");
        // The checkout itself is untouched, and a second run is silent.
        assert!(!fresh.join(".yaks").exists());
        let mut again = 0;
        let d2 =
            discover_bootstrapping(&fresh, None, bootstrap_home(&base), |_| again += 1).unwrap();
        assert_eq!(again, 0);
        assert_eq!(canon(&d2.root), wt.join(".yaks"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_local_branch_with_no_worktree_is_bootstrapped_and_a_deleted_one_is_recreated() {
        let (base, code, wt) = branch_repo(true);
        let wt = wt.unwrap();
        fs::remove_dir_all(&wt).unwrap(); // deleted by hand; git still lists it
        let d = discover_bootstrapping(&code, None, bootstrap_home(&base), |_| {}).unwrap();
        assert_eq!(
            canon(&d.root),
            canon(&base.join("data/farms/code-1234/.yaks"))
        );
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn bootstrap_refuses_a_shared_clone_and_an_occupied_home_and_no_branch_means_no_farm() {
        let (base, code, _) = branch_repo(false);
        git(
            &base,
            &[
                "clone",
                "-q",
                "--shared",
                &code.display().to_string(),
                "clone",
            ],
        );
        let clone = base.join("clone");
        let msg = format!(
            "{:#}",
            discover_bootstrapping(&clone, None, bootstrap_home(&base), |_| {})
                .err()
                .unwrap()
        );
        assert!(msg.contains("Delta clone") && msg.contains("code"), "{msg}");
        assert!(!base.join("data").exists(), "nothing created for a clone");
        // The place is taken by something else.
        fs::create_dir_all(base.join("data/farms/code-1234")).unwrap();
        let msg = format!(
            "{:#}",
            discover_bootstrapping(&code, None, bootstrap_home(&base), |_| {})
                .err()
                .unwrap()
        );
        assert!(msg.contains("already exists"), "{msg}");
        // No farm branch anywhere: the plain "no farm" error, nothing created.
        git(&code, &["branch", "-q", "-D", "yaks"]);
        fs::remove_dir_all(base.join("data")).unwrap();
        let msg = format!(
            "{:#}",
            discover_bootstrapping(&code, None, bootstrap_home(&base), |_| {})
                .err()
                .unwrap()
        );
        assert!(msg.contains("yaks init"), "{msg}");
        assert!(!base.join("data").exists());
        let _ = fs::remove_dir_all(&base);
    }

    /// yaks-8a92: a farm branch worktree on an old schema whose upstream is
    /// already migrated is behind, and is told to fast-forward, not migrate.
    #[test]
    fn a_stale_farm_whose_upstream_is_migrated_is_told_to_fast_forward() {
        let (base, _code, wt) = branch_repo(true);
        let wt = wt.unwrap();
        let root = wt.join(".yaks");
        fs::write(root.join("schema"), "7\n").unwrap();
        git(&wt, &["add", ".yaks"]);
        git(&wt, &["commit", "-q", "-m", "schema 7"]);
        let remote = base.join("remote.git");
        git(
            &base,
            &["init", "-q", "--bare", &remote.display().to_string()],
        );
        git(
            &wt,
            &["remote", "add", "origin", &remote.display().to_string()],
        );
        git(&wt, &["push", "-q", "-u", "origin", "yaks"]);
        // Upstream on the same old schema: migrate, but sync first.
        let msg = migration_refusal(&root).unwrap();
        assert!(
            msg.contains("yaks migrate") && msg.contains("yaks sync"),
            "{msg}"
        );
        // Another machine migrated and pushed; this checkout is behind.
        fs::write(root.join("schema"), format!("{SCHEMA}\n")).unwrap();
        git(&wt, &["commit", "-q", "-am", "migrated"]);
        git(&wt, &["push", "-q", "origin", "yaks"]);
        git(&wt, &["reset", "-q", "--hard", "HEAD~1"]);
        let msg = migration_refusal(&root).unwrap();
        assert!(
            msg.contains("origin/yaks") && msg.contains("yaks sync"),
            "{msg}"
        );
        assert!(msg.contains("don't migrate"), "{msg}");
        assert!(!msg.contains("git -C"), "no git command to copy: {msg}");
        let _ = fs::remove_dir_all(&base);
    }

    // -- the farm at the branch root (yaks-6ffd) -----------------------------

    /// [`branch_repo`] with the farm at the branch ROOT: `config.yaml` and
    /// `schema` at the top of the `yaks` branch, no `.yaks/`.
    fn root_branch_repo() -> (PathBuf, PathBuf, PathBuf) {
        let base = scratch();
        let code = base.join("code");
        fs::create_dir_all(&code).unwrap();
        git(&code, &["init", "-q", "-b", "main"]);
        fs::write(code.join("a.txt"), "a\n").unwrap();
        git(&code, &["add", "."]);
        git(&code, &["commit", "-q", "-m", "code"]);
        let wt = base.join("farm");
        git(
            &code,
            &[
                "worktree",
                "add",
                "-q",
                "--orphan",
                "-b",
                "yaks",
                &wt.display().to_string(),
            ],
        );
        fs::write(wt.join("config.yaml"), "herd: yak\n").unwrap();
        fs::write(wt.join("schema"), format!("{SCHEMA}\n")).unwrap();
        git(&wt, &["add", "."]);
        git(&wt, &["commit", "-q", "-m", "yaks: seed"]);
        (base, code, wt)
    }

    #[test]
    fn farm_root_in_tells_the_layouts_apart() {
        let base = scratch();
        // Nothing: no farm.
        assert_eq!(farm_root_in(&base), None);
        // The `.yaks/` layout.
        fs::create_dir_all(base.join(".yaks")).unwrap();
        assert_eq!(farm_root_in(&base), Some(base.join(".yaks")));
        // A config at the top wins over a `.yaks/` beside it (the stub).
        fs::write(base.join(".yaks/schema"), "9\n").unwrap();
        fs::write(base.join("config.yaml"), "herd: y\n").unwrap();
        assert_eq!(farm_root_in(&base), Some(base.clone()));
        // A bare schema at the top is a root farm too, but a `.yaks/` dir wins.
        let b2 = scratch();
        fs::write(b2.join("schema"), "8\n").unwrap();
        assert_eq!(farm_root_in(&b2), Some(b2.clone()));
        let _ = fs::remove_dir_all(&base);
        let _ = fs::remove_dir_all(&b2);
    }

    #[test]
    fn a_branch_with_the_farm_at_its_root_is_found_and_is_a_farm_branch() {
        let (base, code, wt) = root_branch_repo();
        let found = discover_with(&code, None).unwrap().root;
        assert_eq!(canon(&found), canon(&wt));
        let fg = farm_git(&found).expect("a farm branch at the root layout");
        assert_eq!(fg.prefix, "");
        assert_eq!(canon(&fg.top), canon(&wt));
        assert_eq!(fg.repo_path("h/yaks/h-1.md"), "h/yaks/h-1.md");
        assert_eq!(farm_branch(&found).as_deref(), Some("yaks"));
        // The same through a stub `.yaks/schema`: the root layout still wins.
        fs::create_dir_all(wt.join(".yaks")).unwrap();
        fs::write(wt.join(".yaks/schema"), "9\n").unwrap();
        assert_eq!(canon(&discover_with(&code, None).unwrap().root), canon(&wt));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn the_dot_yaks_layout_has_the_dot_yaks_prefix() {
        let (base, code, wt) = branch_repo(true);
        let found = discover_with(&code, None).unwrap().root;
        assert_eq!(canon(&found), canon(&wt.unwrap().join(".yaks")));
        let fg = farm_git(&found).expect("a farm branch");
        assert_eq!(fg.prefix, ".yaks/");
        assert_eq!(fg.repo_path("h/yaks/h-1.md"), ".yaks/h/yaks/h-1.md");
        // A `YAKS_DIR` scratch farm is no farm branch, in either layout.
        let plain = scratch();
        assert!(farm_git(&farm_at(&plain)).is_none());
        let _ = fs::remove_dir_all(&base);
        let _ = fs::remove_dir_all(&plain);
    }

    #[test]
    fn init_writes_a_farm_at_a_branch_root_and_refuses_an_existing_one() {
        let base = scratch();
        let cfg = InitConfig {
            prefix: "acme".into(),
            default_type: "chore".into(),
            default_priority: 1,
            vim_mode: false,
        };
        // The directory exists already (a worktree): the markers decide.
        assert!(matches!(init(&base, &cfg).unwrap(), InitOutcome::Created));
        assert!(base.join("config.yaml").is_file());
        assert_eq!(
            fs::read_to_string(base.join("schema")).unwrap(),
            format!("{SCHEMA}\n")
        );
        assert!(matches!(
            init(&base, &cfg).unwrap(),
            InitOutcome::AlreadyExists
        ));
        // An existing `.yaks/` is a farm whatever it holds.
        let b2 = scratch();
        fs::create_dir_all(b2.join(".yaks")).unwrap();
        assert!(matches!(
            init(&b2.join(".yaks"), &cfg).unwrap(),
            InitOutcome::AlreadyExists
        ));
        let _ = fs::remove_dir_all(&base);
        let _ = fs::remove_dir_all(&b2);
    }

    #[test]
    fn a_stale_root_layout_farm_reads_the_upstream_schema_at_the_root() {
        let (base, _code, wt) = root_branch_repo();
        fs::write(wt.join("schema"), "7\n").unwrap();
        git(&wt, &["commit", "-q", "-am", "schema 7"]);
        let remote = base.join("remote.git");
        git(
            &base,
            &["init", "-q", "--bare", &remote.display().to_string()],
        );
        git(
            &wt,
            &["remote", "add", "origin", &remote.display().to_string()],
        );
        git(&wt, &["push", "-q", "-u", "origin", "yaks"]);
        fs::write(wt.join("schema"), format!("{SCHEMA}\n")).unwrap();
        git(&wt, &["commit", "-q", "-am", "migrated"]);
        git(&wt, &["push", "-q", "origin", "yaks"]);
        git(&wt, &["reset", "-q", "--hard", "HEAD~1"]);
        let msg = migration_refusal(&wt).unwrap();
        assert!(
            msg.contains("origin/yaks") && msg.contains("yaks sync"),
            "{msg}"
        );
        let _ = fs::remove_dir_all(&base);
    }

    /// yaks-07ff: `yaks sync` on a checkout behind an upstream another
    /// machine migrated fast-forwards to it; with commits of its own on the
    /// old schema, or with the upstream not yet migrated, it refuses and
    /// touches nothing.
    #[test]
    fn sync_catches_a_stale_farm_up_to_its_migrated_upstream() {
        let (base, _code, wt) = root_branch_repo();
        fs::write(wt.join("schema"), "7\n").unwrap();
        git(&wt, &["commit", "-q", "-am", "schema 7"]);
        let remote = base.join("remote.git");
        git(
            &base,
            &["init", "-q", "--bare", &remote.display().to_string()],
        );
        git(
            &wt,
            &["remote", "add", "origin", &remote.display().to_string()],
        );
        git(&wt, &["push", "-q", "-u", "origin", "yaks"]);
        let opts = crate::sync::Opts::default();
        // Nobody has migrated yet: it needs `yaks migrate`, nothing moves.
        let err = format!("{:#}", crate::sync::run(&wt, &opts).unwrap_err());
        assert!(err.contains("yaks migrate"), "{err}");
        assert_eq!(fs::read_to_string(wt.join("schema")).unwrap(), "7\n");
        // Another machine migrates and pushes; this checkout is behind.
        fs::write(wt.join("schema"), format!("{SCHEMA}\n")).unwrap();
        git(&wt, &["commit", "-q", "-am", "migrated"]);
        git(&wt, &["push", "-q", "origin", "yaks"]);
        git(&wt, &["reset", "-q", "--hard", "HEAD~1"]);
        // A commit of its own on the old schema: refused, nothing moves.
        fs::write(wt.join("note.md"), "mine\n").unwrap();
        git(&wt, &["add", "note.md"]);
        git(&wt, &["commit", "-q", "-m", "mine"]);
        let err = format!("{:#}", crate::sync::run(&wt, &opts).unwrap_err());
        assert!(err.contains("1 commit(s) of its own"), "{err}");
        assert_eq!(fs::read_to_string(wt.join("schema")).unwrap(), "7\n");
        // Without it, sync fast-forwards to the migrated upstream.
        git(&wt, &["reset", "-q", "--hard", "HEAD~1"]);
        let report = crate::sync::run(&wt, &opts).unwrap().render();
        assert!(report.contains("caught up"), "{report}");
        assert_eq!(
            fs::read_to_string(wt.join("schema")).unwrap(),
            format!("{SCHEMA}\n")
        );
        assert!(migration_refusal(&wt).is_none());
        let _ = fs::remove_dir_all(&base);
    }

    // -- one farm worktree per repository (yaks-35b5) -------------------------

    #[test]
    fn remote_urls_normalize_to_host_and_path() {
        for url in [
            "https://github.com/Org/repo",
            "https://github.com/Org/repo.git",
            "https://GitHub.com/Org/repo/",
            "https://user:token@github.com/Org/repo.git",
            "ssh://git@github.com:22/Org/repo.git",
            "git@github.com:Org/repo.git",
            "github.com:Org/repo",
        ] {
            assert_eq!(
                normalize_remote_url(url).as_deref(),
                Some("github.com/Org/repo"),
                "{url}"
            );
        }
        assert_eq!(
            normalize_remote_url("/src/repo/.git").as_deref(),
            Some("/src/repo")
        );
        assert_eq!(
            normalize_remote_url("file:///src/repo.git").as_deref(),
            Some("/src/repo")
        );
        assert_eq!(normalize_remote_url("  "), None);
    }

    /// The human's checkout and Delta's managed bare repo are unrelated git
    /// dirs holding one repository: with one `origin` they get one farm home,
    /// named after the repository (not `repository`, the bare repo's name).
    #[test]
    fn git_dirs_with_one_origin_share_a_farm_home() {
        let (base, code, _) = branch_repo(false);
        let bare = base.join("repository.git");
        git(
            &base,
            &[
                "clone",
                "-q",
                "--bare",
                &code.display().to_string(),
                &bare.display().to_string(),
            ],
        );
        let env = |k: &str| (k == "XDG_DATA_HOME").then(|| "/xdg".to_string());
        // No origin: each git dir has its own home, named after its directory.
        let own = farm_home_with(&code, env);
        assert!(
            own.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("code-")
        );
        git(
            &code,
            &["remote", "add", "origin", "https://github.com/o/schism.git"],
        );
        git(
            &bare,
            &["remote", "set-url", "origin", "git@github.com:o/schism"],
        );
        let a = farm_home_with(&code, env);
        let b = farm_home_with(&bare, env);
        assert_eq!(a, b);
        assert!(
            a.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("schism-"),
            "{a:?}"
        );
        assert_ne!(a, own);
        let _ = fs::remove_dir_all(&base);
    }

    /// A git dir with no farm worktree of its own adopts the one another git
    /// dir of the same repository made at the shared home, and nothing else.
    #[test]
    fn a_farm_worktree_at_the_shared_home_is_adopted_by_the_same_repository_only() {
        let (base, code, wt) = branch_repo(true);
        let wt = canon(&wt.unwrap());
        let bare = base.join("repository.git");
        git(
            &base,
            &[
                "clone",
                "-q",
                "--bare",
                &code.display().to_string(),
                &bare.display().to_string(),
            ],
        );
        // The checkout has no origin yet (the bare clone's is the checkout's
        // path): nothing names them as one repository.
        assert_eq!(shared_farm_worktree(&bare, "yaks", &wt), None);
        git(
            &code,
            &["remote", "add", "origin", "https://github.com/o/schism.git"],
        );
        git(
            &bare,
            &["remote", "set-url", "origin", "git@github.com:o/schism"],
        );
        assert_eq!(shared_farm_worktree(&bare, "yaks", &wt), Some(wt.clone()));
        // Another branch, another repository, or no farm there: not adopted.
        assert_eq!(shared_farm_worktree(&bare, "other", &wt), None);
        git(
            &bare,
            &["remote", "set-url", "origin", "git@github.com:o/elsewhere"],
        );
        assert_eq!(shared_farm_worktree(&bare, "yaks", &wt), None);
        assert_eq!(
            shared_farm_worktree(&bare, "yaks", &base.join("nope")),
            None
        );
        let _ = fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod replied_tests {
    use super::*;

    fn task_with(needs: Option<&str>, notes: &[(&str, Option<&str>, &str)]) -> Task {
        let mut body = String::new();
        for (ts, actor, text) in notes {
            body = append_note(&body, ts, *actor, text);
        }
        Task {
            id: "t-1".into(),
            title: "t".into(),
            kind: "task".into(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: needs.map(String::from),
            verify: None,
            doc: crate::document::Document::new("", Default::default(), body),
        }
    }

    fn ask(who: &str) -> String {
        ask_text("human", Some(who))
    }

    #[test]
    fn a_plain_note_by_someone_else_after_the_ask_is_a_reply() {
        let t = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
            ],
        );
        assert!(is_replied(&t));
    }

    #[test]
    fn the_askers_own_latest_note_is_not_a_reply() {
        // The asker adding to its own question, or a human ask the asker
        // follows with a note, is not a reply.
        let own = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("coord"), "more context"),
            ],
        );
        assert!(!is_replied(&own));
        let just_asked = task_with(
            Some("human"),
            &[("2026-01-01T00:00:00Z", Some("coord"), &ask("which?"))],
        );
        assert!(!is_replied(&just_asked));
        // Spec: the LATEST note decides, so a reply the asker then talks over
        // is no longer flagged.
        let talked_over = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
                ("2026-01-01T00:02:00Z", Some("coord"), "thanks"),
            ],
        );
        assert!(!is_replied(&talked_over));
    }

    #[test]
    fn moved_and_pickup_entries_are_not_replies() {
        let t = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                (
                    "2026-01-01T00:01:00Z",
                    Some("joel"),
                    &transition_text(Status::Shorn, Status::Hairy),
                ),
                ("2026-01-01T00:02:00Z", Some("joel"), &pickup_text(None)),
            ],
        );
        assert!(!is_replied(&t));
    }

    /// `agent_why` reads the latest ask/request marker: a request (alone or
    /// after an answered ask) is `Requested`; an answered ask or a hand-set
    /// `needs: agent` is `Answered`; a yak not awaiting an agent has none.
    #[test]
    fn agent_why_follows_the_latest_ask_or_request_marker() {
        let requested = task_with(
            Some("agent"),
            &[(
                "2026-01-01T00:00:00Z",
                Some("joel"),
                &request_text(Some("tidy")),
            )],
        );
        assert_eq!(agent_why(&requested), Some(AgentWhy::Requested));
        let answered = task_with(
            Some("agent"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
            ],
        );
        assert_eq!(agent_why(&answered), Some(AgentWhy::Answered));
        let request_after_answer = task_with(
            Some("agent"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
                ("2026-01-01T00:02:00Z", Some("joel"), &request_text(None)),
            ],
        );
        assert_eq!(agent_why(&request_after_answer), Some(AgentWhy::Requested));
        assert_eq!(
            agent_why(&task_with(Some("agent"), &[])),
            Some(AgentWhy::Answered)
        );
        assert_eq!(agent_why(&task_with(Some("human"), &[])), None);
        assert_eq!(agent_why(&task_with(None, &[])), None);
    }

    #[test]
    fn an_earlier_ask_is_superseded_by_the_latest_one() {
        // Reply to the first ask, then a second ask by someone else: the
        // reference point is the latest ask, so nothing has replied to it yet.
        let t = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("one?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "A"),
                ("2026-01-01T00:02:00Z", Some("agt"), &ask("two?")),
            ],
        );
        assert!(!is_replied(&t));
    }

    #[test]
    fn only_a_yak_awaiting_a_human_with_a_known_asker_can_be_replied() {
        let notes = [
            ("2026-01-01T00:00:00Z", Some("coord"), ask("which?")),
            ("2026-01-01T00:01:00Z", Some("joel"), "B".to_string()),
        ];
        let notes: Vec<_> = notes.iter().map(|(a, b, c)| (*a, *b, c.as_str())).collect();
        assert!(!is_replied(&task_with(Some("agent"), &notes)));
        assert!(!is_replied(&task_with(None, &notes)));
        // A `needs:` with no `asked:` note (hand-set, or pre-marker) has no
        // known asker: never flagged.
        let legacy = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), "which?"),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
            ],
        );
        assert!(!is_replied(&legacy));
    }
}

#[cfg(test)]
mod layout_tests {
    //! The flat layout (schema 4), and the refusal of the old one.
    use super::*;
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
}

/// The new note shape (`#### <ts>` heading, italic `*actor · key: value*`
/// line, no `---`) beside the old one: the reader accepts both, the writer
/// follows the farm's schema, and `convert_notes` is pure and idempotent.
#[cfg(test)]
mod note_shape_tests {
    use super::*;

    fn n(ts: &str, actor: Option<&str>, meta: &[(&str, &str)], text: &str) -> NoteEntry {
        NoteEntry {
            ts: ts.into(),
            actor: actor.map(String::from),
            meta: meta
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            text: text.into(),
        }
    }

    /// `notes` appended to `desc` in `shape`.
    fn build(shape: NoteShape, desc: &str, notes: &[NoteEntry]) -> String {
        notes
            .iter()
            .fold(desc.to_string(), |b, e| append_entry_in(shape, &b, e))
    }

    #[test]
    fn the_new_shape_is_a_heading_an_italic_line_and_the_text() {
        let body = append_note_meta_in(
            NoteShape::New,
            "Desc.",
            "2026-11-04T22:13:03Z",
            Some("linkplan-lead"),
            &[("kind", "move"), ("from", "hairy"), ("to", "shaving")],
            "moved: hairy -> shaving",
        );
        assert_eq!(
            body,
            "Desc.\n\n#### 2026-11-04T22:13:03Z\n\n\
             *linkplan-lead · kind: move · from: hairy · to: shaving*\n\n\
             moved: hairy -> shaving"
        );
        assert!(!body.contains("---"), "no separator");
        // No actor, no metadata: no italic line at all.
        assert_eq!(
            append_note_meta_in(NoteShape::New, "", "2026-01-01T00:00:00Z", None, &[], "hi"),
            "#### 2026-01-01T00:00:00Z\n\nhi"
        );
        // An actor with no metadata.
        assert_eq!(
            append_note_meta_in(
                NoteShape::New,
                "D",
                "2026-01-01T00:00:00Z",
                Some("a"),
                &[],
                "hi"
            ),
            "D\n\n#### 2026-01-01T00:00:00Z\n\n*a*\n\nhi"
        );
    }

    #[test]
    fn both_shapes_parse_to_the_same_entries() {
        let notes = vec![
            n(
                "2026-11-04T22:13:03Z",
                Some("a"),
                &[("kind", "move")],
                "one",
            ),
            n("2026-11-04T22:13:03Z", None, &[], "two\n\nparagraphs"),
            n("2026-11-04T22:13:04Z", Some("opus@joel"), &[], "three"),
            n("2026-11-04T22:13:05Z", None, &[("kind", "snooze")], "four"),
        ];
        let old = build(NoteShape::Old, "Desc.", &notes);
        let new = build(NoteShape::New, "Desc.", &notes);
        assert_ne!(old, new);
        assert_eq!(parse_notes(&old), notes);
        assert_eq!(parse_notes(&new), notes);
        assert_eq!(body_shape(&old), Some(NoteShape::Old));
        assert_eq!(body_shape(&new), Some(NoteShape::New));
        assert_eq!(description(&new), "Desc.");
        assert_eq!(description(&old), "Desc.");
    }

    #[test]
    fn awkward_actors_and_values_round_trip() {
        let notes = vec![
            n(
                "2026-01-01T00:00:00Z",
                Some("a · b"),
                &[("k", "x · y")],
                "t",
            ),
            n(
                "2026-01-01T00:00:01Z",
                Some("'q"),
                &[("k", "'quoted'")],
                "t",
            ),
            n("2026-01-01T00:00:02Z", Some("\"dq"), &[("k", "\"dq")], "t"),
            n(
                "2026-01-01T00:00:03Z",
                Some("o'brien"),
                &[("k", "it's · fine")],
                "t",
            ),
            n("2026-01-01T00:00:04Z", Some("foo:"), &[("k", "")], "t"),
            n("2026-01-01T00:00:05Z", Some("-"), &[("k", "a: b")], "t"),
            n("2026-01-01T00:00:06Z", Some("star*"), &[("k", "v*")], "t"),
            n("2026-01-01T00:00:07Z", Some("*lead"), &[("k", "· x")], "t"),
            n(
                "2026-01-01T00:00:08Z",
                Some("delta:Fix (bug) in x"),
                &[],
                "t",
            ),
            n("2026-01-01T00:00:09Z", Some("kind: x"), &[], "t"),
        ];
        for shape in [NoteShape::Old, NoteShape::New] {
            let body = build(shape, "", &notes);
            assert_eq!(parse_notes(&body), notes, "{shape:?}\n{body}");
        }
        // The same entries, old in, converted, new out.
        let (new, count) = convert_notes(&build(NoteShape::Old, "D", &notes));
        assert_eq!(count, notes.len());
        assert_eq!(parse_notes(&new), notes, "{new}");
    }

    #[test]
    fn a_text_that_opens_with_an_italic_line_is_not_taken_for_one() {
        let notes = vec![
            n("2026-01-01T00:00:00Z", None, &[], "*note: done*\n\nbody"),
            n("2026-01-01T00:00:01Z", None, &[], "*emphasis*"),
            n("2026-01-01T00:00:02Z", Some("a"), &[], "*note: done*"),
        ];
        let body = build(NoteShape::New, "", &notes);
        assert_eq!(parse_notes(&body), notes, "{body}");
    }

    #[test]
    fn a_heading_inside_a_fence_or_with_other_text_is_not_a_note() {
        let text = "Like this:\n\n```text\n#### 2026-01-09T00:00:00Z\n\n*fake*\n\nhi\n```\n\n\
                    #### Not a timestamp\n\n#### 2026-13-45\n\nend";
        let body = build(
            NoteShape::New,
            "Desc.",
            &[
                n("2026-01-01T00:00:00Z", Some("a"), &[], text),
                n("2026-01-02T00:00:00Z", Some("a"), &[], "next"),
            ],
        );
        let notes = parse_notes(&body);
        assert_eq!(notes.len(), 2, "{body}");
        assert_eq!(notes[0].text, text);
        assert_eq!(note_starts(&body.lines().collect::<Vec<_>>()).len(), 2);
        // Unclosed fence in one note does not swallow the next.
        let body = build(
            NoteShape::New,
            "",
            &[
                n("2026-01-01T00:00:00Z", None, &[], "```\nopen"),
                n("2026-01-02T00:00:00Z", None, &[], "next"),
            ],
        );
        assert_eq!(parse_notes(&body).len(), 2);
    }

    #[test]
    fn a_note_whose_text_has_headings_parses_by_the_timestamp_heading_only() {
        let text = "## Findings\n\n### Detail\n\n#### Sub\n\nbody";
        let notes = vec![
            n("2026-01-01T00:00:00Z", Some("a"), &[], text),
            n("2026-01-02T00:00:00Z", Some("a"), &[], "after"),
        ];
        let body = build(NoteShape::New, "", &notes);
        assert_eq!(parse_notes(&body), notes);
    }

    #[test]
    fn convert_notes_converts_old_to_new_and_is_idempotent() {
        let old = "Desc.\n\n---\n\n## kept rule above\n\n---\n\u{25b8} 2026-11-04T22:13:03Z [a]\nkind: move\nfrom: hairy\nto: shaving\n---\n\nmoved: hairy -> shaving\n\n---\n\u{25b8} 2026-11-04T22:13:03Z\nschema-4 text right under\n\n---\n\u{25b8} 2026-11-04T22:14:00Z [b]\n\n```text\n---\n\u{25b8} 2026-01-01T00:00:00Z [fake]\n```";
        let (new, count) = convert_notes(old);
        assert_eq!(count, 3);
        assert_eq!(
            new,
            "Desc.\n\n---\n\n## kept rule above\n\n\
             #### 2026-11-04T22:13:03Z\n\n*a · kind: move · from: hairy · to: shaving*\n\nmoved: hairy -> shaving\n\n\
             #### 2026-11-04T22:13:03Z\n\nschema-4 text right under\n\n\
             #### 2026-11-04T22:14:00Z\n\n*b*\n\n```text\n---\n\u{25b8} 2026-01-01T00:00:00Z [fake]\n```"
        );
        assert_eq!(parse_notes(&new), parse_notes(old));
        assert_eq!(description(&new), description(old));
        // Idempotent: a converted body, or one with no notes, is returned as is.
        assert_eq!(convert_notes(&new), (new.clone(), 0));
        assert_eq!(
            convert_notes("just a description"),
            ("just a description".into(), 0)
        );
        assert_eq!(convert_notes(""), (String::new(), 0));
    }

    #[test]
    fn convert_notes_leaves_a_body_it_cannot_carry_alone() {
        // A `#### <timestamp>` outside a fence would become a note of its own.
        let old = "Desc\n\n#### 2026-01-01T00:00:00Z\n\n---\n\u{25b8} 2026-01-02T00:00:00Z\n\nx";
        assert_eq!(convert_notes(old), (old.to_string(), 0));
        // A timestamp the heading cannot carry.
        let old = "---\n\u{25b8} t1 [a]\n\nx";
        assert_eq!(convert_notes(old), (old.to_string(), 0));
    }

    #[test]
    fn a_body_never_mixes_shapes_when_appended_to() {
        let new = append_note_meta_in(NoteShape::New, "D", "2026-01-01T00:00:00Z", None, &[], "a");
        // An old-shape farm shape asked for, a new-shape body: stays new.
        let more =
            append_note_meta_in(NoteShape::Old, &new, "2026-01-02T00:00:00Z", None, &[], "b");
        assert_eq!(body_shape(&more), Some(NoteShape::New));
        assert!(!more.contains('\u{25b8}'), "{more}");
        let old = append_note("D", "2026-01-01T00:00:00Z", None, "a");
        let more =
            append_note_meta_in(NoteShape::New, &old, "2026-01-02T00:00:00Z", None, &[], "b");
        assert_eq!(body_shape(&more), Some(NoteShape::Old));
        assert!(!more.contains("####"), "{more}");
        assert_eq!(parse_notes(&more).len(), 2);
    }

    #[test]
    fn drop_latest_request_works_in_the_new_shape() {
        let req = |t| request_text(Some(t));
        let a = append_note_meta_in(
            NoteShape::New,
            "Desc.",
            "2026-01-01T00:00:00Z",
            Some("x"),
            &[],
            &req("old"),
        );
        let b = append_note_meta_in(
            NoteShape::New,
            &a,
            "2026-01-02T00:00:00Z",
            Some("x"),
            &[],
            "middle",
        );
        let c = append_note_meta_in(
            NoteShape::New,
            &b,
            "2026-01-03T00:00:00Z",
            Some("j"),
            &[("kind", "request")],
            &req("new"),
        );
        assert_eq!(drop_latest_request(&c).as_deref(), Some(b.as_str()));
        let d = append_note_meta_in(
            NoteShape::New,
            &c,
            "2026-01-04T00:00:00Z",
            Some("x"),
            &[],
            "after",
        );
        let out = drop_latest_request(&d).unwrap();
        assert_eq!(
            parse_notes(&out)
                .iter()
                .map(|e| e.ts.as_str())
                .collect::<Vec<_>>(),
            [
                "2026-01-01T00:00:00Z",
                "2026-01-02T00:00:00Z",
                "2026-01-04T00:00:00Z"
            ]
        );
    }

    #[test]
    fn a_farm_writes_the_shape_its_schema_says() {
        let dir = std::env::temp_dir().join(format!("yaks-noteshape-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (schema, shape) in [
            (None, NoteShape::Old),
            (Some("8"), NoteShape::Old),
            (Some("9"), NoteShape::New),
            (Some("10"), NoteShape::New),
        ] {
            let root = dir.join(format!("{}", schema.unwrap_or("none")));
            fs::create_dir_all(root.join("h/yaks")).unwrap();
            if let Some(v) = schema {
                fs::write(root.join("schema"), format!("{v}\n")).unwrap();
            }
            assert_eq!(NoteShape::of_farm(&root), shape, "schema {schema:?}");
            let t = Task {
                id: "h-0001".into(),
                title: "T".into(),
                kind: "task".into(),
                priority: 3,
                status: Status::Hairy,
                created: None,
                parent: None,
                tags: Vec::new(),
                depends_on: Vec::new(),
                source: None,
                prs: Vec::new(),
                needs: None,
                verify: None,
                doc: crate::document::Document::new("", Default::default(), "Desc."),
            };
            write::save(&root, &t).unwrap();
            // `move_task` writes its entry through the farm's shape.
            move_task(&root, "h-0001", Status::Shaving, Some("w")).unwrap();
            let text = fs::read_to_string(task_path(&root, "h-0001")).unwrap();
            let loaded = Task::parse(&text).unwrap();
            assert_eq!(body_shape(&loaded.body), Some(shape), "{text}");
            let notes = parse_notes(&loaded.body);
            assert_eq!(notes.len(), 1);
            assert_eq!(notes[0].actor.as_deref(), Some("w"));
            assert_eq!(notes[0].get("to"), Some("shaving"));
            match shape {
                NoteShape::Old => assert!(text.contains("\n---\n\u{25b8} "), "{text}"),
                NoteShape::New => {
                    assert!(text.contains("\n#### "), "{text}");
                    assert!(!text.contains('\u{25b8}'), "{text}");
                }
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// Yak files to round-trip: a directory named by `YAKS_NOTES_SAMPLE`, else
    /// the farm this checkout belongs to, else none (the test then only runs
    /// the generated cases above). `YAKS_NOTES_LIMIT` raises the 200 files.
    fn real_yak_files(limit: usize) -> Vec<PathBuf> {
        let root = std::env::var_os("YAKS_NOTES_SAMPLE")
            .map(PathBuf::from)
            .or_else(|| {
                let cwd = std::env::current_dir().ok()?;
                discover(&cwd).ok().map(|d| d.root)
            });
        let Some(root) = root else { return Vec::new() };
        let mut files: Vec<PathBuf> = Vec::new();
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            let Ok(rd) = fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "md")
                    && path_owner(&rel_path(&root, &p)).is_some()
                    && attachment_owner(&rel_path(&root, &p)).is_none()
                {
                    files.push(p);
                }
            }
        }
        files.sort();
        files.truncate(limit);
        files
    }

    /// Old shape in, converted, parsed: the same `NoteEntry` list (meta, actor,
    /// text, order) over the real bodies of a farm, and the anchors of every
    /// note resolve in both. Reads files only; writes nothing into the farm.
    #[test]
    fn real_yak_bodies_convert_to_the_same_notes() {
        let limit = std::env::var("YAKS_NOTES_LIMIT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(200);
        let files = real_yak_files(limit);
        let (mut notes_seen, mut converted, mut left_alone) = (0, 0, 0);
        for f in &files {
            let text = fs::read_to_string(f).unwrap();
            let Some((_, body)) = split_frontmatter(&text) else {
                continue;
            };
            let old = parse_notes(body);
            let (new, count) = convert_notes(body);
            let after = parse_notes(&new);
            assert_eq!(old, after, "{}", f.display());
            assert_eq!(description(body), description(&new), "{}", f.display());
            // Idempotent.
            assert_eq!(convert_notes(&new), (new.clone(), 0), "{}", f.display());
            if count > 0 {
                assert_eq!(count, old.len(), "{}", f.display());
                assert_eq!(body_shape(&new), Some(NoteShape::New), "{}", f.display());
                converted += 1;
            }
            // A body with a note header that is not an RFC 3339 timestamp (a
            // hand-written `▸ 2026-08-12 E2E VERIFIED ...`) is never converted,
            // since the new heading cannot carry it; it has no anchor either.
            if old
                .iter()
                .any(|n| chrono::DateTime::parse_from_rfc3339(&n.ts).is_err())
            {
                assert_eq!(count, 0, "{}", f.display());
                assert_eq!(new, body, "{}", f.display());
                left_alone += 1;
                notes_seen += old.len();
                continue;
            }
            // Anchors: both forms name each note, in either body.
            for i in 0..old.len() {
                for (shape, b) in [(NoteShape::Old, body), (NoteShape::New, new.as_str())] {
                    let notes = parse_notes(b);
                    let a = crate::links::note_anchor(shape, &notes, i);
                    assert!(crate::links::is_note_anchor(&a), "{a}");
                    assert_eq!(crate::links::find_note(&notes, &a), Some(i), "{a}");
                    let other = crate::links::note_anchor(
                        if shape == NoteShape::Old {
                            NoteShape::New
                        } else {
                            NoteShape::Old
                        },
                        &notes,
                        i,
                    );
                    assert_eq!(crate::links::find_note(&notes, &other), Some(i), "{other}");
                }
            }
            notes_seen += old.len();
        }
        eprintln!(
            "round trip: {} yaks, {converted} converted, {left_alone} left alone (a note header that is not a timestamp), {notes_seen} notes",
            files.len()
        );
    }

    /// Not a check: writes the converted body of one yak to a file, to render
    /// it on a markdown host (`gh api markdown`). `YAKS_CONVERT_FROM` is a yak
    /// file, `YAKS_CONVERT_TO` the output. `cargo test -p yaks convert_one_yak
    /// -- --ignored`.
    #[test]
    #[ignore]
    fn convert_one_yak_to_a_file() {
        let (Some(from), Some(to)) = (
            std::env::var_os("YAKS_CONVERT_FROM"),
            std::env::var_os("YAKS_CONVERT_TO"),
        ) else {
            return;
        };
        let text = fs::read_to_string(from).unwrap();
        let (_, body) = split_frontmatter(&text).unwrap();
        let (new, count) = convert_notes(body);
        eprintln!("converted {count} notes");
        fs::write(to, format!("{new}\n")).unwrap();
    }
}
