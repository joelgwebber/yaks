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

## The wider landscape (research for Joel's four questions, 2026-12-31)

Sources: [ACP RFD](/sources/2027/01/2027-01-01-68220782-acp-rfd-additional-workspace-roots-for-session.md),
[Claude Code](/sources/2027/01/2027-01-01-767f2e33-claude-code-add-dir-and-permissionsadditionaldir.md),
[pi-add-dir](/sources/2027/01/2027-01-01-22279e63-pi-add-dir-readme-external-directories-in-a-pi.md); the rest was read from the
installed packages and the Delta plugin source. Downloads are npm's last month, as an adoption signal only.

### 1. With several Delta worktrees mounted, what is the agent told, and what nudges it to work in them?

**Nothing tells it they exist.** Mounted is not announced:

- The prompt has Pi's own "Current working directory" line, and Delta's section: connected to a thread, the thread URL,
  a generic description of Delta, how to recover history. No repositories. (From `context.ts`; the extended probe
  records the real prompt's context-file paths, cwd line and any `/Users/...` path it names, to confirm.)
- Delta registers **11 commands and no tools**. Pi's own tools take any absolute path and there is no sandbox, so the agent
  *can* edit an attached repository; only the user naming it will make it.
- **Pi loads instructions from the agent dir, the working directory and its parents, never from a child or sibling**
  (docs/configuration.md "Context files"; project `.agents/skills` likewise walk up). So an attached `api` contributes
  none of its `AGENTS.md`, skills or `.pi` config, and in a workspace folder none of its children do. The agent edits
  `api` blind of api's conventions, of api's yaks skill and of api's farm. (This is the gap `pi-add-dir` fills.)
- What Delta does for an attached repository is sync it: edits go to the thread, and other participants' edits come back
  as `[Delta]` messages carrying `<external-edits worktree="...">` blocks (a worktree reference, not a path). The status
  bar says "Syncing" and names a directory only when something is wrong.
- Joining a thread: Pi starts **in the one worktree when there is one, otherwise in the mount root the `delta` CLI
  returns** (`join.ts`: `worktrees.length === 1 ? worktrees[0].directory : directory`). What that root looks like was not
  verified here (no joined multi-repository mount exists on this machine); the probe logs it.

### 2. Is there a command that shows the mounted worktrees?

Yes, but under a misleading name: **`/delta-detach` with no argument lists them** (`Checkouts:` then `name: directory`, or
"This session has no checkouts."); the README's command table says "List attached repositories or remove one". Nothing else
lists them: `/delta-link` only copies the link, the status bar shows no set, and no command is called `status` or `list`.
The CLI has `delta worktree list [--thread T]` (machine-wide without `--thread`; with it, cloud and sign-in). A plain
`/delta-attach` or a `/delta-status` would be the natural home: a small upstream ask.

### 3. What other extensions and patterns handle several directories in one Pi session?

Pi itself has none: one directory per session, no issue in its tracker asking for more (searched), and its MCP client
answers `roots/list` with exactly `[cwd]`. Five patterns have appeared:

| Pattern | Who (npm, last month) | How | Tells other extensions? |
|---|---|---|---|
| **Add a root, keep cwd** | `pi-add-dir` (4.7k) | `/add-dir`, `/dirs`, tools `add_directory` and `search_external_files`; each added directory's `AGENTS.md`, `CLAUDE.md` and skills are put in the system prompt every turn; suggests workspace members, submodules, siblings | No event. Persists a session entry `add-dir:state` `{dirs}` |
| **A virtual cwd** | `@harms-haus/pi-cwd` (6.8k) | `/cwd`; rewrites the prompt's cwd line, prefixes bash with `cd`, shows it in the footer | No event; a custom entry. `ctx.cwd` goes stale |
| **Hop the session** | `pi-project-switcher` (0.7k), `@maxiaochao/pi-worktree` (1.5k), `@narumitw/pi-worktree` (4k), `@yefengr/pi-worktree` (1.9k), and Delta's own `/delta-join` | `SessionManager.create(newCwd)` then `ctx.switchSession`: the conversation moves into a new session rooted elsewhere (since a session's cwd never changes) | `session_start` fires again, so extensions re-read `ctx.cwd` |
| **Name the repo in a tool** | `pi-roundtable-coding` (8.1k) | `repo_add`, `repo_task(repo, task)`: the agent passes the repository as an argument; workers run in per-repo worktrees | The tool result |
| **A peer session per repo** | `pi-subagents`' `subagent_project` | opens a Pi session rooted in the other repository (in Herdr, and Rex is named as a host); "so subagents launched from that pane use that project's config, agents, skills, files, git state, and missions"; the parent keeps coordination | A public TS API (`pi-subagents/project-panes`) |

### 4. Multi-agent extensions: are they solving it, and converging?

- **`pi-subagents`** (943k, far the largest): per-task `cwd`; managed `worktree: true` runs; durable missions keyed per project
  (its own noun map: project/codebase, mission, run, receipt); project panes; a versioned API for other extensions.
- **`@tintinweb/pi-subagents`** (191k): deliberately copies Claude Code's surface (`Agent`, `SendMessage`, ...) including
  worktree isolation. **`@gotgenes/pi-subagents`** (47k) is the one that factors the question into an interface: a pluggable
  `WorkspaceProvider`, with worktrees as one provider (`-worktrees`, 5k). **`pi-straw-boss`** (33k) makes peers in one project
  find each other (a presence "net" per tab, a tower per workspace).
- **Delta** syncs each `pi-subagents` child as a subthread; a child in an isolated checkout is a separate Delta worktree.
- **Claude Code**'s subagents have `isolation: worktree`.

What they converge on is **isolating one repository with a worktree, and one session or agent per directory**. None makes
*one session span several repositories*: they avoid it by giving each repository its own session. The spanning case is
left to the `add-dir` family.

### Convergence on the root set itself

Four independent efforts agree on one model: **a primary `cwd`, plus an ordered, additive list.**

- **ACP** (Zed Industries and JetBrains) has a *Completed* RFD, "Additional Workspace Roots for Session Lifecycle Requests":
  `additionalDirectories?: string[]` on `session/new`, `load`, `resume` and `fork`, gated by a capability; "`cwd` remains the
  primary working directory"; a session is "an ordered root set starting with `cwd`". Its stated reason is ours: without a
  standard field "clients and agents must rely on implementation-specific conventions... multi-root behavior fragmented".
  Non-goals: directory layouts, instruction formats, per-root permissions.
- **Claude Code** `--add-dir`, `permissions.additionalDirectories`, "the session's primary working directory", `/cd`;
  **Codex** `--add-dir` ("write access alongside the main workspace"); **Gemini CLI** `--include-directories`;
  **MCP** `roots` (Pi implements it, with one root).
- **Pi** has no native form; the ecosystem's `/add-dir` is a 4.7k-a-month package. **Delta's `/delta-attach`** is the same
  idea on a private list, with nothing connecting it to ACP or Pi.

So there are at least three private lists of a session's extra directories (Delta's, `add-dir:state`, `pi-cwd`'s), no event
for any, and a standard that Zed's own protocol already has and Pi and Delta do not use.

## What this changes

Three shapes of multi-repository work, which need different things from yaks:

1. **One session, several roots** (Delta attach, `add-dir`, a workspace folder). The only shape that needs new code, and
   its source of truth is unstandardised.
2. **One session per repository, coordinated** (project panes, subagents with a `cwd`). The extension already works unchanged
   in each: the farm comes from that session's cwd, and the actor is `pi:<that session's id>`. One caveat from Delta's
   README: foreground `pi-subagents` children do not load the parent's extensions by default, so the child must be given
   the yaks extension (`subagentOnlyExtensions`) to show a footer.
3. **Hopping** (`switchSession`): a new session starts in the new directory, `session_start` fires, and the extension
   re-reads. Works today.

## Option A: a session's farms follow its roots (the first proposal)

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

## Option B: one primary farm, plus "elsewhere" (lighter)

The primary farm keeps every surface as today (footer, widget, digest, completion, `/yaks`). Added, cheaply:

- **Attention from the other farms**: the footer gains one segment, e.g. `+ hearth 2 for you`, from `yaks farms --json`'s
  inbox counts, for the farms in play (below), so something waiting on you in the repository you attached is not invisible.
- **`/yaks <id>` opens any farm's yak**: the id's herd prefix says which farm (`farms` lists each farm's herds) and the open
  runs with `YAKS_DIR`; a dok or view takes `--farm <name>`.
- **The digest names the other farms in play in one line** and how to address them (`yaks -C <checkout>`), which is
  also what the agent needs to work in an attached repository at all.
- "Farms in play" is then only needed as a short list, so the reader stays simple: cwd's farm, farms under a workspace cwd,
  an explicit setting, and whatever a small `roots` module can read cheaply (it would read `add-dir:state`, a known
  session entry, and leave Delta to the upstream ask below).

## Option C: almost nothing in the extension

Teach the agent (the `yaks` skill, the digest) to address another farm with `yaks -C <checkout>` or `YAKS_DIR`, and rely on
one-session-per-repository (shape 2) for real multi-repo work. Cheapest, and right for people who work that way, but it
leaves shape 1 silent: in `~/src/fs/subtext` there is still no footer.

## Recommendation

**B, built on a small `roots` module** so A can grow from it. Reasons: shape 1 is the only one that needs code and its
source is unstandardised, so the surfaces that depend on it should degrade gracefully (a missing root costs a segment, not a
farm); the cheap, high-value parts (attention, open by id, naming farms to the agent) do not need a complete, correct root
list; and it does not bet on a private list that Delta or `add-dir` may change.

Upstream, worth asking for because the fragmentation is the root problem (each is a draft to write, not sent):

1. **Pi**: a native `additionalDirectories` on a session, as ACP specifies, with an event when it changes. Every extension
   (this one, `pi-add-dir`, Delta) would then publish or read one list. No such request exists in Pi's tracker.
2. **Delta**: emit its attached checkouts on `pi.events` (or set the ACP-shaped list if Pi adopts it), and give the list
   command a discoverable name.

## Decisions it needs

1. Option A (full, several farms everywhere), B (primary plus elsewhere) or C (teach the agent only)?
2. For B: is a footer segment for other farms' attention wanted, and for which farms (those in play, or every farm on the machine)?
3. The digest: name the other farms in one line, or carry each farm's digest?
4. Upstream: draft the two asks (Pi `additionalDirectories` as in ACP; Delta event and a listing command)?
5. Whether to read `add-dir:state` (a convention of one 4.7k-a-month package) or wait for something standard.

## What was not verified

- What Pi's directory is after joining a multi-repository Delta thread, whether the joined checkouts are paths
  outside `~/src` (they would need `farms <dir>`, not the table), and what the agent's system prompt actually says
  about directories in a Delta session. The probe `target/pi-research/multi-farm/probe.ts` logs all of it (paths and
  event names only) when run beside delta-pi.
- Download counts are one month's npm numbers, a rough signal (they include CI and mirrors). The packages' behaviour
  was read from their READMEs and source, not run, except that the probe itself was run.
- Codex's and Gemini's `--add-dir` / `--include-directories` are from their CLI reference pages only; how they tell the
  model about the extra directories was not checked.
- Whether a farm resolves for a Delta-managed checkout of a repository that has no checkout elsewhere.
