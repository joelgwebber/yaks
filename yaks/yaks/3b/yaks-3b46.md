---
id: yaks-3b46
title: Review and tidy ride every tick, not a weekly clock; drain the backlog
status: shorn
type: task
priority: 2
created: '2026-12-10T21:06:12Z'
parent: yaks-5f7e
tags:
- skills
- cli
---

Joel (2026-12-10): "review as often as we tick. The weekly cadence just seems way too slow", and he sometimes ticks by hand to consolidate more aggressively.

Today review, reflection and tidy are three weekly recurring yaks, review reads at most eight notes a round, and after the first round nine session notes were still unreviewed. A weekly cap can keep the backlog from ever draining.

## Proposal (lean)

- `yaks tick` already prints counts; add two derived lines: unreviewed session notes, and `yaks check` findings that an agent may act on. No stored state.
- The tick round (the `yaks-tick` skill, [yaks-e46c](/yaks/yaks/e4/yaks-e46c.md)) runs review whenever unreviewed notes exist, and tidy whenever findings exist, draining the backlog in batches of eight until empty or a stated limit. Reflection stays on a clock (it needs a window of new notes to say anything): weekly, or "when at least N new notes".
- Retire the weekly "Review session notes" and "Tidy the doks" recurring yaks, or keep them as a floor if a farm is never ticked by an agent. Decide in the work.
- Update `yaks-upkeep`'s "Setting it up" and the farms already set up (this one, and Joel's work farm).

## Open

- [ ] Should a manual tick consolidate harder (a flag, or just more rounds per tick)? Lean: no flag; a tick does the same work and a bigger backlog takes longer.
- [ ] Per-tick cost bound: a cap on notes or findings per tick, so a tick never runs for an hour unasked.

#### 2026-12-10T21:16:27Z

*memory-1*

Partly done in the `yaks-tick` skill ([yaks-e46c](/yaks/yaks/e4/yaks-e46c.md)): the skill runs review (three batches a tick) and tidy whenever there is a backlog. Still open: the `tick` report's own unreviewed and findings lines, retiring or keeping the weekly yaks, and the per-tick bound. Branch `skills-tick-session`, commit 0c61178d.

#### 2026-12-14T23:31:39Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T23:40:02Z

*memory-1*

Landed (PR 11): tick reports unreviewed session notes; the tick skill already runs review and tidy every tick with bounds (yaks-741f). The weekly recurring review and tidy yaks stay as the floor for a farm nobody ticks with an agent; no change to them.

#### 2026-12-14T23:40:02Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T23:40:02Z

*memory-1 · kind: change · section: added*

`yaks tick` reports how many session notes are unreviewed (summary line, a hint, and `unreviewed` in `--json`).
