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
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Arrange {
    /// Rows in sort order.
    Flat,
    /// Each document under its parent ([`Forest`]): a yak under its
    /// `parent:`, a dok, source or session note under its directory;
    /// siblings in sort order, a subtree placed by its best descendant.
    Tree,
    /// A header row per value of a field, then the rows with that value,
    /// arranged flat or as a tree ([`group`]).
    Group(GroupBy, Inner),
}

/// How a group's own rows are laid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Inner {
    Flat,
    Tree,
}

impl Arrange {
    /// Whether the rows (or each group's rows) form a tree.
    pub fn is_tree(&self) -> bool {
        matches!(self, Arrange::Tree | Arrange::Group(_, Inner::Tree))
    }

    /// The name a saved view and `--json` use: `flat`, `tree`,
    /// `group:<key>`, `group:<key>/tree`.
    pub fn name(&self) -> String {
        match self {
            Arrange::Flat => "flat".into(),
            Arrange::Tree => "tree".into(),
            Arrange::Group(by, Inner::Flat) => format!("group:{}", by.as_str()),
            Arrange::Group(by, Inner::Tree) => format!("group:{}/tree", by.as_str()),
        }
    }

    /// [`Arrange::name`] read back.
    pub fn parse(s: &str) -> Option<Arrange> {
        Some(match s {
            "flat" => Arrange::Flat,
            "tree" => Arrange::Tree,
            _ => {
                let g = s.strip_prefix("group:")?;
                let (key, inner) = match g.strip_suffix("/tree") {
                    Some(k) => (k, Inner::Tree),
                    None => (g, Inner::Flat),
                };
                Arrange::Group(GroupBy::parse(key)?, inner)
            }
        })
    }
}

/// What a [`Arrange::Group`] groups by: any field a document answers
/// ([`crate::query::Subject::values`]), single- or multi-valued, and two
/// keys with their own values and header.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum GroupBy {
    /// Who the yak waits on: a human, then an agent, then nobody
    /// ([`NEEDS_GROUPS`]).
    Needs,
    /// The actors who wrote to the yak (its notes' authors). The caller
    /// supplies them, and the header is the actor's shed summary.
    Actor,
    /// A field by its canonical key (`tags`, `type`, `status`, `herd`,
    /// `kind`, `priority`, any frontmatter key).
    Field(String),
}

/// The groups of [`GroupBy::Needs`], in order, each with its header label.
pub const NEEDS_GROUPS: [&str; 3] = [
    "\u{23f3} Awaiting a human",
    "\u{2705} Awaiting an agent",
    "Nothing asked",
];

/// The group of the documents a field-valued key finds no value on.
pub const NO_VALUE: &str = "(none)";

impl GroupBy {
    /// A key by name: `needs`, `actor`, else a field (`tag` is `tags`).
    pub fn parse(s: &str) -> Option<GroupBy> {
        let k = crate::query::canonical_key(s);
        Some(match k.as_str() {
            "" => return None,
            "needs" => GroupBy::Needs,
            "actor" => GroupBy::Actor,
            _ => GroupBy::Field(k),
        })
    }

    pub fn as_str(&self) -> &str {
        match self {
            GroupBy::Needs => "needs",
            GroupBy::Actor => "actor",
            GroupBy::Field(k) => k,
        }
    }

    /// The values `s` has under this key: its needs group's label, or the
    /// field's values (none is [`NO_VALUE`]). An actor's are the caller's.
    pub fn values(&self, s: &dyn crate::query::Subject) -> Vec<String> {
        match self {
            GroupBy::Needs => {
                let i = match s.task() {
                    Some(t) if t.awaiting_human() => 0,
                    Some(t) if t.awaiting_agent() => 1,
                    _ => 2,
                };
                vec![NEEDS_GROUPS[i].to_string()]
            }
            GroupBy::Actor => Vec::new(),
            GroupBy::Field(k) => {
                let v = s.values(k);
                if v.is_empty() {
                    vec![NO_VALUE.to_string()]
                } else {
                    v
                }
            }
        }
    }

    /// The order of the groups the key fixes itself (the needs groups');
    /// any other value comes after them, in value order.
    pub fn order(&self) -> &'static [&'static str] {
        match self {
            GroupBy::Needs => &NEEDS_GROUPS,
            GroupBy::Actor | GroupBy::Field(_) => &[],
        }
    }

    /// The default header provider: the value and how many rows it holds.
    /// (An actor's header is its shed summary, which the caller draws.)
    pub fn header(&self, value: &str, count: usize) -> String {
        match self {
            GroupBy::Needs => value.to_string(),
            GroupBy::Actor | GroupBy::Field(_) => format!("{value} ({count})"),
        }
    }

    /// Whether a list grouped by this key counts its groups rather than its
    /// rows: the Sheds tab counts the actors that want a look.
    pub fn counts_groups(&self) -> bool {
        matches!(self, GroupBy::Actor)
    }
}

/// `items` grouped by value: each item under every value `values` gives it
/// (a yak with two tags is in both groups), groups in `order` first (the
/// order a key or a caller fixes: [`GroupBy::order`], the sheds'
/// attention order), the rest by value with [`NO_VALUE`] last. Each group
/// keeps the items' order. A group with no items is not there.
pub fn group<T: Clone>(
    items: Vec<T>,
    values: impl Fn(&T) -> Vec<String>,
    order: &[&str],
) -> Vec<(String, Vec<T>)> {
    let mut groups: Vec<(String, Vec<T>)> = Vec::new();
    for item in items {
        let mut vals = values(&item);
        vals.dedup();
        for v in vals {
            match groups.iter_mut().find(|(g, _)| *g == v) {
                Some((_, members)) => members.push(item.clone()),
                None => groups.push((v, vec![item.clone()])),
            }
        }
    }
    let rank = |v: &str| match order.iter().position(|o| *o == v) {
        Some(i) => (0, i),
        None if v == NO_VALUE => (2, 0),
        None => (1, 0),
    };
    groups.sort_by(|(a, _), (b, _)| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)));
    groups
}

/// A label made `'static` for a row that names it ([`GroupBy::header`]'s
/// values): each distinct label is stored once for the life of the
/// process, so the rows that show it can be copied freely. Bounded by the
/// distinct field values a session groups by.
pub fn intern(s: &str) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    static SEEN: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut seen = SEEN
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(&k) = seen.get(s) {
        return k;
    }
    let k: &'static str = Box::leak(s.to_string().into_boxed_str());
    seen.insert(k);
    k
}

/// The documents a tree can hold, each naming its parent by index: the
/// one tree of every view and command ([`Forest::arrange`]). A yak's
/// parent is its `parent:` yak; a dok's, source's or session note's its
/// directory, a node of its own ([`dir_of`]).
#[derive(Default, Debug)]
pub struct Forest {
    /// Each node's parent.
    pub parent: Vec<Option<usize>>,
    /// The matches: what the scope keeps (bright rows).
    pub focus: Vec<bool>,
    /// Done: only a kind with a lifecycle (`Cap::Lifecycle`, a yak shorn
    /// or dead) is ever finished. `remaining` drops finished subtrees.
    pub finished: Vec<bool>,
}

/// One row [`Forest::arrange`] placed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placed {
    pub node: usize,
    pub depth: u16,
    /// Context, not a match: an ancestor rooting a match, or a descendant
    /// the family scope brought along.
    pub ghost: bool,
    pub has_children: bool,
}

impl Forest {
    /// Add a node; its index.
    pub fn push(&mut self, parent: Option<usize>, focus: bool, finished: bool) -> usize {
        self.parent.push(parent);
        self.focus.push(focus);
        self.finished.push(finished);
        self.parent.len() - 1
    }

    /// The rows of the tree: the matches, their ancestors (always, to root
    /// them) and the descendants `family` brings, each family under its
    /// root in pre-order. Siblings go in `sort` order over each node's
    /// `facts`, each placed by the best match in its subtree, so "newest
    /// first" puts the family with the newest match on top. Which nodes
    /// show never depends on the sort.
    pub fn arrange(
        &self,
        family: FamilyScope,
        sort: Sort,
        facts: &dyn Fn(usize) -> Facts,
    ) -> Vec<Placed> {
        let n = self.parent.len();
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, p) in self.parent.iter().enumerate() {
            if let Some(p) = *p {
                children[p].push(i);
            }
        }
        let mut member = self.focus.clone();
        // Ancestors, walked up once each (a parent cycle stops).
        for i in (0..n).filter(|&i| self.focus[i]) {
            let mut seen = vec![i];
            let mut p = self.parent[i];
            while let Some(x) = p {
                if seen.contains(&x) {
                    break;
                }
                seen.push(x);
                member[x] = true;
                p = self.parent[x];
            }
        }
        for d in self.family_descendants(family, &children) {
            member[d] = true;
        }
        let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut roots = Vec::new();
        for i in (0..n).filter(|&i| member[i]) {
            match self.parent[i].filter(|&p| member[p]) {
                Some(p) => kids[p].push(i),
                None => roots.push(i),
            }
        }
        let facts: Vec<Option<Facts>> = (0..n).map(|i| member[i].then(|| facts(i))).collect();
        let fact = |i: usize| facts[i].as_ref().expect("a member's facts");
        let mut best: Vec<Option<usize>> = vec![None; n];
        for &r in &roots {
            self.best_match(r, &kids, sort, &fact, &mut best);
        }
        let place = |i: usize| fact(best[i].unwrap_or(i));
        let order = |a: &usize, b: &usize| compare(sort, place(*a), place(*b)).then(a.cmp(b));
        roots.sort_by(order);
        for k in &mut kids {
            k.sort_by(order);
        }
        let mut out = Vec::new();
        let mut stack: Vec<(usize, u16)> = roots.into_iter().rev().map(|r| (r, 0)).collect();
        while let Some((i, depth)) = stack.pop() {
            out.push(Placed {
                node: i,
                depth,
                ghost: !self.focus[i],
                has_children: !kids[i].is_empty(),
            });
            stack.extend(kids[i].iter().rev().map(|&c| (c, depth + 1)));
        }
        out
    }

    /// The best match in `i`'s subtree under `sort`, recorded for every
    /// node that has one. A subtree with no match is placed by its root.
    fn best_match<'f>(
        &self,
        i: usize,
        kids: &[Vec<usize>],
        sort: Sort,
        fact: &dyn Fn(usize) -> &'f Facts,
        best: &mut Vec<Option<usize>>,
    ) -> Option<usize> {
        let mut b = self.focus[i].then_some(i);
        for &c in &kids[i] {
            if let Some(x) = self.best_match(c, kids, sort, fact, best) {
                b = match b {
                    Some(y) if compare(sort, fact(y), fact(x)).is_le() => Some(y),
                    _ => Some(x),
                };
            }
        }
        best[i] = b;
        b
    }

    /// The descendants of the matches `family` brings: none (`lone`), every
    /// one (`all`), or (`remaining`) the unfinished ones and the finished
    /// nodes that connect them to their match.
    fn family_descendants(&self, family: FamilyScope, children: &[Vec<usize>]) -> Vec<usize> {
        if family == FamilyScope::Lone {
            return Vec::new();
        }
        let n = self.parent.len();
        let mut below = vec![false; n];
        let mut stack: Vec<usize> = (0..n).filter(|&i| self.focus[i]).collect();
        while let Some(i) = stack.pop() {
            for &c in &children[i] {
                if !self.focus[c] && !below[c] {
                    below[c] = true;
                    stack.push(c);
                }
            }
        }
        if family == FamilyScope::All {
            return (0..n).filter(|&i| below[i]).collect();
        }
        let mut keep: Vec<bool> = (0..n).map(|i| below[i] && !self.finished[i]).collect();
        let open: Vec<usize> = (0..n).filter(|&i| keep[i]).collect();
        for open in open {
            let mut p = self.parent[open];
            while let Some(x) = p {
                if self.focus[x] || !below[x] || keep[x] {
                    break;
                }
                keep[x] = true;
                p = self.parent[x];
            }
        }
        (0..n).filter(|&i| keep[i]).collect()
    }
}

/// The directory of farm path `path` (`doks/design/` of
/// `doks/design/nav.md`, `doks/` of `doks/design/`), `None` at the top.
/// A directory's path ends in `/`.
pub fn dir_of(path: &str) -> Option<&str> {
    let p = path.strip_suffix('/').unwrap_or(path);
    p.rfind('/').map(|i| &path[..=i])
}

/// Where a [`Node`] hangs in the tree.
#[derive(Clone, Copy, Debug)]
pub enum Up<'a> {
    /// Under the node keyed so (a yak's `parent:`); a root when no node has
    /// that key.
    Parent(Option<&'a str>),
    /// Under its directory ([`dir_of`] its key, a path).
    Dir,
}

/// One document [`forest`] places: its key (a yak's id, a document's
/// path), where it hangs, whether it is a match and whether it is done.
#[derive(Clone, Copy, Debug)]
pub struct Node<'a> {
    pub key: &'a str,
    pub up: Up<'a>,
    pub focus: bool,
    pub finished: bool,
}

/// A row of [`tree`]: one of the items, or a directory they hang in.
#[derive(Clone, Copy, Debug)]
pub enum Treed<'a, T> {
    Item(T),
    Dir(&'a str),
}

/// `items` as a tree, the one tree of every view and command: a yak (an
/// item `as_yak` names) under its parent yak, any other item (a document,
/// keyed by its path) under its directory. `pool` is every yak of the farm
/// as an item, where a yak's ancestors and family come from (one that is no
/// item is context); a directory is a match when `dir_focus` says so.
/// Rows come in pre-order with their [`Placed`] (`node` is the row's index
/// into neither list: read the row itself).
#[allow(clippy::too_many_arguments)]
pub fn tree<'a, T: Copy>(
    items: &[T],
    pool: impl IntoIterator<Item = T>,
    as_yak: impl Fn(T) -> Option<&'a Task>,
    key: impl Fn(T) -> &'a str,
    family: FamilyScope,
    sort: Sort,
    facts: &dyn Fn(Treed<'a, T>) -> Facts,
    dir_focus: &dyn Fn(&str) -> bool,
) -> Vec<(Placed, Option<&'a str>, Treed<'a, T>)> {
    let matched: std::collections::HashSet<&str> = items
        .iter()
        .filter_map(|&i| as_yak(i).map(|t| t.id.as_str()))
        .collect();
    let mut all: Vec<T> = if matched.is_empty() {
        Vec::new()
    } else {
        pool.into_iter().collect()
    };
    all.extend(items.iter().copied().filter(|&i| as_yak(i).is_none()));
    let nodes: Vec<Node<'a>> = all
        .iter()
        .map(|&i| match as_yak(i) {
            Some(t) => Node {
                key: &t.id,
                up: Up::Parent(t.parent.as_deref()),
                focus: matched.contains(t.id.as_str()),
                finished: !t.status.is_open(),
            },
            None => Node {
                key: key(i),
                up: Up::Dir,
                focus: true,
                finished: false,
            },
        })
        .collect();
    let (forest, dirs) = forest(&nodes, dir_focus);
    let at = |i: usize| match all.get(i) {
        Some(&item) => Treed::Item(item),
        None => Treed::Dir(dirs[i - all.len()]),
    };
    let key_at = |i: usize| match all.get(i) {
        Some(_) => nodes[i].key,
        None => dirs[i - all.len()],
    };
    forest
        .arrange(family, sort, &|i| facts(at(i)))
        .into_iter()
        .map(|p| (p, forest.parent[p.node].map(key_at), at(p.node)))
        .collect()
}

/// The [`Forest`] of `nodes` and the directories they hang in: node `i`
/// is `nodes[i]`, node `nodes.len() + j` is directory `dirs[j]` (a path
/// ending in `/`, borrowed from a key). A directory is never finished; it
/// is a match when `dir_focus` says so (a search that names it), else
/// context rooting the documents in it.
pub fn forest<'a>(nodes: &[Node<'a>], dir_focus: &dyn Fn(&str) -> bool) -> (Forest, Vec<&'a str>) {
    use std::collections::HashMap;
    let mut f = Forest::default();
    for n in nodes {
        f.push(None, n.focus, n.finished);
    }
    let by_key: HashMap<&str, usize> = nodes.iter().enumerate().map(|(i, n)| (n.key, i)).collect();
    let mut dirs: Vec<&'a str> = Vec::new();
    let mut dir_at: HashMap<&str, usize> = HashMap::new();
    for (i, n) in nodes.iter().enumerate() {
        match n.up {
            Up::Parent(p) => f.parent[i] = p.and_then(|p| by_key.get(p).copied()),
            Up::Dir => {
                let mut child = i;
                let mut up = dir_of(n.key);
                while let Some(d) = up {
                    if let Some(&node) = dir_at.get(d) {
                        f.parent[child] = Some(node);
                        break;
                    }
                    let node = f.push(None, dir_focus(d), false);
                    dirs.push(d);
                    dir_at.insert(d, node);
                    f.parent[child] = Some(node);
                    child = node;
                    up = dir_of(d);
                }
            }
        }
    }
    (f, dirs)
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

/// How much of a match's family a tree pulls in *below* it. (Ancestors
/// are always shown to root the chain; this governs descendants.) A view's
/// lens has a default ([`Lens::family`]); a per-view override of it is
/// persisted in the UI-state cache.
#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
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
    /// The default of a tree that does not choose one.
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

    /// The `F`-key cycle over the scopes `lens` offers ([`Lens::families`]):
    /// lone -> remaining -> all -> lone, or lone -> all -> lone on a tree of
    /// documents only, from the scope in effect (`cur`, an override, else
    /// the lens's default). `None` means the next scope is the default: the
    /// override is cleared, so the view inherits it (shown `~remaining`),
    /// rather than the default being a state of its own (yaks-59be).
    pub fn cycle(lens: &Lens, cur: Option<FamilyScope>) -> Option<FamilyScope> {
        let offered = lens.families();
        let now = lens.family_in_effect(cur);
        let at = offered.iter().position(|&s| s == now).unwrap_or(0);
        let next = offered[(at + 1) % offered.len()];
        (next != lens.family_in_effect(None)).then_some(next)
    }
}

/// A list's four parts. The family scope in effect is the view's override,
/// else the lens's own `family`; only a tree reads it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Lens {
    pub scope: Scope,
    pub arrange: Arrange,
    pub sort: Sort,
    pub family: FamilyScope,
}

impl Lens {
    /// A lens with the default family scope ([`FamilyScope::DEFAULT`]).
    pub const fn new(scope: Scope, arrange: Arrange, sort: Sort) -> Lens {
        Lens {
            scope,
            arrange,
            sort,
            family: FamilyScope::DEFAULT,
        }
    }

    pub fn with_family(self, family: FamilyScope) -> Lens {
        Lens { family, ..self }
    }

    /// Whether the family scope (`F`) means anything here: any tree.
    pub fn takes_family(&self) -> bool {
        self.arrange.is_tree()
    }

    /// The family scopes `F` cycles through: all three, but on a tree of
    /// documents only lone and all, since nothing there can be finished
    /// (so `remaining` would be `all`).
    pub fn families(&self) -> &'static [FamilyScope] {
        if self.scope == Scope::Docs {
            &[FamilyScope::Lone, FamilyScope::All]
        } else {
            &[FamilyScope::Lone, FamilyScope::Remaining, FamilyScope::All]
        }
    }

    /// The family scope in effect under `override_`: it, else the lens's
    /// own, read as one the lens offers (`remaining` is `all` on documents).
    pub fn family_in_effect(&self, override_: Option<FamilyScope>) -> FamilyScope {
        let f = override_.unwrap_or(self.family);
        if self.families().contains(&f) {
            f
        } else {
            FamilyScope::All
        }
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

    /// The facts with another due date: the occurrence a shorn recurring yak
    /// regrows at ([`crate::recur::next_due`]).
    pub fn due_at(self, due: Option<DateTime<Utc>>) -> Facts {
        Facts { due, ..self }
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
        .then_with(|| natural(&a.key, &b.key))
}

/// Text in the order a person reads it: runs of digits compare as numbers, so
/// `v0.0.9` comes before `v0.0.10` and `yaks-2` before `yaks-10`. Anything
/// else compares byte by byte; a tie on value (`07` against `7`) falls back to
/// the plain text, so the order is total.
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.as_bytes(), b.as_bytes());
    loop {
        match (x.first(), y.first()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let run = |s: &[u8]| s.iter().take_while(|c| c.is_ascii_digit()).count();
                let (n, m) = (run(x), run(y));
                // Compare the runs as numbers without parsing (no overflow):
                // leading zeros off, then length, then digits.
                let trim = |s: &[u8]| {
                    let z = s.iter().take_while(|&&c| c == b'0').count();
                    s[z.min(s.len().saturating_sub(1))..].to_vec()
                };
                let (p, q) = (trim(&x[..n]), trim(&y[..m]));
                let o = p.len().cmp(&q.len()).then_with(|| p.cmp(&q));
                if o != Ordering::Equal {
                    return o;
                }
                (x, y) = (&x[n..], &y[m..]);
            }
            (Some(c), Some(d)) => {
                if c != d {
                    return c.cmp(d);
                }
                (x, y) = (&x[1..], &y[1..]);
            }
        }
    }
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
            dir.apply(natural(&fold(&a.title), &fold(&b.title)))
        }
        SortKey::Key => dir.apply(a.kind.cmp(&b.kind).then_with(|| natural(&a.key, &b.key))),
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
    fn keys_and_titles_sort_numbers_as_numbers() {
        let rows = [
            Facts::doc(KIND_DOK, "doks/releases/v0.0.10.md", "yaks v0.0.10", None),
            Facts::doc(KIND_DOK, "doks/releases/v0.0.9.md", "yaks v0.0.9", None),
            Facts::doc(KIND_DOK, "doks/releases/v0.0.2.md", "yaks v0.0.2", None),
        ];
        let want = [
            "doks/releases/v0.0.2.md",
            "doks/releases/v0.0.9.md",
            "doks/releases/v0.0.10.md",
        ];
        assert_eq!(order(Sort::by(SortKey::Key), &rows), want);
        assert_eq!(order(Sort::by(SortKey::Title), &rows), want);
        assert_eq!(natural("yaks-2", "yaks-10"), Ordering::Less);
        assert_eq!(natural("a07", "a7"), "a07".cmp("a7"));
        assert_eq!(natural("x", "x"), Ordering::Equal);
        assert_eq!(natural("abc", "abd"), Ordering::Less);
        assert_eq!(natural("9", "10"), Ordering::Less);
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

    /// The tree's nodes as `key@depth`, ghosts in brackets.
    fn shape(nodes: &[Node<'_>], family: FamilyScope) -> Vec<String> {
        let (f, dirs) = forest(nodes, &|_| false);
        let key = |i: usize| match nodes.get(i) {
            Some(n) => n.key.to_string(),
            None => dirs[i - nodes.len()].to_string(),
        };
        f.arrange(family, Sort::by(SortKey::Key), &|i| {
            Facts::doc(KIND_DOK, &key(i), "", None)
        })
        .into_iter()
        .map(|p| {
            let k = format!("{}@{}", key(p.node), p.depth);
            if p.ghost { format!("[{k}]") } else { k }
        })
        .collect()
    }

    fn yak_node<'a>(
        key: &'a str,
        parent: Option<&'a str>,
        focus: bool,
        finished: bool,
    ) -> Node<'a> {
        Node {
            key,
            up: Up::Parent(parent),
            focus,
            finished,
        }
    }

    fn doc_node(key: &str, focus: bool) -> Node<'_> {
        Node {
            key,
            up: Up::Dir,
            focus,
            finished: false,
        }
    }

    /// Documents nest under their directories, which are nodes of their
    /// own (ghosts unless a search names them); siblings by the sort.
    #[test]
    fn a_tree_of_documents_hangs_each_under_its_directory() {
        let nodes = [
            doc_node("doks/b.md", true),
            doc_node("doks/design/nav.md", true),
            doc_node("doks/a.md", true),
            doc_node("sessions/2026/12/x.md", true),
        ];
        assert_eq!(
            shape(&nodes, FamilyScope::All),
            [
                "[doks/@0]",
                "doks/a.md@1",
                "doks/b.md@1",
                "[doks/design/@1]",
                "doks/design/nav.md@2",
                "[sessions/@0]",
                "[sessions/2026/@1]",
                "[sessions/2026/12/@2]",
                "sessions/2026/12/x.md@3",
            ]
        );
        assert_eq!(dir_of("doks/design/nav.md"), Some("doks/design/"));
        assert_eq!(dir_of("doks/design/"), Some("doks/"));
        assert_eq!(dir_of("doks/"), None);
    }

    /// Family on a tree: lone keeps the matches and their ancestors,
    /// remaining the unfinished descendants and the finished links to them,
    /// all every descendant. On documents nothing is finished, so the lens
    /// offers lone and all.
    #[test]
    fn family_scope_on_a_tree_of_yaks_and_of_documents() {
        let nodes = [
            yak_node("a", None, true, false),
            yak_node("b", Some("a"), false, true),
            yak_node("c", Some("b"), false, false),
            yak_node("d", Some("a"), false, true),
        ];
        assert_eq!(shape(&nodes, FamilyScope::Lone), ["a@0"]);
        assert_eq!(
            shape(&nodes, FamilyScope::Remaining),
            ["a@0", "[b@1]", "[c@2]"]
        );
        assert_eq!(
            shape(&nodes, FamilyScope::All),
            ["a@0", "[b@1]", "[c@2]", "[d@1]"]
        );
        // A matching directory brings its documents under `all`.
        let docs = [doc_node("doks/x/a.md", false), doc_node("doks/y.md", true)];
        let (f, _) = forest(&docs, &|d| d == "doks/x/");
        let rows = |fam| {
            f.arrange(fam, Sort::by(SortKey::Key), &|i| {
                Facts::doc(KIND_DOK, &i.to_string(), "", None)
            })
            .len()
        };
        assert_eq!(rows(FamilyScope::Lone), 3, "doks/, doks/x/, doks/y.md");
        assert_eq!(rows(FamilyScope::All), 4, "and doks/x/a.md");
        let docs_lens = Lens::new(Scope::Docs, Arrange::Tree, Sort::by(SortKey::Key));
        assert_eq!(docs_lens.families(), [FamilyScope::Lone, FamilyScope::All]);
        assert_eq!(
            docs_lens.family_in_effect(Some(FamilyScope::Remaining)),
            FamilyScope::All
        );
        let docs_lens = docs_lens.with_family(FamilyScope::All);
        assert_eq!(
            FamilyScope::cycle(&docs_lens, None),
            Some(FamilyScope::Lone)
        );
        assert_eq!(
            FamilyScope::cycle(&docs_lens, Some(FamilyScope::Lone)),
            None
        );
        let sheds = Lens::new(
            Scope::Sheds,
            Arrange::Group(GroupBy::Actor, Inner::Tree),
            Sort::by(SortKey::Modified),
        )
        .with_family(FamilyScope::Lone);
        assert!(sheds.takes_family());
        assert_eq!(
            FamilyScope::cycle(&sheds, None),
            Some(FamilyScope::Remaining)
        );
        assert_eq!(
            FamilyScope::cycle(&sheds, Some(FamilyScope::All)),
            None,
            "back to the default, lone"
        );
        assert!(!Lens::new(Scope::All, Arrange::Flat, Sort::LIST).takes_family());
    }

    /// A tree places each family by its best match under the sort.
    #[test]
    fn a_tree_places_a_family_by_its_best_descendant() {
        let nodes = [
            yak_node("a", None, true, false),
            yak_node("a1", Some("a"), true, false),
            yak_node("b", None, true, false),
        ];
        let (f, _) = forest(&nodes, &|_| false);
        let at = [1, 9, 5];
        let order: Vec<&str> = f
            .arrange(FamilyScope::All, Sort::by(SortKey::Modified), &|i| {
                Facts::doc(KIND_YAK, nodes[i].key, "", None).modified(Some(at[i]))
            })
            .into_iter()
            .map(|p| nodes[p.node].key)
            .collect();
        assert_eq!(order, ["a", "a1", "b"], "a1 (9) puts a's family first");
    }

    /// Grouping by any field: a document goes under each of its values, the
    /// groups by value with no-value last; the needs groups keep their own
    /// order.
    #[test]
    fn grouping_is_by_any_field_and_multi_valued() {
        let items = vec![
            ("y1", vec!["cli", "tui"]),
            ("y2", vec!["tui"]),
            ("y3", vec![]),
        ];
        let by = GroupBy::parse("tag").unwrap();
        assert_eq!(by, GroupBy::Field("tags".into()));
        let groups = group(
            items,
            |(_, tags)| {
                if tags.is_empty() {
                    vec![NO_VALUE.to_string()]
                } else {
                    tags.iter().map(|t| t.to_string()).collect()
                }
            },
            by.order(),
        );
        let shape: Vec<(String, Vec<&str>)> = groups
            .iter()
            .map(|(v, m)| (v.clone(), m.iter().map(|(id, _)| *id).collect()))
            .collect();
        assert_eq!(
            shape,
            [
                ("cli".to_string(), vec!["y1"]),
                ("tui".to_string(), vec!["y1", "y2"]),
                (NO_VALUE.to_string(), vec!["y3"]),
            ]
        );
        assert_eq!(by.header("tui", 2), "tui (2)");
        // Needs: a human, then an agent, whatever the item order.
        let needs = group(
            vec![NEEDS_GROUPS[1], NEEDS_GROUPS[0]],
            |v| vec![v.to_string()],
            GroupBy::Needs.order(),
        );
        assert_eq!(needs[0].0, NEEDS_GROUPS[0]);
        assert_eq!(GroupBy::Needs.header(NEEDS_GROUPS[0], 3), NEEDS_GROUPS[0]);
        assert!(GroupBy::Actor.counts_groups());
    }

    #[test]
    fn an_arrangement_reads_back_its_name() {
        for a in [
            Arrange::Flat,
            Arrange::Tree,
            Arrange::Group(GroupBy::Needs, Inner::Flat),
            Arrange::Group(GroupBy::Actor, Inner::Tree),
            Arrange::Group(GroupBy::Field("type".into()), Inner::Flat),
        ] {
            assert_eq!(Arrange::parse(&a.name()), Some(a.clone()), "{}", a.name());
        }
        assert_eq!(Arrange::parse("bogus"), None);
    }
}
