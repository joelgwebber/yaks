---
id: yaks-8df1
title: 'Write path: cut what remains of ~1.8 s of git time per yak write'
status: hairy
type: task
priority: 1
created: '2026-12-08T05:18:22Z'
parent: yaks-169f
tags:
- perf
- git
---

What is left of a yak write after yaks-df12, measured on a scratch clone of the
real farm (1505 files, global fsmonitor on, a busy machine): about 1.8 s of git
time, 21 git processes, per write. The same list holds for the TUI, whose write
runs the same per-change commit. Per command, steady-state medians (ms):

- status x2: 232 + 231 (the snapshot before the command and the check after it)
- write-tree 261, reset 190, update-index 137, read-tree 135, commit-tree 125,
  update-ref 105, hash-object ~85
- ~13 small calls (rev-parse, config, worktree list, show, var) at 25-60 ms each,
  roughly 0.4-0.5 s together; on this machine every spawn costs 20+ ms

Ideas, in order of what they would save (none started; the structure from
yaks-4df8 puts each in one module):

1. Build the commit's tree incrementally: replace the changed blob in HEAD's tree
   instead of read-tree + update-index + write-tree over the whole 1505-file
   index (~530 ms, and it grows with the farm). In git::write::commit_tree only.
   Options: git mktree / update-index --index-info with only the touched
   directories, or a Rust library for the object writes (yaks-5c55).
2. Drop the second git status: the writer already knows the paths it wrote (a
   ChangeSet). Status is needed for hand edits elsewhere in the farm; look at
   whether a cheaper check (stat the index, or status limited to a path list) is
   enough (~230 ms).
3. Drop `reset -q -- <path>` (~190 ms): bring the real index up to date some
   other way, or leave the index alone and let the next status refresh it.
4. Fold the small calls: one process for several answers (cat-file --batch,
   rev-parse with several arguments), or answer them from git::facts without a
   spawn (the remaining repeat on a files repo is `config --get yaks.branch` x2).
5. Run the commit off the UI thread (yaks-768f decides whether that is allowed:
   a crash between the write and the commit loses the commit, not the file).

Each needs a number before and after, from a scratch clone, never a real farm
(a plain clone is reftable here; use --ref-format=files for the other format).
