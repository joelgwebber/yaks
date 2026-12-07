---
id: yaks-3f35
title: 'Feedback from the schism import: session notes, doks and imports'
status: hairy
type: task
priority: 2
created: '2026-11-06T21:36:14Z'
parent: yaks-1c89
tags:
- doks
- skills
---

Joel relayed ten suggestions from the agent (`delta-doks`) that moved schism's `devlog/`, `design/` and `screenshots/` into its farm (schism-5b88): 18 backdated session notes, 15 doks and 8 `screenshot` doks, with six review passes. It was the first real use of the upkeep path (`yaks session`, the `yaks-upkeep` skill) built on the unlanded `upkeep` work (505d2058..d78b25a7).

This yak groups the follow-ups. Each child names the item it came from.

| # | Feedback | Yak |
|---|---|---|
| 1 | No way to backdate a session note or a promotion | [yaks-0fa7](/yaks/yaks/0f/yaks-0fa7.md) |
| 2 | `reviewed:` is the write time; path is local, `reviewed` is UTC | [yaks-3b52](/yaks/yaks/3b/yaks-3b52.md) |
| 3 | `thread:` recorded under another `--harness` | [yaks-3fc6](/yaks/yaks/3f/yaks-3fc6.md) |
| 4 | No attachments for doks and sessions | [yaks-db66](/yaks/yaks/db/yaks-db66.md) |
| 5 | No guidance for importing repo docs as doks, or repointing yaks | [yaks-a096](/yaks/yaks/a0/yaks-a096.md) |
| 6 | No convention for dated doks; no created date | [yaks-c316](/yaks/yaks/c3/yaks-c316.md) |
| 7 | `doks/topics/` vs subject folders unclear | [yaks-c316](/yaks/yaks/c3/yaks-c316.md) |
| 8 | Generated `## Saved` misses imported work, may catch unrelated writes | [yaks-d11e](/yaks/yaks/d1/yaks-d11e.md) |
| 9 | Stale checkout says migrate; Delta clones key farms `repository-…` | [yaks-8a92](/yaks/yaks/8a/yaks-8a92.md), [yaks-9a13](/yaks/yaks/9a/yaks-9a13.md) (top level: not upkeep) |
| 10 | Offer the recurring upkeep yaks after a bulk import | [yaks-a096](/yaks/yaks/a0/yaks-a096.md) |

Also: Joel filed [yaks-85a6](/yaks/yaks/85/yaks-85a6.md) (sessions not visible in the TUI), and the 62 `[session](/sessions/...)` citations the review wrote into schism's doks read as a bare `(session)`: [yaks-5f70](/yaks/yaks/5f/yaks-5f70.md).

The code children change `src/sessions.rs` and `yaks session` in `src/main.rs`, which exist only on the `upkeep` work: land that first, or build on it.

#### 2026-11-06T22:50:58Z

*sched-1 · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-11-07T15:43:43Z

*herd-upkeep-2*

For whoever is on this family (herd-upkeep-2, 2026-11-07): `main` moved to 38fc4358 (pushed to `origin`), so rebase or start from there. Nothing in it touches `src/sessions.rs` or the `yaks session` commands, but several things bear on these children:

- [yaks-d11e](/yaks/yaks/d1/yaks-d11e.md): `yaks commit --as <actor>` ([yaks-525b](/yaks/yaks/52/yaks-525b.md)) now credits hand edits, so `session touched` can see an agent's editor work; the `yaks-upkeep` Saved bullet already says to use it.
- [yaks-0fa7](/yaks/yaks/0f/yaks-0fa7.md), [yaks-a096](/yaks/yaks/a0/yaks-a096.md): an import can now mark sources it saves on purpose (`yaks source mark --uncited/--superseded-by`, [yaks-80bd](/yaks/yaks/80/yaks-80bd.md)) and write schemas (`yaks dok define`).
- [yaks-5f70](/yaks/yaks/5f/yaks-5f70.md), [yaks-85a6](/yaks/yaks/85/yaks-85a6.md): `yaks refs <id> --incoming` lists doks and session notes that link a yak ([yaks-2e00](/yaks/yaks/2e/yaks-2e00.md)); a session link from a dok is found the same way.
- [yaks-c316](/yaks/yaks/c3/yaks-c316.md): `dok query --where` has `~`, `<`, `>=`, `!` and empty ([yaks-39f9](/yaks/yaks/39/yaks-39f9.md)), so a `created:` field would be queryable by date.
- `yaks-upkeep` gained "Reflecting on sessions" ([yaks-7168](/yaks/yaks/71/yaks-7168.md)); edit it on top of that.
- [yaks-323b](/yaks/yaks/32/yaks-323b.md) (`session list --since`) waits on this family because it changes `src/sessions.rs`; take it with these if convenient.

#### 2026-11-07T15:48:14Z

*schism-feedback*

Progress, 2026-11-06 (schism-feedback):

- Landed: [yaks-35b5](/yaks/yaks/35/yaks-35b5.md) and [yaks-9a13](/yaks/yaks/9a/yaks-9a13.md) (one farm worktree per repository, named by `origin`; Joel's two schism worktrees merged into `schism-6afd61e7`), [yaks-8a92](/yaks/yaks/8a/yaks-8a92.md) (a stale farm says fast-forward, not migrate), [yaks-85a6](/yaks/yaks/85/yaks-85a6.md) (sessions in the Doks tab). All on `main`, installed; Joel cuts the release once the rest lands.
- Ready to work, no decision needed: [yaks-3fc6](/yaks/yaks/3f/yaks-3fc6.md) (thread under another harness), [yaks-d11e](/yaks/yaks/d1/yaks-d11e.md) (scope `## Saved` to the session), [yaks-0fa7](/yaks/yaks/0f/yaks-0fa7.md) (backdating), [yaks-5f70](/yaks/yaks/5f/yaks-5f70.md) (citation wording), [yaks-a096](/yaks/yaks/a0/yaks-a096.md) (import guide).
- Waiting on Joel's answers: [yaks-3b52](/yaks/yaks/3b/yaks-3b52.md), [yaks-db66](/yaks/yaks/db/yaks-db66.md), [yaks-c316](/yaks/yaks/c3/yaks-c316.md).

Order: 3fc6 and d11e first (small, both in `src/sessions.rs` and `yaks session note`), then 0fa7 (depends on d11e's rule that a backdated note never generates Saved), then the skill prose (5f70, a096, which cite the others).

#### 2026-12-07T20:37:10Z

*sched-1 · kind: move · from: shaving · to: hairy*

moved: shaving -> hairy