---
id: yaks-6b85
title: 'Arch slice 12: decide on a yaks-core crate (go/no-go, after slices 1-11)'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:49Z'
parent: yaks-4df8
depends_on:
- yaks-6115
tags:
- architecture
---

Joel's call once the graph is a DAG (dok decision 1, agreed: layer in place first). Measure first: the public surface (about 200 items the TUI uses today), `#[cfg(test)]` helpers the TUI tests use from the core (a `test-support` feature), the extra test binary's link time, and the docs that say `cargo test -p yaks ...` (AGENTS.md, the land skill, docs/cli.md, RELEASING.md). If go: `crates/yaks-core` (L0-L5), the root package stays the `yaks` binary (cargo install --path ., release.yml, npm unchanged; `version.workspace = true`), skills.rs stays in the bin. Record the decision on yaks-4df8.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-08T03:50:32Z

*sched-1*

Data for the go/no-go, after slices 1-11 landed: the module graph is layered with no upward edge, enforced by tests/architecture.rs in cargo test and CI. A yaks-core lib would need the ~160 distinct core items the TUI names made pub (plus what main.rs uses), a test-support feature for the cfg(test) helpers TUI tests share, and doc edits for every 'cargo test -p yaks ...'. Its unique gain over the ratchet is compiler-checked privacy at the edge. Incremental builds measured at 2.4-3.8 s before the work; I could not re-measure fairly now (load average 17-21 on 14 cores from other processes: 16-21 s for any edit). Recommendation: no-go for now; revisit if a ratchet exception keeps coming back or when gix arrives. Joel's call.

#### 2026-12-08T04:49:22Z

*sched-1*

Decision: no crate split (Joel, 2026-12-08). The TUI names 158 core items; about 70 are leaks (note-format editing, path building, link resolution, archive browsing) a crate edge would freeze as public API. If a second UI becomes likely, first move those behind Farm and add a ratchet rule limiting which modules the TUI may name; a core crate is cheap after that.

#### 2026-12-08T04:49:24Z

*sched-1 · kind: move · from: hairy · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-12-08T04:49:24Z

*sched-1 · kind: change · section: none*

No user-facing change.

#### 2026-12-08T13:25:59Z

*sched-1*

Follow-up filed: yaks-b94d (narrow the TUI's interface, then split into crates).
