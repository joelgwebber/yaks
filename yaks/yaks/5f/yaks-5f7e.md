---
id: yaks-5f7e
title: 'Knowledge loop: tick-driven review, consolidation and cross-linking, with a measurable payoff'
status: hairy
type: epic
priority: 2
created: '2026-12-10T21:05:36Z'
parent: yaks-1c89
tags:
- doks
- skills
---

Joel's goal (2026-12-10): run a session note when it isn't triggered automatically, then `yaks tick` whenever he likes, and the whole knowledge base incrementally cross-links, tidies and consolidates itself, with high confidence the patterns are the right ones.

Starting point: [the agent-memory research](/doks/research/agent-memory-dreaming.md) (transcripts, notes, representations, context, and dreaming across them) and what the first real upkeep rounds showed (review round 1, reflection round 2, tidy; account on [yaks-dad8](/yaks/yaks/da/yaks-dad8.md), [yaks-20ff](/yaks/yaks/20/yaks-20ff.md), [yaks-0686](/yaks/yaks/06/yaks-0686.md)).

## Decisions so far (Joel, 2026-12-10)

- The loop is driven by `tick`, not a weekly clock: review as often as we tick, and a manual tick is a deliberate "consolidate harder".
- A verify or consolidate pass may rewrite a dok's prose: every write is a commit, so `yaks undo` and git history are the safety.
- Consolidation should end in less overlap, not more: each concept gets one main home and the rest link to it. Test the claim against the research before building (see the research child).
- Session-end hooks are welcome where reliable; a manual trigger is the accepted fallback.
- Agent-written doks are the farm's norm, but tool-generated wikis stay out of the farm (Joel, 2026-12-01, [Graphicle](/doks/research/graphicle.md)): any consolidation must be done by the user's own agent through the normal dok commands.

## Children, in order

1. Research: the knowledge-management patterns, and how we'd know they work. Gates the three designs marked "after research".
2. Entry points: skills `yaks-tick` and `yaks-session` as slash commands.
3. Review and tidy ride every tick.
4. Tick notices sessions with no session note.
5. A verify pass for flagged doks, and writing missing descriptions.
6. Consolidation: one home per concept, with orphan and overlap findings (after research).
7. Reflection and review read beyond session notes.
8. The always-loaded set, defined and budgeted (after research).
9. Measuring the loop (after research).
10. Small fixes: `code-moved` noise on research doks; trim `knowledge-store.md`; stale `skills install` help.

Related, not duplicated here: [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) (No AI Slop proposals: review notes, authorship, heartbeats, word budgets, rework measure), [yaks-ff8e](/yaks/yaks/ff/yaks-ff8e.md) (run notes), [yaks-a6c5](/yaks/yaks/a6/yaks-a6c5.md) (skill evals), [yaks-323b](/yaks/yaks/32/yaks-323b.md).

The epic is done when a person can run `yaks tick` and a session note and the loop's rounds happen and are visible, and the research dok says which of its patterns we adopted and what evidence we will watch.
