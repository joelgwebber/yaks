---
id: yaks-8aa7
title: yaks skills install --help names four skills; the repo bundles seven
status: shorn
type: bug
priority: 4
created: '2026-12-10T21:06:30Z'
parent: yaks-5f7e
tags:
- cli
- skills
---

`yaks skills install --help` says "Always the whole set: yaks, yaks-tracker, yaks-coordinating and yaks-working" (`src/main.rs`, around the `skills install` doc comment). `BUNDLED` in `src/skills.rs` has seven: `yaks`, `yaks-tracker`, `yaks-coordinating`, `yaks-working`, `yaks-research`, `yaks-scheduling`, `yaks-upkeep`. Generate the sentence from `BUNDLED` or drop the list, and check `docs/cli.md` and the README for the same list. Found while answering a question about slash commands (memory-1, 2026-12-10); not checked against a built binary beyond reading the help.

#### 2026-12-10T21:16:27Z

*memory-1*

Fixed on branch `skills-tick-session` (commit 0c61178d): the help names all nine bundled skills. Not built; part of the e46c gate run.

#### 2026-12-14T00:18:12Z

*memory-1*

Landed on `main` in 856e2bd7 (rebase-merge of PR #1; the help text names all nine bundled skills). Evidence: CI run 49183728663 passed `cargo fmt --check`, the clippy architecture lint and `cargo test --workspace --locked`.

#### 2026-12-14T00:18:13Z

*memory-1 · kind: move · from: hairy · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shorn

#### 2026-12-14T00:18:13Z

*memory-1 · kind: change · section: fixed*

`yaks skills install --help` lists all nine bundled skills, not four
