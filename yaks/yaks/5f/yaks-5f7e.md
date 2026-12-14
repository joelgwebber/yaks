---
id: yaks-5f7e
title: 'Knowledge loop: tick-driven review, consolidation and cross-linking, with a measurable payoff'
status: shaving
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

#### 2026-12-10T21:06:31Z

*memory-1*

Children filed 2026-12-10 (memory-1), in dependency order:

- [yaks-59fe](/yaks/yaks/59/yaks-59fe.md) research: patterns and how to know they work (gates the three marked *after research*)
- [yaks-e46c](/yaks/yaks/e4/yaks-e46c.md) entry points: skills `yaks-tick` and `yaks-session` (with [yaks-d426](/yaks/yaks/d4/yaks-d426.md), same gap)
- [yaks-3b46](/yaks/yaks/3b/yaks-3b46.md) review and tidy ride every tick
- [yaks-2c45](/yaks/yaks/2c/yaks-2c45.md) tick notices sessions with no note
- [yaks-83e6](/yaks/yaks/83/yaks-83e6.md) verify pass for flagged doks, may rewrite prose
- [yaks-5f7d](/yaks/yaks/5f/yaks-5f7d.md) reflection and review read beyond session notes, with [yaks-f8f7](/yaks/yaks/f8/yaks-f8f7.md) the log filter
- [yaks-a5f7](/yaks/yaks/a5/yaks-a5f7.md) consolidation: one home per concept (after research)
- [yaks-7b92](/yaks/yaks/7b/yaks-7b92.md) always-loaded set and budget (after research)
- [yaks-89d1](/yaks/yaks/89/yaks-89d1.md) measure the loop (after research)
- small: [yaks-78a2](/yaks/yaks/78/yaks-78a2.md) `code-moved` and research doks, [yaks-6d26](/yaks/yaks/6d/yaks-6d26.md) trim knowledge-store, [yaks-8aa7](/yaks/yaks/8a/yaks-8aa7.md) stale skills-install help

#### 2026-12-10T21:12:56Z

*memory-1 · kind: move · from: hairy · to: shaving · child: yaks-e46c · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-10T21:37:13Z

*memory-1*

Status 2026-12-10 (memory-1):

- **Research done** ([yaks-59fe](/yaks/yaks/59/yaks-59fe.md), shorn): [/doks/research/knowledge-management-patterns-and-measures.md](/doks/research/knowledge-management-patterns-and-measures.md), 22 new sources. It marks patterns adopted, rejected or open, and gives a recommendation for each of [yaks-a5f7](/yaks/yaks/a5/yaks-a5f7.md), [yaks-7b92](/yaks/yaks/7b/yaks-7b92.md), [yaks-89d1](/yaks/yaks/89/yaks-89d1.md), [yaks-83e6](/yaks/yaks/83/yaks-83e6.md), [yaks-3b46](/yaks/yaks/3b/yaks-3b46.md), [yaks-2c45](/yaks/yaks/2c/yaks-2c45.md). I spot-checked its farm measurements against `main` (AGENTS.md 20,483 bytes: matches).
- **Entry points built, not yet gated** ([yaks-e46c](/yaks/yaks/e4/yaks-e46c.md)): branch `skills-tick-session`; `cargo test` could not run in the sandbox.
- **Three asks await Joel** (children of this epic, needs: human): [yaks-113d](/yaks/yaks/11/yaks-113d.md) always-loaded budget and split, [yaks-5cda](/yaks/yaks/5c/yaks-5cda.md) the home of a product fact versus the "update every surface" rule, [yaks-741f](/yaks/yaks/74/yaks-741f.md) signal-triggered reflection and per-tick bounds. The designs for consolidation, the always-loaded check and measurement should wait on the first two.
- Note for the bounds ask: `yaks-tick` as built runs review as three batches of eight per tick; the research recommends eight oldest per tick plus at most three verifies and one consolidation concept. [yaks-741f](/yaks/yaks/74/yaks-741f.md) decides which.

#### 2026-12-13T20:39:03Z

*tick-1*

Tick 2026-12-13 (tick-1): Joel answered all three asks (yaks-113d: A, with the budget numbers and an advisory check; yaks-5cda: A, `docs/` is the home, and see the docs rethink in yaks-8697; yaks-741f: A, plus a way to say "now's a good time to reflect" even with few new notes). They still await an agent, and this tick did not build them, for two reasons:

- **The branch they build on is missing.** [yaks-e46c](/yaks/yaks/e4/yaks-e46c.md) says the `yaks-tick` and `yaks-session` skills are on branch `skills-tick-session`, commit `0c61178d`. Neither exists in `/Users/joel/src/yaks`, in either Delta clone under it, or on origin. The installed copies in `~/.agents/skills/yaks-tick` and `~/.agents/skills/yaks-session` (stamped 0.0.45) are the only trace. yaks-741f rewrites those two skills, and yaks-113d and yaks-5cda rewrite the skills and `AGENTS.md` around them, so recover the branch (or rebuild it from the installed copies) first.
- **Size.** Each one is a multi-file skill and `AGENTS.md` rewrite with a cold-read check, which is work for a working session, not a bounded tick.

#### 2026-12-14T00:35:23Z

*memory-1*

**v0.0.46 released (2026-12-13)** with the entry points: [yaks-e46c](/yaks/yaks/e4/yaks-e46c.md) and [yaks-8aa7](/yaks/yaks/8a/yaks-8aa7.md) shorn. Landed through a pull request so CI was the gate (fmt, the clippy architecture lint and `cargo test --workspace --locked` on the PR and again on the release commit `1e832fd9`), tag `v0.0.46`, release workflow green, all six `@j15r/*` packages at 0.0.46, GitHub Release written from the changelog section. [The release dok](/doks/releases/v0.0.46.md).

Not done here and still open: `cargo install` of the landed tree (the sandbox cannot build; Joel installs it), the `tick-agents-schema-bump` branch with the [yaks-dab7](/yaks/yaks/da/yaks-dab7.md) paragraph (it exists only on Joel's laptop), and the three answered proposals ([yaks-113d](/yaks/yaks/11/yaks-113d.md), [yaks-5cda](/yaks/yaks/5c/yaks-5cda.md), [yaks-741f](/yaks/yaks/74/yaks-741f.md)).

Next, in the order agreed: the verify pass ([yaks-83e6](/yaks/yaks/83/yaks-83e6.md)), then the tick report's backlog lines ([yaks-3b46](/yaks/yaks/3b/yaks-3b46.md)) with the answered signal and bounds rule.

#### 2026-12-14T21:55:22Z

*memory-1*

2026-12-14: v0.0.47 released with the verify pass, per-tick bounds, always-loaded trims (113d), log filters and the research-sharing steps (f8f7, 5f7d) and pinned-citation skip (78a2). Still open under this epic: 3b46 and 2c45 (tick report lines), a5f7 (consolidation findings), 7b92 (always-loaded budget check), 89d1 (measures), 6d26 (trim knowledge-store, subtract words), 87bf. Also open elsewhere: yaks-6dbd (commit stages everything at the farm root; p2, needs an allowlist-vs-denylist decision) and yaks-a591 (shear without pickup leaves needs: agent).

#### 2026-12-14T23:14:37Z

*memory-1*

2026-12-14 (later): shorn yaks-6dbd (commit stages only owned paths; follow-up yaks-67f8 for a config entry and a check) and yaks-a591 (shave/shorn pick up an agent request). Both unreleased, on main after v0.0.47.

#### 2026-12-14T23:40:03Z

*memory-1*

2026-12-14 (end): shorn 3b46 and 2c45 (tick lines). Still open under this epic: a5f7 (consolidation findings), 7b92 (always-loaded budget check), 89d1 (measures), 6d26 (trim knowledge-store), 87bf; plus 67f8 (stray-files config and check) under 6dbd. Unreleased after v0.0.47: 6dbd, a591, 3b46, 2c45.
