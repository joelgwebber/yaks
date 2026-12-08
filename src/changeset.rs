//! What moved in the farm: the one record the TUI watcher and the writers
//! hand to whatever reloads (yaks-c3f9; design:
//! `/doks/design/architecture-boundaries.md`, lesson (c)).
//!
//! The watcher fills it with the paths its events name, classified by
//! [`crate::layout::classify`] (git's own files and the farm's bookkeeping
//! are dropped before they get here); a writer that knows which yaks it
//! wrote records those ([`ChangeSet::yaks`]); a write or a sync that cannot
//! say what it touched records [`ChangeSet::everything`]. What a consumer
//! re-reads is decided in one place, [`ChangeSet::scope`]: a handful of yak
//! files is re-read by id, anything else is the whole farm.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// More yaks than this moved at once (a pull, a checkout) and re-reading
/// them one by one is no cheaper than reading the farm.
const MAX_YAKS: usize = 32;

/// What a [`ChangeSet`] asks a consumer to re-read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    /// Nothing moved.
    Nothing,
    /// Only these yaks' own files (by id); a missing file means the yak is
    /// gone.
    Yaks(BTreeSet<String>),
    /// Anything may have moved: the whole farm.
    Everything,
}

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

    /// The yaks `ids` of the farm at `root`, which a writer just wrote.
    pub(crate) fn yaks<'a>(root: &Path, ids: impl IntoIterator<Item = &'a str>) -> ChangeSet {
        let mut set = ChangeSet::default();
        for id in ids {
            set.add(root.join(crate::layout::yak_rel(id)));
        }
        set
    }

    /// Record one changed path. A path under `.git`, or the farm's own
    /// bookkeeping (the lock file, a writer's temporary file), is not the
    /// farm's content and is not recorded.
    pub(crate) fn add(&mut self, path: PathBuf) {
        if matches!(
            crate::layout::classify(&path),
            crate::layout::PathClass::Content
        ) {
            self.paths.insert(path);
        }
    }

    /// What to re-read for this set in the farm at `root`: the yaks named,
    /// when every path is a yak's file or attachment and there are few of
    /// them, else everything (a dok, `config.yaml`, a path outside `root`,
    /// a directory: none of them is a yak to patch).
    pub(crate) fn scope(&self, root: &Path) -> Scope {
        if self.all {
            return Scope::Everything;
        }
        let mut ids = BTreeSet::new();
        for p in &self.paths {
            let owner = p
                .strip_prefix(root)
                .ok()
                .and_then(|_| crate::layout::path_owner(&crate::layout::rel_path(root, p)));
            match owner {
                Some(id) => {
                    ids.insert(id);
                }
                None => return Scope::Everything,
            }
        }
        match ids.len() {
            0 => Scope::Nothing,
            n if n > MAX_YAKS => Scope::Everything,
            _ => Scope::Yaks(ids),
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

    fn ids(ids: &[&str]) -> Scope {
        Scope::Yaks(ids.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn a_few_yak_files_are_a_yak_scope_and_anything_else_is_everything() {
        let root = Path::new("/f");
        let mut c = ChangeSet::default();
        assert_eq!(c.scope(root), Scope::Nothing);

        // The farm's own bookkeeping and git are not changes at all.
        c.add(PathBuf::from("/f/.lock"));
        c.add(PathBuf::from("/f/h/yaks/12/.h-1234.md.99.tmp"));
        c.add(PathBuf::from("/f/.git/index"));
        assert_eq!(c.scope(root), Scope::Nothing);

        // A yak's file, and an attachment of another, name those yaks.
        c.add(PathBuf::from("/f/h/yaks/12/h-1234.md"));
        c.add(PathBuf::from("/f/h/yaks/56/h-5678/shot.png"));
        assert_eq!(c.scope(root), ids(&["h-1234", "h-5678"]));

        // A writer's own set is the same thing.
        assert_eq!(
            ChangeSet::yaks(root, ["h-1234"]).scope(root),
            ids(&["h-1234"])
        );

        // One path that is not a yak (a dok, the config, a path outside the
        // farm) makes it the whole farm.
        for other in [
            "/f/doks/a.md",
            "/f/config.yaml",
            "/elsewhere/h/yaks/12/h-1234.md",
        ] {
            let mut d = ChangeSet::yaks(root, ["h-1234"]);
            d.add(PathBuf::from(other));
            assert_eq!(d.scope(root), Scope::Everything, "{other}");
        }
        assert_eq!(ChangeSet::everything().scope(root), Scope::Everything);
    }

    #[test]
    fn a_flood_of_yaks_is_the_whole_farm() {
        let root = Path::new("/f");
        let names: Vec<String> = (0..=MAX_YAKS).map(|i| format!("h-{i:04x}")).collect();
        let few = ChangeSet::yaks(root, names[..MAX_YAKS].iter().map(String::as_str));
        assert!(matches!(few.scope(root), Scope::Yaks(_)));
        let many = ChangeSet::yaks(root, names.iter().map(String::as_str));
        assert_eq!(many.scope(root), Scope::Everything);
    }
}
