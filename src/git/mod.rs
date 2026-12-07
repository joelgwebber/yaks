//! The one place yaks starts a `git` process (yaks-d65a; design:
//! `/doks/design/architecture-boundaries.md`, "The git facade").
//!
//! Every `git` the program runs is built by [`command`], which says, per
//! call, what it does with the git environment variables a caller may have
//! inherited (`yaks` runs under git hooks, merge drivers and other tools
//! that set them). `tests/architecture.rs` fails on a `Command::new("git")`
//! anywhere else, and clippy's `disallowed_methods` (`clippy.toml`) flags
//! any other `Command::new` that is not marked as a reviewed exception.
//!
//! The typed queries, the repository facts and the commit builder that the
//! design puts behind this module come in later slices; today callers still
//! pass their own arguments.

pub(crate) mod facts;

use std::process::Command;

/// What a `git` process inherits from this process's git environment.
///
/// Each call site keeps the policy it had before the runner existed:
/// unifying them is a behaviour change, made deliberately and separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Env {
    /// Inherit everything, as a plain `Command::new("git")` does.
    Inherit,
    /// Drop `GIT_DIR` and `GIT_WORK_TREE`, so `-C <dir>` decides the
    /// repository.
    NoRepo,
    /// Also drop `GIT_INDEX_FILE`.
    NoRepoNoIndex,
}

/// A `git` command with `env`'s policy applied, ready for the caller's
/// arguments.
#[allow(clippy::disallowed_methods)] // the one git spawner
pub(crate) fn command(env: Env) -> Command {
    let mut c = Command::new("git");
    match env {
        Env::Inherit => {}
        Env::NoRepo => {
            c.env_remove("GIT_DIR").env_remove("GIT_WORK_TREE");
        }
        Env::NoRepoNoIndex => {
            c.env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE");
        }
    }
    c
}
