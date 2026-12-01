---
id: yaks-3ac6
title: 'TUI: one scope evaluator (parent facet is a no-op; tab counts disagree with rows; facet changes not marked modified)'
status: shaving
type: bug
priority: 3
created: '2026-12-01T16:51:22Z'
parent: yaks-cdcb
tags:
- tui
---

From the [navigation design](/doks/design/navigation.md), section 1.

- The drawer's `parent` facet does nothing: nothing in `src/tui` reads `filter.parent`. The TUI evaluates `spec.matches` (content only) plus `admits_status` / the `eff` list in `tree::build_with`, bypassing `filter::mask`, which the CLI uses and which handles `--parent-of`. Headless check: All with parent `yaks-9bcd` still lists every yak.
- Tab counts come from `view_count` (the view's saved spec, a second dispatch) while rows use the live filter; the Doks count counts only doks and ignores the facets; All drops its doks when any facet changes while its count keeps them.
- `spec_eq` ignores herds, needs, run_on, source, wheres and paths, so toggling the inbox or herd chip neither marks the view modified nor reverts on `Esc`.

Fix the rule, not the cases: the TUI calls `filter::mask` for scope, counts come from the memoised rows, and `spec_eq` is `PartialEq`. Each removes a copy.

#### 2026-12-01T17:59:06Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
