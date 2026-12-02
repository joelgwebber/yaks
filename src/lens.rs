//! The lens (/doks/design/navigation.md §2, §3): which documents a list holds
//! (its [`Scope`]), how they are arranged ([`Arrange`]), in what order
//! ([`Sort`]) and how much family a tree brings along ([`FamilyScope`]), as
//! data the CLI and the TUI read alike.
//!
//! Order is one typed comparator per [`SortKey`], over the [`Facts`] of a row
//! (a yak, a document or a starred place). Every key ends the same way: the
//! kind of row (yaks, then doks, sources, session notes, then other places),
//! then the row's key (a yak's id, a document's path), so two rows never tie.
//! A document with no time (uncommitted, not in the index) is the newest.

use std::cmp::Ordering;

use chrono::{DateTime, Utc};

use crate::model::{Status, Task};
use crate::zone::Zone;

/// What a list is ordered by.
#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum SortKey {
    /// When the document last changed on purpose (newest first).
    Modified,
    /// The `created:` time (newest first).
    Created,
    /// Priority, p1 first, then the oldest created first.
    Priority,
    /// The `due:` instant, soonest first; undated last.
    Due,
    /// The title, ignoring case.
    Title,
    /// The kind, then the id or path.
    Key,
    /// How well the row matches the search, best first.
    Rank,
    /// The order things were starred in (the Starred view's).
    #[value(skip)]
    Star,
}

impl SortKey {
    pub fn as_str(self) -> &'static str {
        match self {
            SortKey::Modified => "modified",
            SortKey::Created => "created",
            SortKey::Priority => "priority",
            SortKey::Due => "due",
            SortKey::Title => "title",
            SortKey::Key => "key",
            SortKey::Rank => "rank",
            SortKey::Star => "star",
        }
    }

    /// A key by name; `updated` (before schema 11) and `id` (before the
    /// lens) are the names a saved view may still hold.
    pub fn parse(s: &str) -> Option<SortKey> {
        Some(match s {
            "modified" | "updated" => SortKey::Modified,
            "created" => SortKey::Created,
            "priority" => SortKey::Priority,
            "due" => SortKey::Due,
            "title" => SortKey::Title,
            "key" | "id" => SortKey::Key,
            "rank" => SortKey::Rank,
            "star" => SortKey::Star,
            _ => return None,
        })
    }

    /// The direction a key reads in unless told otherwise: times and match
    /// quality best (newest) first, the rest ascending.
    pub fn default_dir(self) -> SortDir {
        match self {
            SortKey::Modified | SortKey::Created | SortKey::Rank => SortDir::Desc,
            _ => SortDir::Asc,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortDir {
    Asc,
    Desc,
}

impl SortDir {
    fn apply(self, o: Ordering) -> Ordering {
        match self {
            SortDir::Asc => o,
            SortDir::Desc => o.reverse(),
        }
    }
}

/// A key and a direction, and whether the status leads: the status views'
/// trees and `yaks list` put shaving, then hairy, shorn and dead first
/// ([`status_rank`]), then order each status by the key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sort {
    pub key: SortKey,
    pub dir: SortDir,
    pub status_first: bool,
}

impl Sort {
    /// `key` in its own direction.
    pub const fn of(key: SortKey, dir: SortDir) -> Sort {
        Sort {
            key,
            dir,
            status_first: false,
        }
    }

    /// `key` in its default direction ([`SortKey::default_dir`]).
    pub fn by(key: SortKey) -> Sort {
        Sort::of(key, key.default_dir())
    }

    /// The status, then priority, then created: a status view's tree.
    pub const TREE: Sort = Sort {
        key: SortKey::Priority,
        dir: SortDir::Asc,
        status_first: true,
    };

    /// The status, then the id: `yaks list` without `--sort`.
    pub const LIST: Sort = Sort {
        key: SortKey::Key,
        dir: SortDir::Asc,
        status_first: true,
    };
}

/// The one status order: work in hand, then work to do, then done, then
/// dropped. A document (no status) comes after every yak status.
pub fn status_rank(s: Option<Status>) -> u8 {
    match s {
        Some(Status::Shaving) => 0,
        Some(Status::Hairy) => 1,
        Some(Status::Shorn) => 2,
        Some(Status::Dead) => 3,
        None => 4,
    }
}

/// How the rows are laid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arrange {
    /// Rows in sort order.
    Flat,
    /// Each yak under its parent; siblings in sort order, a subtree placed
    /// by its best descendant.
    Tree,
    /// A header row per group, then the group's rows in sort order.
    Group(GroupBy),
}

/// What a [`Arrange::Group`] groups by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GroupBy {
    /// Who the yak waits on: a human, then an agent, then nobody.
    Needs,
}

/// The groups of [`GroupBy::Needs`], in order, each with its header label.
pub const NEEDS_GROUPS: [&str; 3] = [
    "\u{23f3} Awaiting a human",
    "\u{2705} Awaiting an agent",
    "Nothing asked",
];

impl GroupBy {
    /// The index of the group `t` is in.
    pub fn group_of(self, t: &Task) -> usize {
        match self {
            GroupBy::Needs if t.awaiting_human() => 0,
            GroupBy::Needs if t.awaiting_agent() => 1,
            GroupBy::Needs => 2,
        }
    }

    pub fn labels(self) -> &'static [&'static str] {
        match self {
            GroupBy::Needs => &NEEDS_GROUPS,
        }
    }
}

/// Which documents a list draws from (the filter narrows within it).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    /// Yaks.
    Yaks,
    /// Every kind: yaks and, while no yak-only facet is narrowed, doks,
    /// sources and session notes.
    All,
    /// Doks, sources and session notes.
    Docs,
    /// The starred working set: yaks, documents and other places.
    Starred,
    /// The repository's checkouts and the yaks each touched.
    Sheds,
}

impl Scope {
    pub fn as_str(self) -> &'static str {
        match self {
            Scope::Yaks => "yaks",
            Scope::All => "all",
            Scope::Docs => "docs",
            Scope::Starred => "starred",
            Scope::Sheds => "sheds",
        }
    }

    pub fn parse(s: &str) -> Option<Scope> {
        Some(match s {
            "yaks" => Scope::Yaks,
            "all" => Scope::All,
            "docs" => Scope::Docs,
            "starred" => Scope::Starred,
            "sheds" => Scope::Sheds,
            _ => return None,
        })
    }
}

/// How much of an anchor yak's family a tree pulls in *below* the anchor.
/// (Ancestors are always shown to root the chain; this governs descendants.)
/// A per-view override of this is persisted in the UI-state cache; the absence
/// of an override means "auto": inherit [`FamilyScope::DEFAULT`].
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

/// A list's four parts. The family scope in effect is the view's override,
/// else [`FamilyScope::DEFAULT`]; only a tree reads it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lens {
    pub scope: Scope,
    pub arrange: Arrange,
    pub sort: Sort,
}

impl Lens {
    pub const fn new(scope: Scope, arrange: Arrange, sort: Sort) -> Lens {
        Lens {
            scope,
            arrange,
            sort,
        }
    }

    /// Whether the family scope (`F`) means anything here: a tree of yaks.
    pub fn takes_family(&self) -> bool {
        self.arrange == Arrange::Tree && matches!(self.scope, Scope::Yaks | Scope::All)
    }
}

impl Default for Lens {
    /// A tree of yaks in the status views' order: a view saved before views
    /// had a sort.
    fn default() -> Lens {
        Lens::new(Scope::Yaks, Arrange::Tree, Sort::TREE)
    }
}

/// The kind of row, the first tiebreak of every key.
pub const KIND_YAK: u8 = 0;
pub const KIND_DOK: u8 = 1;
pub const KIND_SOURCE: u8 = 2;
pub const KIND_SESSION: u8 = 3;
pub const KIND_PLACE: u8 = 4;

/// What the comparators read about one row. `None` is "has none": an untimed
/// document is the newest; a row without a priority, due date, rank or star
/// comes after every row with one, in either direction.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub kind: u8,
    /// A yak's id, a document's path, a place's destination.
    pub key: String,
    pub title: String,
    pub status: Option<Status>,
    pub priority: Option<u8>,
    pub created: Option<String>,
    /// Seconds, the index's modified time.
    pub modified: Option<i64>,
    pub due: Option<DateTime<Utc>>,
    pub rank: Option<crate::query::Rank>,
    /// The position in the working set.
    pub star: Option<usize>,
}

impl Facts {
    /// A yak's facts; its due date read in `zone`.
    pub fn yak(t: &Task, zone: Zone) -> Facts {
        Facts {
            kind: KIND_YAK,
            key: t.id.clone(),
            title: t.title.clone(),
            status: Some(t.status),
            priority: Some(t.priority),
            created: t.created.clone(),
            due: crate::recur::due(t).map(|d| d.instant(zone)),
            ..Facts::default()
        }
    }

    /// A document's facts: its kind group, path and title, and its
    /// `created:` when it has one.
    pub fn doc(kind: u8, path: &str, title: &str, created: Option<String>) -> Facts {
        Facts {
            kind,
            key: path.to_string(),
            title: title.to_string(),
            created,
            ..Facts::default()
        }
    }

    /// A CLI document row ([`crate::query::Doc`]).
    pub fn query_doc(d: &crate::query::Doc) -> Facts {
        use crate::query::Kind;
        let kind = match d.kind {
            Kind::Yak | Kind::Dok => KIND_DOK,
            Kind::Source => KIND_SOURCE,
            Kind::Session => KIND_SESSION,
        };
        Facts::doc(
            kind,
            &d.dok.path,
            &d.dok.title(),
            d.dok.str_field("created"),
        )
    }

    pub fn modified(self, at: Option<i64>) -> Facts {
        Facts {
            modified: at,
            ..self
        }
    }

    pub fn rank(self, rank: Option<crate::query::Rank>) -> Facts {
        Facts { rank, ..self }
    }

    pub fn star(self, at: usize) -> Facts {
        Facts {
            star: Some(at),
            ..self
        }
    }
}

/// `a` against `b` under `sort`: the status when it leads, the key's own
/// comparator, then the kind of row, then the row's key.
pub fn compare(sort: Sort, a: &Facts, b: &Facts) -> Ordering {
    let lead = if sort.status_first {
        status_rank(a.status).cmp(&status_rank(b.status))
    } else {
        Ordering::Equal
    };
    lead.then_with(|| by_key(sort.key, sort.dir, a, b))
        .then(a.kind.cmp(&b.kind))
        .then_with(|| a.key.cmp(&b.key))
}

/// A value against another where a missing one sorts last in both
/// directions.
fn present_first<T: Ord>(dir: SortDir, a: &Option<T>, b: &Option<T>) -> Ordering {
    match (a, b) {
        (Some(x), Some(y)) => dir.apply(x.cmp(y)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// A time against another, a missing one the newest.
fn newest_untimed<T: Ord>(dir: SortDir, a: &Option<T>, b: &Option<T>) -> Ordering {
    let o = match (a, b) {
        (Some(x), Some(y)) => x.cmp(y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    };
    dir.apply(o)
}

/// The one comparator of each key.
fn by_key(key: SortKey, dir: SortDir, a: &Facts, b: &Facts) -> Ordering {
    match key {
        SortKey::Modified => newest_untimed(dir, &a.modified, &b.modified),
        SortKey::Created => newest_untimed(dir, &a.created, &b.created),
        SortKey::Priority => present_first(dir, &a.priority, &b.priority)
            .then_with(|| newest_untimed(SortDir::Asc, &a.created, &b.created)),
        SortKey::Due => present_first(dir, &a.due, &b.due),
        SortKey::Title => {
            let fold = |s: &str| s.chars().flat_map(char::to_lowercase).collect::<String>();
            dir.apply(fold(&a.title).cmp(&fold(&b.title)))
        }
        SortKey::Key => dir.apply(a.kind.cmp(&b.kind).then_with(|| a.key.cmp(&b.key))),
        SortKey::Rank => present_first(dir, &a.rank, &b.rank),
        SortKey::Star => star_group(a.kind)
            .cmp(&star_group(b.kind))
            .then_with(|| present_first(dir, &a.star, &b.star)),
    }
}

/// The Starred view's three groups: yaks, documents of any kind, places.
fn star_group(kind: u8) -> u8 {
    match kind {
        KIND_YAK => 0,
        KIND_PLACE => 2,
        _ => 1,
    }
}

/// `items` in `sort` order, each item's facts read once.
pub fn sorted<T>(items: Vec<T>, sort: Sort, facts: impl Fn(&T) -> Facts) -> Vec<T> {
    let f: Vec<Facts> = items.iter().map(facts).collect();
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&i, &j| compare(sort, &f[i], &f[j]));
    let mut slots: Vec<Option<T>> = items.into_iter().map(Some).collect();
    order
        .into_iter()
        .map(|i| slots[i].take().expect("each index once"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yak(id: &str, status: Status, priority: u8) -> Facts {
        Facts {
            kind: KIND_YAK,
            key: id.into(),
            title: id.into(),
            status: Some(status),
            priority: Some(priority),
            ..Facts::default()
        }
    }

    fn order(sort: Sort, rows: &[Facts]) -> Vec<String> {
        sorted(rows.to_vec(), sort, Facts::clone)
            .into_iter()
            .map(|f| f.key)
            .collect()
    }

    #[test]
    fn modified_puts_untimed_first_newest_first_and_ties_by_kind_then_key() {
        let rows = [
            yak("b", Status::Hairy, 3).modified(Some(10)),
            yak("a", Status::Hairy, 3).modified(Some(10)),
            Facts::doc(KIND_DOK, "doks/x.md", "X", None).modified(Some(10)),
            yak("c", Status::Hairy, 3).modified(Some(20)),
            yak("d", Status::Hairy, 3),
        ];
        assert_eq!(
            order(Sort::by(SortKey::Modified), &rows),
            ["d", "c", "a", "b", "doks/x.md"]
        );
        // Oldest first keeps the untimed one the newest: last.
        assert_eq!(
            order(Sort::of(SortKey::Modified, SortDir::Asc), &rows)[4],
            "d"
        );
    }

    #[test]
    fn created_treats_a_missing_time_as_newest() {
        let mut a = yak("a", Status::Hairy, 3);
        a.created = Some("2026-01-01".into());
        let mut b = yak("b", Status::Hairy, 3);
        b.created = Some("2026-02-01".into());
        let c = yak("c", Status::Hairy, 3);
        assert_eq!(
            order(Sort::by(SortKey::Created), &[a, b, c]),
            ["c", "b", "a"]
        );
    }

    #[test]
    fn priority_is_p1_first_then_oldest_created_and_documents_last() {
        let mut a = yak("a", Status::Hairy, 2);
        a.created = Some("2026-02-01".into());
        let mut b = yak("b", Status::Hairy, 2);
        b.created = Some("2026-01-01".into());
        let c = yak("c", Status::Hairy, 1);
        let d = Facts::doc(KIND_DOK, "doks/a.md", "A", None);
        assert_eq!(
            order(
                Sort::by(SortKey::Priority),
                &[d.clone(), a.clone(), b.clone(), c.clone()]
            ),
            ["c", "b", "a", "doks/a.md"]
        );
        // Reversed, a document still has no priority: last.
        assert_eq!(
            order(Sort::of(SortKey::Priority, SortDir::Desc), &[d, a, b, c])[3],
            "doks/a.md"
        );
    }

    #[test]
    fn due_is_soonest_first_undated_last() {
        let at = |s: &str| Some(DateTime::parse_from_rfc3339(s).unwrap().to_utc());
        let mut a = yak("a", Status::Hairy, 3);
        a.due = at("2026-12-05T00:00:00Z");
        let mut b = yak("b", Status::Hairy, 3);
        b.due = at("2026-12-01T00:00:00Z");
        let c = yak("c", Status::Hairy, 3);
        assert_eq!(order(Sort::by(SortKey::Due), &[c, a, b]), ["b", "a", "c"]);
    }

    #[test]
    fn title_ignores_case() {
        let mut a = yak("a", Status::Hairy, 3);
        a.title = "beta".into();
        let mut b = yak("b", Status::Hairy, 3);
        b.title = "Alpha".into();
        assert_eq!(order(Sort::by(SortKey::Title), &[a, b]), ["b", "a"]);
    }

    #[test]
    fn key_is_kind_then_id_or_path() {
        let rows = [
            Facts::doc(KIND_SESSION, "sessions/a.md", "", None),
            Facts::doc(KIND_DOK, "doks/z.md", "", None),
            yak("y", Status::Hairy, 3),
            Facts::doc(KIND_SOURCE, "sources/a.md", "", None),
        ];
        assert_eq!(
            order(Sort::by(SortKey::Key), &rows),
            ["y", "doks/z.md", "sources/a.md", "sessions/a.md"]
        );
    }

    #[test]
    fn rank_is_best_first_ties_by_key() {
        use crate::query::Rank;
        let r = |score| {
            Some(Rank {
                id_prefix: false,
                score,
            })
        };
        let rows = [
            yak("a", Status::Hairy, 3).rank(r(1)),
            yak("c", Status::Hairy, 3).rank(r(5)),
            yak("b", Status::Hairy, 3).rank(r(5)),
        ];
        assert_eq!(order(Sort::by(SortKey::Rank), &rows), ["b", "c", "a"]);
    }

    #[test]
    fn star_is_yaks_then_documents_then_places_each_in_star_order() {
        let rows = [
            Facts::doc(KIND_PLACE, "t0/a.png", "", None).star(0),
            Facts::doc(KIND_DOK, "doks/a.md", "", None).star(2),
            yak("y2", Status::Hairy, 3).star(3),
            Facts::doc(KIND_SESSION, "sessions/a.md", "", None).star(1),
            yak("y1", Status::Hairy, 3).star(4),
        ];
        // Documents of every kind are one group, in star order.
        assert_eq!(
            order(Sort::by(SortKey::Star), &rows),
            ["y2", "y1", "sessions/a.md", "doks/a.md", "t0/a.png"]
        );
    }

    #[test]
    fn status_first_puts_shaving_then_hairy_then_shorn_then_dead() {
        let rows = [
            yak("a", Status::Dead, 1),
            yak("b", Status::Shorn, 1),
            yak("c", Status::Hairy, 2),
            yak("d", Status::Hairy, 1),
            yak("e", Status::Shaving, 3),
        ];
        assert_eq!(order(Sort::TREE, &rows), ["e", "d", "c", "b", "a"]);
        assert_eq!(order(Sort::LIST, &rows), ["e", "c", "d", "b", "a"]);
    }

    #[test]
    fn every_key_parses_its_own_name_and_the_old_ones() {
        for k in [
            SortKey::Modified,
            SortKey::Created,
            SortKey::Priority,
            SortKey::Due,
            SortKey::Title,
            SortKey::Key,
            SortKey::Rank,
            SortKey::Star,
        ] {
            assert_eq!(SortKey::parse(k.as_str()), Some(k));
        }
        assert_eq!(SortKey::parse("updated"), Some(SortKey::Modified));
        assert_eq!(SortKey::parse("id"), Some(SortKey::Key));
    }
}
