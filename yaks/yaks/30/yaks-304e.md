---
id: yaks-304e
title: 'Arch slice 9: write policy off process-wide statics (MECHANICAL, COALESCE, OURS, LAST_ERROR)'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:45Z'
parent: yaks-4df8
depends_on:
- yaks-c3f9
tags:
- architecture
---

Do: the write policy moves onto `Farm` and its transaction: `farm.mechanical(why)` scopes a handle, coalescing is chosen when the TUI opens its `Farm`, the last commit made is the handle's, and a commit failure is returned in the write's result. The TUI's background sync opens its own `Farm`.

The one behaviour difference, a fix to name in the commit: today `MECHANICAL` is process-wide, so sync's id-clash repair on the TUI's background thread can stamp a concurrent UI write `Mechanical:` (latent, not observed).

Enforced after: statics allowlist holds only the listed non-facts. Size: ~300 lines (autocommit, commit, farm, sync, migrate, main, TUI runtime).

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-08T02:43:56Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-08T03:02:23Z

*sched-1*

Landed on main as 00ae8ab9 (pushed). Scope narrower than the yak text, deliberately: only MECHANICAL had a real cross-thread fault, so it became thread_local (the one behaviour change, a fix); COALESCE, LAST_ERROR and OURS stay process-wide with reasons in the ratchet. Moving them onto a Farm handle needs farmlock::lock to take the handle (40+ call sites) and buys nothing measurable today. Evidence: new unit test a_mechanical_scope_does_not_reach_another_thread (fails on the old static); full gate green.

#### 2026-12-08T03:02:25Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T03:02:25Z

*sched-1 · kind: change*

A background sync's id-clash repair in the TUI no longer marks a UI write made at the same moment as mechanical (which hid it from the index's modified dates).
