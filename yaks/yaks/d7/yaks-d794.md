---
id: yaks-d794
title: yaks path --all prints the farm root instead of every yak
status: shorn
type: task
priority: 3
created: '2026-10-22T00:42:06Z'
parent: yaks-cdcb
tags:
- cli
- bug
---

Found by cold-read-1 ([yaks-b048](/yaks/yaks/b0/yaks-b048.md)): `yaks path --all` prints the farm root, because `--all` alone is not counted as a filter, so it falls into the no-arguments case. Expected: every yak's path, dead included. `yaks path --status shorn` works.

#### 2026-12-01T16:51:39Z

*sched-1*

Moved under [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md) by the [navigation design](/doks/design/navigation.md) pass (nav-design, 2026-12-01).

#### 2026-12-01T17:59:08Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T17:59:11Z

*sched-1*

Claim: the yakherd `nav-design` fixes this itself (a one-line `run_path` change), alongside batch 1.

#### 2026-12-01T18:23:48Z

*sched-1*

Fixed (nav-design), commit `a`… see the landed note. `run_path` counted only filter flags as selecting, so `--all` alone fell into the "which farm?" case. `--all` now selects too: alone, it prints every yak, dead included, and with ids it is the same usage error as filter flags.

Evidence:

- New test `path_all_alone_lists_every_yak_dead_included`; `path_with_nothing_...` also checks `--all` with ids.
- On the real farm, `yaks path --all | wc -l` gives 895, the same as `list --all --json`.
- Gate `cargo test -p yaks` green (1472 unit tests plus integration), `cargo fmt --check` clean.
- `--help` and `docs/cli.md` updated.

#### 2026-12-01T18:23:50Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T18:23:50Z

*sched-1 · kind: change*

yaks path --all alone prints every yak's path (dead included) instead of the farm root

#### 2026-12-01T18:24:09Z

*sched-1*

Correction to the note above: the commit is `cef8cf25` (in the yakherd's thread checkout; it lands on `main` with batch 1).
