---
id: yaks-169f
title: 'Slow yak writes: skip doks reload, cut commit spawns, decide on batching'
status: shaving
type: task
priority: 1
created: '2026-12-07T03:58:11Z'
tags:
- tui
- perf
---

Family for the slow-write path (parent of yaks-15e4 and the write-cost work).
Trace evidence: a yak write costs 0.7-1.0 s, almost all in autocommit::finish
(a dozen git spawns); the reload that follows costs 0.2-0.4 s, mostly the
doks re-read. See yaks-6959 for the trace history.

- A: skip the doks reload when no changed path is under a doks root (yaks-15e4 part 1)
- B: cut the git spawns per per-change commit, keeping it synchronous
- C: batching or async commits: needs a durability decision before any code
- D: incremental reload of changed yaks, only if the reload still matters after A

#### 2026-12-07T03:58:19Z

*sched-1 · kind: move · from: hairy · to: shaving · child: yaks-7eae · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-08T15:15:17Z

*sched-1*

...
