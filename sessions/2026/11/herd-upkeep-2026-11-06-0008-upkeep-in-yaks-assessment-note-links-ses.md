---
type: session-review
title: 'Upkeep in yaks: assessment, note links, session notes, yaks-upkeep'
source: session-note
actor: herd-upkeep
person: Joel Webber
host: joel
harness: delta
thread: ksQQKUp3Ux8dTNqgb6cSSWpUMpLOAEX_fZIBxBCA0aLJyrhJPreUvVwLftHG
day: 2026-11-06
reviewed: '2026-11-06T05:08:43Z'
good: 3
promoted: 2026-12-08
---

## Summary

Joel asked where yaks stands on taking over Hearth's knowledge management. The assessment found storage, search, sources and checks covered, but nothing for session notes, session review or the housekeeping procedure. That became the family [yaks-1c89](/yaks/yaks/1c/yaks-1c89.md), with the session-note design settled on [yaks-bca6](/yaks/yaks/bc/yaks-bca6.md#2026-11-06t045654z). This session then built the path to a usable skill on branch `upkeep`: note links ([yaks-c5bd](/yaks/yaks/c5/yaks-c5bd.md#2026-11-06t045806z)), `yaks session` ([yaks-17f5](/yaks/yaks/17/yaks-17f5.md#2026-11-06t045806z), [yaks-e58f](/yaks/yaks/e5/yaks-e58f.md#2026-11-06t045807z)) and the `yaks-upkeep` skill ([yaks-3fa5](/yaks/yaks/3f/yaks-3fa5.md#2026-11-06t045807z)). It ended with a build installed for Joel to try, not yet landed on `main`.

## Turns

- good: assess the yaks skills against Hearth's knowledge-management goals
- good: file the work as a family under [yaks-44b3](/yaks/yaks/44/yaks-44b3.md), with the design question as an ask
- good: build it so the skills can be tried; the review and housekeeping procedures are untested on real data

## Discussion

Joel's refinement of the design: a session note cites the yak notes that hold the work instead of restating them, and keeps exposition for what no yak holds. That needed a link to one note, so a note is now addressed by its timestamp, with `-1`, `-2` for later notes of the same second (common: a shear note and its move).

## Saved

- [yaks-17f5](/yaks/yaks/17/yaks-17f5.md): Command: write a session note into sessions/ (created, hairy -> shorn)
  - [verify: `cargo test --test sessions && cargo test --bin yaks sessions` -> PAS...](/yaks/yaks/17/yaks-17f5.md#2026-11-06t045712z)
  - [Done on branch `upkeep` (505d2058): `yaks session note|touched|list|promote`...](/yaks/yaks/17/yaks-17f5.md#2026-11-06t045806z)
- [yaks-1c89](/yaks/yaks/1c/yaks-1c89.md): Upkeep: session notes, session review and housekeeping (Hearth's knowledge procedures in yaks) (created, hairy -> shaving)
  - [Filed the family (herd-upkeep, 2026-11-05):](/yaks/yaks/1c/yaks-1c89.md#2026-11-06t042855z)
- [yaks-252c](/yaks/yaks/25/yaks-252c.md): Hash-checked dok edits (no silent overwrite from a stale read) (created)
- [yaks-2e00](/yaks/yaks/2e/yaks-2e00.md): refs --incoming on a yak: include doks and session notes (created)
- [yaks-39f9](/yaks/yaks/39/yaks-39f9.md): dok query: contains, compare, not-equal and missing (created)
- [yaks-3fa5](/yaks/yaks/3f/yaks-3fa5.md): Skill: yaks-upkeep (session notes, session review, housekeeping) (created, hairy -> shorn)
  - [verify: `cargo test --bin yaks skills && cargo test --test init_modes` -> PAS...](/yaks/yaks/3f/yaks-3fa5.md#2026-11-06t045721z)
  - [Done on branch `upkeep` (505d2058): the yaks-upkeep skill, bundled.](/yaks/yaks/3f/yaks-3fa5.md#2026-11-06t045807z)
- [yaks-525b](/yaks/yaks/52/yaks-525b.md): Attribute an agent's hand edits committed with yaks commit (created)
- [yaks-6cdd](/yaks/yaks/6c/yaks-6cdd.md): Write and delete table dok rows by key (created)
- [yaks-7168](/yaks/yaks/71/yaks-7168.md): Design: weekly reflection, what moves to yaks (created)
- [yaks-80bd](/yaks/yaks/80/yaks-80bd.md): Small tool gaps: mark sources, write schemas, backdate imports (created)
- [yaks-b6a7](/yaks/yaks/b6/yaks-b6a7.md): TUI: following a note link lands on its note (created)
- [yaks-bca6](/yaks/yaks/bc/yaks-bca6.md): Design: session notes in a farm (narrative plus references to yak notes) (created, hairy -> shorn)
  - [Decision (Joel, 2026-11-05, in the assessment thread): a session note referen...](/yaks/yaks/bc/yaks-bca6.md#2026-11-06t042854z)
  - [ask: Four details to settle before yaks-c5bd and yaks-17f5 are built; my lean on e...](/yaks/yaks/bc/yaks-bca6.md#2026-11-06t042854z-1)
  - [pickup: herd-upkeep: recording the answers and building on them (yaks-c5bd, yaks-17f5).](/yaks/yaks/bc/yaks-bca6.md#2026-11-06t043803z)
  - [Decision (Joel, 2026-11-06, answering the ask): all four leans, with one refi...](/yaks/yaks/bc/yaks-bca6.md#2026-11-06t045654z)
- [yaks-c5bd](/yaks/yaks/c5/yaks-c5bd.md): Links to one note of a yak (created, hairy -> shorn)
  - [verify: `cargo test --test links && cargo test --bin yaks a_note_link` -> PAS...](/yaks/yaks/c5/yaks-c5bd.md#2026-11-06t045707z)
  - [Done on branch `upkeep` (505d2058): a link can name one note of a yak by its...](/yaks/yaks/c5/yaks-c5bd.md#2026-11-06t045806z)
- [yaks-e58f](/yaks/yaks/e5/yaks-e58f.md): Session review mechanics: list unreviewed session notes, stamp promoted: (created, hairy -> shorn)
  - [verify: `cargo test --test sessions` -> PASS (exit 0)](/yaks/yaks/e5/yaks-e58f.md#2026-11-06t045717z)
  - [Done on branch `upkeep` (505d2058): `yaks session list --unreviewed` (agents'...](/yaks/yaks/e5/yaks-e58f.md#2026-11-06t045807z)
- [yaks-fcdc](/yaks/yaks/fc/yaks-fcdc.md): Tools an agent layer needs on top of a farm (created)
- [yaks-ff4c](/yaks/yaks/ff/yaks-ff4c.md): Remove import-hearth
  - [Joel, 2026-11-05: go ahead. Hearth never built a real data repo beyond tests,...](/yaks/yaks/ff/yaks-ff4c.md#2026-11-06t042855z)

## Lessons

- `yaks commit` stamps no actor on hand edits, so an agent's hand-edited dok is missing from `session touched` ([yaks-525b](/yaks/yaks/52/yaks-525b.md)).
- The first real `touched` run showed noisy gists (`verify: verify: ...`, raw link targets); fixed in the second commit. Running a new listing on the real farm caught what the tests didn't.
- `cargo fmt -- <files>` still reformatted `src/actor.rs` and `tests/commits.rs`, as AGENTS.md warns; check `git status` after each run.
- `tests/init_modes.rs` `farm_works_from_a_git_worktree...` fails intermittently on `git worktree add` into a temp path; looks environmental, not checked against `main`.
