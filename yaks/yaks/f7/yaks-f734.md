---
id: yaks-f734
title: 'Arch slice 5: split store.rs by concern (pure moves, re-exports for one slice)'
status: shorn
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

#### 2026-12-08T00:55:34Z

*sched-1*

Landed on main as 5f296529 (pushed). store.rs 5.7k -> 1.0k lines; new modules discovery (1355), notes (1586), layout (670), farmconfig (549), farmschema (287), times (247), farmlock (81), each with its tests; store re-exports them. Also moved: transition_text -> notes, LOCK_FILE + ensure_lock_ignored -> layout. notes sits in L2 for now (it reads the farm schema file and formats attachment links via links); slice 6 moves those to make it L0. Evidence: argv and stdout of 10 commands identical to main on scratch clones (files + reftable); full suite (5-7 min), fmt, clippy lint green; AGENTS.md Layout and invariants name the new homes. Re-exports remain: dropping them module by module is follow-up work inside slice 6/11.

#### 2026-12-08T00:55:36Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T00:55:36Z

*sched-1 · kind: change · section: none*

No user-facing change.
