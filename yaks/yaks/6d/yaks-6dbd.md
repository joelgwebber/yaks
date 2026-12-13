---
id: yaks-6dbd
title: 'commit/sync stage every untracked file at the farm root: stage only what yaks owns, refuse likely secrets'
status: hairy
type: bug
priority: 2
created: '2026-12-13T20:29:02Z'
tags:
- git
- cli
source: 'feedback-to-yaks:joelgwebber/hearth#2026-12-05: `yaks commit` and `yaks sync` commit any file at the farm root that git doesn''t ignore'
---

From joelgwebber/hearth's `/doks/feedback-to-yaks.md` (2026-12-05): a `hearth.env` holding API keys sat at the root of the farm checkout; six `yaks: farm config` commits took it and pushed it to GitHub. History rewritten, keys rotated.

Confirmed in code: `src/commit.rs` stages with `git add -A -- .` over the whole farm worktree.

Proposal: stage only paths yaks owns (herd dirs, `doks/`, `sources/`, `schemas/`, `sessions/`, `config.yaml`, `.gitignore`, `.gitattributes`, the farm's own dot files); list anything else as left out. At minimum refuse (with the path named) names like `*.env`, `.env*`, `*.pem`, `*key*`, `id_*`. Same for the per-change autocommit and `sync`.
