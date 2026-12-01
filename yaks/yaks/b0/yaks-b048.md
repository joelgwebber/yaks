---
id: yaks-b048
title: 'Rewrite the skills for one farm per machine: collapse the farm-mode and environment layers'
status: shorn
type: task
priority: 2
created: '2026-10-18T05:15:36Z'
updated: '2026-10-22T00:59:43Z'
parent: yaks-6a34
depends_on:
- yaks-7bfd
tags:
- skills
---

If the trial ([yaks-6a34](/yaks/yaks/6a/yaks-6a34.md)) holds, the private skill's runtime rules (one live farm, live claims and asks, one writer per yak, workers stage nothing under `.yaks/`) apply to every farm, and the team skill's landing rules move to "the yakherd commits the farm on `farm` and merges it into main". One farm-mode skill, with a short paragraph per remaining difference (private: ids out of git). Cold-read with a cheap scout per the skills README rule. Blocked on the trial's verdict.

#### 2026-10-19T04:30:31Z

*delta:herd-pass*

Audit (herd pass, 2026-10-19), against the skills at v0.0.21. Nothing in `yaks init` writes AGENTS.md boilerplate (grep: no AGENTS/CLAUDE in src/); the yaks sections in canon/hearth/j15r AGENTS.md were hand-written by agents from the skills, so fixing the skills fixes the source, and the repos need a one-time edit (see [yaks-7cd1](/yaks/yaks/7c/yaks-7cd1.md) for giving that guidance a home in the farm instead).

## What is stale
- **yaks** (bundled): Hard rule 2 and "Two workflows" still frame team mode as `.yaks/` committed beside the code, with the farm branch as an exception paragraph; `git ls-files .yaks` as THE mode signal is wrong for a branch farm (prints nothing, which reads as private). "Local-only across machines" (nested repo) and much of the hiding-method list are superseded by a never-pushed farm branch. The sheds/changes/answer@shed rows describe per-shed copies. `preflight` git-state fails on a branch farm's normal uncommitted state (seen at the 0.0.21 landing).
- **yaks-coordinating** (core): section 1 routes on `git ls-files .yaks`; section 3's watch list (`changes <shed>`, `inbox --sheds`, `show --sheds`, `answer <id>@<shed>`) and section 8's answer-in-the-shed rule assume per-shed farms.
- **yaks-coordinating-team**: everything after its first section (claim commits, worker stages `.yaks/<id>.md`, squash with human drift, asks in a shed's copy, provenance via file-follow, PR churn) is the retired model.
- **yaks-coordinating-private**: its runtime rules (one live farm, live claims/asks, one writer per yak, workers stage nothing) are now the universal rules; only "ids out of git" and the YAKS_DIR plumbing are private-specific.
- **yaks-coordinating-delta**: `yaks changes <dir id>`, `inbox --sheds`, `answer <id>@<worker>`, "in a team farm commit the claim", and the stale-yak-copy hazards; land.sh mechanics stay until [yaks-e5fb](/yaks/yaks/e5/yaks-e5fb.md).
- **yaks-coordinating-worktrees**: "team farm: cut the shed after the claim commit; the shed has its own copy of .yaks/".
- **yaks-working**: the team-mode finish (stage `.yaks/<id>.md` with the code).

## Proposed structure (four skills, from eight)
- `yaks` (bundled): one model. The farm is wherever discovery says (`yaks path`); the common case is the farm branch, reached from every checkout. Two orthogonal settings, each one paragraph: is the farm shared (pushed) or private (never pushed / out-of-tree pointer), and may ids appear in commit messages. Workflow, evidence, ask/answer, commands.
- `yaks-tracker` (bundled): unchanged.
- `yaks-working` (opt-in): one finish: never stage `.yaks/`, commit your code (ids in the message if the farm allows), the yakherd commits the farm.
- `yaks-coordinating` (opt-in): one coordinator skill; the private/team split disappears (live claims and asks everywhere), and the environment differences shrink to a section each: git worktrees (cut, file-tool pitfalls) and Delta (spawn, brief, landing by SHA via land.sh / `yaks land`, landing in the human's checkout). If the Delta section stays long, keep `yaks-coordinating-delta` as the one environment companion (it carries land.sh), and drop team/private/worktrees.

Also fold in: [yaks-248d](/yaks/yaks/24/yaks-248d.md) (linking yaks, now stable paths), [yaks-8f2e](/yaks/yaks/8f/yaks-8f2e.md) (large-farm command-line traps), the "every surface" docs (README, docs/*, .agents/skills/README.md, BUNDLED in src/skills.rs + its guard test). Check with the README's cold-read procedure.

Order: decide [yaks-9eaa](/yaks/yaks/9e/yaks-9eaa.md)'s fate for `changes`/`inbox --sheds`/`answer @shed` first (or write the skills as if they are gone), so the skills never teach a command we are about to delete.

#### 2026-10-21T03:30:36Z

*delta:herd-pass*

Joel (2026-10-19), on the proposal above:
- Go with one `yaks-coordinating` and simplify as much as possible ("Yes, please!").
- The skills stop teaching `changes <shed>`, `inbox --sheds`, `show --sheds` and `answer <id>@<shed>` now ("That SGTM"); they are slated for deletion under [yaks-9eaa](/yaks/yaks/9e/yaks-9eaa.md).
- The bundled `yaks` skill gets a brevity pass too: it has grown long-winded and should be slimmed for clarity, not just rewritten for the new model.

#### 2026-10-21T22:54:55Z

*delta:herd-dirs*

moved: hairy -> shaving

#### 2026-10-21T23:11:05Z

*delta:herd-dirs*

First pass written (uncommitted in the delta:herd-dirs checkout, pending Joel's review):

- `yaks` 321 -> 156 lines: one "Where the farm lives" section (branch farm first; team/private/pointer as short bullets), when-to-sync rule, compact command map (sheds/changes/answer@shed/show --sheds/attachment no longer taught), the large-farm xargs trap ([yaks-8f2e](/yaks/yaks/8f/yaks-8f2e.md)), task format trimmed.
- `yaks-working` 153 -> 46: one Finish section with a three-way yak-files rule.
- `yaks-coordinating` 168 -> 93, absorbing the four companions (Delta and worktrees are sections 9-10); companions deleted, retired by [yaks-4c93](/yaks/yaks/4c/yaks-4c93.md).
- `yaks-tracker`: private-farm paragraph updated. Docs: docs/skills.md, docs/README.md, docs/cli.md, README, AGENTS.md, .agents/skills/README.md.

Gate green; skill loads through the real `skill` tool. No cold-read scout yet.

#### 2026-10-22T00:59:43Z

*delta:herd-dirs*

Done. Landed on main:
- `00fbc8c` [yaks-4c93](/yaks/yaks/4c/yaks-4c93.md): retire the four companion skills (RETIRED list, install removes untouched copies).
- `567c64c` first pass: 8 skills to 4, `yaks` 321 -> 156 lines, when-to-sync, large-farm traps.
- `f615cfb` second pass, per Joel: drop the in-tree farm from the skills, `yaks-working` defers to `yaks brief` (18 lines), AGENTS.md 235 -> 181.
- `51549a7` cold-read fixes (cold-read-1, Sonnet scout; all four skills loaded): one commit-id rule by farm visibility, session-start order, `sync --no-push` before publishing, the judge shears, counting recipe. Spun off [yaks-d794](/yaks/yaks/d7/yaks-d794.md) (`path --all` bug).
- `0739dcd` [yaks-f800](/yaks/yaks/f8/yaks-f800.md) (docs/cli.md rows) and `3b1e175` [yaks-8c99](/yaks/yaks/8c/yaks-8c99.md) (one-line --help summaries).

Evidence: full gate (`cargo build --release && cargo test --release --no-fail-fast`) 20 suites green on 3b1e175; `cargo test --bin yaks skills::` 37 passed; real-binary retirement run in a temp dir (3 removed, edited one kept).

#### 2026-10-22T00:59:43Z

*delta:herd-dirs*

moved: shaving -> shorn