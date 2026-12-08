---
id: yaks-768f
title: 'Decide: batch or async per-change commits (durability trade-off)'
status: shaving
type: task
priority: 3
created: '2026-12-07T03:58:15Z'
parent: yaks-169f
depends_on:
- yaks-4df8
tags:
- perf
---

#### 2026-12-07T04:02:43Z

*sched-1*

Not started. Decided after the trace split: writes cost 0.7-1.0 s, almost all in autocommit::finish (git spawns), reloads 0.2-0.4 s. See yaks-169f.

#### 2026-12-08T14:10:07Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
