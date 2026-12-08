//! The one way the TUI re-reads the farm (yaks-c3f9): [`App::apply`] takes
//! what moved (a [`ChangeSet`]: the watcher's paths, the yaks a writer wrote,
//! or "everything" from a sync) and decides what to re-read. The reloads are
//! private to this module, so nothing else can go around it. A set that names
//! only a few yaks re-reads just those files and leaves the doks alone
//! (yaks-15e4); any other set re-reads the whole farm. Not yet smaller: the
//! sync chip's `git status`, read after either.

use super::*;
pub(crate) use crate::changeset::ChangeSet;
use crate::changeset::Scope;

/// Where the cursor goes after the farm is re-read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Keep {
    /// On the same row, by its key (an external change, most writes).
    Selection,
    /// Wherever it was, clamped to the new rows (a write that moved the row
    /// away on purpose).
    Clamp,
}

impl App {
    /// Re-read what `changes` says moved, keeping the cursor by `keep`. A
    /// no-op for an empty set.
    pub(crate) fn apply(&mut self, changes: &ChangeSet, keep: Keep) {
        let scope = match &self.farm {
            Some(h) => changes.scope(h.root()),
            None if changes.is_empty() => Scope::Nothing,
            None => Scope::Everything,
        };
        if scope == Scope::Nothing {
            return;
        }
        match keep {
            Keep::Selection => self.keeping_cursor(|app| app.reread(&scope)),
            Keep::Clamp => {
                self.reread(&scope);
                let len = self.row_count();
                self.cursor = if len == 0 {
                    0
                } else {
                    self.cursor.min(len - 1)
                };
            }
        }
    }

    /// Re-read everything after a write that cannot say what it touched (or
    /// touched other yaks' files too: a rename rewrites the references to it).
    pub(crate) fn apply_write(&mut self, keep: Keep) {
        self.apply(&ChangeSet::everything(), keep);
    }

    /// Re-read after a write that wrote exactly these yaks' own files and
    /// nothing else. A caller that is unsure names no yaks by guessing: it
    /// uses [`App::apply_write`].
    pub(crate) fn apply_yaks<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>, keep: Keep) {
        if let Some(h) = &self.farm {
            let changes = ChangeSet::yaks(h.root(), ids);
            self.apply(&changes, keep);
        }
    }

    /// Re-read what `scope` names, then the sync chip. Silent: it must not
    /// clobber a mutation's own notification, and the event loop only calls it
    /// for the watcher while idle (no overlay). The cursor is the caller's.
    fn reread(&mut self, scope: &Scope) {
        if let (Some(h), Scope::Yaks(ids)) = (&self.farm, scope) {
            // Only the named yak files, and no doks: nothing else moved. A
            // file that cannot be read falls through to the whole farm.
            let mut all = std::mem::take(&mut self.all);
            let patched = h.refresh_yaks(&mut all, ids).is_ok();
            self.all = all;
            if patched {
                self.touch();
                self.refresh_farm_sync();
                return;
            }
        }
        if let Some(h) = &self.farm {
            if let Ok(all) = h.list(FilterSpec::default(), true) {
                self.all = all;
                self.touch();
            }
        }
        self.refresh_farm_sync();
        self.reload_doks();
    }
}
