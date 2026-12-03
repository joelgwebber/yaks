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

/// The files that can link to the farm path `path` (a document, any anchor
/// or rev). A source's file is also linked by its stem and by its bare
/// `<date>-<sha8>` id, with or without `.md` (the forms
/// [`crate::locate::farm_file_in`] reads as it): each is looked up.
pub fn links_to(farm: &Path, path: &str) -> Option<Narrow> {
    let i = fresh(farm)?;
    let path = path.strip_prefix('/').unwrap_or(path);
    let mut forms = vec![path.to_string()];
    let name = crate::sources::split_path(path)
        .filter(|(_, tail)| tail.is_empty())
        .and_then(|(n, _)| n.strip_suffix(".md"));
    if let Some(name) = name {
        let id = crate::sources::id_of(name);
        let month = crate::sources::month_dir(name).unwrap_or_default();
        for f in [name, id] {
            forms.push(format!("{month}/{f}"));
            forms.push(format!("{month}/{f}.md"));
        }
    }
    let mut candidates = HashSet::new();
    for f in forms {
        candidates.extend(i.backlinks(&f).ok()?);
    }
    Some(Narrow {
        candidates,
        indexed: i.paths().ok()?,
    })
}

/// The index of `farm`, brought up to date, with the modified time of every
/// file it holds: what the TUI keeps between keystrokes (it narrows its `/`
/// with [`Index::candidates`] and orders All by the times). `idle` is an
/// index the caller already holds, else it is opened (in `dir`, a test's
/// scratch directory, else the cache). It may take seconds on a first build,
/// so the TUI runs it off its UI thread. `None` is the usual "no index".
pub fn refreshed(
    farm: &Path,
    dir: Option<&Path>,
    idle: Option<Index>,
) -> Option<(Index, HashMap<String, i64>)> {
    if !enabled() {
        return None;
    }
    let mut i = match (idle, dir) {
        (Some(i), _) => i,
        (None, Some(dir)) => Index::open_in(farm, dir).ok()?,
        (None, None) => Index::open(farm).ok()?,
    };
    i.refresh().ok()?;
    let times = i.times().ok()?;
    Some((i, times))
}

/// The modified time of every markdown file of the farm, by farm-relative
/// path: from the index, else by scanning with the same rule.
pub fn times(farm: &Path) -> HashMap<String, i64> {
    fresh(farm)
        .and_then(|i| i.times().ok())
        .or_else(|| Index::scan_times(farm).ok())
        .unwrap_or_default()
}
