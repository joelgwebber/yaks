---
id: yaks-a1dc
title: 'Act on the No AI Slop findings: review notes, recorded authorship, heartbeats, budgets'
status: shorn
type: idea
priority: 2
created: '2026-11-21T16:25:12Z'
tags:
- design
- skills
---

Act on [the No AI Slop findings](/doks/research/no-ai-slop-manifesto.md#what-yaks-could-do). Six proposals, one per finding:

1. A `kind: review` note (`yaks review <id>`) and a short "shorn, not reviewed" list in `tick` / `inbox --for human`, ordered by stakes.
2. Authorship recorded, not inferred: `whoami --set` records agent vs human; no agent write falls through to the human's git name.
3. A `kind: heartbeat` note that `sheds` counts and the TUI and `show` fold, so milestone notes are the only notes a reader sees.
4. A word budget on the bundled skills.
5. Rework as the outcome measure: a derived query over regrows, `redo` reviews, reverts and bugs that link a shorn yak.
6. The human's words on the yak; agent-filed follow-ups as drafts ([yaks-02ac](/yaks/yaks/02/yaks-02ac.md)).

Filed as one yak on purpose: split it into children only for the proposals Joel picks.

#### 2026-11-21T16:25:21Z

*noslop-1 · kind: ask · needs: human*

asked: needs human

Which of the six proposals should become yaks, and in what order?

My lean, in order:

1. **Authorship recorded (2)**: small, and it fixes a case where an agent's note is stamped as yours.
2. **Review note kind (1)**: the core of the manifesto for yaks, and the input that rework (5) and reflection need.
3. **Heartbeats folded (3)**: cuts the reading load of every yak a worker touched.
4. **Skill word budget (4)**: cheap, as a test.
5. **Rework query (5)**: after (1) exists.
6. **Human's words / drafts (6)**: a skill line now; drafts with [yaks-02ac](/yaks/yaks/02/yaks-02ac.md).

Two design questions inside (1):

- Should review stay optional and sampled (my lean), or be required before shear for some kinds of yak (a format or skill change)?
- Should an agent be able to write a `kind: review` at all? I lean yes, labelled as an agent's, never counted as yours.

#### 2026-12-13T19:50:53Z

*sched-1 · kind: answer · needs: agent*

Those all sound good to me, and some (eg, skill budget) are being worked on already as part of [yaks-e46c](/yaks/yaks/e4/yaks-e46c.md) and related work.

On (1), there may already be related yaks for this, but I'm definitely seeing some weird edge-cases in how names get associated with comments. In particular, I keep ending up with some random shed associated with my own comments.

On ordering, feel free to take these in whatever order you see fit. They don't have to go directly in this family -- it would probably be better to just associate them with other functionally-related yaks.

#### 2026-12-13T20:38:14Z

*tick-1 · kind: pickup*

picked up

tick-1: splitting the six proposals into yaks beside the work they belong to, as Joel asked

#### 2026-12-13T20:38:14Z

*tick-1*

Split 2026-12-13 (tick-1) per Joel's answer: each proposal went beside the functionally related work, not into a family here.

1. Review note kind: [yaks-ec18](/yaks/yaks/ec/yaks-ec18.md) (new; carries the two design decisions: optional and sampled; agents may review, labelled).
2. Authorship: [yaks-2c1c](/yaks/yaks/2c/yaks-2c1c.md) (new, p2 bug). It holds the diagnosis of Joel's "random shed on my comments": `/Users/joel/src/yaks/.git/config` has `yaks.actor = sched-1`, which the farm worktree also reads, so his own writes are stamped `sched-1`.
3. Heartbeats: [yaks-78d6](/yaks/yaks/78/yaks-78d6.md) (new).
4. Skill word budget: [yaks-7b92](/yaks/yaks/7b/yaks-7b92.md) (existing; numbers decided on yaks-113d).
5. Rework measure: [yaks-89d1](/yaks/yaks/89/yaks-89d1.md) (existing).
6. The person's words: [yaks-6856](/yaks/yaks/68/yaks-6856.md) (new, skill line) and [yaks-02ac](/yaks/yaks/02/yaks-02ac.md) (existing, drafts).

Joel left the order open; the lean was 2, 1, 3, 4, 5, 6.

#### 2026-12-13T20:38:15Z

*tick-1 · kind: move · from: hairy · to: shorn · thread: ksQQfiBAk9FkSlqZkciLJID2cZLOALJkypIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn
