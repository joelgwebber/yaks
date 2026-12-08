//! The one way the TUI re-reads the farm (yaks-c3f9): [`App::apply`] takes
//! what moved (a [`ChangeSet`]: the watcher's paths, or "everything" from a
//! write or a sync) and decides what to re-read. The two reloads are private
//! to this module, so nothing else can go around it; today any non-empty set
//! re-reads the whole farm, as before. Making that smaller (only the yaks or
//! documents that moved, no `git status` when git did not move) is the
//! optimization this door exists for (yaks-15e4), and it happens here.

use super::*;
pub(crate) use crate::changeset::ChangeSet;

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
        if changes.is_empty() {
            return;
        }
        match keep {
            Keep::Selection => self.reload_keeping_selection(),
            Keep::Clamp => self.reload_clamping(),
        }
    }

    /// Re-read everything after a write that cannot (yet) say what it
    /// touched. The writers' own change-sets come with the `Farm` write API.
    pub(crate) fn apply_write(&mut self, keep: Keep) {
        self.apply(&ChangeSet::everything(), keep);
    }

    /// Re-query the farm view after a mutation and keep the cursor in range.
    fn reload_clamping(&mut self) {
        if let Some(h) = &self.farm {
            if let Ok(all) = h.list(FilterSpec::default(), true) {
                self.all = all;
                self.touch();
            }
        }
        self.refresh_farm_sync();
        self.reload_doks();
        let len = self.row_count();
        self.cursor = if len == 0 {
            0
        } else {
            self.cursor.min(len - 1)
        };
    }

    /// Re-read the farm from disk (external change) while keeping the cursor on
    /// the same row ([`App::keeping_cursor`]). Silent: it must not clobber a
    /// mutation's own notification, and the event loop only calls it while
    /// idle (no overlay).
    fn reload_keeping_selection(&mut self) {
        self.keeping_cursor(|app| {
            if let Some(h) = &app.farm {
                if let Ok(all) = h.list(FilterSpec::default(), true) {
                    app.all = all;
                    app.touch();
                }
            }
            app.refresh_farm_sync();
            app.reload_doks();
        });
    }
}
