---
id: yaks-1f9c
title: Cut git spawns per per-change commit (keep it synchronous)
status: dead
type: task
priority: 2
created: '2026-12-07T03:58:14Z'
parent: yaks-169f
depends_on:
- yaks-4df8
tags:
- perf
---

#### 2026-12-07T04:02:43Z

*sched-1*

Not started. Decided after the trace split: writes cost 0.7-1.0 s, almost all in autocommit::finish (git spawns), reloads 0.2-0.4 s. See [yaks-169f](/yaks/yaks/16/yaks-169f.md).

#### 2026-12-07T19:48:38Z

*sched-1*

Baseline measured with GIT_TRACE on one CLI write (scratch clone of hearth-webber): 30 git spawns per write.

Repeats (same answer every time within one write):
- symbolic-ref --short -q HEAD x5 (farm_git and its callers)
- config --get yaks.actor x2 (the actor is already cached per process; the CLI path still reads it twice)
- config --get yaks.herd/farm/branch, rev-parse --show-toplevel, --git-common-dir, worktree list: discovery repeated per call
- rev-parse MERGE_HEAD and CHERRY_PICK_HEAD (pending-operation check)

Not repeats, keep:
- status --porcelain x2: the snapshot is the tree before the command, finish is the tree after. Reusing one would miss the command's own paths.
- hash-object, read-tree, update-index, write-tree, commit-tree, update-ref, reset: the commit itself.

Target: remove the repeats, keep the commit chain and both status calls. Re-measure against the 30.

#### 2026-12-07T19:49:10Z

*sched-1*

Incident: two GIT_TRACE probe writes (yaks update family-907c --note 'trace probe') landed as farm commits on the real hearth-webber farm. 994346f is mine (note 'trace probe on real checkout', actor delta:...). 64e939f is not mine (Joel's deletion, Yaks-Actor: Joel Webber) and is left alone. Reverting 994346f with yaks undo is refused: the farm has an uncommitted change in family/yaks/f9/family-f938.md (a one-line deletion not made by the agent). Waiting for the farm to be clean before reverting. Lesson: measure on a scratch clone, never a real farm.

#### 2026-12-07T19:59:07Z

*sched-1*

Resolved: after the sync, the probe commit a5905ac (note 'trace probe on real checkout') was reverted with yaks undo as 80f9d4a. The farm is clean and Joel's own commits were left as they were.

#### 2026-12-07T20:16:06Z

*sched-1*

Measured the TUI path on a scratch clone (headless, 29 git spawns per session, no writes): rev-parse x9, symbolic-ref x7, config x5, status x4, log x2, rev-list x1, worktree x1. Almost all repeat the same question (farm discovery, branch, toplevel).

Design notes for the 'use git more efficiently' goal:
- Read-only queries (discovery, branch, config, modified times) are the bulk of spawns and the lowest-risk to move in-process or cache per process.
- Writes (the per-change commit chain: read-tree, update-index, write-tree, commit-tree, update-ref) stay on git's own code path. Git's on-disk formats (objects, refs, index, config, lock protocol) are documented and stable, so a library is safe in principle; the risk is library bugs (e.g. gitoxide #2421: index write did not update the tree extension).
- gix is a viable pure-Rust read path; libgit2 is the mature write-capable option. Filed as a research yak to decide, not to act.

Plan: (1) cache per-process farm facts (no behaviour change, farm_git keeps re-reading HEAD on purpose), (2) re-measure CLI and TUI on the scratch clone, (3) research yak on a gix read path.

#### 2026-12-07T20:16:29Z

*sched-1*

Refined measurement (scratch clone, TUI, reads only: no writes; the key script does not reach the write path):
- 27 git spawns in a ~1.1 s session, almost all at startup (farm discovery: rev-parse toplevel/git-dir/common-dir, config yaks.herd/farm/branch/actor, symbolic-ref HEAD x7, MERGE_HEAD/CHERRY_PICK_HEAD, upstream).
- The symbolic-ref x7 come from farm_git (store.rs) being called in a burst; they spawn only because the scratch clone's HEAD is the placeholder ref: refs/heads/.invalid. Real farm HEAD is a plain ref, so those do not spawn there. The scratch numbers overstate the real farm.
- worktree_facts already caches top/git-dir/branch per root (WORKTREE_FACTS, store.rs); discovery in store.rs (lines ~127-442) bypasses it.

Decision needed before code: cache discovery per process (no behaviour change, the simplest cut) vs leave discovery alone and only remove the write-path repeats (config actor x2, pending-op checks). Recommend the first, scoped to startup.

#### 2026-12-07T20:30:47Z

*sched-1*

Phase timing of one CLI write on a scratch clone of the real farm (1505 tracked files, 14 packs, 1520 loose objects), total ~1.2 s, 29 spawns:
- ~20 spawns at ~13 ms each (discovery, config, symbolic-ref, MERGE_HEAD, status, the commit plumbing): ~0.4 s.
- Four whole-tree calls at 185-270 ms each: symbolic-ref after status (the gap is our code between spawns), show HEAD:<file> (+192), write-tree (+272), rev-parse <tree>^{tree} (+206).
- Standalone: rev-parse 10 ms, show 10 ms, write-tree 170 ms, status 70 ms.

So the cost is not the spawn count. The write rebuilds a whole-farm tree per commit: write-tree walks the full index (1505 files) and the packs, so cost is O(farm) per yak write. That is the core of the write-path question (yaks-768f, and the research side).

Write-path ideas to keep on a yak (per Joel): build the commit from a tree we update incrementally (replace only the changed blob in the parent tree, no full write-tree), batch writes into one commit, and move the write-tree off the UI thread.

#### 2026-12-08T04:56:51Z

*sched-1*

CORRECTION to my 'Phase timing' note above: I read each GIT_TRACE gap as the duration of the command AFTER it. A gap is the time since the previous command started, so it belongs to the command BEFORE it. The slow calls are the two git status runs, update-index and write-tree, not symbolic-ref, show or rev-parse.

Re-measured on main 4d9b7a71 (profiling build), scratch clone of hearth-webber made with --ref-format=files (1505 tracked files), real per-command durations from GIT_TRACE2_PERF, 6 alternating pairs after a cold one, CLI 'yaks update --note':
- core.fsmonitor=true (Joel's global config): wall median 3121 ms (2774-5426), git time 2621 ms
- core.fsmonitor=false: wall median 2065 ms (1955-2749), git time 1538 ms
- per command (on/off, last pair, ms): status 578/200 and 429/144, update-index 255/118, reset 432/118, write-tree 304/213, read-tree 125/107. The ~13 small calls (rev-parse, config, show, hash-object, ...) are 20-60 ms each either way.
- 106 fsmonitor daemons were running on the machine; the count did not change across the runs.

Reading: yaks writes a file and immediately asks git about it (status, update-index). With fsmonitor the daemon has to see that write first, so each such command waits on filesystem events. fsmonitor cannot help the per-change commit's temporary index at all. Correctness note: yaks-798d found git status missing fresh writes under fsmonitor in the test suite, and autocommit uses status to decide what to commit, so the same hazard exists on a real farm.

Not yet verified: farms much larger than ~1500 files, where fsmonitor may pay for itself on idle status; other machines with fewer daemons.

#### 2026-12-08T05:18:23Z

*sched-1*

Status after the architecture work and yaks-df12: on a files repo the repeated spawns are mostly gone (git::facts is the registry; the only true repeat left is config --get yaks.branch x2). The cost per write is dominated by a few slow commands, not the spawn count, so this yak's 'cut the repeats' scope is mostly moot. The remaining ideas are on the write-path yak. Suggest closing this one as superseded once Joel agrees.

#### 2026-12-08T13:38:52Z

*sched-1*

Revised: on this machine a spawn costs 11-44 ms depending on load, so spawn count does matter after all, but the discovery repeats are one-time at startup, not per write. Per TUI write it is ~13 processes plus a third status; see yaks-8df1 for the breakdown and the order I would cut them. Keeping this open until Joel decides whether yaks-8df1 supersedes it.

#### 2026-12-08T16:56:06Z

*sched-1*

Closing as superseded (Joel agreed). On files-format repos the repeated discovery spawns are gone; the only true repeat left is config --get yaks.branch x2 (reftable repos pay more: HEAD is a placeholder, so farm_git spawns symbolic-ref). What remains of the write cost is tracked in yaks-8df1, and the TUI side landed in yaks-df12 (fsmonitor off), yaks-768f (deferred commit) and yaks-15e4 (smaller reloads).

#### 2026-12-08T16:56:07Z

*sched-1 · kind: move · from: hairy · to: dead · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> dead
