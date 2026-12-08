//! The farm's version-control operations as `Farm` methods (yaks-6115): its
//! uncommitted changes and standing, `yaks commit`, `yaks sync`, and the
//! failure of the last per-change commit. The TUI reaches them only here,
//! never through `changes`, `commit`, `sync`, `farmlock` or git directly
//! (`tests/architecture.rs`); the CLI keeps calling the commands, which
//! these wrap unchanged.

use crate::farm::Farm;
use crate::status::SyncState;
use anyhow::Result;
use std::path::Path;

/// What the farm's status chip shows: how many files are uncommitted (the
/// way `yaks status` counts them) and where the branch stands.
pub(crate) struct Standing {
    pub dirty: usize,
    pub sync: Option<SyncState>,
}

impl Farm {
    /// The farm's uncommitted changes and branch standing, from one `git
    /// status` (local only). `None` for a farm outside git, or when git
    /// cannot say. No per-yak diff against HEAD, unlike `yaks status`.
    pub(crate) fn standing(&self) -> Option<Standing> {
        let (changes, sync) = crate::changes::read_with_sync(self.root()).ok()??;
        let classified = crate::changes::classify(&changes);
        Some(Standing {
            dirty: classified.yaks.len() + classified.other.len(),
            sync,
        })
    }

    /// Whether `yaks sync` has a remote to talk to: the farm branch's
    /// configured remote, else `origin` (the same rule as `sync::run`'s), and
    /// the farm is a branch at all.
    pub(crate) fn has_remote(&self) -> bool {
        let Some(fg) = crate::discovery::farm_git(self.root()) else {
            return false;
        };
        let (top, branch) = (fg.top.as_path(), fg.branch);
        let git = |args: &[&str]| {
            crate::branchfarm::git(top, args)
                .ok()
                .filter(|s| !s.is_empty())
        };
        let remote = git(&["config", "--get", &format!("branch.{branch}.remote")])
            .unwrap_or_else(|| "origin".to_string());
        git(&["remote", "get-url", &remote]).is_some()
    }

    /// Whether this farm is private (it pulls but never pushes).
    pub(crate) fn is_private(&self) -> bool {
        crate::discovery::farm_git(self.root())
            .is_some_and(|g| crate::privatefarm::is_private(&g.top))
    }

    /// `yaks commit`: commit every uncommitted farm change, under the lock.
    pub(crate) fn commit_all(&self) -> Result<crate::commit::Outcome> {
        let root = self.root();
        crate::farmlock::lock_for_commit(root)
            .and_then(|_lock| crate::commit::run(root, None, false))
    }

    /// `yaks sync` with `opts`.
    pub(crate) fn sync(&self, opts: &crate::sync::Opts) -> Result<crate::sync::Report> {
        crate::sync::run(self.root(), opts)
    }

    /// The last per-change commit failure in this process, cleared by
    /// reading it (the write is on disk; `yaks commit` commits it).
    pub(crate) fn take_commit_error() -> Option<String> {
        crate::autocommit::take_error()
    }

    /// Whether a deferred per-change commit is still running: the TUI defers
    /// them to a worker that holds the farm lock (yaks-768f), and the farm's
    /// git state is half-way until it is done.
    pub(crate) fn commits_pending(&self) -> bool {
        crate::farmlock::commits_pending()
    }

    /// Test only: count a deferred commit as in flight until the guard drops.
    #[cfg(test)]
    pub(crate) fn hold_commit_pending() -> impl Drop {
        crate::farmlock::PendingHold::new()
    }

    /// Block until every deferred per-change commit has landed (as the TUI
    /// exits: a commit is not left half-made when the process ends).
    pub(crate) fn wait_for_commits(&self) {
        crate::farmlock::wait_for_commits(self.root());
    }

    /// Write `text` to the farm file `path` under the farm lock, if it still
    /// holds `expected` (else `Ok(Err(<what is there now>))`, writing
    /// nothing). A dok (`dok_target`, its farm path) is saved in its normal
    /// form; any other file byte for byte. Returns what is on disk after.
    pub(crate) fn write_file_if_unchanged(
        &self,
        path: &Path,
        expected: &str,
        text: &str,
        dok_target: Option<&str>,
    ) -> Result<std::result::Result<String, String>> {
        let root = self.root();
        let _lock = crate::farmlock::lock(root)?;
        let on_disk = std::fs::read_to_string(path)?;
        if on_disk != expected {
            return Ok(Err(on_disk));
        }
        match dok_target {
            Some(target) => {
                crate::doks::save(root, &crate::doks::Dok::parse(target, text))?;
            }
            None => crate::store::write::atomic_write(path, text)?,
        }
        Ok(Ok(std::fs::read_to_string(path)?))
    }
}
