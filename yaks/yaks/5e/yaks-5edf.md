---
id: yaks-5edf
title: Sketch the architecture plan (design dok), then wait for review
status: shorn
type: task
priority: 1
created: '2026-12-07T20:42:48Z'
parent: yaks-4df8
tags:
- architecture
---

Sketch the architecture plan as a design dok (`doks/design/`), then stop for
review. No source changes, no branches, no implementation yaks until Joel has
reviewed it.

The plan has to:

- Map what exists, from measurement: which modules depend on which (`use
  crate::` edges), who runs `git` (every non-test `Command::new("git")` and the
  helpers wrapping it), who reads or writes the process-wide statics, who walks
  the farm tree, who calls `reload`. Numbers, not impressions.
- Propose the layering and, if it earns its cost, a crate split (core, git, farm
  state, index, tui, the binary), with the dependency direction and what each
  owns. Weigh the costs: compile time, the workspace, packaging, test helpers,
  docs and skills parity.
- Say how each boundary is enforced (visibility, a crate edge, clippy
  `disallowed_methods`, a test), so a later change cannot go around it.
- Say where the lessons from the investigation land (a repository handle that
  owns discovery facts and their invalidation; one definition of "farm content"
  vs VCS bookkeeping; a change-set the watcher and writers both speak; a git
  facade that can later swap its read side for a Rust implementation without
  touching callers; reftable-aware fast paths).
- Cut the migration into slices that each land alone with the suite green, in
  order, with the first slice small.
- List risks and open questions for Joel.

#### 2026-12-07T20:43:08Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-07T21:06:18Z

*sched-1*

Plan drafted: [architecture-boundaries](/doks/design/architecture-boundaries.md). Waiting for Joel's review; no code changed, no implementation yaks filed, left shaving. Proposal: layer in one crate (L0 vocabulary, L1 git, L2 farm read, L3 farm tx + index, L4 the Farm handle, L5 commands, L6 frontends), enforced by a ratchet architecture test in cargo test plus a clippy disallowed_methods rule, in twelve slices; the yaks-core/yaks crate split is slice 12 and Joel's go/no-go. Measured: 40-module cycle but only 18 of 423 edges point up; 34 production git spawn sites in 24 files with three env policies; a write is 22 spawns on a files repo, 29 on reftable. Lesson 8 looks like core.fsmonitor=true in the global git config, not shared statics: 4-7 unit-test failures in each of 4 default runs, 0 in 2 runs with fsmonitor off.

#### 2026-12-07T21:35:54Z

*sched-1*

Reviewed by Joel 2026-12-07; plan accepted. Evidence: [the dok](/doks/design/architecture-boundaries.md) with decisions checked off under Open questions; the twelve slice yaks are listed on yaks-4df8.

#### 2026-12-07T21:35:55Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-07T21:35:55Z

*sched-1 · kind: change · section: none*

No user-facing change.
