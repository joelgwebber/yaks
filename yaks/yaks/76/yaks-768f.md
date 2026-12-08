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

#### 2026-12-08T14:10:08Z

*sched-1*

Decision (proposed, to be tested live by Joel before it lands): run the TUI's per-change commit on a worker thread that holds the farm lock, instead of on the UI thread.

Why: a TUI write profile on a scratch clone (yaks-8df1) shows the commit is ~13 git processes, ~1.2 s on this loaded machine, run synchronously inside FarmLock::drop on the UI thread. The reload after it is ~6 processes and mostly background. Making the commit cheaper with plain git plumbing does not pay (incremental-tree prototype was slower); only moving it off the UI thread, or an in-process library (yaks-5c55), removes the stall.

Design: farmlock::FarmLock::drop, when the TUI has turned deferral on (autocommit::set_deferred, the same MODE static as coalescing, so the ratchet's static count is unchanged), moves the lock file and the snapshot into a worker thread that runs the same autocommit::finish and then closes the file. Nothing else changes: the commit still happens under the lock, so a second write, a CLI command, W or a sync simply waits for the pending commit and commits stay serialized. The file is written before the commit, so a crash in the window loses only the commit, which yaks commit already recovers (a failed commit never fails the command: autocommit's existing rule).

Details that need care: the Mechanical: stamp is thread-local (yaks-304e), so the snapshot captures it on the writer's thread and the worker re-applies it; the sync chip must not run git status against a half-committed farm, so it refreshes when the lock is free; the TUI waits for pending commits at exit by taking the lock; a spawn failure falls back to committing synchronously.

Not changed: the CLI (it must commit before the process exits), coalescing, the commit chain itself. Trade-off for Joel: a write returns before its commit lands (about 1 s later), and a second write within that window waits for the first commit, so rapid bursts stall as today; isolated writes no longer do.
