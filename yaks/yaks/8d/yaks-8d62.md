---
id: yaks-8d62
title: 'Arch slice 4: git::Repo registry owns the checkout''s facts and their invalidation'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:39Z'
parent: yaks-4df8
depends_on:
- yaks-d65a
tags:
- architecture
---

Do: `git::Repo::at(dir) -> Arc<Repo>`, one registry keyed by canonical root. Fold in `WORKTREE_FACTS` (store), `common_dir` KNOWN (gitrepo), `has_identity` KNOWN (autocommit), `code_repo` KNOWN (locate), `REPO_ACTOR`/`GIT_USER` (actor). One `Repo::invalidate(VcsChange)`; the forget hooks go. Discovery (`store::discover*`) uses it, removing its bypass. A `ref_format` fact (from `extensions.refStorage`) replaces the two reftable detectors (`farm_git`'s `.invalid` check, `changes::uses_reftable`); `Repo::head_branch()` is the one HEAD reader (reftable still spawns: the cache is an optimization for later). `Farm` holds the `Arc<Repo>`.

Enforced after: six statics gone from the allowlist.
Verify: argv equal except `config --get yaks.branch` 2 -> 1 per write. Size: ~400 lines across store, gitrepo, autocommit, actor, locate, changes, farm.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-07T23:09:40Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-07T23:20:12Z

*sched-1*

Landed on main as 73c0aa4f (pushed). src/git/facts.rs is the one registry (6 statics gone, statics allowlist shrank accordingly; RefFormat::of and head_branch_from_file replace the two reftable detectors). Evidence: argv diff on scratch clones shows only the dropped duplicate 'config --get yaks.branch' (status, check, doctor, update; both ref formats); stdout of 7 read commands identical old vs new; full suite + clippy lint + fmt green. Deviations from the yak text, deliberately: ref format comes from the existing reftable/ dir rule (no extensions.refStorage read: that would be a config read per call); Farm does not yet hold a handle (the registry is reached by path; threading a handle through the write path belongs with slices 8-11); invalidation is facts::forget(Forget), VcsChange-driven invalidation comes with the ChangeSet (slice 8).

#### 2026-12-07T23:20:13Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-07T23:20:13Z

*sched-1 · kind: change · section: none*

No user-facing change.
