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
//! [`facts`] keeps what git has said about a checkout; [`write`] builds farm
//! commits. Read queries still pass their own arguments to [`command`].

pub(crate) mod facts;
pub(crate) mod write;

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

/// [`command`] for a call on the farm's own worktree, or on the plumbing that
/// builds its commits, with `core.fsmonitor` off for that process (yaks-df12).
///
/// yaks writes a farm file and asks git about it at once (`status`,
/// `update-index`, `reset`), and with fsmonitor on, git first waits for the
/// daemon to see the write. Measured on a 1500-file farm with a hundred
/// daemons running, that was 2.6 s of git time per write against 1.5 s off,
/// and every command on the commit's temporary index was slower too, where
/// fsmonitor cannot help at all. A `status` that misses a just-written file
/// would also make the per-change commit leave that file out (yaks-798d).
/// A farm is a small dedicated checkout, so the daemon has little to save.
///
/// Calls on a user's code repository (`land`, `preflight`, `release`) keep
/// their config: a large repository is where fsmonitor pays.
pub(crate) fn farm_command(env: Env) -> Command {
    let mut c = command(env);
    // A global option, so it goes before the caller's `-C <dir> <subcommand>`.
    c.args(["-c", "core.fsmonitor=false"]);
    c
}

/// Cut `c`'s child off from the terminal this process is on (yaks-b578), so it
/// can neither ask for anything there nor draw on it.
///
/// `git` and the `ssh` under it ask for a password, a passphrase or a host-key
/// "yes" by opening `/dev/tty`, not stdin, so a null stdin does not stop them. In
/// the TUI that prompt is drawn over the frame and reads the person's keys. A
/// child in a session of its own has no controlling terminal: `/dev/tty` cannot
/// be opened, and git and ssh fail with a message instead of asking.
/// `GIT_TERMINAL_PROMPT=0` makes git's own message say that. A credential helper
/// or an ssh agent, which need no terminal, work as before.
///
/// For a child the TUI starts in the background. A command the person typed
/// (`yaks sync`) is on their terminal on purpose and keeps asking. No effect off
/// unix, where nothing here is run in a TUI that shares a terminal this way.
pub(crate) fn detached(c: &mut Command) -> &mut Command {
    c.env("GIT_TERMINAL_PROMPT", "0");
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: runs in the forked child before exec; `setsid` is
        // async-signal-safe and touches no memory. It fails only for a process
        // group leader, which a fresh child never is; if it did, spawning fails
        // rather than leaving the child able to prompt.
        unsafe {
            c.pre_exec(|| {
                if libc::setsid() == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    c
}

/// The checkout's git dir: `<root>/.git` itself, or, for a linked worktree or
/// submodule where `.git` is a file, the directory its `gitdir:` line names.
/// Per checkout, so each Delta clone or worktree has its own. Reads two files
/// at most and starts no process; the path need not exist (see
/// [`git_dir_exists`]). (`skills` keeps its own copy: it is a vocabulary
/// module and may not name this one.)
fn git_dir(root: &std::path::Path) -> Option<std::path::PathBuf> {
    let dot_git = root.join(".git");
    if dot_git.is_dir() {
        return Some(dot_git);
    }
    let text = std::fs::read_to_string(&dot_git).ok()?;
    let target = text.lines().find_map(|l| l.strip_prefix("gitdir:"))?.trim();
    Some(root.join(target)) // an absolute `target` replaces `root`
}

/// Whether the checkout at `root` still has its git dir: false for a linked
/// worktree whose repository was deleted, or a directory that is no checkout.
/// The cheap test (no process) that tells a dead worktree from a live one
/// before asking git anything.
pub(crate) fn git_dir_exists(root: &std::path::Path) -> bool {
    git_dir(root).is_some_and(|d| d.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    /// A scratch repository whose own config turns fsmonitor on, removed on drop.
    struct Repo(PathBuf);

    impl Repo {
        fn new(tag: &str) -> Repo {
            let dir = std::env::temp_dir().join(format!(
                "yaks-fsmonitor-{tag}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            for args in [vec!["init", "-q"], vec!["config", "core.fsmonitor", "true"]] {
                let out = isolated(command(Env::NoRepo), &dir)
                    .args(args)
                    .output()
                    .unwrap();
                assert!(out.status.success(), "{out:?}");
            }
            Repo(dir)
        }
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// `c` aimed at `dir`, without the suite's `core.fsmonitor=false` (the
    /// `[env]` of `.cargo/config.toml`) or the machine's git config, so the
    /// repository's own config is what git reads.
    fn isolated(mut c: Command, dir: &Path) -> Command {
        c.env_remove("GIT_CONFIG_COUNT")
            .env_remove("GIT_CONFIG_KEY_0")
            .env_remove("GIT_CONFIG_VALUE_0")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .arg("-C")
            .arg(dir);
        c
    }

    /// yaks-b578: a detached child leads a session of its own (so it has no
    /// controlling terminal and `/dev/tty` cannot be opened), a plain one stays
    /// in ours. The CI has no terminal to prompt on, so the session is what is
    /// checked.
    #[cfg(unix)]
    #[test]
    fn a_detached_child_has_a_session_of_its_own_and_a_plain_one_shares_ours() {
        fn session_of_a_sleeper(detach: bool) -> (libc::pid_t, libc::pid_t) {
            #[allow(clippy::disallowed_methods)] // a stand-in child, not git
            let mut c = Command::new("sleep");
            c.arg("5");
            if detach {
                detached(&mut c);
            }
            let mut child = c.spawn().unwrap();
            let pid = child.id() as libc::pid_t;
            // SAFETY: plain queries of a live child's session.
            let sid = unsafe { libc::getsid(pid) };
            child.kill().unwrap();
            child.wait().unwrap();
            (pid, sid)
        }
        // SAFETY: a plain query of our own session.
        let ours = unsafe { libc::getsid(0) };
        let (pid, sid) = session_of_a_sleeper(true);
        assert_eq!(sid, pid, "the detached child leads its own session");
        assert_ne!(sid, ours);
        let (_, sid) = session_of_a_sleeper(false);
        assert_eq!(sid, ours, "a plain child stays in our session");
    }

    #[test]
    fn a_detached_git_says_why_it_cannot_prompt() {
        let mut c = command(Env::NoRepo);
        detached(&mut c);
        let prompt = c
            .get_envs()
            .find(|(k, _)| *k == "GIT_TERMINAL_PROMPT")
            .and_then(|(_, v)| v);
        assert_eq!(prompt, Some(std::ffi::OsStr::new("0")));
    }

    fn fsmonitor(c: Command, dir: &Path) -> String {
        let mut c = isolated(c, dir);
        let out = c
            .args(["config", "--get", "core.fsmonitor"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn a_farm_command_runs_with_fsmonitor_off_and_a_plain_one_keeps_the_config() {
        let repo = Repo::new("cfg");
        assert_eq!(fsmonitor(command(Env::NoRepo), &repo.0), "true");
        for env in [Env::Inherit, Env::NoRepo, Env::NoRepoNoIndex] {
            assert_eq!(fsmonitor(farm_command(env), &repo.0), "false", "{env:?}");
        }
    }
}
