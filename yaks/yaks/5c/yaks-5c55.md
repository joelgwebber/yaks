---
id: yaks-5c55
title: 'Research: a pure-Rust git read path (gix) for yaks'' read-only git queries'
status: hairy
type: task
priority: 3
created: '2026-12-07T20:16:07Z'
parent: yaks-169f
depends_on:
- yaks-4df8
tags:
- perf
- research
---

#### 2026-12-08T13:38:51Z

*sched-1*

Input from yaks-8df1: spawn cost is 11-44 ms per git process on Joel's machine depending on load (fseventsd saturated), and a TUI write runs ~13 git processes plus a third status in the reload. In-process reads and object writes would remove spawn overhead entirely, which is worth more under load than the tree work itself. The incremental-tree prototype with plain git plumbing was slower than the current path, so a library is the only way an incremental tree pays. Questions for the research: object-format and ref-format support (files and reftable), lock-file compatibility with git, index-extension handling on write (gitoxide #2421 corrupted the tree cache), and whether gix status is fast enough to replace git status at all.

#### 2026-12-08T16:56:08Z

*sched-1*

Parked as a standalone low-priority follow-up (Joel: defer, keep with the research so far); moved out of yaks-169f so the family can finish. What we know: (1) gix (gitoxide) is mature for read-only work (discovery, config, refs, status) but its worktree-status path is hand-driven and it has had write-side gaps (tree-extension index issue gitoxide#2421); git2/libgit2's write paths are older and better exercised. (2) git's on-disk formats (objects, refs, index, lock protocol) are a documented, stable contract, so a library writing them is safe in principle; the risk is a library bug, not a format disagreement. (3) Measured: replacing read-tree/update-index/write-tree with ls-tree/mktree over only the touched directories took 347 ms against 275 ms for the current three commands, so an incremental tree only pays in-process; write-tree --missing-ok changed nothing. (4) Open questions for any write-side use: reftable repos (Joel's global init.defaultRefFormat=reftable), lock-file compatibility with a concurrent git, and the index tree-cache bug. Only worth doing if we want in-process commits; the read-only spawns are already mostly gone on files repos.
