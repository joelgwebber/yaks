---
type: topic
title: 'Pi and several farms: what Pi and Delta give an extension, and a proposal'
created: '2026-12-31T17:16:26Z'
tags:
- pi
- design
---

Research and a proposal for [yaks-d03c](/yaks/yaks/d0/yaks-d03c.md): the Pi extension assumes one farm, the one
git finds from Pi's working directory. This dok records what Pi and Delta actually give an extension (read from
their docs and source, and run where noted), what yaks already offers across farms, and a proposal with the
decisions it needs. Nothing here is built.

## What the extension does today

Every call it makes (the probe, the footer, the widget, the digest, the id index, completion, `/yaks`) runs in
`ctx.cwd`, so `yaks` finds the farm of the repository around it. **One farm; and none when Pi's directory is not
inside a repository.** Run in real Pi (an isolated profile, this checkout's extension): in
`~/src/fs/subtext`, which is not a repository and holds 11 repositories, the extension shows no footer, widget,
digest or completion at all; in `~/src/fs/subtext/sightmap` it shows `yaks 2 shaving · 2 for agents`.

## What Pi gives an extension: one directory

- A session records the working directory it was created in and never changes it (docs/sessions.md).
  `ctx.cwd` and `ctx.sessionManager.getCwd()` are the only directory an extension can ask for. There is no
  workspace, no project list, no "additional directories". (Pi's one use of "workspace roots" is answering MCP
  servers that ask for them: docs/mcp.md.)
- The agent's tools take paths, and **`tool_call` events carry them**: `read`, `edit`, `write`, `grep`, `find`
  and `ls` have `input.path`; `bash` has a command string (a `cd` in it is not reliable to parse). So which
  repositories the agent is really working in is observable from Pi alone.
- **An extension command does not fire the `input` event** (docs/extensions.md, "Extension commands run their
  handler. The `input` event does not fire"). Another extension therefore cannot see `/delta-attach` being typed.
  It can only see what the command changed.
- `pi.events` is a bus between extensions, but nothing publishes a workspace on it.

## What Delta gives: nothing Pi can see

Read from `~/src/delta-plugins/pi` (the version installed here):

- A Delta thread can hold several repositories. `/delta-attach <path>` adds a repository to the thread; **Pi's
  working directory stays what it was** (README: "Pi stays in `web`"). Joining a thread with several repositories
  starts Pi "in their containing directory" (README; the code that picks it is in the Delta app, not the plugin,
  so what that directory is has not been checked here).
- The list lives in the plugin's own state (`thread.checkouts()`, in memory) and, saved, in
  `~/.pi/agent/delta/sessions/<producer-id>.json`, under `checkouts` keyed by directory. That file is Delta's
  private format.
- **Nothing is published to other extensions**: the plugin emits no `pi.events` (only
  `subagent:acknowledge-extension`), sets no environment variable, and the `delta-connected` message it puts in
  the transcript carries the thread URL and nothing else.
- The public surface is the CLI: `delta worktree list --json` lists *this computer's* standalone worktrees with
  `directories[].directory` and `state: mounted`, all threads together, without the cloud. `--thread <t>` scopes
  it to one thread but needs sign-in and Cloud access.
- It is not rare: 3 of the last 10 Delta sessions on this machine had several checkouts (`hearth` with
  `hearth-webber`; `potemkin`, `sightkick` and `sightmap`).

So the answer to "is there a Pi-only affordance for several repositories mapped in?" is **no: Pi has one directory
per session, and Delta's list is private to Delta.** What Pi does give, and no Delta, is the cwd, the directories
under it, and the paths the agent touches.

## What yaks already has

- `yaks farms [<dir>...] --json`: one row per farm, `{name, checkout, farm_path, origin, herds, inbox, error}`.
  With directories it resolves each as `yaks -C <dir> path` does; with none it lists every farm on the machine.
  The docs already describe a harness asking it with its terminals' working directories.
- Any command can be pointed at any farm, from any directory, by `YAKS_DIR=<farm_path>`: checked from `/` for
  `context`, `goto` and `open` against another farm. That includes a farm with no checkout here (Delta's bare
  repositories), and `yaks open` hands `YAKS_DIR` on to the pane it starts.
- `inbox --farm <dir>... | --all-farms` is the one command that already reads several farms.
- Measured (release build, this machine): `farms --json` is about 280 ms whatever the number of directories; per
  directory, `farms <dir>` is about 70 ms (761 ms for the 11 repositories of `subtext`). So one table read, then
  match paths against `checkout` in the extension, and `farms <dir>` only for a path outside every known checkout.

## Proposal (for discussion)

**Farms in play**, built from layers, cheapest and most certain first:

1. **cwd's farm**: the primary, as today.
2. **A workspace folder**: when cwd is in no repository, the farms whose checkout is under it (the Delta
   "containing directory", and a plain `pi` started in `~/src/fs/subtext`).
3. **What the agent touches**: the `path` of its file tools, matched to a farm, added the first time one is seen.
4. **Said outright**: a `farms` list in Pi's settings (names or directories), for the case nothing else finds.
5. **Delta, later and only if asked**: an upstream request that Delta emit its checkouts on `pi.events`. Until
   then 1-4 cover its multi-repository threads without knowing about Delta.

Every read goes to a farm as `YAKS_DIR=<farm_path>`, in parallel, so the extension needs no new yaks command to
read several farms. The surfaces:

| Surface | With one farm | With several |
|---|---|---|
| Enabled | the farm of cwd | any farm in play; "no yaks farm" only when none is |
| Footer | as today | one segment per farm that has something to say, named; the single-farm line is unchanged |
| Widget | the yaks this session holds | across farms, each prefixed by its farm's name |
| Digest | `yaks context` | the primary in full, each other farm as a short block, and how to address it (`yaks -C <checkout>` or `YAKS_DIR`) |
| Completion | one `goto` | `goto` over every farm in play, ranked together, a row naming its farm when there are several |
| `/yaks <id>` | opens it | the id's herd prefix says which farm (`farms` lists each farm's herds); a dok or view takes `--farm <name>` |
| Links | one id index | one per farm |

What changes in yaks: nothing is required for the first cut. Worth adding: `goto --farm <dir>...` (as `inbox --farm`)
so ranking is one ranking across farms, instead of the extension interleaving per-farm results.

**Cost**: one `farms --json` at session start (about 0.3 s, in the background), then N parallel reads per refresh
instead of one; with 6 farms the footer's minute poll is 6 `context` calls (about 0.4 s each through the npm
launcher, in parallel).

## Decisions it needs

1. Which layers: all four, or without touched-file inference (a farm appearing in the footer mid-session)?
2. The footer with several farms: a segment per farm, or one total with the farm names only on the farms that
   need you?
3. The digest: every farm in play, or the primary in full and the rest as one line each?
4. Delta: ask for an event, or leave Delta to the Pi-only layers?
5. Whether the setting for layer 4 is a Pi setting (per project) or in `~/.config/yaks/config.yaml`.

## What was not verified

- What Pi's directory is after joining a multi-repository Delta thread, and whether the joined checkouts are
  paths outside `~/src` (they would need `farms <dir>`, not the table). The probe
  `target/pi-research/multi-farm/probe.ts` logs exactly this when run beside delta-pi.
- Whether a farm resolves for a Delta-managed checkout of a repository that has no checkout elsewhere.
