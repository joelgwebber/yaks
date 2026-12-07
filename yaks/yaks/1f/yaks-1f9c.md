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
