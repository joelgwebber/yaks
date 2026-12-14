---
id: yaks-6dbd
title: 'commit/sync stage every untracked file at the farm root: stage only what yaks owns, refuse likely secrets'
status: shorn
type: bug
priority: 2
created: '2026-12-13T20:29:02Z'
tags:
- git
- cli
source: 'feedback-to-yaks:joelgwebber/hearth#2026-12-05: `yaks commit` and `yaks sync` commit any file at the farm root that git doesn''t ignore'
needs: agent
---

From joelgwebber/hearth's `/doks/feedback-to-yaks.md` (2026-12-05): a `hearth.env` holding API keys sat at the root of the farm checkout; six `yaks: farm config` commits took it and pushed it to GitHub. History rewritten, keys rotated.

Confirmed in code: `src/commit.rs` stages with `git add -A -- .` over the whole farm worktree.

Proposal: stage only paths yaks owns (herd dirs, `doks/`, `sources/`, `schemas/`, `sessions/`, `config.yaml`, `.gitignore`, `.gitattributes`, the farm's own dot files); list anything else as left out. At minimum refuse (with the path named) names like `*.env`, `.env*`, `*.pem`, `*key*`, `id_*`. Same for the per-change autocommit and `sync`.

#### 2026-12-14T22:51:52Z

*Joel Webber · kind: request*

requested: needs agent

That works for me. Let's just limit it to the well-known dirs; maybe we can follow up with something to require an explicit config entry for extra dirs, and a doctor feature to check for unintentional ones?

#### 2026-12-14T23:02:34Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T23:06:45Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T23:06:45Z

*memory-1 · kind: change · section: security*

`yaks commit` (and `sync`) on a farm branch now stages only paths yaks owns (`doks/`, `sources/`, `schemas/`, `sessions/`, the herds' `yaks/` and `doks/`, config). A stray new file at the farm root, such as a `.env` of API keys, is left untracked and named in the output instead of being committed and pushed.
