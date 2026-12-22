---
id: yaks-ec18
title: A review note kind (yaks review <id>) and a 'shorn, not reviewed' list in tick and the human inbox
status: hairy
type: feature
priority: 2
created: '2026-12-13T20:37:54Z'
tags:
- cli
- agent
---

Proposal 1 of [the No AI Slop findings](/doks/research/no-ai-slop-manifesto.md#what-yaks-could-do), split from [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) when Joel accepted all six (2026-12-13).

- `yaks review <id> --verdict ok|redo|unsure --note ...` writes a `kind: review` note stamped with the reviewer.
- `yaks tick` and `yaks inbox --for human` show a short "shorn, not reviewed" list, ordered by stakes (format or skill changes, p1/p2 first).
- Decisions from the ask (the leans Joel accepted): review stays optional and sampled, not required before shear; an agent may write a review, labelled as an agent's and never counted as the human's.

It is the input [yaks-89d1](/yaks/yaks/89/yaks-89d1.md)'s rework measure and the reflection round need.

#### 2026-12-22T20:57:50Z

*delta:ksQQUyp6GeISQcGa4xj_EELWopLOAMgs4pIBxBCA*

Input from the Entire research ([doks/research/entire.md](/doks/research/entire.md#trails-review-agents-findings-and-gates)): Entire's trail findings are a tested shape for a review note kind. Each finding belongs to a review of one head sha and has a stable client id, severity, confidence, a status (open, resolved, dismissed) with a required reason, and a location (line, range, file, whole change) carrying the selected text so it stays anchored. Stale (the code under it changed) is kept separate from resolved.
