---
id: yaks-768f
title: 'Decide: batch or async per-change commits (durability trade-off)'
status: shorn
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

#### 2026-12-08T14:51:26Z

*sched-1*

Implemented on branch yaks-768f-deferred-commit, commit 56069225 (on main 4940c6ce). Not landed; installed as ~/.cargo/bin/yaks for Joel to try in the TUI.

What it does: FarmLock::drop, when autocommit::set_deferred is on (interactive TUI only, main.rs; CLI and --headless stay synchronous), moves the lock file and the snapshot to a worker thread that runs autocommit::finish and then closes the file. Still under the lock: the next write, yaks commit, yaks undo and a sync wait for it. PENDING (farmlock.rs, one new static, in the ratchet allowlist) counts commits in flight so a sync holding the lock is not mistaken for one. The sync chip is read when the commit has landed (App::settle_commits); quitting waits for the last commit after the terminal is restored.

Measured through the real TUI (deferred_commit_bench, ignored; scratch clone of the farm, 1507 files, unoptimized build, load 13-19, interleaved inline/deferred): UI thread held by the write's Enter, median 963 ms inline vs 206 ms deferred (n=3 each, 692-995 vs 100-220). The commit lands 0.5-1.0 s after either way. What remains of the 206 ms is mostly the pre-write snapshot's git status (it must precede the write) and the reload.

Tests: deferred release returns with HEAD unmoved and the lock held (a reference-transaction hook holds the worker's update-ref until the test says go), then lands with the writer's Mechanical: stamp; inline release commits as before; the chip waits for a commit and is read after. Full suite 1594 unit tests plus integration targets, fmt, clippy disallowed_methods all pass.

Trade-off, as proposed: a write returns before its commit (about a second later); a second write inside that window waits for the first commit, so a rapid burst stalls as before. A crash in the window loses only the commit; yaks commit recovers it. Not verified live: exit with a commit in flight on a real terminal; a CLI write from another terminal while the TUI's commit is landing (it should just wait on the lock).

#### 2026-12-08T16:20:40Z

*sched-1*

Landed: main 1c3cc66f (with yaks-15e4's first slice), pushed, CI run 48104143727 passed. Joel tried the installed build: 'much faster than before', still noticeable.

#### 2026-12-08T16:20:42Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T18:24:51Z

*sched-1 · kind: change*

In the TUI, a write no longer waits for its git commit: the commit runs on a background worker that holds the farm lock until it lands, so the UI stays responsive (a second write within about a second waits for the first, and quitting waits for the last commit).
