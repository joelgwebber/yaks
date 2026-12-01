---
id: yaks-d794
title: yaks path --all prints the farm root instead of every yak
status: shaving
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
