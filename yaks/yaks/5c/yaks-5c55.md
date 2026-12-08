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
