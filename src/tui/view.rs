//! View model for the list pane — ported from Python `yaktui.view`. A View is a
//! named, ordered entry in the tab strip: a saved `FilterSpec` plus optional
//! sort/limit. The three status views behave like the old fixed tabs (their
//! spec scopes to one status); All is everything, flat, newest first; Starred
//! is the explicit working set. Activating a view loads its spec into the single
//! live filter, so status is just another (removable) filter axis at runtime.

use crate::filter::FilterSpec;
use crate::model::Status;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SortField {
    /// The file's modified time (the index's; `updated` before schema 11,
    /// which a saved view may still name).
    Modified,
    Created,
    Priority,
    Title,
    Id,
    /// The `due:` instant, soonest first (the Due view).
    Due,
}

impl SortField {
    pub fn as_str(self) -> &'static str {
        match self {
            SortField::Modified => "modified",
            SortField::Created => "created",
            SortField::Priority => "priority",
            SortField::Title => "title",
            SortField::Id => "id",
            SortField::Due => "due",
        }
    }

    pub fn parse(s: &str) -> Option<SortField> {
        Some(match s {
            "modified" | "updated" => SortField::Modified,
            "created" => SortField::Created,
            "priority" => SortField::Priority,
            "title" => SortField::Title,
            "id" => SortField::Id,
            "due" => SortField::Due,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SortDir {
    Asc,
    Desc,
}

/// How much of an anchor yak's family a tree view pulls in *below* the anchor.
/// (Ancestors are always shown to root the chain; this governs descendants.)
/// A per-view override of this is persisted in the UI-state cache; the absence
/// of an override means "auto" — inherit [`FamilyScope::DEFAULT`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FamilyScope {
    /// No non-anchor descendants: just the anchors and the ancestors rooting them.
    Lone,
    /// Descendants with open work (hairy/shaving), plus the completed nodes that
    /// connect them back to their anchor. Fully-shorn subtrees are dropped.
    Remaining,
    /// Every descendant, any status (completed ones shown dimmed).
    All,
}

impl FamilyScope {
    /// The global default applied to any view without an explicit override.
    pub const DEFAULT: FamilyScope = FamilyScope::Remaining;

    pub fn as_str(self) -> &'static str {
        match self {
            FamilyScope::Lone => "lone",
            FamilyScope::Remaining => "remaining",
            FamilyScope::All => "all",
        }
    }

    pub fn parse(s: &str) -> Option<FamilyScope> {
        Some(match s {
            "lone" => FamilyScope::Lone,
            "remaining" => FamilyScope::Remaining,
            "all" => FamilyScope::All,
            _ => return None,
        })
    }

    /// The `F`-key cycle over the three scopes: lone -> remaining -> all ->
    /// lone, from the scope in effect (`cur`, an override, else the default).
    /// `None` means the next scope is the default: the override is cleared,
    /// so the view inherits it (shown `~remaining`), rather than the default
    /// being a fourth state of its own (yaks-59be).
    pub fn cycle(cur: Option<FamilyScope>) -> Option<FamilyScope> {
        let next = match cur.unwrap_or(FamilyScope::DEFAULT) {
            FamilyScope::Lone => FamilyScope::Remaining,
            FamilyScope::Remaining => FamilyScope::All,
            FamilyScope::All => FamilyScope::Lone,
        };
        (next != FamilyScope::DEFAULT).then_some(next)
    }
}

#[derive(Clone)]
pub struct View {
    pub name: String,
    pub key: String,
    pub status: Option<Status>,
    pub builtin: bool,
    pub pinned: bool,
    pub spec: FilterSpec,
    pub sort_by: Option<SortField>,
    pub sort_dir: SortDir,
    pub limit: Option<usize>,
}

impl View {
    /// Sorted views render flat; unsorted (status/custom-tree) views build the
    /// parent/child tree.
    pub fn is_flat(&self) -> bool {
        self.sort_by.is_some()
    }
}

fn status_view(name: &str, status: Status) -> View {
    View {
        name: name.into(),
        key: format!("status:{}", status_key(status)),
        status: Some(status),
        builtin: true,
        pinned: true,
        spec: FilterSpec {
            statuses: vec![status],
            ..Default::default()
        },
        sort_by: None,
        sort_dir: SortDir::Desc,
        limit: None,
    }
}

pub fn status_key(s: Status) -> &'static str {
    match s {
        Status::Hairy => "hairy",
        Status::Shaving => "shaving",
        Status::Shorn => "shorn",
        Status::Dead => "dead",
    }
}

pub fn builtin_status_views() -> Vec<View> {
    vec![
        status_view("\u{1f9ac} Hairy", Status::Hairy),
        status_view("\u{1fa92} Shaving", Status::Shaving),
        status_view("\u{1f411} Shorn", Status::Shorn),
    ]
}

/// The inbox: a flat list of every yak carrying a `needs` value (awaiting a
/// human, or answered or requested and awaiting an agent), across all statuses. Driven purely by the shared `needs_only`
/// predicate, so it composes with — rather than overrides — the filter. Not
/// pinned by default (reach it from the view picker, or toggle the `inbox`
/// chip in the filter drawer); replaces the old modal `i` toggle.
pub fn inbox_view() -> View {
    View {
        name: "\u{1f4e5} Inbox".into(),
        key: "inbox".into(),
        status: None,
        builtin: true,
        pinned: false,
        spec: FilterSpec {
            needs_only: true,
            ..Default::default()
        },
        sort_by: Some(SortField::Modified),
        sort_dir: SortDir::Desc,
        limit: None,
    }
}

/// The key of the Due view (yaks-f561).
pub const DUE_KEY: &str = "due";

/// Due: every open yak that has a `due:`, flat, soonest first, so the overdue
/// ones lead. The predicate is `FilterSpec::due_only`; the sort is by the
/// `due:` instant. Not pinned by default, like Inbox (the tab strip is
/// narrow): reach it from the view picker (`\``) or pin it there; the red
/// `\u{23f0}N overdue` chip on the tab row says when to.
pub fn due_view() -> View {
    View {
        name: "\u{23f0} Due".into(),
        key: DUE_KEY.into(),
        status: None,
        builtin: true,
        pinned: false,
        spec: FilterSpec {
            due_only: true,
            ..Default::default()
        },
        sort_by: Some(SortField::Due),
        sort_dir: SortDir::Asc,
        limit: None,
    }
}

pub fn working_set_view() -> View {
    View {
        name: "\u{2b50} Starred".into(),
        key: "working-set".into(),
        status: None,
        builtin: true,
        pinned: true,
        spec: FilterSpec::default(),
        sort_by: None,
        sort_dir: SortDir::Desc,
        limit: None,
    }
}

/// The key of the Sheds tab (yaks-98f1): rows are the repository's checkouts
/// (`yaks sheds`), not yaks, so the yak row/count paths branch on it.
pub const SHEDS_KEY: &str = "sheds";

/// The Sheds tab: every checkout of the repository and the yaks each wrote
/// (`yaks sheds`), refreshed in the background while shown.
/// Pinned by default (Joel, yaks-98f1); its spec is unused.
pub fn sheds_view() -> View {
    View {
        name: "\u{1f6d6} Sheds".into(),
        key: SHEDS_KEY.into(),
        status: None,
        builtin: true,
        pinned: true,
        spec: FilterSpec::default(),
        sort_by: None,
        sort_dir: SortDir::Desc,
        limit: None,
    }
}

/// The key of the Doks tab (yaks-ebb2): rows are the farm's doks and
/// sources, not yaks, so the yak row/count paths branch on it.
pub const DOKS_KEY: &str = "doks";

/// The Doks tab: the farm's doks (`doks/`, `<herd>/doks/`) and saved
/// sources (`sources/`), opened in the rendered viewer. Pinned by default;
/// its spec is unused except the live filter's `search` (`/`).
pub fn doks_view() -> View {
    View {
        name: "\u{1f4d6} Doks".into(),
        key: DOKS_KEY.into(),
        status: None,
        builtin: true,
        pinned: true,
        spec: FilterSpec::default(),
        sort_by: None,
        sort_dir: SortDir::Desc,
        limit: None,
    }
}

/// The key of the All view (phase 6a of /doks/design/tui-model.md): every
/// yak (dead included), dok and source, newest first by the index's modified
/// time (yaks-7183), so a query's count and
/// the list behind it say what the farm holds. Rows are not only yaks, so the
/// flat row/count paths branch on it.
pub const ALL_KEY: &str = "all";

/// The key the Recent view had before it merged into All (yaks-7350): a
/// saved views file that names it keeps its place and pin as All's.
pub const RECENT_KEY: &str = "recent";

/// The All view: everything, flat, newest change first, with no row cap (the
/// yaks by `updated:` then the documents in the Doks's order until the index
/// has given the times). Pinned, beside the status
/// views: Recent merged into it (yaks-7350, Joel 2026-11-27, overriding
/// decisions 3 and 7 of the tui-model design). Its spec lists every status,
/// so a flat list keeps dead yaks.
pub fn all_view() -> View {
    View {
        name: "\u{1f9fa} All".into(),
        key: ALL_KEY.into(),
        status: None,
        builtin: true,
        pinned: true,
        spec: FilterSpec {
            statuses: vec![Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead],
            ..Default::default()
        },
        sort_by: Some(SortField::Modified),
        sort_dir: SortDir::Desc,
        limit: None,
    }
}

pub fn default_views() -> Vec<View> {
    let mut v = builtin_status_views();
    v.push(all_view());
    v.push(inbox_view());
    v.push(due_view());
    v.push(working_set_view());
    v.push(doks_view());
    v.push(sheds_view());
    v
}

/// A user-created view with a stable generated key. Pinned by default so it
/// lands on the tab bar; not built-in, so the picker can rename or delete it.
pub fn custom_view(
    name: String,
    spec: FilterSpec,
    sort_by: Option<SortField>,
    sort_dir: SortDir,
    limit: Option<usize>,
    key_seed: &str,
) -> View {
    View {
        name,
        key: format!("view:{}", short_hash(key_seed)),
        status: None,
        builtin: false,
        pinned: true,
        spec,
        sort_by,
        sort_dir,
        limit,
    }
}

/// FNV-1a → 8 hex chars, for custom-view keys.
pub fn short_hash(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")[..8].to_string()
}
