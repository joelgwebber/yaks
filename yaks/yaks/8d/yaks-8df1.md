---
id: yaks-8df1
title: 'Write path: cut what remains of ~1.8 s of git time per yak write'
status: shorn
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

#### 2026-12-08T13:38:50Z

*sched-1*

Findings after landing yaks-df12 (main 4940c6ce), measured on a scratch clone of the real farm (files format, 1507 files), CLI and standalone git:

1. The machine was at load average ~20 on 14 cores while I measured (fseventsd at 97% CPU, 106 fsmonitor daemons, long-running Fullstory dev services, Chrome). A bare 'git rev-parse HEAD' cost 44 ms in one run and 15 ms (min 11) a minute later; /usr/bin/true is 5 ms. So absolute wall times above are inflated 2-3x; trust relative changes from alternating/blocked runs, and judge ideas by spawn count and CPU, which do not move with load.
2. Negative result: replacing read-tree + update-index + write-tree with an ls-tree/mktree chain over only the touched directories (4 levels, 9 spawns) took 347 ms against 275 ms for the current three commands. Tree work above the spawn floor is small (read-tree +38, update-index +36, write-tree +69 ms at that load; write-tree --missing-ok changed nothing, so object lookups are not the cost). Incremental trees only pay in-process (a Rust library), not with more git spawns. The 'O(farm) write-tree' diagnosis in yaks-1f9c and yaks-768f was overstated.
3. Per-write cost in the TUI is not the CLI's 21 spawns: the first ~8 (discovery, config, actor) happen once at startup. A TUI write is roughly: status x2, show, hash-object, rev-parse HEAD, read-tree, update-index, write-tree, rev-parse tree, commit-tree, update-ref, reset (~13), then the reload's FarmSync::read adds a third git status.
4. So the biggest remaining item is the three git status runs per write (about 40% of git time at load): the snapshot before the command, the check after it (autocommit::commit_changes), and the reload's chip (FarmSync::read). Each stats ~1500 files with --untracked-files=all.

Order I would take them in (each needs a spawn count and a CPU number, not just wall time): (a) writers return the paths they changed (the ChangeSet that yaks-15e4 needs anyway) so the reload skips its status and loads only the changed yaks; (b) decide how far to trust writer-reported paths in commit_changes in place of the second status (design call: status is the safety net for a file a writer forgot to report); (c) in-process object writes if yaks-5c55 shows gix is safe on the write side.

#### 2026-12-08T14:51:28Z

*sched-1*

Progress: the biggest synchronous cost (the per-change commit on the UI thread) is addressed by yaks-768f's deferral (branch yaks-768f-deferred-commit, 56069225, not landed). What is left on the UI thread after it, ~200 ms: the pre-write snapshot's git status, the file write, and the reload (a status for the sync chip, now held until the commit lands). Remaining ideas, unchanged in order: writers return their paths (yaks-15e4) so the reload is smaller; one status instead of two in the commit (design call); in-process object writes (yaks-5c55). The commit itself is now off the UI thread, so cutting its processes helps CPU contention more than latency.

#### 2026-12-08T17:14:03Z

*sched-1*

Re-profile after yaks-15e4 (release build, scratch clone of the yaks farm, 1794 tracked files, machine load ~24 on 14 cores so numbers are noisy by +-50 ms). The TUI's own reload is now ~1 ms (apply_yaks 0.6-0.8 ms; it was 50-130 ms). What a deferred shear still spends on the UI thread inside Farm::transition_noting, ~200-250 ms total: lock + pre-write snapshot (git status) 50-70 ms; check_transition 35-50 ms (a full load of every yak to check one yak's parent and children; a finishing move needs the children, so it cannot just read two files); move_task 5-50 ms and the change-note save 24-45 ms (each is one small file read+write, no fsync; the spread looks like load); ~50 ms unattributed, probably scheduling. Ideas, none started: (1) skip the snapshot when our own last commit left the farm clean and the watcher saw no outside change since (saves ~50-70 ms; trades safety, needs a design and a test for an outside edit between two writes); (2) for an opening move (shave, regrow) check_transition needs only the yak and its parent, not the farm (saves ~35-50 ms for those moves, not for a shear); (3) a children index for the finishing check. Measure on an unloaded machine before choosing: under this load I cannot separate the code from the contention.

#### 2026-12-08T17:47:26Z

*sched-1*

Decision: NOT skipping the pre-write git status (idea 1), on measurement. A stat pass over the farm's 1794 files took 23-66 ms (python, an upper bound) against 62-141 ms for git status on the same clone (machine at load ~50), so it saves about half of one status, ~30-50 ms. Safe use would also need git-side state in the fingerprint (HEAD, the index and the branch ref or reftable list, since a user's git add/commit changes what is dirty without touching a file), racy-timestamp guards like git's own, and a new process-wide cache (the architecture ratchet forbids a new static by default). That is real risk to 'a commit holds exactly what the write changed' for ~40 ms. Revisit only with an in-process git (yaks-5c55), where the status is free. Done instead, all deterministic: (a) load_task_by_id and move_task read+parse once, not twice; (b) an opening move (shave, regrow) checks its parent and lifts its ancestors by reading those yak files, not by loading the whole farm (a shave did two full loads; a finishing move keeps its one scan, since only a scan finds children); test an_opening_move_does_not_read_the_rest_of_the_farm uses an unreadable yak elsewhere to prove it; (c) HEAD and its tree come from one rev-parse and commit_tree is told the parent's tree, so the extra rev-parse is gone: 21 -> 20 git spawns per CLI write, ~12 -> 11 per TUI write. The rest of the chain (status x2, hash-object, read-tree, update-index, write-tree, commit-tree, update-ref, reset) is the floor without in-process git.

#### 2026-12-08T18:24:55Z

*sched-1 · kind: change*

Writes read each yak file once and check a shave by its parent and ancestors instead of loading every yak; one git call fewer per write.

#### 2026-12-08T18:24:58Z

*sched-1 · kind: move · from: hairy · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn
