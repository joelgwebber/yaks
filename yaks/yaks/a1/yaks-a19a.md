---
id: yaks-a19a
title: 'Arch slice 6: break the 18 upward module edges (the graph becomes a DAG)'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:41Z'
parent: yaks-4df8
depends_on:
- yaks-f734
tags:
- architecture
---

Do (dok Appendix A.2): attachment listing (`list_attachments*`, `locate_attachment`, `attachment_path`, `EVERY`) out of farm.rs into `farm::layout`; `relocate` and the release-dok kind below `Farm`; `Farm::migrate` up into `migrate`; `branchlog::gather` placement; `repo_config`, `normalize_remote_url`, `configured_farm_branch` into `git`; `parse_notes` users onto L0 `notes`; `sources -> check::citations`, `changes -> preflight::yak_id_of`, `sessions -> autocommit::farm_commits`, `kinds -> release::DOK_KIND` to their proper layer. The lock's commit-on-drop stays but `store`/`farm::tx` no longer reach up.

Enforced after: the layer table in the ratchet test has no allowlisted edges. Size: ~15 files.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-08T00:55:40Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-08T01:55:53Z

*sched-1*

Landed on main as 9385fb56 (pushed). UPWARD_EDGES empty: the module graph is layered (L0 vocabulary, L1 git, L2 farm read, L3 farm tx, L4 Farm, L5 commands, L6 frontends). Moves listed in the commit. notes stays in L2 (it reads the farm schema file and formats attachment links). Evidence: argv/stdout identical on scratch clones; full suite, fmt, clippy lint green.

#### 2026-12-08T01:55:58Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T01:55:58Z

*sched-1 · kind: change · section: none*

No user-facing change.
