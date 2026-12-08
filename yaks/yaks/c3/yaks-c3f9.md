---
id: yaks-c3f9
title: 'Arch slice 8: ChangeSet from watcher and writers, App::apply the one reload door'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:44Z'
parent: yaks-4df8
depends_on:
- yaks-158b
tags:
- architecture
---

Do: `ChangeSet { paths: BTreeMap<RelPath, PathClass>, vcs: VcsChange, all }`. The watcher keeps the paths it now drops into a `()` channel; `Farm` write methods return `#[must_use] Written { changes, .. }` (the transaction records paths written; the per-change commit knows what it committed); sync and `yaks commit` report `all`. `App::apply(&ChangeSet)` in `tui::refresh` replaces the 22 reload call sites and the 6 direct `reload_doks` calls; `reload*` become private. `apply` does exactly today's full reload for any non-empty set.

Enforced after: compiler (privacy, `#![deny(unused_must_use)]`).
Verify: insta snapshots and headless frames unchanged; reload count in a trace equal. Size: ~6 TUI files + farm signatures.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-08T02:24:41Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-08T02:43:52Z

*sched-1*

Landed on main as f2ea0f53 (pushed). changeset::ChangeSet; watcher sends paths; tui::refresh::{apply, apply_write, Keep}; reload_* private (compiler-enforced). Deviation: Farm write methods do not yet return a Written{changes}; writers pass ChangeSet::everything via apply_write (behaviour identical). Returning per-write change-sets is the remaining piece for yaks-15e4 (the per-change commit already knows the paths it committed). Evidence: full gate green; watcher covered by unit tests, not a driven session.

#### 2026-12-08T02:43:54Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T02:43:54Z

*sched-1 · kind: change · section: none*

No user-facing change.
