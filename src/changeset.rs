//! What moved in the farm: the one record the TUI watcher and the writers
//! hand to whatever reloads (yaks-c3f9; design:
//! `/doks/design/architecture-boundaries.md`, lesson (c)).
//!
//! The watcher fills it with the paths its events name, classified by
//! [`crate::layout::classify`] (git's own files are dropped before they get
//! here); a write or a sync that cannot say what it touched records
//! [`ChangeSet::everything`]. Today every consumer still reloads the whole
//! farm for any non-empty set: the point of this type is that a smaller
//! reload can be decided in one place, from facts the producers already
//! have, without touching them.

use std::collections::BTreeSet;
use std::path::PathBuf;

/// The farm paths that changed, or "everything".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ChangeSet {
    paths: BTreeSet<PathBuf>,
    all: bool,
}

impl ChangeSet {
    /// A change of unknown extent: everything may have moved.
    pub(crate) fn everything() -> ChangeSet {
        ChangeSet {
            paths: BTreeSet::new(),
            all: true,
        }
    }

    /// Record one changed path. A path under `.git` is not the farm's
    /// content and is not recorded.
    pub(crate) fn add(&mut self, path: PathBuf) {
        if !matches!(
            crate::layout::classify(&path),
            crate::layout::PathClass::Vcs(_)
        ) {
            self.paths.insert(path);
        }
    }

    /// Fold `other` into this set.
    pub(crate) fn merge(&mut self, other: ChangeSet) {
        self.all |= other.all;
        self.paths.extend(other.paths);
    }

    /// Nothing changed.
    pub(crate) fn is_empty(&self) -> bool {
        !self.all && self.paths.is_empty()
    }

    /// Everything may have changed.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn is_everything(&self) -> bool {
        self.all
    }

    /// The recorded paths (empty for [`ChangeSet::everything`]).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.paths.iter()
    }

    /// This set, leaving an empty one in its place.
    pub(crate) fn take(&mut self) -> ChangeSet {
        std::mem::take(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_paths_are_not_recorded_and_everything_absorbs() {
        let mut c = ChangeSet::default();
        assert!(c.is_empty());
        c.add(PathBuf::from("/f/.git/index.lock"));
        assert!(c.is_empty(), "a git write is not a farm change");
        c.add(PathBuf::from("/f/h/yaks/12/h-1234.md"));
        assert!(!c.is_empty() && !c.is_everything());
        assert_eq!(c.paths().count(), 1);
        c.merge(ChangeSet::everything());
        assert!(c.is_everything());
        let taken = c.take();
        assert!(taken.is_everything() && c.is_empty());
    }
}
