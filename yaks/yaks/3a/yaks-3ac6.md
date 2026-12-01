---
id: yaks-3ac6
title: 'TUI: one scope evaluator (parent facet is a no-op; tab counts disagree with rows; facet changes not marked modified)'
status: shorn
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

#### 2026-12-01T18:45:36Z

*scope-1*

Decision: scope comes from `filter::mask(all, spec, false)` in both `tree::build_with` (the seeds) and `App::flat_rows`. Rejected: adding a parent-descendant check next to `spec.matches` (a third copy) and calling `FilterSpec::scope` by hand (`mask` also builds the `InScope` set). Side effect: `FilterSpec::admits_status` and its `NON_DEAD` are dead and deleted.

Decision: one row builder, `App::view_rows(view, filter)`; `build_rows` is it plus `apply_collapse`, and `count_rows` is it, ghosts dropped. Rejected: keeping `view_count`'s per-view dispatch with a corrected Doks branch. The active view's filter is the live one (`App::filter_of`), others use their saved spec, so a tab count previews the drawer's edits and no other tab moves.

Decision: counts are memoised per view key in `App.count_cache`, valid while that view's `RowsKey` (data gen, query, filter, sort, collapsed, family scope) is unchanged; under `cfg(test)` every hit is re-checked, like `rows()`. Rejected: counting only for the active view (other tabs would go stale).

Decision: a tab's count is its rows, so Doks counts doks, sources and sessions (was doks only: 4 -> 6 in the Doks snapshots) and the Sheds count is the busy sheds among the filtered rows. Deleted `doks_count`, `docs_matching_query`, `busy_sheds_count`, `Snapshot::busy`.

Decision: `spec_eq` compares every field by `PartialEq` after sorting and deduping the multi-value facets. Rejected: bare `==`, where toggling a chip off and on (order change) would mark the view modified.

Decision: `All` keeps its documents only while `facets_are_the_views(live, saved)` (search ignored), now a free function using `spec_eq`, so herd, needs and run_on count with no extra clauses.

Snapshot changes, each intended: `doks_tab_list`, `doks_tab_dok` (Doks (4) -> (6)), `the_viewer_following_a_dok_link_with_a_peek` (Doks (5) -> (7)): the count is the rows; `filter_drawer_overlay`: `Hairy* (2)` -> `(4)`, because the status chip `hairy` is on in a tree view whose rows then show the whole family.

Tests: new `tui::tests::scope` (6 tests). On the old code 5 fail (parent facet flat and tree, count == rows, count follows its own view's facets, herd/needs/run_on/source/path mark modified); the sixth (reordered facets are not a change) passes on both. Existing assertions changed: `tab_counts_apply_the_query` (Doks 1 -> 2), and the doks tests that read `doks_count`.

Docs: `docs/tui.md` (filter drawer: one scope rule, tab counts, `*` on any facet; Doks and Sheds count lines).

#### 2026-12-01T18:45:58Z

*scope-1*

Correction to the snapshot note: in `filter_drawer_overlay` the `Space` toggles the `hairy` chip *off* on the Hairy view, which empties the status scope, so the tree lists all four live yaks. The rows already showed 4 before; only the tab said `Hairy* (2)` (the saved spec). It now says `(4)`: count == rows.

#### 2026-12-01T19:13:05Z

*scope-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-01T19:18:36Z

*scope-1*

Summary: flat and tree views take their scope from `filter::mask` (the parent facet works in both); a tab's count is the memoised row builder under that view's facets; `spec_eq` covers every field. Gate `yaks verify` PASS; `cargo fmt --check` clean. Source delta in src/docs: +314 / -238 across 14 files (about +160 of it new tests and docs; production code is net negative). Docs parity grep for `admits_status|doks_count|busy_sheds_count|docs_matching_query|same_set|searches()` over src, docs, .agents, README.md: no hits.

#### 2026-12-01T19:18:38Z

*scope-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAItRD5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T19:18:38Z

*scope-1 · kind: change*

TUI: flat and tree views share the CLI's scope evaluator (the drawer's parent facet now works); tab counts come from the memoised rows (Doks and All-with-facets agree); herd, inbox and every other facet mark the view modified and revert on Esc

#### 2026-12-01T19:19:09Z

*nav-design · kind: landed · commit: 1860690cd0b379aa89eecafbe3dcd8cc32538670 · source: cc09a232594e84905486dfec31de0a588cd2b4a2 · branch: main*

landed: [1860690c](https://github.com/joelgwebber/yaks/commit/1860690cd0b379aa89eecafbe3dcd8cc32538670) yaks-3ac6: one scope evaluator for TUI views, counts from rows, spec_eq covers every facet

#### 2026-12-01T19:21:37Z

*sched-1*

Yakherd check (nav-design): landed as `1860690c`. I looked at the attached PNG: All with parent `yaks-cdcb` lists exactly that family's 19 descendants and the tab reads `All* (19)`. Before, the facet changed nothing. The diff deletes `admits_status`, `doks_count`, `docs_matching_query`, `busy_sheds_count` and `Snapshot::busy`. Scope now comes from `filter::mask` in both builders, and there is one `view_rows` with memoised counts. `cargo fmt --check` is clean.

Seen in the frame, not fixed here: the filter chip still reads `filter: (all)` while the parent facet is set, because the chip's summary doesn't describe `parent`. Folded into [yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md), where the facets are described once.
