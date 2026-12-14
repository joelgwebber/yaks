---
id: yaks-113d
title: 'Proposal: bring the always-loaded text under a budget (AGENTS.md and the yaks skill)'
status: shorn
type: task
priority: 3
created: '2026-12-10T21:33:46Z'
parent: yaks-5f7e
tags:
- skills
- design
needs: agent
---

Proposal from the research in [the knowledge-management dok](/doks/research/knowledge-management-patterns-and-measures.md#always-loaded-set-yaks-7b92). It edits `AGENTS.md` and a skill, so it waits for Joel; the check that measures the budget is [yaks-7b92](/yaks/yaks/7b/yaks-7b92.md).

Measured 2026-12-10 (git history of the code checkout): `AGENTS.md` 9.6 KB (10-21), 13.0 KB (11-10), 20.5 KB and 332 lines now; the `yaks` skill 12.8 KB, 32.4 KB, 44.5 KB and 322 lines now. Both are read by every session. Claude Code's own guidance is under 200 lines per instruction file.

#### 2026-12-10T21:34:02Z

*km-research · kind: ask · needs: human*

asked: needs human

Which way do we bring the always-loaded text under a budget, and at what numbers?

**Options**

- **A. Split** the `yaks` skill into a core (workflow, hard rules, the command map, note rules; about 30 KB) and a second bundled skill, `yaks-reference` (task format, filtering syntax, link grammar details, due dates and recurring yaks), loaded on demand. Trim `AGENTS.md` to about 200 lines and 13 KB by replacing the layout and architecture paragraphs an agent can read from the code with one link each. Needs the new skill in `BUNDLED` in `src/skills.rs`.
- **B. Trim in place**: delete repeated prose in both files, no new skill.
- **C. Do nothing now**: build only the check and the tick-report line, and let the trend decide.

**Budget numbers (leans):** `AGENTS.md` 200 lines and 13 KB (20.5 KB now); `yaks` skill 30 KB (44.5 KB now); skill catalog descriptions 4 KB (3.0 KB now); `lessons.md` 50 lines (kept).

**Check:** a `yaks check` finding per file over budget plus a line in the tick report, not a failing test (a test blocks unrelated work; the farm's rule is that checks advise).

**My lean:** A, with the numbers above and the advice finding. Evidence: the independent study found context files raised cost about 20% and that repository overviews did not help; the vendor's claim that length lowers adherence has no data on our models, so I argue from cost and derivability, not adherence. If you want less churn, C first and decide at the second trend point.

#### 2026-12-13T18:17:45Z

*sched-1 · kind: answer · needs: agent*

That sounds like a solid plan to me. Let's see how that works out.

#### 2026-12-14T02:08:35Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T02:15:48Z

*memory-1*

Half one: the skill split is PR #5 (branch `always-loaded`; CI green on rerun after one unrelated flake, filed). The `yaks` skill goes from 44.5 KB to 34.9 KB; the lookup material (filters, note metadata, task format and due dates, the full link grammar) is the new tenth skill `yaks-reference`, loaded on demand. Short of the 30 KB lean: the rest is the workflow, hard rules, note-writing rules and the command map the proposal keeps in the core. Half two: trim `AGENTS.md` (20.5 KB) by moving the layout and deep build notes into a design dok.

#### 2026-12-14T02:47:59Z

*memory-1*

PRs #5 (split yaks skill, new yaks-reference) and #6 (AGENTS.md trim) are CI-green and waiting for Joel's OK to merge; shear after they land.

#### 2026-12-14T21:23:51Z

*memory-1*

Landed (PRs 5, 6): the yaks skill is 34.9 KB (was 44.5), exact syntax is in the new bundled yaks-reference skill; AGENTS.md is 13.6 KB (was 20.5), the module map is the dok doks/design/code-layout.md.

#### 2026-12-14T21:23:51Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T21:23:51Z

*memory-1 · kind: change · section: changed*

The `yaks` skill is smaller: filters, task format, note metadata and the full link grammar moved to a new bundled skill, `yaks-reference`, that an agent reads when it needs the exact syntax.
