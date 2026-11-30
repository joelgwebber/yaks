//! Shared task filtering + dependency resolution. Semantics: AND across
//! fields; OR within a
//! multi-value field; an empty field is unconstrained.
//!
//! A dependency counts as "resolved" when its task is shorn OR dead, so
//! slaughtering a blocker unblocks its dependents.

use std::collections::{HashMap, HashSet};

use crate::model::{Status, Task};

const NON_DEAD: [Status; 3] = [Status::Hairy, Status::Shaving, Status::Shorn];

#[derive(Default, Clone, PartialEq)]
pub struct FilterSpec {
    /// Empty = unconstrained (caller's default scope applies).
    pub statuses: Vec<Status>,
    pub types: Vec<String>,
    pub priorities: Vec<u8>,
    pub tags: Vec<String>,
    pub search: Option<String>,
    pub ready_only: bool,
    pub tangled_only: bool,
    /// Keep only yaks carrying a `needs` block (the inbox predicate). Composes
    /// with any view; the status-independent inbox is this plus no status scope.
    pub needs_only: bool,
    /// Keep only yaks whose description or any note has run-on lines (lines
    /// markdown joins into one paragraph; see [`crate::markdown_lint`]).
    pub run_on: bool,
    /// Descendant-of scope (a task id); matches its descendants at any depth.
    pub parent: Option<String>,
    /// Herd scope: keep only yaks whose id prefix is in this set. Empty =
    /// unconstrained; OR within, like the other multi-value fields.
    pub herds: Vec<String>,
    /// Keep only yaks whose own `source:` is exactly this URL (a yak does not
    /// inherit it for this filter, unlike `rollup`).
    pub source: Option<String>,
    /// Keep only open (hairy or shaving) yaks that have a readable `due:`:
    /// the Due view's predicate (yaks-f561). A finished yak is never due.
    pub due_only: bool,
}

impl FilterSpec {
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
            || !self.herds.is_empty()
            || self.source.is_some()
    }

    /// Whether `status` is inside the status scope: the listed statuses, or
    /// (none listed) every status but dead, which a list shows only when asked.
    /// The flat views' rule, so their rows and counts agree with the drawer's
    /// status chips.
    pub fn admits_status(&self, status: Status) -> bool {
        if self.statuses.is_empty() {
            NON_DEAD.contains(&status)
        } else {
            self.statuses.contains(&status)
        }
    }

    /// Per-task content predicate (ignores status + parent scope), shared by
    /// `apply` and the tree's focus computation. Mirrors Python
    /// `FilterSpec.matches`.
    pub fn matches(&self, t: &Task, resolved: &HashSet<&str>) -> bool {
        if !self.types.is_empty() && !self.types.iter().any(|k| k == &t.kind) {
            return false;
        }
        if !self.priorities.is_empty() && !self.priorities.contains(&t.priority) {
            return false;
        }
        if !self.tags.is_empty() && !t.tags.iter().any(|l| self.tags.contains(l)) {
            return false;
        }
        if !self.herds.is_empty() {
            let h = t.id.split('-').next().unwrap_or("");
            if !self.herds.iter().any(|x| x == h) {
                return false;
            }
        }
        if self.source.is_some() && t.source != self.source {
            return false;
        }
        if let Some(q) = &self.search {
            let q = q.to_lowercase();
            let blob = format!("{} {} {}", t.title, t.body, t.id).to_lowercase();
            if !blob.contains(&q) {
                return false;
            }
        }
        let has_unresolved = t.depends_on.iter().any(|d| !resolved.contains(d.as_str()));
        // An open question (`needs` other than `agent`) is a soft, external
        // dependency: it keeps a hairy yak out of `next` without being a status
        // of its own. `needs: agent` (answered) does not block.
        if self.ready_only && (has_unresolved || t.awaiting_human()) {
            return false;
        }
        if self.due_only && !(t.status.is_open() && crate::recur::due(t).is_some()) {
            return false;
        }
        if self.needs_only && t.needs.is_none() {
            return false;
        }
        if self.tangled_only && !has_unresolved {
            return false;
        }
        // Last: it parses markdown, the most expensive predicate.
        if self.run_on && !crate::markdown_lint::has_run_on(&t.body) {
            return false;
        }
        true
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
    let resolved = resolved_ids(tasks);
    let scope = spec.parent.as_ref().map(|p| {
        let dead_rows = if spec.statuses.is_empty() {
            include_dead
        } else {
            spec.statuses.contains(&Status::Dead)
        };
        descendant_ids(tasks, p, dead_rows)
    });

    tasks
        .iter()
        .map(|t| {
            if !spec.statuses.is_empty() {
                if !spec.statuses.contains(&t.status) {
                    return false;
                }
            } else if !include_dead && !NON_DEAD.contains(&t.status) {
                return false;
            }
            if let Some(scope) = &scope {
                if !scope.contains(&t.id) {
                    return false;
                }
            }
            spec.matches(t, &resolved)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(id: &str, status: Status, deps: &[&str], parent: Option<&str>) -> Task {
        Task {
            id: id.into(),
            title: format!("title {id}"),
            kind: "task".into(),
            priority: 3,
            status,
            created: None,
            updated: None,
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
