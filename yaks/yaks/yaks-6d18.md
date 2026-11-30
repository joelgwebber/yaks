---
id: yaks-6d18
title: Tests write index caches into the real ~/Library/Caches/yaks/index
status: shaving
type: bug
priority: 3
created: '2026-11-30T20:38:49Z'
updated: '2026-11-30T20:38:50Z'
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
