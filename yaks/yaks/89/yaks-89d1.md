---
id: yaks-89d1
title: 'Measure the loop: derived counts of staleness, recurrence and rework over time (after research)'
status: hairy
type: task
priority: 3
created: '2026-12-10T21:06:13Z'
parent: yaks-5f7e
depends_on:
- yaks-59fe
tags:
- cli
- skills
---

Joel: "Definitely open to ideas on how we approach this. It should be well-trodden territory in the research." So the research child chooses the measures; this yak builds them.

Candidates, all derivable from the farm's own history with no new stored state:

- reflection's `recurred` / `gone` for last round's fixes (exists, by hand);
- findings by kind per tick, and how many a round cleared (`yaks check` counts over time, read from the farm's git history);
- doks flagged then verified, and the time between;
- unreviewed session notes and sessions with no note (the backlog and detection children);
- rework: shorn yaks later contradicted by a bug, a regrow, a redo or a revert ([yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) item 5);
- always-loaded size over time;
- reader's cost proxies: words per note, dok size against its citations.

Where it shows: a short "since last round" block in the tick report, and each round's shear note, so the trend is visible without a dashboard. Watch for gaming: agents grading their own sessions (21 good, 2 partial, none failed in November) is not a measure.

#### 2026-12-13T20:38:12Z

*tick-1*

Proposal 5 of [the No AI Slop findings](/doks/research/no-ai-slop-manifesto.md#what-yaks-could-do) (rework as the outcome measure: regrows, `redo` reviews, reverts and bugs that link a shorn yak) folds in here, from [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) (Joel accepted, 2026-12-13). Its `redo` input is the review note kind, [yaks-ec18](/yaks/yaks/ec/yaks-ec18.md).
