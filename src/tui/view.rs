//! View model for the list pane. A View is a named, ordered entry in the tab
//! strip: a saved `FilterSpec` and a [`Lens`] (scope, arrangement, sort).
//! The built-in views are the rows of one table ([`default_views`]).
//! Activating a view loads its spec into the single live filter, so status
//! is just another (removable) filter axis at runtime.

use crate::filter::FilterSpec;
use crate::lens::{
    Arrange, FamilyScope as Family, GroupBy, Inner, Lens, Scope, Sort, SortDir, SortKey,
};
use crate::model::Status;

pub use crate::lens::FamilyScope;

#[derive(Clone)]
pub struct View {
    pub name: String,
    pub key: String,
    pub status: Option<Status>,
    pub builtin: bool,
    pub pinned: bool,
    /// The filter the view loads into the drawer.
    pub spec: FilterSpec,
    /// Which documents, how arranged, in what order.
    pub lens: Lens,
    pub limit: Option<usize>,
}

pub fn status_key(s: Status) -> &'static str {
    match s {
        Status::Hairy => "hairy",
        Status::Shaving => "shaving",
        Status::Shorn => "shorn",
        Status::Dead => "dead",
    }
}

/// The key of the Due view (yaks-f561).
pub const DUE_KEY: &str = "due";
/// The key of the Sheds tab (yaks-98f1).
pub const SHEDS_KEY: &str = "sheds";
/// The key of the Doks tab (yaks-ebb2).
pub const DOKS_KEY: &str = "doks";
/// The key of the All view (phase 6a of /doks/design/tui-model.md).
pub const ALL_KEY: &str = "all";
/// The key the Recent view had before it merged into All (yaks-7350): a
/// saved views file that names it keeps its place and pin as All's.
pub const RECENT_KEY: &str = "recent";

/// The built-in views, in tab order: one row each of key, name, pinned,
/// filter and lens (/doks/design/navigation.md \u{a7}3). The row builder
/// ([`crate::tui::App::view_rows`]) reads the lens; nothing else in the TUI
/// asks which view it is.
///
/// - Hairy / Shaving / Shorn: the yaks of that status as a tree, the status
///   order then priority then created (Shorn: newest change first), each
///   family placed by its best match.
/// - All: every yak (dead included), dok, source and session note, flat,
///   newest change first.
/// - Inbox: yaks with a `needs`, grouped awaiting a human, then an agent,
///   newest change first in each. Not pinned (the tab strip is narrow).
/// - Due: open yaks with a `due:`, soonest first. Not pinned.
/// - Starred: the working set: yaks, documents, places, each in star order.
/// - Doks: doks, sources and session notes as a tree by directory, by kind
///   then path.
/// - Sheds: the yaks each actor touched, grouped by actor (a header per
///   shed, attention first), each group a tree whose family scope starts
///   lone, shaving first then newest change first.
pub fn default_views() -> Vec<View> {
    use Arrange::{Flat, Tree};
    let of = |statuses: &[Status]| FilterSpec {
        statuses: statuses.to_vec(),
        ..Default::default()
    };
    let newest = Sort::by(SortKey::Modified);
    let table: [(&str, &str, bool, FilterSpec, Lens); 9] = [
        (
            "status:hairy",
            "\u{1f9ac} Hairy",
            true,
            of(&[Status::Hairy]),
            Lens::new(Scope::Yaks, Tree, Sort::TREE),
        ),
        (
            "status:shaving",
            "\u{1fa92} Shaving",
            true,
            of(&[Status::Shaving]),
            Lens::new(Scope::Yaks, Tree, Sort::TREE),
        ),
        (
            "status:shorn",
            "\u{1f411} Shorn",
            true,
            of(&[Status::Shorn]),
            Lens::new(Scope::Yaks, Tree, newest),
        ),
        (
            ALL_KEY,
            "\u{1f9fa} All",
            true,
            of(&[Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead]),
            Lens::new(Scope::All, Flat, newest),
        ),
        (
            "inbox",
            "\u{1f4e5} Inbox",
            false,
            FilterSpec {
                needs_only: true,
                ..Default::default()
            },
            Lens::new(
                Scope::Yaks,
                Arrange::Group(GroupBy::Needs, Inner::Flat),
                newest,
            ),
        ),
        (
            DUE_KEY,
            "\u{23f0} Due",
            false,
            FilterSpec {
                due_only: true,
                ..Default::default()
            },
            Lens::new(Scope::Yaks, Flat, Sort::of(SortKey::Due, SortDir::Asc)),
        ),
        (
            "working-set",
            "\u{2b50} Starred",
            true,
            FilterSpec::default(),
            Lens::new(Scope::Starred, Flat, Sort::by(SortKey::Star)),
        ),
        (
            DOKS_KEY,
            "\u{1f4d6} Doks",
            true,
            FilterSpec::default(),
            Lens::new(Scope::Docs, Tree, Sort::by(SortKey::Key)).with_family(Family::All),
        ),
        (
            SHEDS_KEY,
            "\u{1f6d6} Sheds",
            true,
            of(&[Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead]),
            Lens::new(
                Scope::Sheds,
                Arrange::Group(GroupBy::Actor, Inner::Tree),
                Sort {
                    status_first: true,
                    ..newest
                },
            )
            .with_family(Family::Lone),
        ),
    ];
    table
        .into_iter()
        .map(|(key, name, pinned, spec, lens)| View {
            name: name.into(),
            key: key.into(),
            status: match spec.statuses[..] {
                [s] => Some(s),
                _ => None,
            },
            builtin: true,
            pinned,
            spec,
            lens,
            limit: None,
        })
        .collect()
}

/// A user-created view with a stable generated key. Pinned by default so it
/// lands on the tab bar; not built-in, so the picker can rename or delete it.
pub fn custom_view(
    name: String,
    spec: FilterSpec,
    lens: Lens,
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
        lens,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lens::Arrange::{Flat, Tree};

    /// Each built-in view's lens, one row per row of the table
    /// (/doks/design/navigation.md \u{a7}3).
    #[test]
    fn each_built_in_view_is_one_lens() {
        let tree = Sort::TREE;
        let newest = Sort::of(SortKey::Modified, SortDir::Desc);
        let want = [
            ("status:hairy", Scope::Yaks, Tree, tree, true),
            ("status:shaving", Scope::Yaks, Tree, tree, true),
            ("status:shorn", Scope::Yaks, Tree, newest, true),
            (ALL_KEY, Scope::All, Flat, newest, true),
            (
                "inbox",
                Scope::Yaks,
                Arrange::Group(GroupBy::Needs, Inner::Flat),
                newest,
                false,
            ),
            (
                DUE_KEY,
                Scope::Yaks,
                Flat,
                Sort::of(SortKey::Due, SortDir::Asc),
                false,
            ),
            (
                "working-set",
                Scope::Starred,
                Flat,
                Sort::of(SortKey::Star, SortDir::Asc),
                true,
            ),
            (
                DOKS_KEY,
                Scope::Docs,
                Tree,
                Sort::of(SortKey::Key, SortDir::Asc),
                true,
            ),
            (
                SHEDS_KEY,
                Scope::Sheds,
                Arrange::Group(GroupBy::Actor, Inner::Tree),
                Sort {
                    status_first: true,
                    ..newest
                },
                true,
            ),
        ];
        let views = default_views();
        assert_eq!(views.len(), want.len());
        for (v, (key, scope, arrange, sort, pinned)) in views.iter().zip(want) {
            assert_eq!(v.key, key);
            let family = match key {
                SHEDS_KEY => Family::Lone,
                DOKS_KEY => Family::All,
                _ => Family::DEFAULT,
            };
            assert_eq!(
                v.lens,
                Lens::new(scope, arrange, sort).with_family(family),
                "{key}"
            );
            assert_eq!(v.pinned, pinned, "{key}");
            assert!(v.builtin);
        }
        // Only the status views carry a status; every tree takes a family
        // scope, the Doks and the Sheds' included.
        let status: Vec<_> = views.iter().filter_map(|v| v.status).collect();
        assert_eq!(status, [Status::Hairy, Status::Shaving, Status::Shorn]);
        let family: Vec<_> = views
            .iter()
            .filter(|v| v.lens.takes_family())
            .map(|v| v.key.as_str())
            .collect();
        assert_eq!(
            family,
            [
                "status:hairy",
                "status:shaving",
                "status:shorn",
                DOKS_KEY,
                SHEDS_KEY
            ]
        );
    }
}
