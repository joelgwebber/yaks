---
id: yaks-798d
title: 'Arch slice 1: hermetic git for the test suite (core.fsmonitor off)'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:35Z'
parent: yaks-4df8
tags:
- architecture
---

Tests inherit the user's global git config. With `core.fsmonitor=true` (Joel's ~/.gitconfig) the unit suite failed 4-7 tests in each of four runs, a different set each time; with fsmonitor off it passed twice and ran ~35% faster (dok, "Surprises").

Do: add `.cargo/config.toml` `[env]` setting `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=core.fsmonitor`, `GIT_CONFIG_VALUE_0=false` (fsmonitor off only; a full `GIT_CONFIG_GLOBAL` fixture is later). Check no test sets `GIT_CONFIG_COUNT` itself (only tests/attribution.rs sets `GIT_CONFIG_GLOBAL`).

Done when: five full `cargo test` runs in a row are green. Size: one file, ~10 lines.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-07T22:03:31Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-07T22:48:55Z

*sched-1*

Landed on main as 42f82144: .cargo/config.toml [env] GIT_CONFIG_COUNT=1 core.fsmonitor=false. Evidence: five full cargo test --workspace --locked runs in a row, all green (296-418 s each on a busy machine); before, four of four default runs failed 4-7 tests.

#### 2026-12-07T22:48:58Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-07T22:48:58Z

*sched-1 · kind: change · section: none*

No user-facing change.
