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
