---
id: yaks-6d18
title: Tests write index caches into the real ~/Library/Caches/yaks/index
status: shorn
type: bug
priority: 3
created: '2026-11-30T20:38:49Z'
updated: '2026-12-01T00:10:18Z'
parent: yaks-9bcd
tags:
- tests
---

Some tests still write per-user index caches into the real `~/Library/Caches/yaks/index/` (seen: `yaks-archive-restore-*`, `yaks-archive-batch-*`, `yaks-labelnorm-*`): they run a yaks binary without `XDG_CACHE_HOME` pointed at a temp dir, as `tests/common` does. Fix every such test (grep `tests/` for `Command::new` / binary runs that don't go through the common helper; `tests/cli.rs` `labelnorm`, `tests/archive.rs`), and add a guard: a test helper or an env check that makes an integration test fail if it would write the real cache (e.g. set `XDG_CACHE_HOME` in every helper, or a test that counts dirs before/after the suite is not reliable; prefer setting it everywhere through one helper).

Evidence: the full gate leaves no new directory in `~/Library/Caches/yaks/index/` (count before and after). Gate, fmt.

#### 2026-11-30T20:38:49Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T20:38:50Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `leak-1` (claude-haiku-5-5: a mechanical test fix), base `b2b9c256`. Scope: `tests/*.rs` and `tests/common/` only. Judge: the yakherd.

#### 2026-11-30T20:48:17Z

*leak-1*

Start `date -u`: 2026-11-30 20:39 UTC. Yak path: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-6d18.md`. Checkout top-level: `/Users/joel/src/yaks/.delta/worktrees/tkykvp25yt34/yaks`. Base `b2b9c256`.

Cause: `src/index/cache.rs` falls back to `~/Library/Caches` when `XDG_CACHE_HOME` is unset. Count of `~/Library/Caches/yaks/index` before the run: 23.

Plan: add `common::cache_home` (a per-repo sibling, removed by `cleanup`) and `common::shared_cache_home` (one temp dir per test binary), then set `XDG_CACHE_HOME` at every spawn site that lacked it.

#### 2026-11-30T20:48:17Z

*leak-1*

Decision: per-repo `cache_home` beside the repo for `Repo`/`cli`-style tests with a repo, and one `shared_cache_home` per test binary for fixture farms and runs with no repo (`scan-ids` on the fixture, `dash_c`, `sheds`, `sync`, `merge_driver`, `skills_*`). Rejected: one global cache dir for every test (parallel test binaries would share the index and race on it), and a count-the-dirs test (not reliable, the brief says so).

#### 2026-11-30T20:52:36Z

*leak-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-30T20:52:43Z

*leak-1*

Summary: every test that runs the yaks binary now sets `XDG_CACHE_HOME` in its spawn, through `common::cache_home` (per repo) or `common::shared_cache_home` (per test binary). Nine files changed, all under `tests/`: `archive`, `cli`, `common/mod`, `dash_c`, `merge_driver`, `sheds`, `skills_install`, `skills_notice`, `sync`. Each spawn site was found by scanning `tests/` for binary runs and checking the env for `XDG_CACHE_HOME`.

Evidence: `cargo test --workspace` exit 0, 1789 passed, 0 failed. `cargo fmt --check` clean. `~/Library/Caches/yaks/index` held 23 entries before the run and 23 after, with an empty diff of the name list.

#### 2026-11-30T20:52:43Z

*leak-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAImjJpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T20:52:43Z

*leak-1 · kind: change · section: none*

No user-facing change.

#### 2026-11-30T20:53:02Z

*herd-unify · kind: landed · commit: ac9523cc6d0248fe173f24f11ba708d4663d8013 · source: 109dc9aa8b6e72de67c817cc450db1161b268142 · branch: main*

landed: [ac9523cc](https://github.com/joelgwebber/yaks/commit/ac9523cc6d0248fe173f24f11ba708d4663d8013) [yaks-6d18](/yaks/yaks/6d/yaks-6d18.md): tests set XDG_CACHE_HOME on every yaks run so the index cache stays out of the real cache dir

#### 2026-11-30T20:58:10Z

*herd-unify*

Landed as `ac9523cc` (herd-unify). Coordinator gate: 1789 passed, 0 failed, fmt clean; ~/Library/Caches/yaks/index had 23 entries before and after the full suite.

#### 2026-12-01T00:10:18Z

*herd-unify*

Landed as `ac9523cc` (herd-unify). Gate 1789/0, fmt clean; real cache entries unchanged across the suite.
