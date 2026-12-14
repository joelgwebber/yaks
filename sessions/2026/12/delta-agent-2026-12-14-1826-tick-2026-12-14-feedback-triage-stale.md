---
type: session-review
title: 'Tick 2026-12-14: feedback triage, stale needs cleared, light upkeep'
source: session-note
actor: delta-agent
person: Joel Webber
host: joel
harness: delta
thread: ksQQXulny9c-QzuncDQU6OnxfpLOALXW-5IBxBCA0aLJyrhJPreUvVwLftHG
day: 2026-12-14
written: '2026-12-14T18:26:24Z'
good: 1
---

## Summary

Joel ran `/yaks-tick`. The round synced, ticked and worked what woke: feedback triage ([yaks-feaf](/yaks/yaks/fe/yaks-feaf.md), nothing new across three farms), and found that two of the five "awaiting an agent" yaks ([yaks-5cda](/yaks/yaks/5c/yaks-5cda.md), [yaks-741f](/yaks/yaks/74/yaks-741f.md)) were already shorn but still `needs: agent`; it cleared them with `pickup` and filed the cause as [yaks-a591](/yaks/yaks/a5/yaks-a591.md). [yaks-113d](/yaks/yaks/11/yaks-113d.md) waits on Joel merging PRs #5 and #6; [yaks-df6b](/yaks/yaks/df/yaks-df6b.md) is build work. Upkeep: review (one note, promoted), reflection on signal (one partial turn), housekeeping (v0.0.46 release dok regenerated), verify (three pinned snapshot doks noted, not rewritten).

## Turns

- good: run the tick round.

## Saved

- yaks-0686: Tidy the doks
  - [Housekeeping in the 2026-12-14 tick (delta-agent): `yaks check` 56 findings b...](/yaks/yaks/06/yaks-0686.md#2026-12-14t182614z)
- yaks-20ff: Reflect on the week's sessions
  - [Reflection, light round in the 2026-12-14 tick (delta-agent), run on signal a...](/yaks/yaks/20/yaks-20ff.md#2026-12-14t182601z)
- yaks-5cda: Proposal: name the home of a product fact, and narrow the 'update every surface' rule
  - [pickup: tick (delta-agent): clearing a stale needs: agent. The answered work landed a...](/yaks/yaks/5c/yaks-5cda.md#2026-12-14t182357z)
- yaks-741f: Proposal: signal-triggered reflection and per-tick bounds in yaks-upkeep and yaks-tick
  - [pickup: tick (delta-agent): clearing a stale needs: agent. The answered work landed a...](/yaks/yaks/74/yaks-741f.md#2026-12-14t182358z)
- yaks-a591: shorn leaves needs: agent set, so tick lists finished yaks as awaiting an agent (created)
- yaks-dad8: Review session notes
  - [Review in the 2026-12-14 tick (delta-agent), ahead of this yak's due day. One...](/yaks/yaks/da/yaks-dad8.md#2026-12-14t182614z)
- yaks-feaf: Collect yaks feedback from other farms (shorn -> shorn)
  - [regrow: regrew for the 2026-12-14 occurrence (0 skipped)](/yaks/yaks/fe/yaks-feaf.md#2026-12-14t180924z-1)
  - [request: Recurring: regrew for the 2026-12-14 occurrence. Its description is the stand...](/yaks/yaks/fe/yaks-feaf.md#2026-12-14t180924z-2)
  - [pickup: tick (delta-agent): feedback triage round 2026-12-14](/yaks/yaks/fe/yaks-feaf.md#2026-12-14t182142z)
  - [Round 2026-12-14 (delta-agent). Three farms have a feedback dok: cowpaths/joe...](/yaks/yaks/fe/yaks-feaf.md#2026-12-14t182143z)
- changed [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md): Architecture: boundaries that hold (core, git, farm state, TUI)
- changed [/doks/research/no-ai-slop-manifesto.md](/doks/research/no-ai-slop-manifesto.md): The No AI Slop manifesto, read against yaks
- changed [/doks/research/vercel-board.md](/doks/research/vercel-board.md): Vercel Board compared with yaks: a hosted message board for agents
- changed [/doks/releases/v0.0.46.md](/doks/releases/v0.0.46.md): yaks v0.0.46

## Lessons

- `yaks tick` trusts `needs:` alone: a yak sheared without `pickup` keeps showing as awaiting an agent. Check status before treating an awaiting yak as work (filed as yaks-a591).
- `yaks create` takes `--tags`, not `--tag`; `yaks dok query` takes `--path`, not a positional path.
