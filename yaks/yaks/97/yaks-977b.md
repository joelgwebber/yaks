---
id: yaks-977b
title: 'CLI: --ready/--tangled ignore status; next, tangled and inbox silently overwrite --status'
status: shorn
type: bug
priority: 3
created: '2026-12-01T16:51:22Z'
parent: yaks-cdcb
tags:
- cli
---

From the [navigation design](/doks/design/navigation.md), section 1.

- `list --ready` returns 96 hairy, 7 shaving and 725 shorn yaks; the help says "Keep only hairy yaks". `Rel::Ready` / `Rel::Tangled` in `src/query.rs` do not check status; only `next` sets it. The TUI drawer chips share the predicate.
- `next` and `tangled` overwrite `--status` with hairy, `inbox` with every status: `inbox --status dead` returns hairy yaks.

Fix: `ready`/`tangled` imply `status: hairy` in the query tree (one place); a command that fixes status refuses a conflicting `--status` rather than ignoring it.

#### 2026-12-01T17:59:06Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T17:59:09Z

*sched-1*

Claim (yakherd `nav-design`), batch 1 of the [navigation design](/doks/design/navigation.md). Owner: worker `cli-1` (claude-sonnet-5-5), base `0b333b9b`.

Scope:

- `Rel::Ready` and `Rel::Tangled` in `src/query.rs` imply `status: hairy`, in one place, so `list --ready` and `list --tangled` agree with their help and with `next`/`tangled`.
- `next`, `tangled` and `inbox` (`src/farm.rs` and their `src/main.rs` regions) stop overwriting `--status`. Either honour it, or refuse a `--status` that conflicts with what the command fixes, with an error. Record which as a `Decision:`.
- Update the `--help` text, `docs/cli.md` and the `yaks` skill's Filtering section to match.

Out of scope: `src/tui/` (worker `scope-1` owns it); `src/filter.rs` beyond what the `Rel` change forces; `run_path` (the coordinator is fixing [yaks-d794](/yaks/yaks/d7/yaks-d794.md)).

Evidence: a test that fails before and passes after, for each of the three behaviours; the real-farm counts before and after (`list --ready` against `next`); the gate; `cargo fmt --check`. Judge: the yakherd, at landing.

#### 2026-12-01T18:00:23Z

*cli-1*

Start: Tue Dec  1 18:00:23 UTC 2026; farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/97/yaks-977b.md; checkout: /Users/joel/src/yaks/.delta/worktrees/7trjthde6fy3/yaks

#### 2026-12-01T18:22:26Z

*cli-1*

Decision: `next`, `tangled` and `inbox` **honour** `--status` (it narrows) rather than refusing a conflicting one with an error.

- Rejected: refusing with an error. It needs a conflict check per command and a second rule next to the query's own; honouring needs none, and it is what `list --ready --status shorn` does anyway (an empty result), so `next` and `list --ready` stay identical.
- Rejected: keeping the overwrite. That is the bug.
- Cost: `next --status shorn` prints "No yaks ready to shave." instead of an error. The help and docs say so.

Decision: `ready`/`tangled` imply hairy inside `rel()` in `src/query.rs` (`Rel::Ready`, `Rel::Tangled` check `t.status == Hairy`), not as a status added in `FilterSpec::scope`/`content`.

- Rejected: setting `statuses` in `src/filter.rs`. It would collide with a user `--status` (the very overwrite bug) and is out of scope.
- The TUI drawer chips share the predicate, so they now agree too; `src/tui/` is untouched.

Decision: `inbox` simply stops overwriting: `needs_rows` passes the spec through. The "every status" default is the existing empty-`statuses` + `include_dead = true` path in `filter::scope`, so no `EVERY` list is needed.

#### 2026-12-01T19:00:02Z

*cli-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-01T19:04:33Z

*cli-1*

Summary: `Rel::Ready` and `Rel::Tangled` (`src/query.rs`) now check `status == hairy`, so `list --ready`/`--tangled` match `next`/`tangled` (and the TUI chips). `Farm::next`, `Farm::tangled` and `needs_rows` (`inbox`) no longer overwrite `--status`; it narrows. Help (`src/main.rs`), `docs/cli.md` and the `yaks` skill Filtering section updated. New `tests/status_scope.rs` (4 tests) fails on the old source (4/4) and passes now.

Real farm, before then after (release binary):

- `list --ready`: 832 (95 hairy, 11 shaving, 726 shorn), then 95 hairy; `next`: 95.
- `list --tangled`: 8 (5 hairy, 3 shorn), then 5 hairy; `tangled`: 5.
- `inbox --status dead`: 4 hairy, then 0. `next --status shorn`: 95, then 0. `tangled --status shorn`: 5, then 0.

Gate: `yaks verify` PASS; `cargo fmt --check` clean. Line delta in tracked files: +31 −19 (src/farm.rs net −1; removed 3 overwrite lines), plus the new 140-line test file.

#### 2026-12-01T19:04:34Z

*cli-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAItPZ5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T19:04:34Z

*cli-1 · kind: change*

list --ready and --tangled now keep only hairy yaks, matching next and tangled; next, tangled and inbox honour --status instead of overwriting it

#### 2026-12-01T19:05:19Z

*nav-design · kind: landed · commit: f2403fc608bd6e3961c70a36a45ea2e5bcea7255 · source: bbe841d7e14c2943b4150cf6a52614d65987ee80 · branch: main*

landed: [f2403fc6](https://github.com/joelgwebber/yaks/commit/f2403fc608bd6e3961c70a36a45ea2e5bcea7255) yaks-977b: ready/tangled imply hairy; next, tangled, inbox honour --status

#### 2026-12-01T19:07:45Z

*sched-1*

Yakherd check (nav-design): landed as `f2403fc6`. With my own release build, `list --ready` and `next` both return 95; `next --status shorn` prints "No yaks ready to shave."; `inbox --status dead` is empty. `tests/status_scope.rs` passes 4/4 and `cargo fmt --check` is clean. The diff is as described: the rule lives once in `query::rel`, and the two `spec.statuses` overwrites and the `EVERY` clone are gone. The full gate runs once more after the rest of batch 1 lands.
