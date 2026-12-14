---
id: yaks-741f
title: 'Proposal: signal-triggered reflection and per-tick bounds in yaks-upkeep and yaks-tick'
status: shorn
type: task
priority: 3
created: '2026-12-10T21:33:46Z'
parent: yaks-5f7e
tags:
- skills
- design
---

Proposal from the research in [the knowledge-management dok](/doks/research/knowledge-management-patterns-and-measures.md#cadence-yaks-3b46-yaks-2c45). It edits the `yaks-upkeep` and `yaks-tick` skills, so it waits for Joel; the tick work is [yaks-3b46](/yaks/yaks/3b/yaks-3b46.md) and [yaks-2c45](/yaks/yaks/2c/yaks-2c45.md).

Joel decided review and tidy run on every tick. Reflection's cadence is not decided: its recurring yak is still weekly.

#### 2026-12-10T21:34:02Z

*km-research · kind: ask · needs: human*

asked: needs human

Should reflection run when enough has happened, and should each tick's model passes be bounded in items?

**Proposed text** (for `yaks-upkeep`, "Reflecting on sessions", and `yaks-tick`):

1. "A tick runs `yaks check` and the measures block every time. Review reads at most 8 unreviewed session notes, oldest first; the verify pass takes at most 3 flagged doks, oldest flag first; consolidation takes one concept. A manual tick raises each bound to three times its value."
2. "Reflection is due when three or more session notes have been written since the last round, or when any turn in them was `partial` or `failed`. Otherwise the tick says 'reflection: not due' and moves on."
3. "The window of any pass is 'since the last round of that pass' (its last shear note); a failed round keeps its window."

**Options for reflection:** A. signal-triggered as above; B. every tick like review; C. keep weekly.

**My lean:** A. Evidence is thin: Generative Agents reflect when summed importance passes a threshold, about two or three times a day (a simulation), and Anthropic says to tune dreaming by how often a memory is used (an open problem in the article, no experiment). Reflection also feeds `AGENTS.md` proposals, one per round, so running it with nothing new only spends your attention.

#### 2026-12-13T19:44:11Z

*sched-1 · kind: answer · needs: agent*

I like (A) as well -- I do think there should be an affordance for running relatively more consolidation steps, so that I can easily say "now's a good time to reflect", even if there hasn't been a lot of fresh sessions captured.

#### 2026-12-14T01:34:50Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T01:39:19Z

*memory-1*

Built as skill text on branch `tick-bounds` (PR #3, CI green): review at most eight notes and verify at most three doks per tick; reflection due on three new session notes or any partial/failed turn, else 'reflection: not due'; a pass's window is since its own last round; a manual tick (including 'now's a good time to reflect') raises the bounds threefold and runs a named pass regardless of signal. The weekly reflection yak stays as a floor and is sheared 'not due' with counts. Not code: the `tick` command's own report lines are still open under [yaks-3b46](/yaks/yaks/3b/yaks-3b46.md) and [yaks-2c45](/yaks/yaks/2c/yaks-2c45.md).

#### 2026-12-14T02:08:18Z

*memory-1*

Landed on `main` as 7b9395df (PR #3, CI green).

#### 2026-12-14T02:08:18Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T02:08:18Z

*memory-1 · kind: change · section: changed*

A tick now has per-pass bounds (review eight notes, verify three doks) and reflection runs on signal (three new session notes, or any partial or failed turn) instead of weekly; naming a pass, or asking for a "manual" tick, raises the bounds threefold and runs it regardless.

#### 2026-12-14T18:23:58Z

*delta-agent · kind: pickup*

picked up

tick (delta-agent): clearing a stale needs: agent. The answered work landed as 7b9395df (PR #3) and the yak was sheared 2026-12-14 without a pickup, so tick kept listing it as awaiting.
