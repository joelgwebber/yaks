//! What git has said about a checkout, kept for the life of the process:
//! the one cache of git facts and its one way to forget (yaks-8d62; design:
//! `/doks/design/architecture-boundaries.md`, lesson (a)).
//!
//! Before this, each fact had its own process-wide static, keyed its own way
//! (by farm root, by checkout, by top level), with its own forget hook or
//! none, and discovery asked again what the farm's git facts already knew.
//! Now every such fact is a [`Fact`] in one registry, keyed by the
//! canonical directory it is about, and [`forget`] is the only invalidation.
//!
//! The registry holds answers, not questions: each caller still says how to
//! ask git (the closure), and nothing here decides when an answer goes
//! stale beyond what the callers did before. Only facts that cannot change
//! under a running process belong here; the checked-out branch, for one, is
//! read each time (see `store::farm_git`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// One kind of fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Fact {
    /// `rev-parse --path-format=absolute --show-toplevel --git-dir`, as
    /// `"<top>\n<git dir>"`.
    TopAndGitDir,
    /// `git config yaks.branch`, else the default (`store::configured_farm_branch`).
    ConfiguredBranch,
    /// `rev-parse --git-common-dir`, canonical.
    CommonDir,
    /// Whether git has a committer identity here (`var GIT_COMMITTER_IDENT`).
    HasIdentity,
    /// The hosting repository of a code checkout (`locate`'s links), or none.
    HostingRepo,
}

/// A fact about the process rather than a directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ProcessFact {
    /// `git config --get yaks.actor` (from the working directory).
    RepoActor,
    /// `git config user.name` (from the working directory).
    GitUser,
}

/// What [`forget`] drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Forget {
    /// Every fact (a test that rewrites a repository under the process).
    #[cfg_attr(not(test), allow(dead_code))]
    All,
    /// One process fact (after this process wrote that config).
    Process(ProcessFact),
}

#[derive(Default)]
struct Registry {
    dirs: HashMap<(Fact, PathBuf), Value>,
    process: HashMap<ProcessFact, Option<String>>,
}

#[derive(Clone)]
enum Value {
    Text(String),
    Path(PathBuf),
    Flag(bool),
    Hosting(Option<crate::hosting::Repo>),
}

static REGISTRY: Mutex<Option<Registry>> = Mutex::new(None);

fn key(dir: &Path) -> PathBuf {
    dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf())
}

fn get(fact: Fact, dir: &Path) -> Option<Value> {
    let g = REGISTRY.lock().ok()?;
    g.as_ref()?.dirs.get(&(fact, key(dir))).cloned()
}

fn put(fact: Fact, dir: &Path, v: Value) {
    if let Ok(mut g) = REGISTRY.lock() {
        g.get_or_insert_with(Default::default)
            .dirs
            .insert((fact, key(dir)), v);
    }
}

/// A text fact about `dir`: the kept answer, else `read`'s, kept only when
/// it is `Some` (a failed question is asked again next time).
pub(crate) fn text(
    fact: Fact,
    dir: &Path,
    read: impl FnOnce() -> Option<String>,
) -> Option<String> {
    if let Some(Value::Text(t)) = get(fact, dir) {
        return Some(t);
    }
    let v = read()?;
    put(fact, dir, Value::Text(v.clone()));
    Some(v)
}

/// Record a text fact someone just asked git for, so the next [`text`]
/// for it need not ask again.
pub(crate) fn remember_text(fact: Fact, dir: &Path, value: &str) {
    put(fact, dir, Value::Text(value.to_string()));
}

/// A path fact about `dir`, kept only when found.
pub(crate) fn path(
    fact: Fact,
    dir: &Path,
    read: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    if let Some(Value::Path(p)) = get(fact, dir) {
        return Some(p);
    }
    let v = read()?;
    put(fact, dir, Value::Path(v.clone()));
    Some(v)
}

/// A yes/no fact about `dir`, kept either way.
pub(crate) fn flag(fact: Fact, dir: &Path, read: impl FnOnce() -> bool) -> bool {
    if let Some(Value::Flag(b)) = get(fact, dir) {
        return b;
    }
    let v = read();
    put(fact, dir, Value::Flag(v));
    v
}

/// The hosting repository of the checkout at `dir`, kept either way.
pub(crate) fn hosting(
    dir: &Path,
    read: impl FnOnce() -> Option<crate::hosting::Repo>,
) -> Option<crate::hosting::Repo> {
    if let Some(Value::Hosting(r)) = get(Fact::HostingRepo, dir) {
        return r;
    }
    let v = read();
    put(Fact::HostingRepo, dir, Value::Hosting(v.clone()));
    v
}

/// A process fact, kept either way.
pub(crate) fn process(fact: ProcessFact, read: impl FnOnce() -> Option<String>) -> Option<String> {
    if let Ok(g) = REGISTRY.lock()
        && let Some(v) = g.as_ref().and_then(|r| r.process.get(&fact))
    {
        return v.clone();
    }
    let v = read();
    if let Ok(mut g) = REGISTRY.lock() {
        g.get_or_insert_with(Default::default)
            .process
            .insert(fact, v.clone());
    }
    v
}

/// Drop kept facts: the only way any of them is invalidated.
pub(crate) fn forget(what: Forget) {
    let Ok(mut g) = REGISTRY.lock() else { return };
    match what {
        Forget::All => *g = None,
        Forget::Process(f) => {
            if let Some(r) = g.as_mut() {
                r.process.remove(&f);
            }
        }
    }
}

/// How a repository stores its refs. A `reftable` repository's `HEAD` file
/// is a placeholder (`ref: refs/heads/.invalid`) and its refs are not files,
/// so a reader that would look at the files must ask git instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RefFormat {
    Files,
    Reftable,
}

impl RefFormat {
    /// The format of the repository whose (worktree) git dir is `git_dir`:
    /// reftable when its common dir holds `reftable/` (a linked worktree's
    /// `commondir` file names the common dir). A stat, not a git process.
    pub(crate) fn of(git_dir: &Path) -> RefFormat {
        let common = std::fs::read_to_string(git_dir.join("commondir"))
            .map(|c| git_dir.join(c.trim()))
            .unwrap_or_else(|_| git_dir.to_path_buf());
        if common.join("reftable").is_dir() {
            RefFormat::Reftable
        } else {
            RefFormat::Files
        }
    }
}

/// The branch `HEAD` names in the worktree whose git dir is `git_dir`, read
/// from the `HEAD` file when the ref format keeps it there (no process);
/// `None` when the file does not say (a detached `HEAD`, or a reftable
/// repository), and the caller must ask git.
pub(crate) fn head_branch_from_file(git_dir: &Path) -> Option<String> {
    if RefFormat::of(git_dir) == RefFormat::Reftable {
        return None;
    }
    std::fs::read_to_string(git_dir.join("HEAD"))
        .ok()?
        .trim()
        .strip_prefix("ref: refs/heads/")
        .map(String::from)
}
