---
id: yaks-dad8
title: Review session notes
status: hairy
type: task
priority: 3
created: '2026-11-10T17:57:09Z'
tags:
- meta
needs: agent
due: 2026-12-23
every: P1W
wake: agent
regrown: 2026-12-16T05:00:35Z
---

Review the unreviewed session notes and the week's yak notes (the yaks-upkeep skill, "Reviewing session notes"): keep what they learned in doks, file the work they found, `yaks session promote` each, shear with the account. This farm tracks yaks itself, so yaks friction becomes a yak here, not a feedback dok.

#### 2026-12-09T03:38:52Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-09T03:40:17Z

*memory-1*

Round 1 of the weekly review, run by memory-1 at Joel's request (the first review round; the farm's clock says 2026-12-09, so it is a month late).

## Session notes (8 of 17 unreviewed; the cap is 8 a round)

I took the eight oldest. Seventeen were unreviewed because the old `reviewed:` field was really the written time (yaks-3b52 renamed it `written:`), so no note before this round had been reviewed.

- `herd-upkeep-2026-11-06-0008`: nothing to keep. Its design is in [/doks/design/session-reflection.md](/doks/design/session-reflection.md) and the docs; its lessons are tracked (yaks-525b) or in [/doks/lessons.md](/doks/lessons.md).
- `herd-upkeep-2-2026-11-06-1904`: nothing to keep. Joel's five reflection decisions are in the design dok; the parallel-landing lesson is in `lessons.md`.
- `herd-stars-2026-11-07`: nothing to keep. Its lessons are in `lessons.md`, and the `cargo fmt` one was fixed by mechanism (yaks-b89d).
- `memory-1-2026-11-08` (mine): nothing to keep; findings are in [/doks/research/agent-memory-dreaming.md](/doks/research/agent-memory-dreaming.md).
- `herd-unlock-2026-11-10-1910`: nothing to keep. The cross-farm feedback and cheaper-model preferences became yaks-20fe and yaks-2788, and are now in the skills.
- `herd-unlock-2026-11-10-2204`: nothing to keep as a fact. "Check a CLI change against a copy of the farm" is a lesson; left for reflection.
- `herd-unlock-2026-11-10-2300`: one item moved: the `npx` ETARGET lag after a publish is a code-repo doc change, filed as [yaks-74b8](/yaks/yaks/74/yaks-74b8.md). The rest is already tracked (yaks-d426, yaks-2788).
- `linkplan-lead-2026-11-15`: nothing to keep; [/doks/howto/migrate-a-farm.md](/doks/howto/migrate-a-farm.md) already has the clone rehearsal, the bare-clone origin and `stray-layout`.

All eight promoted. Nine remain unreviewed for the next round: `sources-triage` (2), `herd-files` (4), `noslop-1`, `research` and `rex-research` (2026-12-08).

## Yak notes (a week, 2026-12-02 to 2026-12-09)

372 notes, 14 with a `Decision:` (the lens/tab/pin/search arc, schema 12, the `refs` work). All are product decisions that live in code, `docs/` and each yak's `kind: change` note, which the release doks collect. Nothing to move into a dok.

## Left alone

- Friction with `yaks verify` falling back to the config default (herd-unlock-2204) is too vague to file; not filed.

#### 2026-12-09T03:40:17Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-10T19:58:15Z

*memory-1 · kind: move · from: shorn · to: hairy*

moved: shorn -> hairy

#### 2026-12-10T19:58:15Z

*memory-1 · kind: regrow · occurrence: '2026-12-09'*

regrew for the 2026-12-09 occurrence (3 skipped)

#### 2026-12-10T19:58:15Z

*memory-1 · kind: request*

requested: needs agent

Recurring: regrew for the 2026-12-09 occurrence. Its description is the standing instruction.

#### 2026-12-13T20:29:39Z

*tick-1 · kind: pickup*

picked up

tick-1: reviewing the 11 unreviewed session notes and the yak notes since 2026-12-09

#### 2026-12-13T20:33:04Z

*tick-1*

Round 2 of the review, run by tick-1 in a `yaks tick` round (2026-12-13). The backlog is drained: 11 notes reviewed (the 9 left by round 1 and two since), none unreviewed.

## Session notes

- `sources-triage-2026-11-18-0008`: nothing to keep. Its lessons are already in [/doks/lessons.md](/doks/lessons.md) (re-run it yourself, measure first, schema bumps) and the schema-bump one is now [yaks-dab7](/yaks/yaks/da/yaks-dab7.md); the safety-filter one is a harness quirk.
- `sources-triage-2026-11-18-0100`: nothing to keep ("extend a command, don't add a verb" is already how the CLI is shaped).
- `herd-files-2026-11-19-0413`: nothing to keep. The seam is in [/doks/design/files-directories-archives.md](/doks/design/files-directories-archives.md); headless tab counting is [yaks-3dae](/yaks/yaks/3d/yaks-3dae.md).
- `noslop-1-2026-11-21`: nothing to keep. Findings in [/doks/research/no-ai-slop-manifesto.md](/doks/research/no-ai-slop-manifesto.md); the stale status read is [yaks-879e](/yaks/yaks/87/yaks-879e.md) (shorn); `source add` outside a checkout is [yaks-76a3](/yaks/yaks/76/yaks-76a3.md).
- `herd-files-2026-11-22-0016`: nothing to keep. The LFS finding (`github.com/.../raw/<sha>` serves LFS, `raw.githubusercontent.com` does not) is in [/doks/design/changelog.md](/doks/design/changelog.md); `GIT_TRACE` is in lessons.
- `herd-files-2026-11-22-2348`: nothing to keep; the CI `GIT_CONFIG_GLOBAL` fix lives in the code (`src/git/mod.rs`, `tests/attribution.rs`).
- `herd-files-2026-11-22-2351`: nothing to keep; "the reported case" is in lessons, `session note` gaps are [yaks-b6e3](/yaks/yaks/b6/yaks-b6e3.md).
- `research-2026-12-08-2101` (Trama): **two items moved.** JavaScript-rendered pages: a new section in [/doks/howto/fetching-web-and-x-sources.md](/doks/howto/fetching-web-and-x-sources.md#a-javascript-rendered-page-worked-in-a-browser) (last round left this one for review). Trama's path-scoped decision lookup: noted as prior art on [yaks-64c4](/yaks/yaks/64/yaks-64c4.md#2026-12-13t203103z), the report itself being only in that thread.
- `rex-research-2026-12-08-2104`: nothing to keep; [/doks/research/rex-terminal-integration.md](/doks/research/rex-terminal-integration.md) and the [yaks-9551](/yaks/yaks/95/yaks-9551.md) family hold it.
- `memory-1-2026-12-09-0344`: nothing to keep; its lessons are friction already filed ([yaks-f8f7](/yaks/yaks/f8/yaks-f8f7.md)) or for reflection (stale worktree skill; take paths from `--json`).
- `memory-1-2026-12-10-2107`: nothing to keep; the epic [yaks-5f7e](/yaks/yaks/5f/yaks-5f7e.md) holds it.

All 11 promoted.

## Yak notes (2026-12-09T03:45Z to now)

50 notes, by memory-1, km-research and Joel (as `sched-1`). No `Decision:` notes. The research ([yaks-59fe](/yaks/yaks/59/yaks-59fe.md), shorn) is in [its dok](/doks/research/knowledge-management-patterns-and-measures.md). Joel's five answers today (yaks-113d, 5cda, 741f, dab7, a1dc) are decisions on those yaks, and they are the work this tick hands on; nothing to copy into a dok until they are built.

## Left alone

- Leftover in the window: friction "`yaks dok set --old` needs `--old=...` when the text starts with `-`" (herd-files 11-19) is clap's standard behaviour; not filed.

#### 2026-12-13T20:33:05Z

*tick-1 · kind: move · from: hairy · to: shorn · thread: ksQQfiBAk9FkSlqZkciLJID2cZLOALJkypIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-12-14T18:26:14Z

*delta-agent*

Review in the 2026-12-14 tick (delta-agent), ahead of this yak's due day. One unreviewed note: `memory-1-2026-12-13-2345` (reading the first tick round): nothing to keep in a dok; its findings are on [yaks-e46c](/yaks/yaks/e4/yaks-e46c.md#2026-12-13t234446z) and its friction is filed (yaks-072c, yaks-d061, yaks-1cb8, yaks-b0c7). Promoted. Yak notes since 2026-12-13T20:36Z: the PR work of 2026-12-14 (PRs #1-#4 landed, #5-#7 open), Joel's SGTM on [yaks-78a2](/yaks/yaks/78/yaks-78a2.md); no `Decision:` notes, nothing to move into a dok until the open PRs land.

#### 2026-12-16T05:00:35Z

*Joel Webber · kind: move · from: shorn · to: hairy*

moved: shorn -> hairy

#### 2026-12-16T05:00:35Z

*Joel Webber · kind: regrow · occurrence: '2026-12-16'*

regrew for the 2026-12-16 occurrence (0 skipped)

#### 2026-12-16T05:00:35Z

*Joel Webber · kind: request*

requested: needs agent

Recurring: regrew for the 2026-12-16 occurrence. Its description is the standing instruction.
