---
id: yaks-4df8
title: 'Architecture: enforce boundaries between the core, git, farm state and the TUI'
status: shorn
type: task
priority: 1
created: '2026-12-07T20:42:37Z'
tags:
- architecture
- perf
---

Outside the TUI, the yaks core is one large crate with no enforced internal
boundaries. The slow-write investigation (yaks-6959, yaks-169f) found a run of
problems that share one cause: nothing stops a change from going around the code
that holds an optimization or an invariant. This family fixes the structure
first, and lets what we learned decide the structure. The optimization yaks in
yaks-169f wait on it.

## What the investigation showed (the evidence the design must answer)

Measured, with notes in yaks-6959, yaks-15e4, yaks-1f9c and yaks-169f:

1. **A boundary nobody owned.** The TUI's file watcher counted git's own writes
   (`.git/index.lock`, fsmonitor cookies) as farm changes. Each reload ran
   `git status`, which wrote them again: a self-sustaining reload loop that froze
   the UI after a sync. Nothing says what counts as "the farm's content" as
   opposed to the VCS's bookkeeping, so each walker answers for itself.
2. **Global mutable state with ad-hoc invalidation.** `WORKTREE_FACTS`
   (store.rs), the actor caches (actor.rs), `MECHANICAL`, `COALESCE`, `OURS`,
   `LAST_ERROR` and the identity cache (autocommit.rs) are process-wide statics
   under mutexes. Each has its own "forget" hook (`forget_worktree_facts`,
   `forget_repo_actor`), and a cache added in one place is bypassed in another:
   store.rs discovery skips the facts cache that `farm_git` uses.
3. **The same question asked again and again.** One yak write is 26-30 `git`
   spawns on a real farm; startup is ~27. Most repeat an answer that cannot
   change (toplevel, git dir, branch, config).
4. **O(farm) work per write.** The per-change commit runs `write-tree` over the
   whole index (~170-270 ms on 1505 files), then the TUI reloads the whole farm
   again. A write costs 1-3 s on a large farm.
5. **No change-set concept.** Every writer ends in `reload()` or
   `reload_preserving_selection()` (~26 call sites). The watcher knows which
   paths moved and drops them. So a reload cannot be smaller than the farm.
6. **Mixed concerns.** store.rs holds discovery, config, git calls, frontmatter
   parsing and note formatting behind global functions.
7. **A fast path that does not hold everywhere.** `farm_git` reads `.git/HEAD`
   to avoid a spawn, but a reftable repo's `HEAD` is a placeholder
   (`refs/heads/.invalid`), so it spawns `git symbolic-ref` on every call.
   `init.defaultRefFormat = reftable` is set globally on Joel's machine, so a
   fresh clone is reftable (`~/src/hearth` is; hearth-webber is `files`).
8. **Possible shared-state test flakiness.** Two tests failed once under the
   parallel suite and passed alone and serially; the cause is not established.

## Goal

The boundaries that keep optimizations and invariants true are enforced by the
compiler or a test, not by convention. A future change should find the right
door, because there is only one. Examples of the kind of rule we want (the plan
decides which): only one module may run `git` or read `.git`; only the farm layer
writes farm files; the TUI reaches the farm through a handle that owns its
cached facts and their invalidation.

## Not goals

- No behaviour change, no on-disk format change, no new features in the
  restructuring slices.
- Not a rewrite. Slices land independently, each with the suite green.
- The single self-contained binary stays (`cargo install --path .`, the npm
  packages, the release workflow in RELEASING.md).

## Gate

The plan is sketched and reviewed before anyone changes code. The first child is
the plan itself, a design dok under `doks/design/`. Implementation yaks are
created from the reviewed plan, not before.

## After this family

yaks-1f9c (git spawns), yaks-768f (batch/async commits), yaks-5c55 (a Rust git
reader) and yaks-15e4 (reload cost) are blocked by this family and are designed
against whatever structure comes out of it.

#### 2026-12-07T20:42:53Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-07T21:06:19Z

*sched-1*

Design dok for review: [architecture-boundaries](/doks/design/architecture-boundaries.md) (from yaks-5edf). Decisions for Joel are at its top: crate split timing, a CI gate on push, churn policy, slices across releases, which optimization yaks unblock after which slice.

#### 2026-12-07T21:35:48Z

*sched-1*

Plan reviewed and accepted by Joel (2026-12-07), decisions recorded in [the dok](/doks/design/architecture-boundaries.md#open-questions): layer in place in one crate first, crate split is a go/no-go at the end (yaks-6b85); add ci.yml on push/PR in slice 2; re-exports for one slice, one restructuring branch at a time; slices may span releases; the restructure is a blocking wait-state: the optimization yaks stay blocked on this family until it is done. Slices filed in order, each depending on the previous: yaks-798d (1, hermetic git for tests), yaks-9fd2 (2, ratchet test + clippy + CI), yaks-d65a (3, git runner; land yaks-6959-reload-fixes first), yaks-8d62 (4, git::Repo registry), yaks-f734 (5, split store.rs), yaks-a19a (6, DAG), yaks-158b (7, farm content), yaks-c3f9 (8, ChangeSet), yaks-304e (9, write policy), yaks-6a75 (10, git facade), yaks-6115 (11, TUI through Farm), yaks-6b85 (12, crate decision).

#### 2026-12-08T04:49:27Z

*sched-1*

Done: slices 1-11 landed on main and pushed (42f82144 .. 4d9b7a71, CI green on each); slice 12 decided no-go. Results and deviations: /doks/design/architecture-boundaries.md (implementation note) and each slice's yak. The optimization work (yaks-169f family) is unblocked and handed back to the parent thread.

#### 2026-12-08T04:49:32Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T04:49:32Z

*sched-1 · kind: change · section: none*

No user-facing change.
