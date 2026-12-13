---
id: yaks-dab7
title: 'AGENTS.md: after a schema bump, install the last pre-bump build, not main'
status: hairy
type: task
priority: 3
created: '2026-12-09T03:42:35Z'
tags:
- docs
- skills
---

Proposal from reflection round 2 (the weekly reflection yak). Two sessions deviated by hand from `AGENTS.md`'s "Hand the human a build to try", which says to `cargo install --path .` after landing a significant change:

- [2026-11-15](/sessions/2026/11/linkplan-lead-2026-11-15-0845-schema-9-migration-rehearsed-and.md): installed the tree "deliberately as the schema-8 build, so the real farms still open until they are migrated" (a `partial` turn).
- [2026-11-18](/sessions/2026/11/sources-triage-2026-11-18-0008-source-layout-triage-swarm-schema-10.md): "A schema bump makes `cargo install` of `main` lock you out of an unmigrated farm. Until the human migrates, install the last pre-bump commit instead."

Friction this targets: the rule as written is wrong exactly when it matters most, and each session had to rediscover the exception. The next round checks the new notes for it (recurred or gone).

#### 2026-12-09T03:42:46Z

*memory-1 · kind: ask · needs: human*

asked: needs human

Proposed addition to `AGENTS.md`, in "Hand the human a build to try", straight after the `cargo install --path .` block:

> **After a schema bump** (`store::SCHEMA` changed in the landing), do not install `main`: that build refuses every farm that has not been migrated, including the human's. Install the last commit before the bump instead (`cargo install --path . --locked` from that commit's worktree), say so in the landing report, and tell the human to install the new tree right before running `yaks migrate`.

Lean: yes. It is the one place both sessions looked for the rule, and it changes nothing else. Instruction files are never edited by reflection, so this is yours to accept, change or reject; I have not touched `AGENTS.md`.

#### 2026-12-13T19:47:36Z

*sched-1 · kind: answer · needs: agent*

SGTM

#### 2026-12-13T20:39:02Z

*tick-1 · kind: pickup*

picked up

tick-1: applying the accepted text to AGENTS.md

#### 2026-12-13T20:39:03Z

*tick-1 · kind: checkpoint · branch: tick-agents-schema-bump*

The accepted text is in `AGENTS.md`, "Hand the human a build to try", on branch `tick-agents-schema-bump` (commit 67f52936, one paragraph, on top of v0.0.45) in this thread's worktree. It names `farmschema::SCHEMA`, where the constant lives now, instead of the proposal's `store::SCHEMA`. Not merged to `main` and not pushed: landing is Joel's call. Shear it once it lands.
