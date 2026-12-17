//! Shared task filtering + dependency resolution. Semantics: AND across
//! fields; OR within a multi-value field; an empty field is unconstrained.
//!
//! A [`FilterSpec`] is the shared filter flags and the TUI drawer's state; it
//! is a builder of the one query tree ([`crate::query::Node`]): every flag
//! compiles to a field predicate or a relation there ([`FilterSpec::content`],
//! [`FilterSpec::scope`]), and one evaluator answers it, for a yak or any
//! other kind of document.
//!
//! A dependency counts as "resolved" when its task is shorn OR dead, so
//! slaughtering a blocker unblocks its dependents.

use std::collections::{HashMap, HashSet};

use crate::model::{Status, Task};
use crate::query::{self, Ctx, Node, Rel, Where};
use crate::recur;

#[derive(Default, Clone, PartialEq, Debug)]
pub struct FilterSpec {
    /// Empty = unconstrained (caller's default scope applies).
    pub statuses: Vec<Status>,
    pub types: Vec<String>,
    pub priorities: Vec<u8>,
    pub tags: Vec<String>,
    /// A text query ([`crate::query::text`]): words, phrases, `-word`,
    /// `field:value` scopes, through the shared matcher.
    pub search: Option<String>,
    pub ready_only: bool,
    pub tangled_only: bool,
    /// Keep only yaks carrying a `needs` block (the inbox predicate). Composes
    /// with any view; the status-independent inbox is this plus no status scope.
    pub needs_only: bool,
    /// Keep only yaks whose description or any note has run-on lines (lines
    /// markdown joins into one paragraph; see [`crate::markdown_lint`]).
    pub run_on: bool,
    /// Keep only yaks whose description or any note has a lint finding of
    /// one kind, or of any kind ([`crate::markdown_lint::LintFilter`]). A
    /// run-on finding is `run_on` above. CLI only: a saved view does not keep
    /// it.
    pub lint: Option<crate::markdown_lint::LintFilter>,
    /// Descendant-of scope (a task id); matches its descendants at any depth.
    pub parent: Option<String>,
    /// Herd scope: keep only yaks whose id prefix is in this set. Empty =
    /// unconstrained; OR within, like the other multi-value fields.
    pub herds: Vec<String>,
    /// Keep only yaks whose own `source:` is this URL (a yak does not
    /// inherit it for this filter, unlike `rollup`).
    pub source: Option<String>,
    /// Keep only the due yaks ([`crate::recur::next_due`]): open ones with a
    /// readable `due:`, and shorn ones with `every:` (at the occurrence they
    /// regrow at). The Due view's predicate (yaks-f561, yaks-bdfb); `list
    /// --due` is the same one.
    pub due_only: bool,
    /// `--where key=[op]value` field predicates, ANDed (CLI-only).
    pub wheres: Vec<Where>,
    /// `--path` prefixes: keep documents whose farm path is under one, by
    /// whole segments ([`query::under`]). Empty = unconstrained (CLI-only).
    pub paths: Vec<String>,
}

impl FilterSpec {
    /// `self` laid over `base`, facet by facet: a facet `self` sets
    /// (a list with items, a text, a switch turned on) replaces `base`'s;
    /// one it leaves unset keeps `base`'s. `list --view` puts the flags over
    /// a saved view's filter with it.
    pub fn over(self, base: FilterSpec) -> FilterSpec {
        fn pick<T>(set: Vec<T>, base: Vec<T>) -> Vec<T> {
            if set.is_empty() { base } else { set }
        }
        FilterSpec {
            statuses: pick(self.statuses, base.statuses),
            types: pick(self.types, base.types),
            priorities: pick(self.priorities, base.priorities),
            tags: pick(self.tags, base.tags),
            herds: pick(self.herds, base.herds),
            paths: pick(self.paths, base.paths),
            wheres: pick(self.wheres, base.wheres),
            search: self.search.or(base.search),
            source: self.source.or(base.source),
            parent: self.parent.or(base.parent),
            ready_only: self.ready_only || base.ready_only,
            tangled_only: self.tangled_only || base.tangled_only,
            needs_only: self.needs_only || base.needs_only,
            due_only: self.due_only || base.due_only,
            run_on: self.run_on || base.run_on,
            lint: self.lint.or(base.lint),
        }
    }

    /// True when any content predicate is set (status/parent scope excluded).
    /// Drives the tree's re-coloring: an active content filter makes matches
    /// the focus and demotes the rest to context.
    pub fn content_active(&self) -> bool {
        !self.types.is_empty()
            || !self.priorities.is_empty()
            || !self.tags.is_empty()
            || self.search.as_deref().is_some_and(|s| !s.is_empty())
            || self.ready_only
            || self.tangled_only
            || self.run_on
            || self.lint.is_some()
            || !self.herds.is_empty()
            || self.source.is_some()
            || !self.wheres.is_empty()
            || !self.paths.is_empty()
    }

    /// The content predicates as one query (status and parent scope
    /// excluded): what [`FilterSpec::matches`] evaluates. Cheap predicates
    /// come first; the text query and the run-on check, which read the
    /// whole document, last.
    pub fn content(&self) -> Node {
        let mut parts = vec![
            Node::any_of("type", &self.types),
            Node::any_of(
                "priority",
                &self
                    .priorities
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>(),
            ),
            Node::any_of("tags", &self.tags),
            Node::any_of("herd", &self.herds),
            Node::any_of("source", &self.source.iter().collect::<Vec<_>>()),
        ];
        if !self.paths.is_empty() {
            parts.push(Node::Rel(Rel::Under(self.paths.clone())));
        }
        parts.extend(self.wheres.iter().cloned().map(Node::Where));
        for (on, r) in [
            (self.ready_only, Rel::Ready),
            (self.due_only, Rel::Due),
            (self.needs_only, Rel::Needs),
            (self.tangled_only, Rel::Tangled),
        ] {
            if on {
                parts.push(Node::Rel(r));
            }
        }
        if let Some(q) = self.search.as_deref() {
            parts.push(query::text(q, false));
        }
        if self.run_on {
            parts.push(Node::Rel(Rel::RunOn));
        }
        if let Some(l) = &self.lint {
            parts.push(Node::Rel(Rel::Lint(l.clone())));
        }
        Node::and(parts)
    }

    /// The status and parent scope: the listed statuses, else every document
    /// but a dead yak unless `include_dead`; and inside the `--parent-of`
    /// descendant set when one is given.
    pub fn scope(&self, include_dead: bool) -> Node {
        let status = if !self.statuses.is_empty() {
            let names: Vec<&str> = self.statuses.iter().map(|s| s.as_str()).collect();
            Node::any_of("status", &names)
        } else if include_dead {
            Node::All
        } else {
            Node::Rel(Rel::Live)
        };
        let parent = if self.parent.is_some() {
            Node::Rel(Rel::InScope)
        } else {
            Node::All
        };
        Node::and(vec![status, parent])
    }

    /// Scope and content together: the whole query a list runs.
    pub fn node(&self, include_dead: bool) -> Node {
        Node::and(vec![self.scope(include_dead), self.content()])
    }

    /// Per-task content predicate (ignores status + parent scope).
    #[cfg(test)]
    pub fn matches(&self, t: &Task, resolved: &HashSet<&str>) -> bool {
        self.content().eval(
            t,
            &Ctx {
                resolved,
                scope: None,
                regrows: &Default::default(),
            },
        )
    }
}

/// Ids that count as "dep satisfied" — shorn + dead.
pub fn resolved_ids(tasks: &[Task]) -> HashSet<&str> {
    tasks
        .iter()
        .filter(|t| t.status.is_resolved())
        .map(|t| t.id.as_str())
        .collect()
}

/// Unresolved deps of a task, in declared order (for `tangled` "waiting on").
pub fn unresolved_deps<'a>(t: &'a Task, resolved: &HashSet<&str>) -> Vec<&'a str> {
    t.depends_on
        .iter()
        .map(String::as_str)
        .filter(|d| !resolved.contains(d))
        .collect()
}

/// All descendants of `root_id` at any depth, following `parent` pointers.
pub fn descendant_ids(tasks: &[Task], root_id: &str, include_dead: bool) -> HashSet<String> {
    let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
    for t in tasks {
        if !include_dead && t.status == Status::Dead {
            continue;
        }
        if let Some(p) = &t.parent {
            children.entry(p.as_str()).or_default().push(t.id.as_str());
        }
    }
    let mut out = HashSet::new();
    let mut stack: Vec<&str> = children.get(root_id).cloned().unwrap_or_default();
    while let Some(id) = stack.pop() {
        if out.insert(id.to_string()) {
            if let Some(kids) = children.get(id) {
                stack.extend(kids.iter().copied());
            }
        }
    }
    out
}

/// True if `start` (transitively) depends on `target` through `depends_on`
/// edges. Used to keep a new dependency from forming a cycle: adding `target`
/// as a dep of `start` is safe only when `target` does not already reach
/// `start`.
pub fn depends_on_transitively(tasks: &[Task], start: &str, target: &str) -> bool {
    let by_id: HashMap<&str, &Task> = tasks.iter().map(|t| (t.id.as_str(), t)).collect();
    let mut stack: Vec<&str> = vec![start];
    let mut seen: HashSet<&str> = HashSet::new();
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(t) = by_id.get(id) {
            for d in &t.depends_on {
                if d == target {
                    return true;
                }
                stack.push(d.as_str());
            }
        }
    }
    false
}

/// Apply `spec` over a fully-loaded task set. `include_dead` only affects the
/// default scope when `spec.statuses` is empty.
pub fn apply<'a>(tasks: &'a [Task], spec: &FilterSpec, include_dead: bool) -> Vec<&'a Task> {
    tasks
        .iter()
        .zip(mask(tasks, spec, include_dead))
        .filter_map(|(t, keep)| keep.then_some(t))
        .collect()
}

/// [`apply`] as one flag per task, in order: what a caller that owns the
/// tasks uses to keep the matching ones without cloning them.
pub fn mask(tasks: &[Task], spec: &FilterSpec, include_dead: bool) -> Vec<bool> {
    mask_with(tasks, spec, include_dead, &Default::default())
}

/// [`mask`] that knows which shorn yaks will regrow ([`recur::upcoming`]), for
/// `spec.due_only`. Without them a due-only spec keeps open dated yaks alone.
pub fn mask_with(
    tasks: &[Task],
    spec: &FilterSpec,
    include_dead: bool,
    regrows: &recur::Regrows,
) -> Vec<bool> {
    let resolved = resolved_ids(tasks);
    let scope = spec.parent.as_ref().map(|p| {
        let dead_rows = if spec.statuses.is_empty() {
            include_dead
        } else {
            spec.statuses.contains(&Status::Dead)
        };
        descendant_ids(tasks, p, dead_rows)
    });
    let node = spec.node(include_dead);
    let cx = Ctx {
        resolved: &resolved,
        scope: scope.as_ref(),
        regrows,
    };
    tasks.iter().map(|t| node.eval(t, &cx)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `over` puts a spec's set facets over a base: a list or text replaces,
    /// a switch only turns on, an unset facet keeps the base's.
    #[test]
    fn a_spec_laid_over_a_base_replaces_what_it_sets() {
        let base = FilterSpec {
            tags: vec!["cli".into()],
            types: vec!["bug".into()],
            search: Some("crash".into()),
            needs_only: true,
            ..Default::default()
        };
        let top = FilterSpec {
            tags: vec!["docs".into()],
            parent: Some("yak-1".into()),
            ..Default::default()
        };
        let got = top.over(base.clone());
        assert_eq!(got.tags, ["docs"]);
        assert_eq!(got.types, ["bug"]);
        assert_eq!(got.search.as_deref(), Some("crash"));
        assert_eq!(got.parent.as_deref(), Some("yak-1"));
        assert!(got.needs_only);
        assert_eq!(FilterSpec::default().over(base.clone()), base);
    }

    fn t(id: &str, status: Status, deps: &[&str], parent: Option<&str>) -> Task {
        Task {
            id: id.into(),
            title: format!("title {id}"),
            kind: "task".into(),
            priority: 3,
            status,
            created: None,
            parent: parent.map(String::from),
            tags: vec![],
            depends_on: deps.iter().map(|s| s.to_string()).collect(),
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Default::default(),
        }
    }

    fn farm() -> Vec<Task> {
        vec![
            t("a", Status::Shorn, &[], None),
            t("b", Status::Hairy, &["a"], None), // ready (dep a shorn)
            t("c", Status::Hairy, &["d"], None), // tangled (dep d hairy)
            t("d", Status::Hairy, &[], None),
            t("k", Status::Hairy, &[], Some("b")), // child of b
            t("z", Status::Dead, &[], None),
        ]
    }

    fn ids(v: Vec<&Task>) -> Vec<String> {
        let mut o: Vec<String> = v.into_iter().map(|t| t.id.clone()).collect();
        o.sort();
        o
    }

    #[test]
    fn transitive_deps_detect_cycles() {
        // b -> a ; c -> d. b reaches a; c does not reach b.
        let h = farm();
        assert!(depends_on_transitively(&h, "b", "a"));
        assert!(!depends_on_transitively(&h, "a", "b"));
        assert!(!depends_on_transitively(&h, "c", "b"));
        // Multi-hop: x -> y -> a.
        let chain = vec![
            t("x", Status::Hairy, &["y"], None),
            t("y", Status::Hairy, &["a"], None),
            t("a", Status::Hairy, &[], None),
        ];
        assert!(depends_on_transitively(&chain, "x", "a"));
        assert!(!depends_on_transitively(&chain, "a", "x"));
    }

    #[test]
    fn herds_filter_matches_on_id_prefix() {
        let resolved: HashSet<&str> = HashSet::new();
        let web = t("web-0001", Status::Hairy, &[], None);
        let api = t("api-0001", Status::Hairy, &[], None);
        let only_web = FilterSpec {
            herds: vec!["web".into()],
            ..Default::default()
        };
        assert!(only_web.matches(&web, &resolved));
        assert!(!only_web.matches(&api, &resolved));
        assert!(
            only_web.content_active(),
            "a herd scope is an active filter"
        );
        // OR within the field.
        let web_or_api = FilterSpec {
            herds: vec!["web".into(), "api".into()],
            ..Default::default()
        };
        assert!(web_or_api.matches(&web, &resolved) && web_or_api.matches(&api, &resolved));
    }

    #[test]
    fn ready_only_is_hairy_with_resolved_deps() {
        let h = farm();
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            ready_only: true,
            ..Default::default()
        };
        assert_eq!(ids(apply(&h, &spec, false)), vec!["b", "d", "k"]);
    }

    #[test]
    fn tangled_only_is_hairy_with_unresolved_deps() {
        let h = farm();
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            tangled_only: true,
            ..Default::default()
        };
        assert_eq!(ids(apply(&h, &spec, false)), vec!["c"]);
    }

    #[test]
    fn needs_only_keeps_only_blocked_yaks() {
        let mut h = farm();
        // Block "d" (a hairy leaf). needs_only should keep only the blocked one,
        // composing with whatever status scope the view carries.
        h.iter_mut().find(|t| t.id == "d").unwrap().needs = Some("human".into());
        let spec = FilterSpec {
            needs_only: true,
            ..Default::default()
        };
        assert_eq!(ids(apply(&h, &spec, true)), vec!["d"]);
    }

    #[test]
    fn ready_only_excludes_a_needs_block() {
        let mut h = farm();
        let spec = FilterSpec {
            statuses: vec![Status::Hairy],
            ready_only: true,
            ..Default::default()
        };
        // "d" is ready (hairy, no unresolved deps). Blocking it on a human
        // (as `ask` does) drops it out of `next` without changing its status.
        h.iter_mut().find(|t| t.id == "d").unwrap().needs = Some("human".into());
        assert_eq!(ids(apply(&h, &spec, false)), vec!["b", "k"]);
        // Answering hands it to an agent (`needs: agent`): not a block, so it
        // is ready again (the CLI marks it answered).
        h.iter_mut().find(|t| t.id == "d").unwrap().needs = Some("agent".into());
        assert_eq!(ids(apply(&h, &spec, false)), vec!["b", "d", "k"]);
        // ...and `needs_only` (the inbox predicate) still keeps it.
        let inbox = FilterSpec {
            needs_only: true,
            ..Default::default()
        };
        assert_eq!(ids(apply(&h, &inbox, false)), vec!["d"]);
        // A pickup clears it entirely.
        h.iter_mut().find(|t| t.id == "d").unwrap().needs = None;
        assert_eq!(ids(apply(&h, &spec, false)), vec!["b", "d", "k"]);
    }

    #[test]
    fn run_on_keeps_bodies_with_joined_lines() {
        let mut h = farm();
        h.iter_mut().find(|t| t.id == "b").unwrap().body = "one\ntwo".into();
        h.iter_mut().find(|t| t.id == "d").unwrap().body = "one\n\ntwo".into();
        let spec = FilterSpec {
            run_on: true,
            ..Default::default()
        };
        assert!(spec.content_active());
        assert_eq!(ids(apply(&h, &spec, false)), vec!["b"]);
    }

    #[test]
    fn default_scope_excludes_dead() {
        let h = farm();
        let got = ids(apply(&h, &FilterSpec::default(), false));
        assert!(!got.contains(&"z".to_string()));
        assert!(got.contains(&"a".to_string()));
    }

    #[test]
    fn parent_of_scopes_to_descendants() {
        let h = farm();
        let spec = FilterSpec {
            parent: Some("b".into()),
            ..Default::default()
        };
        assert_eq!(ids(apply(&h, &spec, false)), vec!["k"]);
    }

    /// `--all --parent-of` lists dead descendants too, like `--status dead`
    /// does: the scope follows the same dead rule as the rows (yaks-27c1).
    #[test]
    fn parent_of_with_all_includes_dead_descendants() {
        let tasks = vec![
            t("p", Status::Hairy, &[], None),
            t("d", Status::Dead, &[], Some("p")),
            t("g", Status::Shorn, &[], Some("d")),
        ];
        let spec = FilterSpec {
            parent: Some("p".into()),
            ..Default::default()
        };
        assert_eq!(ids(apply(&tasks, &spec, false)), Vec::<&str>::new());
        let mut all = ids(apply(&tasks, &spec, true));
        all.sort();
        assert_eq!(all, vec!["d", "g"]);
    }

    #[test]
    fn search_is_case_insensitive_over_id_title_body() {
        let h = farm();
        let spec = FilterSpec {
            search: Some("TITLE C".into()),
            ..Default::default()
        };
        assert_eq!(ids(apply(&h, &spec, false)), vec!["c"]);
    }
}
