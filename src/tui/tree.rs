//! Task tree building + collapse for the list pane.
//!
//! `build` returns a flat, pre-ordered list of rows for one tab. The tab's
//! status set is the *anchor*; the tab also pulls in each anchor's family
//! (ancestors walked up, descendants walked down — any status) so the tree
//! stays rooted. Non-anchor family rows are marked `ghost` (rendered dimmed).
//! Content-filter re-coloring (bright matches vs dim context) is deferred to
//! the filter slice; this is the no-filter path.

use std::collections::{HashMap, HashSet};

use crate::model::Task;
use crate::sheds::Shed;
use crate::tui::doks_tab::DoksEntry;

/// What a list row is (the design's "rows": /doks/design/tui-model.md#1-rows-and-views).
/// A yak, a document (a dok or a saved source), a shed (an actor on
/// the Sheds view, with the yaks it touched below it) or a place: anything
/// else a person can star (an attachment, a directory, a code file, a commit),
/// named by its link destination (yaks-4381). Only the Starred view lists them.
#[derive(Clone, Copy)]
pub enum Item<'a> {
    Yak(&'a Task),
    Doc(&'a DoksEntry),
    Shed(&'a Shed),
    Place(&'a str),
    /// A group's header (`lens::Arrange::Group`): its label. Dim context,
    /// like a tree's ghost rows: never counted, never acted on.
    Header(&'static str),
    /// A farm directory holding documents in a tree of them (`doks/design/`,
    /// with its trailing `/`): Enter opens it in the directory view.
    Dir(&'static str),
}

/// An [`Item`]'s kind, without the data: what a key binding names to apply to
/// one kind of row (`keymap::Binding::kind`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowKind {
    Yak,
    Doc,
    Shed,
    Place,
}

/// A row's subject by its one name, which is also what the pane shows it by
/// and what history finds it again by (design section 10: one row type,
/// keyed by the subject's link destination). Every farm document, a yak
/// included, is its [`crate::links::dest`]: a yak's id, `/doks/x.md`,
/// `/sources/<name>.md`, `t0/shot.png`, `code:src/a.rs`, `commit:<sha>`. A
/// shed is no farm document and has no destination: it is its actor's name.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    Dest(String),
    Shed(String),
    /// A group header, by its label.
    Group(&'static str),
}

impl Key {
    /// A farm file's key: its destination, `/<path>`.
    pub fn farm(path: &str) -> Key {
        let link = crate::links::Link::Farm {
            path: path.to_string(),
            rev: None,
            anchor: None,
        };
        Key::Dest(crate::links::dest(&link).unwrap_or_else(|| format!("/{path}")))
    }

    /// What a notification calls it: a yak's id, a farm path without its
    /// leading `/` (as the viewer names it), any other destination as
    /// written, a shed's name.
    pub fn label(&self) -> &str {
        match self {
            Key::Dest(d) => d.strip_prefix('/').unwrap_or(d),
            Key::Shed(name) => name,
            Key::Group(label) => label,
        }
    }

    /// The destination, for a farm document.
    pub fn dest(&self) -> Option<&str> {
        match self {
            Key::Dest(d) => Some(d),
            Key::Shed(_) | Key::Group(_) => None,
        }
    }

    /// The yak's id, when the key names a yak: see [`yak_dest`].
    pub fn yak_id(&self) -> Option<&str> {
        self.dest().filter(|d| yak_dest(d))
    }
}

/// Whether destination `dest` names a yak: a bare token, with no `/` or `:`
/// (`links::dest` writes every other kind with one). A yak that is gone keeps
/// its id, so it still reads as a yak, one that is not there.
pub fn yak_dest(dest: &str) -> bool {
    !dest.is_empty() && !dest.contains(['/', ':'])
}

impl Item<'_> {
    /// Which keys apply to the row: a yak's (the kind with a lifecycle), a
    /// document's (any other registry kind), a starred place's (no kind) or
    /// a shed's. Read off [`Item::doc_kind`], so a key follows what the row
    /// is, not which view lists it.
    pub fn kind(&self) -> RowKind {
        match (self, self.doc_kind()) {
            (Item::Shed(_), _) => RowKind::Shed,
            // A directory of documents takes the document keys.
            (Item::Dir(_), _) => RowKind::Doc,
            // A header takes the keys of an empty list of its rows' kind.
            (Item::Header(_), _) => RowKind::Yak,
            (_, Some(k)) if k.has(crate::kinds::Cap::Lifecycle) => RowKind::Yak,
            (_, Some(_)) => RowKind::Doc,
            (_, None) => RowKind::Place,
        }
    }

    /// The row's [`Key`]: the one name every part of the TUI finds it by.
    pub fn key(&self) -> Key {
        match self {
            Item::Yak(t) => Key::Dest(t.id.clone()),
            Item::Doc(e) => Key::farm(&e.path),
            Item::Place(d) => Key::Dest(d.to_string()),
            Item::Shed(s) => Key::Shed(s.name.clone()),
            Item::Header(label) => Key::Group(label),
            Item::Dir(path) => Key::farm(path),
        }
    }

    /// The document kind of the registry (`crate::kinds`) the row is: a yak,
    /// a dok, a session note, a source or a release. `None` for a shed and
    /// for a starred place (an attachment, a directory, a code file, a
    /// commit), which no kind owns.
    pub fn doc_kind(&self) -> Option<&'static crate::kinds::Kind> {
        match self {
            Item::Yak(_) => Some(&crate::kinds::YAK),
            Item::Doc(e) => Some(e.doc_kind()),
            Item::Shed(_) | Item::Place(_) | Item::Header(_) | Item::Dir(_) => None,
        }
    }
}

/// A document row as the shared query reads it ([`crate::query::Doc`]): its
/// file, with the entry's own title and tags winning, as read.
pub fn doc_subject(e: &DoksEntry) -> crate::query::Doc {
    use crate::query::Kind;
    let kind = match e.group {
        crate::tui::doks_tab::DocGroup::Dok => Kind::Dok,
        crate::tui::doks_tab::DocGroup::Source => Kind::Source,
        crate::tui::doks_tab::DocGroup::Session => Kind::Session,
    };
    // `text` is the file, lowercased (the matcher folds case anyway).
    let mut dok = crate::doks::Dok::parse(&e.path, &e.text);
    dok.path = e.path.clone();
    dok.fields
        .set("title", &crate::fields::Value::Str(e.title.clone()));
    if !e.tags.is_empty() {
        let tags = e.tags.iter().cloned().map(crate::fields::Value::Str);
        dok.fields
            .set("tags", &crate::fields::Value::List(tags.collect()));
    }
    crate::query::Doc { kind, dok }
}

/// Whether `item` matches the query `q`, the one rule every view applies:
/// the shared query ([`crate::query::text`], as-you-type, so the last word is
/// a prefix), what `yaks search` and `yaks find` run. Words are whole words
/// (case and accents ignored), `"a phrase"` crosses line breaks, `-word`
/// excludes, `tag:` `status:` `type:` `kind:` `herd:` test a field and any
/// other `field:` scope searches inside that field.
///
/// - a yak: its id, title, tags, every frontmatter field and its body (the
///   notes are in the body);
/// - a document: its path, title, kind and tags, its frontmatter fields and
///   body ([`DoksEntry::text`], the file as `yaks find` reads it);
/// - a shed: its name. A shed also stays when a yak of it matches; that is the
///   tree rule, applied where the shed's rows are built;
/// - a place or a directory: its path (which holds the file's name).
pub fn query_matches(item: Item<'_>, q: &str) -> bool {
    use crate::matcher::Field;
    use crate::query::{self, Ctx, Kind, Loose};
    let node = query::text(q, true);
    if node.is_all() {
        return true;
    }
    let cx = Ctx::empty();
    match item {
        Item::Yak(t) => node.eval(t, &cx),
        Item::Doc(e) => {
            // Reject on the entry's own text before parsing it.
            let mut raw = vec![e.path.as_str(), e.title.as_str(), e.kind.as_str(), &e.text];
            raw.extend(e.tags.iter().map(String::as_str));
            raw.extend(["dok", "session", "source"]);
            if node.text().is_some_and(|q| !query::may_match(q, &raw)) {
                return false;
            }
            node.eval(&doc_subject(e), &cx)
        }
        Item::Shed(s) => node.eval(
            &Loose {
                kind: Kind::Yak,
                values: vec![("name", vec![s.name.clone()])],
                fields: vec![Field::id("name", s.name.clone())],
            },
            &cx,
        ),
        Item::Header(_) => false,
        Item::Place(_) | Item::Dir(_) => {
            let dest = match item {
                Item::Place(d) | Item::Dir(d) => d,
                _ => unreachable!(),
            };
            let path = crate::links::percent_decode(dest).to_string();
            node.eval(
                &Loose {
                    kind: Kind::Dok,
                    values: vec![("path", vec![path.clone()])],
                    fields: vec![Field::id("path", path)],
                },
                &cx,
            )
        }
    }
}

/// The key of a shed in the `collapsed` set: it cannot collide with a yak id
/// (ids have no colon).
pub fn shed_collapse_key(name: &str) -> String {
    format!("shed:{name}")
}

/// The key of a quiet shed (idle, nothing asked) in the `collapsed` set. A
/// quiet shed starts collapsed (yaks-58f0), so for it the key in the set means
/// *expanded*; a key of its own, so a saved choice keeps its meaning when the
/// shed turns active or quiet again.
pub fn shed_open_key(name: &str) -> String {
    format!("shed-open:{name}")
}

/// The key of a directory row in the `collapsed` set.
pub fn dir_collapse_key(path: &str) -> String {
    format!("dir:{path}")
}

pub struct Row<'a> {
    pub item: Item<'a>,
    pub depth: u16,
    pub ghost: bool,
    /// One of the view's own rows (not a ghost) that matches the query:
    /// what `/` highlights and `n`/`N` step through (`App::view_rows`).
    pub matched: bool,
    pub has_children: bool,
    /// Set by `apply_collapse` when this row is a collapsed parent.
    pub collapsed: bool,
    /// Number of descendant rows hidden beneath a collapsed parent.
    pub hidden: usize,
}

impl<'a> Row<'a> {
    /// The yak this row is, or `None` for any other kind of row.
    pub fn yak(&self) -> Option<&'a Task> {
        match self.item {
            Item::Yak(t) => Some(t),
            _ => None,
        }
    }

    /// What this row is called in the `collapsed` set, if it can collapse: a
    /// yak by its id, a shed by [`shed_collapse_key`], a directory by
    /// [`dir_collapse_key`]; a document never does.
    pub fn collapse_key(&self) -> Option<String> {
        match self.item {
            Item::Yak(t) => Some(t.id.clone()),
            Item::Shed(s) if s.quiet() => Some(shed_open_key(&s.name)),
            Item::Shed(s) => Some(shed_collapse_key(&s.name)),
            Item::Dir(p) => Some(dir_collapse_key(p)),
            Item::Doc(_) | Item::Place(_) | Item::Header(_) => None,
        }
    }

    /// Whether this row is collapsed when its key is *not* in the set: a
    /// quiet shed. Toggling flips the key's presence either way.
    pub fn collapsed_by_default(&self) -> bool {
        matches!(self.item, Item::Shed(s) if s.quiet())
    }

    /// A depth-0, non-ghost, childless row of any kind.
    pub fn of(item: Item<'a>) -> Row<'a> {
        Row {
            item,
            depth: 0,
            ghost: false,
            matched: false,
            has_children: false,
            collapsed: false,
            hidden: 0,
        }
    }
}
/// `items` as a tree ([`crate::lens::tree`], the CLI's too): a yak under
/// its parent yak (`pool`, the farm's yaks, is where ancestors and family
/// come from), a document under its directory, the directories rows of
/// their own ([`Item::Dir`]); `dir_focus` says which directories match.
pub fn tree_of<'a>(
    items: &[Item<'a>],
    pool: &'a [Task],
    family: crate::lens::FamilyScope,
    sort: crate::lens::Sort,
    facts: &dyn Fn(Item<'a>) -> crate::lens::Facts,
    dir_focus: &dyn Fn(&str) -> bool,
) -> Vec<Row<'a>> {
    use crate::lens::Treed;
    let item = |t: Treed<'a, Item<'a>>| match t {
        Treed::Item(i) => i,
        Treed::Dir(d) => Item::Dir(crate::lens::intern(d)),
    };
    crate::lens::tree(
        items,
        pool.iter().map(Item::Yak),
        |i| match i {
            Item::Yak(t) => Some(t),
            _ => None,
        },
        |i| match i {
            Item::Doc(e) => e.path.as_str(),
            Item::Place(d) => d,
            _ => "",
        },
        family,
        sort,
        &|t| facts(item(t)),
        dir_focus,
    )
    .into_iter()
    .map(|(p, _, t)| Row {
        item: item(t),
        depth: p.depth,
        ghost: p.ghost,
        matched: false,
        has_children: p.has_children,
        collapsed: false,
        hidden: 0,
    })
    .collect()
}

/// Drop descendants of collapsed ids; annotate collapsed parents with their
/// hidden-row count. Empty `collapsed` returns the input unchanged.
pub fn apply_collapse<'a>(flat: Vec<Row<'a>>, collapsed: &HashSet<String>) -> Vec<Row<'a>> {
    if collapsed.is_empty() && !flat.iter().any(|r| r.collapsed_by_default()) {
        return flat;
    }
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut visible: Vec<Row<'a>> = Vec::new();
    let mut hide_stack: Vec<(String, u16)> = Vec::new();
    for mut row in flat {
        let depth = row.depth;
        // A row with no key (a document) never nests.
        let key = row.collapse_key();
        let in_set = key.as_ref().is_some_and(|k| collapsed.contains(k));
        let is_collapsed = row.has_children && (in_set != row.collapsed_by_default());
        while hide_stack.last().is_some_and(|(_, d)| depth <= *d) {
            hide_stack.pop();
        }
        if hide_stack.is_empty() {
            row.collapsed = is_collapsed;
            visible.push(row);
        } else {
            for (cid, _) in &hide_stack {
                *counts.entry(cid.clone()).or_insert(0) += 1;
            }
        }
        if is_collapsed {
            hide_stack.push((key.unwrap_or_default(), depth));
        }
    }
    for row in &mut visible {
        if row.collapsed {
            let key = row.collapse_key().unwrap_or_default();
            row.hidden = counts.get(&key).copied().unwrap_or(0);
        }
    }
    visible
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::{self, FilterSpec};
    use crate::lens::{self, Facts, FamilyScope, Sort};
    use crate::model::Status;

    /// The tree of the yaks `spec` and `query` keep, as the TUI's status
    /// views build it ([`tree_of`] over [`filter::mask`]).
    fn build<'a>(
        all: &'a [Task],
        spec: &FilterSpec,
        query: Option<&str>,
        family: FamilyScope,
    ) -> Vec<Row<'a>> {
        build_sorted(all, spec, query, family, Sort::TREE, &|t| {
            Facts::yak(t, crate::zone::Zone::default())
        })
    }

    fn build_sorted<'a>(
        all: &'a [Task],
        spec: &FilterSpec,
        query: Option<&str>,
        family: FamilyScope,
        sort: Sort,
        facts: &dyn Fn(&Task) -> Facts,
    ) -> Vec<Row<'a>> {
        let items: Vec<Item<'a>> = all
            .iter()
            .zip(filter::mask(all, spec, false))
            .filter(|(t, keep)| *keep && query.is_none_or(|q| query_matches(Item::Yak(t), q)))
            .map(|(t, _)| Item::Yak(t))
            .collect();
        let facts = |i: Item<'_>| match i {
            Item::Yak(t) => facts(t),
            _ => Facts::default(),
        };
        tree_of(&items, all, family, sort, &facts, &|_| false)
    }

    fn t(id: &str, status: Status, parent: Option<&str>) -> Task {
        Task {
            id: id.into(),
            title: id.into(),
            kind: "task".into(),
            priority: 3,
            status,
            created: None,
            parent: parent.map(String::from),
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Default::default(),
        }
    }

    #[test]
    fn collapse_hides_descendants_and_counts() {
        let all = vec![
            t("a", Status::Hairy, None),
            t("a1", Status::Hairy, Some("a")),
            t("a2", Status::Hairy, Some("a")),
        ];
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            ..Default::default()
        };
        let flat = build(&all, &spec, None, FamilyScope::All);
        assert_eq!(flat.len(), 3);
        let collapsed: HashSet<String> = ["a".to_string()].into_iter().collect();
        let vis = apply_collapse(flat, &collapsed);
        assert_eq!(vis.len(), 1);
        assert!(vis[0].collapsed);
        assert_eq!(vis[0].hidden, 2);
    }

    #[test]
    fn content_filter_focuses_matches_and_dims_ancestors() {
        // a > a1 > a2 ; only a2's title matches. a2 is focus (bright), a + a1
        // come along as dimmed ancestors, and unrelated b is pruned.
        let mut a = t("a", Status::Hairy, None);
        a.title = "root alpha".into();
        let mut a1 = t("a1", Status::Hairy, Some("a"));
        a1.title = "mid".into();
        let mut a2 = t("a2", Status::Hairy, Some("a1"));
        a2.title = "needle here".into();
        let b = t("b", Status::Hairy, None);
        let all = vec![a, a1, a2, b];

        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            search: Some("needle".into()),
            ..Default::default()
        };
        let flat = build(&all, &spec, None, FamilyScope::All);
        let ids: Vec<&str> = flat.iter().map(|r| r.yak().unwrap().id.as_str()).collect();
        assert_eq!(ids, vec!["a", "a1", "a2"]); // b pruned
        let ghost = |id: &str| {
            flat.iter()
                .find(|r| r.yak().unwrap().id == id)
                .unwrap()
                .ghost
        };
        assert!(ghost("a") && ghost("a1"), "non-matching ancestors dim");
        assert!(!ghost("a2"), "the match is the focus");
    }

    #[test]
    fn family_scope_governs_descendants() {
        // a(hairy anchor) with a shorn leaf b and a shaving child c. On the
        // Hairy view b and c are non-anchor descendants, governed by the scope.
        let all = vec![
            t("a", Status::Hairy, None),
            t("b", Status::Shorn, Some("a")),
            t("c", Status::Shaving, Some("a")),
        ];
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            ..Default::default()
        };
        let ids = |scope| {
            let mut v: Vec<String> = build(&all, &spec, None, scope)
                .iter()
                .map(|r| r.yak().unwrap().id.clone())
                .collect();
            v.sort();
            v
        };
        assert_eq!(ids(FamilyScope::Lone), vec!["a"]);
        assert_eq!(ids(FamilyScope::Remaining), vec!["a", "c"]); // shorn leaf b dropped
        assert_eq!(ids(FamilyScope::All), vec!["a", "b", "c"]);
    }

    #[test]
    fn remaining_keeps_completed_connectors_to_open_work() {
        // a(hairy) > b(shorn) > c(shaving): b is completed but connects open c,
        // so "remaining" must keep it (never show a child without its chain).
        let all = vec![
            t("a", Status::Hairy, None),
            t("b", Status::Shorn, Some("a")),
            t("c", Status::Shaving, Some("b")),
        ];
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            ..Default::default()
        };
        let flat = build(&all, &spec, None, FamilyScope::Remaining);
        let mut ids: Vec<String> = flat.iter().map(|r| r.yak().unwrap().id.clone()).collect();
        ids.sort();
        assert_eq!(ids, vec!["a", "b", "c"]);
        let ghost = |id: &str| {
            flat.iter()
                .find(|r| r.yak().unwrap().id == id)
                .unwrap()
                .ghost
        };
        assert!(
            ghost("b") && ghost("c"),
            "connector + open descendant are dim"
        );
        assert!(!ghost("a"), "the anchor is bright");
    }

    /// yaks-b608: a content filter (a herd here) on the Hairy view keeps the
    /// status axis. A shorn or dead child of a hairy match is not focus, and
    /// `remaining` drops it as it does with no filter.
    #[test]
    fn a_content_filter_keeps_the_status_scope() {
        let all = vec![
            t("h-a", Status::Hairy, None),
            t("h-b", Status::Shorn, Some("h-a")),
            t("h-c", Status::Dead, Some("h-a")),
            t("h-d", Status::Hairy, Some("h-a")),
            t("h-e", Status::Shorn, None),
        ];
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            herds: vec!["h".into()],
            ..Default::default()
        };
        let flat = build(&all, &spec, None, FamilyScope::Remaining);
        let mut ids: Vec<&str> = flat.iter().map(|r| r.yak().unwrap().id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, vec!["h-a", "h-d"]);
        // The global query is a content filter too: same rule.
        let flat = build(
            &all,
            &FilterSpec {
                statuses: vec![Status::Hairy],
                ..Default::default()
            },
            Some("h-"),
            FamilyScope::Remaining,
        );
        assert!(
            flat.iter()
                .all(|r| r.yak().unwrap().status == Status::Hairy)
        );
        assert!(flat.iter().all(|r| !r.ghost), "both are hairy matches");
    }

    #[test]
    fn content_filter_includes_descendants_of_matches() {
        // a matches; its open child a1 now comes along as descendant context.
        // (The old filter path dropped descendants of a match — yaksrs-3331.)
        let mut a = t("a", Status::Hairy, None);
        a.title = "needle root".into();
        let a1 = t("a1", Status::Hairy, Some("a"));
        let all = vec![a, a1];
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            search: Some("needle".into()),
            ..Default::default()
        };
        let flat = build(&all, &spec, None, FamilyScope::Remaining);
        let ids: Vec<&str> = flat.iter().map(|r| r.yak().unwrap().id.as_str()).collect();
        assert_eq!(ids, vec!["a", "a1"]);
        let ghost = |id: &str| {
            flat.iter()
                .find(|r| r.yak().unwrap().id == id)
                .unwrap()
                .ghost
        };
        assert!(!ghost("a"), "the match is bright");
        assert!(ghost("a1"), "its descendant is dim context");
    }

    /// A tree orders siblings by the sort and places each family by its best
    /// match: under "newest first" the family whose newest member changed
    /// last leads, though its root is older than another root.
    #[test]
    fn a_tree_places_each_family_by_its_best_descendant() {
        let all = vec![
            t("a", Status::Hairy, None),
            t("a1", Status::Hairy, Some("a")),
            t("a2", Status::Hairy, Some("a")),
            t("b", Status::Hairy, None),
        ];
        let at = |t: &Task| match t.id.as_str() {
            "a" => 1,
            "a1" => 5,
            "a2" => 9,
            _ => 7,
        };
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            ..Default::default()
        };
        let ids = |sort| -> Vec<String> {
            build_sorted(&all, &spec, None, FamilyScope::All, sort, &|t| {
                Facts::yak(t, crate::zone::Zone::default()).modified(Some(at(t)))
            })
            .iter()
            .map(|r| r.yak().unwrap().id.clone())
            .collect()
        };
        let newest = Sort::by(lens::SortKey::Modified);
        assert_eq!(ids(newest), ["a", "a2", "a1", "b"]);
        // The status views' order: shaving, hairy, then priority; ties by id.
        assert_eq!(ids(Sort::TREE), ["a", "a1", "a2", "b"]);
    }

    /// The default tree order is the status (shaving, hairy, shorn), then
    /// priority, then created: what `cmp_child` was, now [`Sort::TREE`].
    #[test]
    fn the_default_tree_order_is_status_then_priority() {
        let mut p1 = t("c", Status::Hairy, Some("r"));
        p1.priority = 1;
        let all = vec![
            t("r", Status::Hairy, None),
            t("a", Status::Shorn, Some("r")),
            t("b", Status::Hairy, Some("r")),
            p1,
            t("d", Status::Shaving, Some("r")),
        ];
        let ids: Vec<String> = build(&all, &FilterSpec::default(), None, FamilyScope::All)
            .iter()
            .map(|r| r.yak().unwrap().id.clone())
            .collect();
        assert_eq!(ids, ["r", "d", "c", "b", "a"]);
    }

    /// The `/` rule is the shared query: whole words with the last a prefix,
    /// accents and case folded, phrases across a line break, frontmatter
    /// searched, shorthand scopes as field tests (yaks-23c9).
    #[test]
    fn query_matches_is_the_shared_query_as_you_type() {
        let mut y = t("yak-1a2b", Status::Hairy, None);
        y.title = "Menu for the café".into();
        y.tags = vec!["TUI".into()];
        y.source = Some("https://github.com/o/r/issues/123".into());
        y.doc.body = "The renderer panics when the\nnew row wraps.".into();
        let m = |q: &str| query_matches(Item::Yak(&y), q);
        assert!(m("cafe") && m("CAFÉ"));
        assert!(m("rend"), "the last word is a prefix while typing");
        assert!(!m("enderer"), "no match inside a word");
        assert!(m("\"when the new row\""), "a phrase across a line break");
        assert!(m("123") && m("source:123"), "frontmatter is searched");
        assert!(m("tag:tui") && !m("tag:tu ") && m("tag:tu"));
        assert!(m("status:hairy -status:dead") && !m("status:shorn"));
        assert!(m("yak-1a"), "an id prefix");
        assert!(m("") && m("   "));
        let e = DoksEntry {
            path: "doks/topics/heat.md".into(),
            title: "Heat pump".into(),
            kind: "topic".into(),
            tags: vec!["hvac".into()],
            group: crate::tui::doks_tab::DocGroup::Dok,
            text: "---\ntype: topic\ntitle: heat pump\nvendor: mitsubishi\n---\n\ncafé notes.\n"
                .into(),
        };
        let d = |q: &str| query_matches(Item::Doc(&e), q);
        assert!(d("cafe") && d("mitsubishi") && d("vendor:mitsu"));
        assert!(d("kind:dok type:topic tag:hvac") && !d("kind:yak"));
        assert!(d("path:doks/topics") && d("heat"));
        assert!(query_matches(Item::Place("doks/a%20b.md"), "b.md"));
    }

    /// yaks-fe9b: one row identity. Every farm document's key is its link
    /// destination, the same string the pane and a star name it by; a dok
    /// row and a starred place naming the same file are one key; the kind
    /// comes from the registry.
    #[test]
    fn every_row_is_keyed_by_its_link_destination() {
        let y = t("yaks-0001", Status::Hairy, None);
        let e = DoksEntry {
            path: "doks/a b.md".into(),
            title: "A".into(),
            kind: "note".into(),
            tags: vec![],
            group: crate::tui::doks_tab::DocGroup::Dok,
            text: String::new(),
        };
        let yak = Item::Yak(&y);
        let dok = Item::Doc(&e);
        assert_eq!(yak.key(), Key::Dest("yaks-0001".into()));
        assert_eq!(yak.key().yak_id(), Some("yaks-0001"));
        assert_eq!(dok.key(), Key::Dest("/doks/a%20b.md".into()));
        assert_eq!(dok.key(), Item::Place("/doks/a%20b.md").key());
        assert_eq!(dok.key().yak_id(), None);
        assert_eq!(dok.key().label(), "doks/a%20b.md");
        assert_eq!(yak.doc_kind(), Some(&crate::kinds::YAK));
        assert_eq!(dok.doc_kind(), Some(&crate::kinds::DOK));
        assert_eq!(Item::Place("t0/a.png").doc_kind(), None);
        // Which keys apply follows the kind: lifecycle is a yak's.
        assert_eq!(yak.kind(), RowKind::Yak);
        assert_eq!(dok.kind(), RowKind::Doc);
        assert_eq!(Item::Place("commit:abc").kind(), RowKind::Place);
    }
}
