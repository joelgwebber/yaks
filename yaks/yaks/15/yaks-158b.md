---
id: yaks-158b
title: 'Arch slice 7: one definition of farm content (farm::layout::classify and walk)'
status: shaving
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
