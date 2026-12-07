---
id: yaks-5edf
title: Sketch the architecture plan (design dok), then wait for review
status: shaving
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
