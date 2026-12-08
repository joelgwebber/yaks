---
id: yaks-6a75
title: 'Arch slice 10: typed git reads and CommitBuilder behind the git facade'
status: shaving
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
