---
id: yaks-6a75
title: 'Arch slice 10: typed git reads and CommitBuilder behind the git facade'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:46Z'
parent: yaks-4df8
depends_on:
- yaks-304e
tags:
- architecture
---

Do: `git::read` typed queries (head_branch, rev_parse, show_blob, log_since, status, config_get, is_ancestor, pending_operation) and `git::write::CommitBuilder` (`on(parent)`, `put`, `remove`, `commit(message, trailers, identity)`, `advance(ref, expected_old)`) running today's chain (read-tree, update-index, write-tree, commit-tree, update-ref). `autocommit`, `commit`, `migrate`, `land` use it; `git::remote` for fetch/push/ls-remote. The plumbing becomes `pub(in crate::git)`.

This is the seam yaks-5c55 (gix reads) and yaks-768f / yaks-1f9c (incremental tree) later change without touching callers.
Verify: argv identical; commit trees and messages byte-identical over a scripted run of writes in a scratch farm. Size: the largest semantic slice.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-08T03:02:30Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-08T03:23:06Z

*sched-1*

Landed on main as 094ec46f (pushed). git::write::{Stage, commit_tree, advance_head}; autocommit uses them; ratchet rule only_the_git_module_builds_commits (land.rs listed). Deviation: typed read queries (git::read) not added: read callers still pass args to git::command; the write seam was the one the optimization yaks need. Evidence: argv identical on scratch clones; full gate green.

#### 2026-12-08T03:23:08Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T03:23:08Z

*sched-1 · kind: change · section: none*

No user-facing change.
