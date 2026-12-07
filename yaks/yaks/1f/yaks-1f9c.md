---
id: yaks-1f9c
title: Cut git spawns per per-change commit (keep it synchronous)
status: hairy
type: task
priority: 2
created: '2026-12-07T03:58:14Z'
parent: yaks-169f
tags:
- perf
---

#### 2026-12-07T04:02:43Z

*sched-1*

Not started. Decided after the trace split: writes cost 0.7-1.0 s, almost all in autocommit::finish (git spawns), reloads 0.2-0.4 s. See [yaks-169f](/yaks/yaks/16/yaks-169f.md).
