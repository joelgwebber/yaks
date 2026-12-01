---
id: yaks-7d57
title: 'Trial: cheaper-model workers follow the sync, heartbeat, actor and branch-checkpoint conventions'
status: hairy
type: task
priority: 2
created: '2026-10-31T15:57:06Z'
updated: '2026-11-01T22:53:27Z'
parent: yaks-039b
depends_on:
- yaks-0071
tags:
- skills
- agent
---

Joel (2026-10-31): before building tooling such as `yaks checkpoint`, run experiments with workers on cheaper models (e.g. Sonnet) and see whether they follow the conventions by hand.

## What to observe

- Do they `yaks sync` after every batch of yak writes, especially on a cloud runner or another machine?
- Do they write heartbeat notes often enough for `stale` to mean dead?
- Do they set `YAKS_ACTOR`, so each thread writes under one stable name?
- Do they push their worker branch to `origin` and note the branch and sha, in the order push, record, sync?

## Shape

- At least one run on a Delta cloud runner and one local, a few workers each, on real yaks.
- Score each convention per worker from the farm and the remote afterwards: `yaks log --by <worker>`, sync times against write times, branches on origin against the shas the notes name.
- Record a `Decision:` per convention: rule is enough, or needs a tool.

#### 2026-10-31T16:55:10Z

*yakherd*

First observations from the 2026-10-31 local run (three LiteLLM Sonnet workers) are on `yaks-039b`'s wave-2 note. Short version: stable `YAKS_ACTOR` names everywhere; notes at milestones rather than on a clock; sync untested (same machine). A cloud-runner run is still needed for the sync and checkpoint conventions.

#### 2026-10-31T17:12:34Z

*yakherd*

Pre-trial finding (`yaks-4728` end-to-end check): the obvious branch naming `yaks/<worker>/...` fails outright beside a branch farm. The skills now warn and `update --meta branch=` warns, so the trial should check that workers pick a different prefix.

#### 2026-11-01T01:10:23Z

*yakherd*

Trial run started by Joel, 2026-11-01: memcraft cloud runner thread `ksQQOn_lPggNQrKkBKNvXOzaN5LOADYRe5IBxBCA0aLJyrhJPreUvVwLftHG`, new yaks `mem-4fcd`, `mem-f4c5`, `mem-f5cf`.

Confounds to read results against:

- **Old skills.** memcraft commits its skills at 0.0.24 (`yaks skills status` there says stale). The runner loads skills from the repo, not the binary, so it is following the pre-`yaks-0071` rules: no `YAKS_ACTOR` rule, sheds described as checkouts, sync only at milestones. Project-local skills are never auto-synced. Its binary comes from `npm i -g @j15r/yaks`, so 0.0.27 after the wipe.
- **The runner was wiped a third time** at the start of this run. Farm writes made before its next `yaks sync` are lost with each wipe.
- **Bootstrap.** The farm worktree on the runner is made by hand in `scripts/runner-setup.sh`, because yaks refuses to on a bare host (filed separately).

#### 2026-11-01T01:20:46Z

*yakherd*

Check at 2026-11-01 ~01:20Z, after Joel updated the runner's skills (`yaks skills install --user`, so `~/.agents/skills` is 0.0.27; the repo's `.agents/skills` is still 0.0.24) and told it to re-read them:

- **Stable name:** it writes as `herd`, set by itself. No `delta:` stamps since. ✓
- **Sync:** each batch reached `origin/yaks` within a minute (`7aa7ab7`, `c798dc6`, `8249341`, `25e3515`). ✓
- **Design questions as asks:** one numbered ask each on `mem-4fcd`, `mem-f4c5` and `mem-f5cf` (`kind: ask` metadata), instead of chat. ✓
- **Breakdown:** 14 child yaks, with dependencies; it claimed the two foundation yaks (`mem-56d9`, `mem-8d69`) itself as prep. `yaks sheds` on the laptop shows `herd active` with both claims and the three asks.
- **Not yet observed:** workers (none spawned yet), checkpoint branches, landed notes, heartbeat cadence.
- **Risk:** workers in subthreads that load skills with the `skill` tool get the repo's 0.0.24 copies, unless the repo is updated or the brief carries the rules.

#### 2026-11-01T15:37:48Z

*yakherd*

Report from the runner yakherd (`herd`, later `delta:herd`), about 8 workers in:

- **Naming:** split three ways (`herd`, `door-1`/`tgt-1`, `delta:Web Deploy v0`) because `export YAKS_ACTOR` doesn't survive fresh shells. Filed with a design ask (`yaks-039b` child).
- **Workers dying:** workers died silently with each runner wipe (4 wipes). The farm lost nothing, because it was synced after every batch.
- **Landing:** `yaks land` worked, including conflict resolution and `--continue`.
- **Thread tools:** unavailable on the runner, so liveness came from note age only.
- **Possible Delta isolation leak:** an isolated worker's new file appeared as an external edit in the herd's worktree. The runner is investigating; that's a Delta question, not yaks.

#### 2026-11-01T15:37:57Z

*yakherd*

Correction to the last note: not a Delta isolation leak. A worker edited the herd's checkout by absolute path (details on `yaks-6344`).

#### 2026-11-01T15:38:30Z

*yakherd*

Resolved: Joel committed the 0.0.27 skills to memcraft as `48ed523` (on `origin/main`), so subthread workers get current skills too. The 0.0.24 copies I reported were from before that push.

#### 2026-11-01T22:53:27Z

*yakherd*

Observed memcraft across a cloud → local → cloud runner switch (farm synced 2026-11-01 ~22:50Z; coordinator now `herd-memcraft`).

## Worked

- **Names:** the coordinator renamed itself `herd-memcraft` (specific, no overlap); dead workers came back under fresh names (`paint-3`, `menu-2`, not `paint-2` again). Moves carry `thread:`.
- **Recovery:** the herd finished door-2's stopped worktree itself, landed `0a53ca6` with recorded evidence, and sheared mem-1457. Before respawning it noted what paint-2 had reached and that menu-1 was lost; each new worker's first note names its checkout and base commit.
- **Farm:** synced within minutes of each change (`sheds`: origin/yaks changed 21m ago). `doctor` clean, no family violations, inbox empty. Project skills on `main` are 0.0.28 (`de1a0d8`).

## Gaps

1. **Checkpoints never pushed:** paint-2 and menu-1 left no `wip/` branch on origin, so their work was redone from scratch. paint-3 ("Checkpoint commit local") and menu-2 (`6762cae`, on no remote branch) repeat it. Filed [yaks-ab81](/yaks/yaks/ab/yaks-ab81.md).
2. **Stale claims not reconciled:** mem-dc6b (`delta:herd`, "worker not started yet", 6h), mem-4fcd and mem-c910 (old `herd`, 7h, "treating as dead pending Joel's go-ahead") are still `shaving`; mem-f5cf is a hairy parent over shaving mem-dc6b (pre-0.0.28; `shave` would now lift it). The old `herd` / `delta:herd` rows stay in `sheds` because of them.
3. **No version reports:** no note records `yaks --version` or `skills status`, so the runners' binary version is still unconfirmed ([yaks-ec00](/yaks/yaks/ec/yaks-ec00.md)).