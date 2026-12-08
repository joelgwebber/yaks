//! The farm lock: the advisory `.lock` every read-then-write holds, and the
//! per-change commit it makes as it is released. Split out of `store`
//! (yaks-f734).

use crate::discovery::farm_git;
use crate::farmschema::newer_schema_refusal;
use crate::layout::{LOCK_FILE, ensure_lock_ignored};
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Deferred commits still running in this process: each one's worker holds the
/// farm lock until it has committed, and counts down only after it has let go.
/// The one piece of state that says "a commit of ours is in flight", as
/// opposed to a sync or a CLI command holding the same lock.
static PENDING: AtomicUsize = AtomicUsize::new(0);

/// Held while a read-modify-write runs; releases the farm lock on drop.
#[must_use = "the lock is released as soon as the guard is dropped"]
pub struct FarmLock {
    /// The open lock file: the lock lasts as long as it is open.
    file: Option<fs::File>,
    /// The farm's dirty files when the lock was taken; on release, what
    /// changed since is committed (per-change commits, yaks-a838).
    snap: Option<crate::autocommit::Snapshot>,
}

/// What a deferred commit's worker owns: the snapshot to commit against and
/// the open lock file, which it closes (releasing the lock) when it is done.
type Job = std::sync::Mutex<Option<(crate::autocommit::Snapshot, fs::File)>>;

impl FarmLock {
    /// Commit the operation's change, still under the lock: the file is
    /// closed, releasing the lock, only after the commit is made.
    ///
    /// With `deferred` (the TUI's choice, [`crate::autocommit::set_deferred`])
    /// the commit runs on a worker thread that takes the lock file and the
    /// snapshot with it, so the writer returns at once while everything that
    /// needs the lock (the next write, `yaks commit`, a sync) waits for the
    /// commit as it would have. The change is already in its file, so a crash
    /// before the commit lands loses only the commit, which `yaks commit`
    /// makes later (a failed commit never fails the write, yaks-a838).
    fn release(&mut self, deferred: bool) {
        let Some(snap) = self.snap.take() else {
            return;
        };
        let Some(file) = self.file.take() else {
            crate::autocommit::finish(snap);
            return;
        };
        fn run(job: &Job) {
            if let Some((snap, file)) = job.lock().ok().and_then(|mut j| j.take()) {
                crate::autocommit::finish(snap);
                drop(file);
            }
        }
        if !deferred {
            run(&std::sync::Mutex::new(Some((snap, file))));
            return;
        }
        let job = std::sync::Arc::new(std::sync::Mutex::new(Some((snap, file))));
        let worker = std::sync::Arc::clone(&job);
        // Counted before the worker can start, so no reader sees it done early.
        PENDING.fetch_add(1, Ordering::AcqRel);
        let spawned = std::thread::Builder::new()
            .name("yaks-commit".into())
            .spawn(move || {
                run(&worker);
                PENDING.fetch_sub(1, Ordering::AcqRel);
            });
        if spawned.is_err() {
            // No thread to be had: commit here, as without deferral.
            run(&job);
            PENDING.fetch_sub(1, Ordering::AcqRel);
        }
    }
}

impl Drop for FarmLock {
    fn drop(&mut self) {
        self.release(crate::autocommit::deferred());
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
    let file = open_lock_file(root)?;
    file.lock()
        .with_context(|| format!("locking {}", path.display()))?;
    Ok(FarmLock {
        file: Some(file),
        snap: None,
    })
}

fn open_lock_file(root: &Path) -> Result<fs::File> {
    let path = root.join(LOCK_FILE);
    fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&path)
        .with_context(|| format!("opening {}", path.display()))
}

/// Whether a deferred commit of this process is still running: the farm's git
/// state is half-way until it lands. `false` whenever commits are not deferred.
pub fn commits_pending() -> bool {
    PENDING.load(Ordering::Acquire) > 0
}

/// Test only: counts a commit as in flight until dropped, so a test of a
/// reader of [`commits_pending`] needs no real deferral (whose switch is
/// process-wide, and would defer every other test's commits).
#[cfg(test)]
pub(crate) struct PendingHold;

#[cfg(test)]
impl PendingHold {
    pub(crate) fn new() -> PendingHold {
        PENDING.fetch_add(1, Ordering::AcqRel);
        PendingHold
    }
}

#[cfg(test)]
impl Drop for PendingHold {
    fn drop(&mut self) {
        PENDING.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Block until every deferred commit of this process has landed: taking the
/// lock is waiting for the workers that hold it. The TUI calls it as it exits.
/// A no-op when none is pending, so it never waits for a sync or another
/// process's write that merely holds the lock.
pub fn wait_for_commits(root: &Path) {
    if commits_pending() {
        drop(lock_for_commit(root));
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A farm on its own `yaks` branch (so a release commits), in a worktree of
    /// a scratch code repository, removed on drop.
    struct Fixture {
        base: PathBuf,
        root: PathBuf,
    }

    impl Fixture {
        fn new(tag: &str) -> Fixture {
            let base = std::env::temp_dir().join(format!(
                "yaks-farmlock-{tag}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            let (code, wt) = (base.join("code"), base.join("farm"));
            std::fs::create_dir_all(&code).unwrap();
            let fx = Fixture {
                root: wt.clone(),
                base,
            };
            fx.git(&code, &["init", "-q", "-b", "main"]);
            std::fs::write(code.join("code.rs"), "fn main() {}").unwrap();
            fx.git(&code, &["add", "."]);
            fx.git(&code, &["commit", "-q", "-m", "code"]);
            fx.git(
                &code,
                &["worktree", "add", "-q", "--detach", wt.to_str().unwrap()],
            );
            fx.git(&wt, &["checkout", "-q", "--orphan", "yaks"]);
            fx.git(&wt, &["rm", "-rfq", "."]);
            std::fs::write(wt.join("schema"), crate::store::SCHEMA.to_string()).unwrap();
            std::fs::write(wt.join("config.yaml"), "herd: yak\n").unwrap();
            std::fs::write(wt.join(".gitignore"), ".lock\n").unwrap();
            fx.git(&wt, &["add", "."]);
            fx.git(&wt, &["commit", "-q", "-m", "farm"]);
            fx
        }

        fn git(&self, dir: &Path, args: &[&str]) -> String {
            let out = crate::git::command(crate::git::Env::NoRepo)
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
                .args(["-c", "commit.gpgsign=false", "-c", "core.fsmonitor=false"])
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }

        fn head(&self) -> String {
            self.git(&self.root, &["rev-parse", "HEAD"])
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.base);
        }
    }

    /// Without deferral the commit is made before the guard is gone.
    #[test]
    fn a_released_lock_commits_what_the_write_changed() {
        let fx = Fixture::new("sync");
        let before = fx.head();
        let mut l = lock(&fx.root).unwrap();
        std::fs::write(fx.root.join("note.md"), "one\n").unwrap();
        l.release(false);
        drop(l);
        assert_ne!(fx.head(), before, "the commit is made as the lock goes");
    }

    /// yaks-768f: a deferred release returns before the commit, which a worker
    /// makes under the lock, and the writer's `Mechanical:` stamp (per thread)
    /// survives the hand-off. The worker's `update-ref` is held by a
    /// `reference-transaction` hook until the test says go, so "the writer is
    /// back and the commit is not" is observed, not timed.
    #[cfg(unix)]
    #[test]
    fn a_deferred_commit_lands_off_the_writers_thread_under_the_lock() {
        use std::os::unix::fs::PermissionsExt;
        let fx = Fixture::new("deferred");
        let go = fx.base.join("go");
        let hook = fx.base.join("code/.git/hooks/reference-transaction");
        std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
        // Bounded (20 s), so a failing test cannot leave a git process waiting.
        std::fs::write(
            &hook,
            format!(
                "#!/bin/sh\nif [ \"$1\" = prepared ]; then i=0; while [ ! -e '{}' ] && [ $i -lt 400 ]; do sleep 0.05; i=$((i+1)); done; fi\nexit 0\n",
                go.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();

        let before = fx.head();
        let _scope = crate::autocommit::mechanical("deferred test");
        let mut l = lock(&fx.root).unwrap();
        std::fs::write(fx.root.join("note.md"), "one\n").unwrap();
        l.release(true);
        drop(l);

        // The writer is back; the worker has the lock and is held at update-ref.
        assert!(commits_pending(), "a worker is committing");
        assert_eq!(fx.head(), before, "the commit has not landed");

        std::fs::write(&go, "").unwrap();
        // Taking the lock is waiting for the worker, which lets go only after
        // the commit. (Not asserted: `!commits_pending()`; another test may hold
        // the process-wide count.)
        wait_for_commits(&fx.root);
        assert_ne!(fx.head(), before, "the commit landed");
        let message = fx.git(&fx.root, &["log", "-1", "--format=%B"]);
        assert!(
            message.contains("Mechanical: deferred test"),
            "the writer's stamp reaches the worker's commit: {message}"
        );
        assert!(
            fx.git(&fx.root, &["show", "--stat", "--format=", "HEAD"])
                .contains("note.md")
        );
    }
}
