//! The farm lock: the advisory `.lock` every read-then-write holds, and the
//! per-change commit it makes as it is released. Split out of `store`
//! (yaks-f734).

use crate::discovery::farm_git;
use crate::farmschema::newer_schema_refusal;
use crate::layout::{LOCK_FILE, ensure_lock_ignored};
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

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
