---
id: yaks-5cda
title: 'Proposal: name the home of a product fact, and narrow the ''update every surface'' rule'
status: shorn
type: task
priority: 3
created: '2026-12-10T21:33:46Z'
parent: yaks-5f7e
tags:
- skills
- design
---

Proposal from the research in [the knowledge-management dok](/doks/research/knowledge-management-patterns-and-measures.md#testing-the-owners-claim). It edits `AGENTS.md` ("Keeping docs current"), so it waits for Joel; the consolidation work is [yaks-a5f7](/yaks/yaks/a5/yaks-a5f7.md).

"Each concept gets one main home" and `AGENTS.md`'s rule that a user-facing change updates `docs/`, the bundled skills, the in-app help and the README in the same change put one fact in four to six places on purpose. Consolidation cannot reduce overlap on product facts until one surface is named the home.

#### 2026-12-10T21:34:02Z

*km-research · kind: ask · needs: human*

asked: needs human

Which surface is the home of a product fact, and may `AGENTS.md`'s "Keeping docs current" rule be narrowed?

Today the rule says: when a CLI command, flag, TUI key or workflow changes, update `docs/`, `README.md`, the bundled skills, the clap `--help` and the in-app help in the same change. That is deliberate parity, and it writes each fact into four to six places.

**Options**

- **A. `docs/` is the home** of user-facing behavior; `--help` and the TUI help are the short generated or hand-kept forms; skills carry only what an agent must act on and link to `docs/` for the rest. Proposed `AGENTS.md` text: "A user-facing change updates its home in `docs/` and its in-app help (`--help`, TUI keys) in the same change. A skill or the README changes only if an agent's or newcomer's *procedure* changed; it links to `docs/` and does not restate it."
- **B. Keep parity everywhere**, and have consolidation skip product facts.
- **C. Skills are the home** for agent-facing behavior and `docs/` for human-facing behavior, each linking to the other for the shared parts.

**My lean:** A. Parity everywhere is why the `yaks` skill is 44.5 KB: the research found redundancy that restates existing docs cost about 20% more per task and gained nothing (ETH Zurich study), and one cadence is stated in eight files today. Risk: skills read in other projects cannot follow a link into this repo's `docs/`, so for those the skill keeps the short form and the command to run.

#### 2026-12-13T18:11:37Z

*sched-1 · kind: answer · needs: agent*

I think (A) makes sense as well. As much DRY as we can get with this structure. Worth thinking about how this plays into the doc rethink in [yaks-8697](/yaks/yaks/86/yaks-8697.md) as well.

#### 2026-12-14T01:35:43Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T01:39:19Z

*memory-1*

Applied to `AGENTS.md` on branch `docs-home` (PR #4, CI green), option A as Joel accepted it: `docs/` is the home of a product fact; skills and the README change only when a procedure did and link to `docs/`. The per-kind mechanics are unchanged. Open: the matching trim of the `yaks` skill (the answered [yaks-113d](/yaks/yaks/11/yaks-113d.md)) and the docs restructuring in [yaks-8697](/yaks/yaks/86/yaks-8697.md).

#### 2026-12-14T02:08:18Z

*memory-1*

Landed on `main` as 530c4d17 (PR #4, CI green).

#### 2026-12-14T02:08:18Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T02:08:18Z

*memory-1 · kind: change · section: none*

No user-facing change.

#### 2026-12-14T18:23:57Z

*delta-agent · kind: pickup*

picked up

tick (delta-agent): clearing a stale needs: agent. The answered work landed as 530c4d17 (PR #4) and the yak was sheared 2026-12-14 without a pickup, so tick kept listing it as awaiting.
