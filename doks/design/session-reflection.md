---
type: topic
title: Reflecting on sessions
tags:
- design
- doks
description: 'Why and how the weekly reflection round keeps /doks/lessons.md: what it writes, its budget, how lessons leave.'
---

# Reflecting on sessions

Accepted by Joel (2026-11-06, [yaks-7168](/yaks/yaks/71/yaks-7168.md)); the procedure is the `yaks-upkeep` skill's "Reflecting on sessions". Originally a proposal: the weekly reflection Hearth planned (hearth-3285, never built), split between yaks and an agent harness by the rule the family follows. What can be decided from the files is a command; judgement is the `yaks-upkeep` skill; putting text in front of a model is the harness's.

## What review leaves undone

Review (the `yaks-upkeep` skill) reads one note at a time and moves its facts into doks. It never looks across notes, so it misses what only shows up in a pile of them:

- the same lesson learned twice, as schism's session notes already show (the `#[serde(untagged)]` trap, "look at the frame before calling it done");
- how the turns went over time, from the verdict counts each note already carries;
- friction with a tool, skill or doc that keeps coming back.

Reflection is that cross-note pass. It runs on a schedule, over the notes since the last round, reviewed or not.

## What it writes

- **A lessons dok**, `doks/lessons.md` (`type: topic`): short rules for working in this farm's project, grouped by subject, each citing the sessions it came from. A lesson goes in when two or more sessions taught it, or when one `failed` or `partial` turn did. Lessons that are about the project's subject (how Bevy resolves asset paths) are facts, and review already put them in subject doks; this dok holds how to work. It is edited like any dok: extend, merge duplicates, drop a lesson only with a note saying why.
- **Yaks for friction** with yaks or its skills, filed where the person tracks yaks' own work, as review already does.
- **Proposals, not edits, for instruction files.** A lesson that belongs in `AGENTS.md` or a skill becomes a yak awaiting the human (`yaks ask`), with the proposed text in it. Reflection never edits those files; at most one such proposal per round. This is Hearth's "at most one skill diff per cycle to review".
- **An account** as the recurring yak's shear note: the window, the verdict counts against last round's, last round's fixes (`recurred` / `gone`), lessons added, merged and removed, yaks filed, the proposal if any.

## Budget and demotion

Added 2026-11-10 ([yaks-2b40](/yaks/yaks/2b/yaks-2b40.md), from [the agent-memory research](/doks/research/agent-memory-dreaming.md), sections 2, 4, 5 and 9). The lessons dok is read in full at every session start, so it gets a budget (about 50 lines) and an index shape: a `## Rules` list of one-line rules linking to per-subject detail, each lesson with *how we know* and a *seen* date.

- A lesson leaves three ways: *absorbed* (now in a skill or `AGENTS.md`, or a yak fixed it), *wrong*, or *faded* (not seen for three rounds).
- A lesson already in context that still recurs gets a yak for a mechanism, not more text; the next round checks each such fix and says `recurred` or `gone`.
- The first round ran by hand on 2026-11-10 ([yaks-20ff](/yaks/yaks/20/yaks-20ff.md)).

## Closing the loop

A lessons dok helps only if agents read it. The `yaks` skill gains one line at session start: read `/doks/lessons.md` when the farm has one. A harness with its own memory (Hearth's `core/MEMORY.md`) can instead copy a few universal lessons into what it injects; that copy is the harness's, not yaks'.

## Mechanics yaks needs

- `yaks session list --since <date>`: the round's notes, reviewed or not. `session list --json` plus a `day` filter in the agent works today, so this is a convenience, after [yaks-3f35](/yaks/yaks/3f/yaks-3f35.md)'s changes to `src/sessions.rs` land.
- Nothing else: the dok, the yaks and the asks use existing commands, and the round is a third recurring yak beside review and tidy (weekly, `--wake agent`).

## Stays in Hearth

Injecting memory into a model's context, judging transcripts the farm doesn't hold, and any trust rule about who may change instructions.
