---
id: yaks-6b85
title: 'Arch slice 12: decide on a yaks-core crate (go/no-go, after slices 1-11)'
status: hairy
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
