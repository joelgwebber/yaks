---
id: yaks-072c
title: yaks sync leaves the farm worktree mid-rebase, and every command then says no worktree has the farm checked out
status: hairy
type: bug
priority: 2
created: '2026-12-13T23:44:46Z'
tags:
- git
- cli
---

Seen on j15r, 2026-12-13 (memory-1). The farm worktree (`~/.local/share/yaks/farms/yaks-539d3edb`) was stuck in an interactive rebase: one `pick` done, the conflict resolved and staged by the merge driver, no commit made. HEAD was detached.

What a person or agent saw:

- From a Delta clone: `error: this repository's farm is the branch yaks, but no worktree has it checked out ... Run any yaks command in its main checkout`.
- From the main checkout: `git worktree add ... yaks-ad4dcb66 yaks: fatal: 'yaks' is already used by worktree at .../yaks-539d3edb`, and `yaks path` printed nothing.

Neither message says the real state (a rebase in progress). `git -C <farm> status` did. Wanted: `sync` finishes or aborts its own rebase (a resolved pick with nothing to continue is just `--continue`), and discovery says "the farm worktree is mid-rebase" and what to run when it cannot recover itself. Related: [yaks-bdc3](/yaks/yaks/bd/yaks-bdc3.md) (the two-machine regrow that started it) and [yaks-879e](/yaks/yaks/87/yaks-879e.md).
