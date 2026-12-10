---
id: yaks-78a2
title: 'check: code-moved ignores pinned citations in research doks'
status: hairy
type: task
priority: 3
created: '2026-12-10T21:06:30Z'
parent: yaks-5f7e
tags:
- cli
- doks
---

First real run of `code-moved` ([yaks-6cf2](/yaks/yaks/6c/yaks-6cf2.md), 2026-12-09): nine lines across four doks, of which three come from point-in-time research doks. `doks/research/vercel-board.md` pins `src/main.rs` at the commit it was read; its claim is "this is what the code was then", so 26 commits since say nothing about whether it is wrong. Joel agreed (2026-12-10) with the lean: skip pinned `code:` citations in doks tagged `research`. Needs no new field, since research doks already say "read on <date>".

Unpinned citations in research doks and everything in other doks stay flagged. Add a test for each, update the `yaks check` paragraph in `docs/cli.md` and the `yaks-research` skill, and say in the finding's help text why research pins are skipped.
