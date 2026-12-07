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
