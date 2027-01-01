---
type: topic
title: 'Pi and several farms: what Pi and Delta give an extension, and a proposal'
created: '2026-12-31T17:16:26Z'
tags:
- pi
- design
description: 'Read before changing how the Pi extension handles more than one repository or farm: what Pi and Delta expose, what other extensions and standards do, and the options with a recommendation.'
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

## Update (2027-01-01): the probe, ACP's relationship to Pi, and the upstream record

### How ACP relates to Pi (corrected)

ACP specifies `additionalDirectories` (stable v1, session-setup page: `session/new`, `load`, `resume`; a capability gate;
`cwd` primary). **Pi does not speak ACP.** It is listed on ACP's agents page only through a third-party adapter,
`svkozak/pi-acp` (848 stars; one commenter calls it "not actively maintained"; a new collaborator joined in December), and
there are more than a dozen forks on npm. An adapter turns `session/new {cwd, additionalDirectories}` into a Pi session
(the SDK or `--mode rpc`), and Pi has nowhere to put the second field. So each adapter had to decide alone:

| Adapter | What it does with `additionalDirectories` |
|---|---|
| `pi-acp` (upstream, 0.0.36) | Predates it: drops it silently. Open issue #54, "Add ability to support multi-root workspace" (Zed's "Add Folder to Project") |
| `@automatalabs/pi-acp`, `@razorbackdb/pi-acp` | Accepts and **ignores** it ("pi is not root-confined"; a stderr warning) |
| `@geohar/pi-acp` | **Prompt only**: writes a `<workspace_roots>` note and passes `--append-system-prompt` to `pi --mode rpc` |
| `@openma/pi-acp`, `@wenzewoo/pi-acp` | **Full**: an in-process hidden extension that blocks any tool call outside `[cwd, ...extra]` and appends a system-prompt note; it self-tests the block and advertises the capability only if it works |

One field, three behaviours, and **none publishes the list to other extensions** (checked: no `events.emit`, no entry). `pi-add-dir`
does not mention ACP at all (checked); it is the same idea arrived at separately.

### What the probe found (real Pi 1.12.0 and delta-pi; a non-repository folder with two throwaway repositories; a private share)

Run twice against the real profile (delta-pi and this yaks extension loaded from source). Logs: `target/pi-research/multi-farm/run-attach.log`
and `run-join.log`. The throwaway repositories, the Delta thread (deleted with `delta thread delete --force`), the session files and
the yaks farm were removed; two `inactive` worktree records with no owner remain in `delta worktree list`, which has no command to remove them.

- **The agent is never told.** After `/delta-attach web` and `api` (the status changed from "Syncing (conversation)" to "Syncing", with
  no transcript message) the system prompt was **the same size (15,828 characters)** and named no repository. Asked which repositories are
  attached, the agent said it "can't tell": Delta's block "lists no repositories or working copies". Before the attach it said the same, and
  only knew `web/` and `api/` because the question named them.
- **`ctx.cwd` never moved.** It is the *realpath* (`/private/tmp/...`), and the agent's tool paths are relative to it.
- **The one observable signal is `delta worktree list --json`**, which showed each attached directory as `mounted` within ~10 s of the
  command. It is machine-wide (it also listed three unrelated worktrees from another session), so it says *that something changed*,
  not *whose*. There is no `DELTA*` environment variable, and the session gains `custom:delta-turn` entries, not a root list.
- **`/delta-detach` with no argument listed both checkouts** (realpaths, no names), as read from the source.
- **Joining the thread in a second Pi**: Pi's cwd became `~/Library/Application Support/delta/thread-mounts/<id>`, a directory holding
  **symlinks** `web` and `api`, each to a **linked git worktree** at `<original repo>/.delta/worktrees/<id>/<name>`. Consequences for yaks, all checked:
  - `yaks` from a mount child resolves **the same farm** as the original checkout (the farm is the repository's, found through the common
    git dir) and lists the same yaks.
  - `yaks farms <mount>/web` reports the *original* path as `checkout`, so **a table of known checkouts never matches a mount path**;
    per-directory resolution is required. `yaks farms <mount root>` returns `[]` (it is not a repository).
  - **A scan for child repositories must follow symlinks**: `readdir` reports these as links, and the probe's own scan found none.
  - The joined agent has the same blind spot: it only guessed `web` and `api` probably exist, from the replayed history.
- The yaks extension is silent in a joined multi-repository session, for the reason it is in any non-repository folder.

### The upstream record

**Pi (`earendil-works/pi`)**: nothing asks for additional directories. Searched issues, PRs and discussions for additional directories,
`additionalDirectories`, multi-root, workspace roots, multiple projects or repositories, and add-dir: no hit on the concept. What exists, and what it
says about how the maintainer decides:

| Item | What happened |
|---|---|
| #1265, #1266 (Feb 2026) load context files from extra directories | Closed by the maintainer the next day: "this should be done as an extension". A later comment: an extension cannot register extra context files natively |
| PR #751 `skills_discover` hook (Jan 2026, by @ben-vargas) | Closed unmerged; the maintainer pointed to #645 ("Extension package management and hot reload"), after which the author said its mechanisms were all static. Pi's own `resources_discover` hook (skills, prompts, themes, dynamically) arrived in 0.50.8 on 2026-02-01, which answers that objection; nothing read says it was built in response, so the link is an inference |
| #175 ACP Support (Dec 2025) | Closed: "I currently have no need for ACP support, so that's a no"; an adapter on RPC mode is "trivial"; a non-invasive PR would be considered |
| PR #836 native ACP mode (Jan 2026) | Closed unmerged: Zed did not yet support its own protocol fully; "should be build as a project separate from pi-mono" |
| Discussion #4444 "Supporting ACP" (May 2026, open) | Community asks to revisit (July, Sept, Nov, Dec). A detailed `--mode acp` proposal (July) lists "Client FS + `additionalDirectories`" as its step 6 and asks the maintainers four questions. **No maintainer reply in the thread** |
| #8554 move a session to a new working directory | Auto-closed (new contributor); the thread explains `switchSession` is only on command contexts, for safety |
| #9839 (open) built-in tools vs `ctx.cwd` | Open, follows PR #8627, which made built-in tools prefer `ctx.cwd` |
| Discussion #2830 | A server running many sessions in many cwds objects to `process.chdir()` |

Process (CONTRIBUTING.md): the core is minimal and "even hook points for extensions... should be well considered and discussed"; issues from
new contributors are auto-closed until a maintainer replies `lgtmi`, PRs need `lgtm`; issues must be short, use a template, and be **in the
author's own voice (not LLM-written)**; Discord for anything urgent.

**Adjacent**: `svkozak/pi-acp` #54 (open, June) is the multi-root request from the ACP side. `itisbryan/pi-add-dir`: #8 (closed) added directories
corrupted the session tree and #10 (open) it sends `/reload` to the model, both from wedging a reload into Pi without a supported way (the same root
cause as Pi's #2023); PR #13 (open) makes **subagents inherit the parent's added directories by reading the parent's session file**, a private
convention. `zed-industries/delta-plugins` is public with no issues and two PRs. ACP: the field is merged into v1 (PRs #2604, #2638, #2660, #3041),
and Zed's `acp_thread` crate references it.

### What this changes

The hope (ACP pushing Pi to a first-class representation) is reasonable, but the record says it will not happen by itself: the maintainer has
declined native ACP twice and treats the core as minimal, nobody has asked Pi for the data model, and the only request touching it is bundled inside
an unreviewed ACP proposal. The strongest lever is not ACP but **consumers**: at least five independent things need one list and each keeps its own
(Delta; `pi-add-dir` and its subagent persistence; the ACP adapters, in three incompatible ways; `pi-cwd`; and yaks), and Pi's own MCP client
answers `[cwd]` only.

**Two tracks, and the first needs nothing from Pi's maintainers.** `pi.events` is already the extension-to-extension bus, and the ecosystem already
namespaces on it (`subagent:async-complete`, `subagent:acknowledge-extension`). What is missing is a shared name and shape, which is a convention,
not core:

1. **A convention** (something like `roots:changed` with `{ primary, additional: string[], source }`, re-emitted on `session_start` and on a
   `roots:request`, so a late subscriber catches up), asked of the packages that own a list: Delta, `pi-add-dir`, and the `@openma`/`@wenzewoo`
   adapters, which already hold the ACP-shaped list in-process. yaks, and any other extension, subscribe.
2. **Core, later and only if the convention proves itself**: the session stores and publishes that list and gives it to MCP's `roots/list`, with no
   meaning attached (the extensions decide whether it means a prompt note, a confinement or a farm). It is the smallest change that matches Pi's own
   rule, and the convention's adopters are the evidence a maintainer asked for.

Meanwhile yaks must not depend on either: option B, with the per-directory resolution found above.

### Revised implementation notes for option B

- Resolve every candidate directory with `yaks farms <dir>...` (one call, about 70 ms each), canonicalised with `realpath`; never match against the
  `checkout` column.
- A workspace folder (cwd in no repository): list its children, **following symlinks**, and resolve them the same way. This is also the Delta
  joined-thread shape.
- Read roots in this order: cwd; children of a workspace cwd; the path arguments of the agent's file tools (relative to cwd); the explicit setting;
  a convention event if one arrives; `add-dir:state` as an optional reader. Polling `delta worktree list` is possible but machine-wide, so it is not a source.

### Upstream asks, for Joel to file in his own voice

Pi's rules forbid LLM-written issues, so these are evidence sheets to write from, not text to paste.

- **Pi** (an issue, then `lgtmi`): the concrete consumers and the smallest ask, a session-level additional-roots list with a change event, feeding MCP
  `roots/list`, with no semantics in core. Evidence: the tables above; ACP's stable field as the shape to follow; #1265 and #751 as the answer to "do
  it as an extension" (an extension cannot give other extensions the list without a shared convention).
- **`zed-industries/delta-plugins`** (public, no issues yet): the attached list is invisible to the agent and to other extensions; ask for the attached
  checkouts on `pi.events`, and a discoverable listing command (`/delta-detach` is the only one).
- **`svkozak/pi-acp` #54 and the `@openma` adapters**: the three behaviours above, and the convention.
- **`itisbryan/pi-add-dir`** (PR #13): publish `add-dir:state` on `pi.events` as well as in the session.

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
4. Upstream: the two-track plan (an events convention among the packages that own a list, then core only if it proves itself)? And who
   files what: Pi's rules need Joel's own voice, so I assemble the evidence.
5. Whether to read `add-dir:state` (a convention of one 4.7k-a-month package) or wait for something standard.

## What was not verified

- The probe ran on two throwaway repositories with a fake remote, not on real ones: what a real remote, an organization policy or a larger
  thread (the three `subtext` repositories) changes about the mount layout was not seen. The mount root held symlinks to linked worktrees;
  whether that holds for every thread shape is one observation.
- Whether Delta removed the thread's *cloud* copy: `delta thread delete --force` reported the thread deleted and its Cloud Runner removed, and the
  local record is gone; the cloud side was not inspected.
- Whether Zed actually sends `additionalDirectories` to an agent in practice: only its `acp_thread` crate was seen to reference the field.
- The adapters' behaviour was read from their source, not run against Zed.
- Download counts are one month's npm numbers, a rough signal (they include CI and mirrors). The other packages' behaviour was read from their
  READMEs and source, not run.
- Codex's and Gemini's `--add-dir` / `--include-directories` are from their CLI reference pages only; how they tell the model about the extra
  directories was not checked.
- A yaks farm that exists only in a repository Delta holds as a bare clone (no checkout on this machine) was not tried; `yaks farms` reports
  such a farm with no `checkout`, which per-directory resolution from a mount child would not depend on.
