---
id: yaks-af9b
title: 'session note: warn when the generated Saved is empty because the work predates the window; name update --note where agents guess ''yaks note'''
status: hairy
type: task
priority: 3
created: '2026-12-13T20:29:03Z'
tags:
- cli
- skills
source: 'feedback-to-yaks:cowpaths/joel#2026-12-04: a session note written long after the session finds nothing to save, and `yaks note` is a natural guess'
---

From cowpaths/joel's `/doks/feedback-to-yaks.md` (2026-12-04): an agent wrote a session note weeks after the work; `yaks session note`'s default window (latest session note, at most 12 hours back) found nothing, so `## Saved` came out empty and it wrote it by hand. The same agent guessed `yaks note <id>` to append a note.

Proposal: when the generated `## Saved` is empty, warn and name `--since`; say in the `--since` help that a note written long after needs it. For `yaks note`: either a clap error hint pointing at `yaks update <id> --note`, or an alias. Shows it: the 2026-12-03 Voyager session note in that farm.
