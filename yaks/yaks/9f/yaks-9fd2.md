---
id: yaks-9fd2
title: 'Arch slice 2: architecture ratchet test, clippy rule, and a CI workflow on push'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:37Z'
parent: yaks-4df8
depends_on:
- yaks-798d
tags:
- architecture
---

The backbone of the family: record today's violations as an explicit allowlist so nothing new can go around the boundaries, and each later slice deletes entries.

Do:
- A test (in `cargo test`) for the rules in the dok's "Enforcement" table: `Command::new("git")` outside `src/git/`; `.git` internals literals (`".git"`, `HEAD`, `MERGE_HEAD`, `reftable`, `commondir`) outside the git module and `farm::layout`; `crate::X` edges against a layer table (a new module must be placed, like `help::GROUPS`); new process-wide statics; `read_dir(` walkers; TUI reaching around `Farm`. Today's counts are the allowlist (Appendices A and B).
- `clippy.toml` with `disallowed-methods = ["std::process::Command::new"]` and `#[allow]` on the 39 current sites (34 git + 5 others) until slice 3 removes the git ones.
- `.github/workflows/ci.yml` on push and pull_request: `cargo test --workspace --locked`, `cargo fmt --check`, `cargo clippy --all-targets -- -A clippy::all -D clippy::disallowed_methods` (no cleanup of the 176 other warnings needed). Joel agreed (dok decision 2).
- AGENTS.md "Build"/"Verifying" mention the clippy command (docs parity).

Done when: green, and a deliberately added violation of each rule fails locally. Size: ~300 lines of test.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-07T22:49:01Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-07T23:09:35Z

*sched-1*

Landed on main as a6a27b1b, pushed to origin; CI run 47939319372 green on Linux (fmt + full suite, 2m50s). tests/architecture.rs: 7 rules, allowlists from today's code (18 upward edges, 34 git spawns, 11 files with statics, 21 with read_dir, 5 TUI files reaching around Farm); each rule seen failing on a deliberate violation in model.rs, and cfg(test) code ignored. The clippy rule moved to slice 3 (it needs 5 allows there instead of 39).

#### 2026-12-07T23:09:36Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-07T23:09:36Z

*sched-1 · kind: change · section: none*

No user-facing change.
