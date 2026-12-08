---
id: yaks-169f
title: 'Slow yak writes: skip doks reload, cut commit spawns, decide on batching'
status: shorn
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

#### 2026-12-08T18:25:00Z

*sched-1*

Family done and landed on main (54327df6, CI 48129189766): a TUI yak write went from ~3 s to a few hundred ms on a large farm. Landed: fsmonitor off for yaks' own git calls (yaks-df12), deferred commit on a worker (yaks-768f), reloads that cost the change (yaks-15e4), fewer reads and one fewer spawn per write (yaks-8df1), doks reload skip (yaks-7eae), the investigation (yaks-6959). Not done, on purpose: skipping the pre-write git status (measured; see yaks-8df1), and in-process git (yaks-5c55, parked as a top-level p3).

#### 2026-12-08T18:25:01Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn
