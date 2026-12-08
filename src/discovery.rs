//! Finding the farm: `$YAKS_DIR`, `git config yaks.farm`, else this
//! repository's farm branch, and the git facts of a farm that is a farm
//! branch's worktree (`farm_git`). Split out of `store` (yaks-f734).

use crate::farmschema::old_layout;
use anyhow::{Context, Result};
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

pub(crate) fn git_line(dir: &Path, args: &[&str]) -> Option<String> {
    crate::git::command(crate::git::Env::NoRepo)
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}

/// The farm branch name configured for the repository containing `dir`
/// (`git config yaks.branch`, read in the host repository so a Delta clone
/// sees its human's setting), else [`FARM_BRANCH`].
///
/// Always asks git; the answer is also recorded as `dir`'s
/// [`Fact::ConfiguredBranch`](crate::git::facts::Fact), so the farm's git
/// facts ([`farm_git`]) need not ask again.
pub fn configured_farm_branch(dir: &Path) -> String {
    let b = repo_config(dir, "yaks.branch").unwrap_or_else(|| FARM_BRANCH.to_string());
    crate::git::facts::remember_text(crate::git::facts::Fact::ConfiguredBranch, dir, &b);
    b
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
/// once per root and kept in the one registry of git facts
/// ([`crate::git::facts`]), so a TUI save does not ask again on every reload
/// and write; discovery's own read of the configured branch is reused. Only a
/// positive answer is kept. `HEAD` is not: [`farm_git`] reads it each time.
fn worktree_facts(dir: &Path) -> Option<(PathBuf, PathBuf, String)> {
    use crate::git::facts::{self, Fact};
    // One call for both paths, absolute whatever the cwd, so a linked
    // worktree's `.git` file needs no reading.
    let out = facts::text(Fact::TopAndGitDir, dir, || {
        git_line(
            dir,
            &[
                "rev-parse",
                "--path-format=absolute",
                "--show-toplevel",
                "--git-dir",
            ],
        )
    })?;
    let mut lines = out.lines();
    let top = PathBuf::from(lines.next()?);
    let git_dir = PathBuf::from(lines.next()?);
    let configured = facts::text(Fact::ConfiguredBranch, dir, || {
        Some(configured_farm_branch(dir))
    })?;
    Some((top, git_dir, configured))
}

/// The farm branch `root` is a dedicated worktree of ([`farm_branch`]) with
/// the git facts a per-change commit needs, or `None`. The checked-out branch
/// is read from the worktree's `HEAD` file on every call, so a farm moved to
/// another branch under a running TUI stops being a farm at once.
pub(crate) fn farm_git(root: &Path) -> Option<FarmGit> {
    // Git runs in the farm root itself: its top level is the root (the root
    // layout) or the root's parent (the `.yaks/` layout).
    let (top, git_dir, configured) = worktree_facts(root)?;
    // A `HEAD` that is not a plain branch ref in a file (a detached HEAD; a
    // reftable repository) is for git to say.
    let branch = match crate::git::facts::head_branch_from_file(&git_dir) {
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

#[cfg(test)]
mod discover_tests {
    use super::*;
    use crate::store::*;
    use std::fs;
    use std::path::{Path, PathBuf};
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
        // The configured name is kept for the process (`farm_git`).
        crate::git::facts::forget(crate::git::facts::Forget::All);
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
