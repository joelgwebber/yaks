---
id: yaks-78d6
title: 'Heartbeat notes: a kind that sheds counts and the TUI and show fold away'
status: hairy
type: feature
priority: 3
created: '2026-12-13T20:37:55Z'
tags:
- cli
- tui
- sheds
---

Proposal 3 of [the No AI Slop findings](/doks/research/no-ai-slop-manifesto.md#what-yaks-could-do), split from [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) (Joel accepted, 2026-12-13).

The skills ask a worker for a note at least every 30 minutes so others can tell a busy worker from a dead one ([yaks-0071](/yaks/yaks/00/yaks-0071.md)). Those liveness notes make up much of a yak's log and bury the milestones. `--meta kind=heartbeat` (or `yaks update --heartbeat`) marks them; `sheds` and stale-claim detection count them; the TUI detail and `show` fold them into one line ("3 heartbeats, last 12:40"), so a reader sees only milestone notes. Update the skills' heartbeat rule to use it.
