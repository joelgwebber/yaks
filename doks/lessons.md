---
type: topic
title: 'Lessons: how to work in this project'
created: '2026-11-10T17:56:26Z'
tags:
- skills
- meta
description: 'Read at every session start: short rules learned across sessions, kept by the weekly reflection round.'
---

# Lessons: how to work in this project

Kept by the weekly reflection round (the `yaks-upkeep` skill, "Reflecting on sessions"); read at session start. Budget: about 50 lines.

## Rules

- Parallel workers: name each worker's files and its part of any shared section in the brief; if two must edit one line (a doc table row, a dispatch arm, snapshots), land them as one serial arc, and regenerate snapshots rather than hand-merge them. ([detail](#landing-parallel-workers))
- Re-run every worker's change yourself with your own build, in a scratch copy of the farm; rasterize and look at regenerated docshots. ([detail](#re-run-it-yourself))
- Measure before blaming or optimizing: `GIT_TRACE` for git spawns, a timing on the real input. ([detail](#measure-first))
- A schema bump locks an unmigrated farm out of `main`'s build: install the last pre-bump commit until the human migrates. ([detail](#schema-bumps-and-installs))
- When a fix explains a different trigger than the one reported, say so and keep the reported case open. ([detail](#the-reported-case))

## Landing parallel workers

- **Rule:** briefs that name files per worker and tell an overlapping pair which part each owns landed seven workers with no conflicts; symbol-scoped briefs alone did not.
- **How we know:** conflicts at every landing ([2026-11-06](/sessions/2026/11/herd-upkeep-2-2026-11-06-1904-wrapping-up-yaks-1c89-tools-refs.md), [2026-11-07](/sessions/2026/11/herd-stars-2026-11-07-2025-starred-batch-13-yaks-shorn-with-sonnet.md)); none with the template ([2026-11-10](/sessions/2026/11/herd-unlock-2026-11-10-2204-second-starred-batch-seven-workers-all.md)); a hand-resolved cherry-pick left conflict markers in 28 snapshots ([landing note](/yaks/yaks/60/yaks-60ad.md#2026-12-03t001315z)).
- **Seen:** 2026-12-03

## Re-run it yourself

- **Rule:** a cheap worker's tests pass more often than its feature works. Run each change with your own build against a copy (`cp -R "$(yaks path)"` plus `YAKS_DIR`): a run on the real farm created a real yak.
- **How we know:** holes only a real run found in four sessions ([2026-11-10](/sessions/2026/11/herd-unlock-2026-11-10-2204-second-starred-batch-seven-workers-all.md), [2026-11-18](/sessions/2026/11/sources-triage-2026-11-18-0008-source-layout-triage-swarm-schema-10.md), [2026-11-19](/sessions/2026/11/herd-files-2026-11-19-0413-files-directories-and-archives-one-seam.md), [2026-11-22](/sessions/2026/11/herd-files-2026-11-22-0016-changelog-research-design-and-the.md)); an unseen key change emptied docshot scenes ([2026-11-07](/sessions/2026/11/herd-stars-2026-11-07-2025-starred-batch-13-yaks-shorn-with-sonnet.md)).
- **Seen:** 2026-11-22

## Measure first

- **Rule:** the YASS slowness was an 842 KiB text, not the file list everyone suspected; `GIT_TRACE=<file>` and a count of `built-in: git` lines finds git-spawn hot spots without a shim.
- **How we know:** [2026-11-18](/sessions/2026/11/sources-triage-2026-11-18-0008-source-layout-triage-swarm-schema-10.md), [2026-11-22](/sessions/2026/11/herd-files-2026-11-22-0016-changelog-research-design-and-the.md).
- **Seen:** 2026-11-22

## Schema bumps and installs

- **Rule:** `AGENTS.md` says to `cargo install` after landing; after a schema bump that locks the human's real farms out. Install the last pre-bump commit, and tell the human to install the new tree right before `yaks migrate`.
- **How we know:** both sessions did it by hand ([2026-11-15](/sessions/2026/11/linkplan-lead-2026-11-15-0845-schema-9-migration-rehearsed-and.md), [2026-11-18](/sessions/2026/11/sources-triage-2026-11-18-0008-source-layout-triage-swarm-schema-10.md)).
- **Seen:** 2026-11-18

## The reported case

- **Rule:** a fix whose cause needs an anchor, for a report that said "no anchor", is not the reported case fixed. Say it in the shear note and leave the case open until someone confirms.
- **How we know:** a `partial` turn ([2026-11-22](/sessions/2026/11/herd-files-2026-11-22-2351-link-handling-round-2-and-landing-yaks.md)).
- **Seen:** 2026-11-22
