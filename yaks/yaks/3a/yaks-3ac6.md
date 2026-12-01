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

#### 2026-12-01T17:59:09Z

*sched-1*

Claim (yakherd `nav-design`), batch 1 of the [navigation design](/doks/design/navigation.md) §1. Owner: worker `scope-1` (claude-sonnet-5-5), base `0b333b9b`.

Scope (`src/tui/`, anchored by symbol):

- **Scope evaluation.** Flat and tree views get their scope from the CLI's evaluator, `filter::mask` / `FilterSpec::scope` (status, parent-of, relations), not from `spec.matches` + `admits_status` + the `eff` list in `tree::build_with`. The drawer's `parent` facet then works in flat views and trees.
- **Counts from rows.** `view_count` (`viewmodel.rs`) stops being a second dispatch. A tab's count comes from the same row builder (memoised, as `rows()` is) under that view's facets. Fix the Doks count and the All-with-facets mismatch with it.
- **`spec_eq`** (`tui.rs`) becomes `PartialEq` (or covers every field), so herd, needs, wheres and paths changes mark the view modified and revert on `Esc`.
- Aim to delete code: report the line delta.

Out of scope: `Rel::Ready`/`Tangled` in `src/query.rs` (worker `cli-1`); view sort, arrangement and the view table ([yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md), later); `linenav.rs` and `mouse.rs` (workers `find-1` and `click-1`); tab switching ([yaks-abdc](/yaks/yaks/ab/yaks-abdc.md)).

Evidence:

- Tests that fail before and pass after: the parent facet in a flat view and in a tree; a count matching rows under modified facets; a herd change marking the view modified.
- A headless frame of All with a parent facet set (attach it).
- Snapshot changes only where intended, each named.
- The gate and `cargo fmt --check`.

Judge: the yakherd, by the frame and the tests.

#### 2026-12-01T17:59:29Z

*sched-1*

Correction: the find worker is `nfind-1`, not `find-1`.

#### 2026-12-01T18:00:41Z

*scope-1*

Start: Tue Dec  1 18:00:36 UTC 2026

- farm path: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/3a/yaks-3ac6.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/0ktkf6fdm8t1/yaks

![scope-all-parent](yaks-3ac6/scope-all-parent.png "All with parent=yaks-cdcb on a copy of this farm: 19 rows, tab reads All* (19) (before: every yak, All 999+)")

![scope-all-parent](yaks-3ac6/scope-all-parent.svg "same frame, SVG")

[scope-all-parent](yaks-3ac6/scope-all-parent.txt "text frames of the same headless script (frame 11)")
