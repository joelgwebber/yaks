---
id: yaks-2c45
title: tick notices work with no session note, and unreviewed work in general
status: shorn
type: task
priority: 3
created: '2026-12-10T21:06:12Z'
parent: yaks-5f7e
tags:
- cli
---

Joel (2026-12-10): session notes mostly aren't triggered automatically. In this farm there are about 17 session notes against hundreds of yak notes a week.

Detection is derivable, so it is a command: `yaks tick` reports actors who wrote yak notes in the window (default the days since the last tick or round) and whose newest note is later than their newest session note, with the count of notes. Report only; never write the note for them (it needs the session's context). The review round already reads yak notes, so a missing session note costs less than before, but the turns, verdicts and lessons only exist in the session note.

Also look at a trigger, kept separate and optional: a session-end hook where a harness has one reliably (Claude Code has hooks; check Codex and Cursor before claiming it). If it cannot be done reliably, the manual `yaks-session` skill ([yaks-e46c](/yaks/yaks/e4/yaks-e46c.md)) is the accepted fallback (Joel).

Care: actors are names, not people. A worker's notes are covered by the coordinating session's note, so the report should group by thread where the note carries one, and the skill says delegated sessions write none.

#### 2026-12-14T23:31:40Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T23:40:02Z

*memory-1*

Landed (PR 11): tick lists actors with three or more yak notes (moves aside) in the last seven days after their newest session note, or with none. Report only. Not done: a session-end hook (no harness reliably offers one; the yaks-session skill stays the fallback, as agreed), and grouping by thread.

#### 2026-12-14T23:40:02Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T23:40:02Z

*memory-1 · kind: change · section: added*

`yaks tick` lists the actors who wrote yak notes with no session note after them (`unnoted` in `--json`), so work that left no session note is visible.
