---
id: yaks-158b
title: 'Arch slice 7: one definition of farm content (farm::layout::classify and walk)'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:43Z'
parent: yaks-4df8
depends_on:
- yaks-a19a
tags:
- architecture
---

Do: `PathClass` (Yak, YakAttachment, Dok, Source, Session, Schema, Config, FarmMeta, Vcs(Head|Refs|Config|Index|Noise), Other), `classify(rel)` and `walk(root, Want)` in `farm::layout`. The watcher (`is_farm_change`), the index walker, the doks stamp, `find`'s walkers, `archive::walk_md` and `changes::classify` use them, each keeping its current rule as a `Want`; table tests pin today's decisions. Differences (watcher counts `.lock`; archive walks dot dirs) are listed for separate behaviour yaks, not changed here.

Enforced after: `read_dir` allowlist down to non-farm dirs.
Verify: the index's document set and the Doks list identical on a scratch clone of hearth-webber (dump before/after). Size: ~8 files.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-08T01:56:01Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-08T02:24:37Z

*sched-1*

Landed on main as 5a9d6f00 (pushed). layout::{PathClass, VcsKind, classify, Walk, Symlinks, walk_files}; watcher, index, find (2), archive, doks stamp use them with their old rules. changes::classify and store::yak_files keep their own (git status, the shard rule). Evidence: index/find/search outputs identical to main on a scratch clone (722 docs); argv identical; table test for classify; full gate green. Open behaviour questions left for a decision: watcher counts .lock and temp files; archive walks dot dirs.

#### 2026-12-08T02:24:39Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T02:24:39Z

*sched-1 · kind: change · section: none*

No user-facing change.
