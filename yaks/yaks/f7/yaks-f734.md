---
id: yaks-f734
title: 'Arch slice 5: split store.rs by concern (pure moves, re-exports for one slice)'
status: shaving
type: task
priority: 1
created: '2026-12-07T21:34:40Z'
parent: yaks-4df8
depends_on:
- yaks-8d62
tags:
- architecture
---

Do (dok Appendix A.3): notes and note-text conventions -> L0 `notes`; time parsing -> L0; paths/ids/yak_files -> `farm::layout`; config + init -> `farm::config`; lock + atomic write + moves/deps/reparent -> `farm::tx`; schema version and refusals -> `farm::schema`; discovery -> `git::discover` + `farm::discover`. `farm.rs` becomes `src/farm/mod.rs`. `pub use` in `store` keeps call sites compiling; drop the re-exports module by module after.

Verify: `git diff -M --stat` shows moves; build warnings unchanged; suite green. Update AGENTS.md's Layout and the `store::yak_rel_dir`/`yak_path_parts` invariant text to the new paths (docs parity). Size: ~5.7k lines moved.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-07T23:20:15Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
