//! How the commands use the index: through functions that never fail and
//! never change an answer.
//!
//! The index only *narrows*. It names the files that can match a query (a
//! superset of the scan's answer, [`super::Index::candidates`]); the command
//! still reads those files and evaluates its own query on them, so what it
//! prints is what a scan prints. A file the index does not hold (a name it
//! does not read, a file created since) is never skipped ([`Narrow::skips`]).
//!
//! Anything that goes wrong (a cache directory that cannot be created or
//! written, a locked or damaged index, git failing) is `None`: the caller
//! scans. `YAKS_NO_INDEX=1` turns the index off for one command.

use super::Index;
use crate::matcher::Query;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Whether the index may be used: not turned off with `YAKS_NO_INDEX`.
pub fn enabled() -> bool {
    !std::env::var("YAKS_NO_INDEX").is_ok_and(|v| !v.is_empty() && v != "0")
}

/// The files a query can be limited to.
pub struct Narrow {
    candidates: HashSet<String>,
    indexed: HashSet<String>,
}

impl Narrow {
    /// Whether the file at farm-relative `path` can be left unread: the
    /// index holds it and it is not a candidate.
    pub fn skips(&self, path: &str) -> bool {
        self.indexed.contains(path) && !self.candidates.contains(path)
    }
}

/// An index of the farm, brought up to date.
fn fresh(farm: &Path) -> Option<Index> {
    if !enabled() {
        return None;
    }
    let mut i = Index::open(farm).ok()?;
    i.refresh().ok()?;
    Some(i)
}

/// The files `query`'s text can match. `None` when it has no positive text
/// (nothing to narrow by) or the index is not available.
pub fn text(farm: &Path, query: &Query) -> Option<Narrow> {
    if matches!(query, Query::All | Query::Not(_)) || !enabled() {
        return None;
    }
    let i = fresh(farm)?;
    Some(Narrow {
        candidates: i.candidates(query).ok()??,
        indexed: i.paths().ok()?,
    })
}

/// The files that can refer to yak `id`: link to it, name it as `parent:` or
/// `depends_on:`, or spell it in a title or text.
pub fn mentions(farm: &Path, id: &str) -> Option<Narrow> {
    let i = fresh(farm)?;
    Some(Narrow {
        candidates: i.mentions_of(id).ok()?,
        indexed: i.paths().ok()?,
    })
}

/// The files that can link to the farm path `path` (a dok, any anchor or rev).
pub fn links_to(farm: &Path, path: &str) -> Option<Narrow> {
    let i = fresh(farm)?;
    Some(Narrow {
        candidates: i.backlinks(path).ok()?.into_iter().collect(),
        indexed: i.paths().ok()?,
    })
}

/// The modified time of every markdown file of the farm, by farm-relative
/// path: from the index, else by scanning with the same rule.
pub fn times(farm: &Path) -> HashMap<String, i64> {
    fresh(farm)
        .and_then(|i| i.times().ok())
        .or_else(|| Index::scan_times(farm).ok())
        .unwrap_or_default()
}
