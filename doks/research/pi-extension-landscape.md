---
type: topic
title: 'Pi extensions in our area: what others built, and what to take'
created: '2026-12-26T20:24:36Z'
tags:
- research
- agent
description: 'A survey of Pi extensions near the yaks extension (trackers, todo overlays, inboxes, status lines, session identity): what was read, nine ideas worth taking, each tied to its yak, and a correction to the tool-cost argument; read before building the next slice of the Pi extension.'
sources:
- /sources/2026/12/2026-12-26-2c3a39b8-readme-of-juicesharprpiv-todo-2160-a-live-todo.md
- /sources/2026/12/2026-12-26-518b1cf4-readme-of-danypopspi-tickets-0295-github-gitlab.md
- /sources/2026/12/2026-12-26-62210df5-readme-of-oisin-eepi-dogsled-05723-pi-extension.md
- /sources/2026/12/2026-12-26-99ba9cd7-readme-of-srobroekpi-beads-enforcer-2113-beads.md
- /sources/2026/12/2026-12-26-b8af0fa3-readme-of-alphacoder-v0pi-loops-0292-cron.md
- /sources/2026/12/2026-12-26-f749630b-readme-of-agent-marshalmarshal-pi-0721-pi-bridge.md
stale_after: P6M
---

# Pi extensions in our area: what others built, and what to take

Joel asked on 2026-12-26 which other Pi extensions cover the ground of [the yaks extension](/doks/design/pi-integration.md): task and issue trackers, status in the UI, inboxes, session identity. This dok is what a survey found, with each idea tied to the yak it feeds. The yak is [yaks-338d](/yaks/yaks/33/yaks-338d.md).

## How it was done, and how far it goes

- `npm search` over the `pi-package` keyword (npm caps a query at 250 results, so this is the first 250, not the whole gallery) and fourteen targeted queries (Linear, Jira, GitHub issues, Beads, backlog, kanban, task tracker, tickets, memory, handoff, session start context, inbox, status line, todo), 2026-12-26.
- The README and the extension source of the closest hits, unpacked from the npm tarball at the version named. Code is cited as `package@version path:line`; `npm pack <package>@<version>` gives it back.
- Not searched: GitHub, and the pi.dev gallery beyond a reachability check. A package seen only in the npm listing says "listing only" below: what is claimed of it is its one-line description.

## The map

| Area | Packages | Read |
|---|---|---|
| A git-backed tracker for agents (the nearest relative) | `@srobroek/pi-beads-enforcer`, `pi-beads-extension`, `@srobroek/pi-speckit-beads` | the first, README and source ([README](/sources/2026/12/2026-12-26-99ba9cd7)) |
| A CLI binary with a Pi panel and inbox (our shape) | `@oisin-ee/pi-dogsled` | README and source ([README](/sources/2026/12/2026-12-26-62210df5)) |
| Hosted trackers as tools | `@danypops/pi-tickets`, `@alasano/pi-linear` (64+ tools), `@pi-stef/atlassian`, `jira-cli-agent` | the first, README ([README](/sources/2026/12/2026-12-26-518b1cf4)); the rest listing only |
| Todo overlays and task graphs | `@juicesharp/rpiv-todo`, `@k03mad/pi-tool-todo`, `@nredd/pi-todo`, `@capdiem/pi-todo`, `@narumitw/pi-progress`, `@agimon-ai/po-task` (dependency-aware task graph) | the first, README and a little source ([README](/sources/2026/12/2026-12-26-2c3a39b8)); the rest listing only |
| Agent coordination and inboxes | `@agent-marshal/marshal-pi`, `@m-cpy/pi-a2a-inbox`, `@alphacoder-v0/pi-loops` (cron, loops, a triage inbox), `@trevonistrevon/pi-loop`, `pi-auto-unattended` | marshal-pi and pi-loops, README ([marshal](/sources/2026/12/2026-12-26-f749630b), [loops](/sources/2026/12/2026-12-26-b8af0fa3)); the rest listing only |
| Status lines | `@narumitw/pi-statusline`, `@feniix/pi-statusline` (shows PR links), `@erichll/pi-statusline`, and about ten more | how three of them treat other extensions' status, source |
| Subagents and workflows | `pi-subagents`, `@tintinweb/pi-subagents`, `pi-extensible-workflows`, `herdr-orchestra` | listing only |
| Memory and handoff | `@samfp/pi-memory`, `@cortexkit/pi-magic-context`, `pi-agent-handoff`, `@2h2d/pi-session-tools` | listing only |

## What to take

Each item names the yak it lands on.

### 1. An actor per session, by rewriting the bash command

Lands on [yaks-3217](/yaks/yaks/32/yaks-3217.md).

`@srobroek/pi-beads-enforcer@2.11.3` gives every Pi session its own tracker identity. A `tool_call` handler on `bash` mutates `event.input.command` to start with `unset BEADS_ACTOR; export BD_ACTOR='<actor>'; ` (`extensions/beads.js:2872`, the handler near 3371). The actor is built from the session's lineage, `pi/<host>/<root session>/.../<this session>`, from `sessionManager.getSessionId()` and the header's `parentSession`, so a subagent's work is attributable to its parent. The prefix is fixed text, not a parse of the command: anything the command sets later wins by shell order and the tracker's own precedence.

Why it matters there, from the README: a claim is idempotent for the actor that holds it, so two sessions sharing an actor can both claim one bead. yaks knows a shed by its actor name too (`yaks sheds`), so two sessions that share one name are one shed.

For yaks: `YAKS_ACTOR` plays the part of `BD_ACTOR` (an explicit `--as` wins, as it should). The mutation route also covers only the agent's bash tool, not `pi.exec` or the person's `!` commands; the bash spawn hook of Pi's `bash-spawn-hook.ts` example is the other route. The lineage idea is new to us: it answers the "forked or resumed session looks like a new actor" risk in the design dok.

### 2. Enforcement may not be worth shipping

Lands on [yaks-20d4](/yaks/yaks/20/yaks-20d4.md).

The Beads plugin is named "enforcer", yet its README says it "refuses no command and adds no advisory to a command's result", and lists what its earlier OpenCode version had and this one does not provide: an actor advisory, claim tracking, a stop nudge, guarded claim release, lease heartbeats, subagent routing. The README does not say why. It is one data point, from a mature tracker integration, that the actor stamp was worth keeping and the gates were not; it does not prove they failed.

### 3. Hide what a directory does not need

Lands on [yaks-ad5e](/yaks/yaks/ad/yaks-ad5e.md).

The same plugin leaves out its tools and its skill where there is no tracker store: "There they would only add text to every request." Two Pi mechanisms do it:

- a tool's `prepareLoadout` hook returns `{ hiddenDeclarations: [...] }` (`beads.js:3432`);
- a `before_agent_start` handler splices the skill out of `event.systemPromptOptions.skills` (`beads.js:3337`).

The yaks skills are installed in `~/.agents/skills`, so all ten sit in the skill catalog of every Pi session in every repo, farm or not (that proposal measured the catalog descriptions at about 3 KB: [yaks-113d](/yaks/yaks/11/yaks-113d.md)). The extension already knows whether there is a farm.

### 4. Pi can carry many tools without paying for them: a correction

Lands on [yaks-007a](/yaks/yaks/00/yaks-007a.md).

The design dok says "no MCP server and no tool per command" because a tool's schema is sent on every request. That is true of `exposure: "direct"` only. Pi also has `deferred` (found by `tool_search`; the prompt lists one line per namespace), `codemode`, and `hidden`, plus `prepareLoadout` (`docs/extensions.md`, "Tool Exposure").

`@oisin-ee/pi-dogsled@0.57.23` shows the shape. It registers its own CLI as an MCP server, `pi.registerMcpServer("dogsled", { command: binary, args: ["mcp"], exposure: "direct", toolExposure: {...} })` (`pi/index.ts:52`), with everyday tools direct, `transfer_*`, `recovery_*` and a few more deferred, and the one it replaces natively hidden. `@danypops/pi-tickets` projects a registry into "one real Pi tool per operation, not a single action-dispatch mega-tool", and `@alasano/pi-linear` has 64+ tools with per-tool settings.

So cost is not the argument against typed yaks tools. The open question is whether a typed tool beats the CLI plus the skills for the model, and `yaks mcp` is a possible shape. Both decisions in [Pi integration](/doks/design/pi-integration.md) are softened accordingly.

### 5. How to wake an agent without losing or repeating a message

Lands on [yaks-703c](/yaks/yaks/70/yaks-703c.md).

- `@oisin-ee/pi-dogsled`'s inbox reader (`pi/inbox.ts`, header comment) claims records, adds them to the session as one custom message, and acknowledges them when Pi ends that message, "after it is in the transcript". A record claimed and never acknowledged is offered again with backoff, so a crash or an aborted run repeats a message and never loses it. It watches the inbox directory with `fs.watch` and `persistent: false` (`inbox.ts:40`) rather than polling.
- `@agent-marshal/marshal-pi@0.72.1` injects direct messages with Pi's steering API, "starting a turn when the recipient is idle", and does a durable inbox pull before each turn to recover what arrived while the session was disconnected.

Our inbox is state in the farm, not a queue: a row stays until someone runs `yaks pickup`, which is already at-least-once. What to take is the presentation (one message per wake, not one per row) and the pull before a turn, which catches rows that arrived while Pi was closed. `fs.watch` on the farm directory is the alternative to `yaks wait`'s two-second poll.

### 6. Version coupling

Lands on [yaks-5af4](/yaks/yaks/5a/yaks-5af4.md).

`@oisin-ee/pi-dogsled` requires the binary's version to equal the extension's, exactly (`pi/index.ts:25-32`, "Install dogsled X on every host so the two match"). Ours reads the `yaks api` contract number, which is looser and is what yaks promises harnesses. One more option the packaging decision opens: the extension ships in the launcher package, so it could run its sibling `bin/yaks.js`, the same version by construction, in place of whatever is first on `PATH`. The cost is that a person's own build (a `cargo install`) would not be the one the footer reads.

### 7. The footer slot is the right one

Three popular status-line packages render other extensions' `setStatus` text through `footerData.getExtensionStatuses()` (`@narumitw/pi-statusline@0.52.0 dist/index.ts:735,762`, `@feniix/pi-statusline@1.2.0 extensions/index.ts:280`, `@erichll/pi-statusline@0.11.1 src/session.ts:177`). So the yaks line still shows when a person installs one of them. An extension that drew its own footer with `setFooter` would fight them for the screen.

### 8. For a panel: the above-editor widget, and stale contexts

Lands on [yaks-588c](/yaks/yaks/58/yaks-588c.md).

`@juicesharp/rpiv-todo@2.16.0` draws its list with `setWidget(KEY, factory, { placement: "aboveEditor" })`, a collapse key (`ctrl+shift+t`), and a `/todos` command that prints the full list. It rebuilds its state from the conversation so it survives `/reload` and compaction; we do not need that, since the farm is our state. It also guards against the stale-context error Pi throws from a captured `ctx` after a session is replaced (`index.ts:111-114`: match the message, swallow only that). Our extension clears its timers at shutdown and wraps its UI writes in `try`, which covers the same ground; a panel would need the same care.

### 9. Two smaller rules

- `@danypops/pi-tickets` registers nothing that starts a daemon on load, "the same rule" as for its footer. We follow it.
- It persists tool-result `details` as a strict, versioned, size-bounded shape, and falls back to the model's content when a stored version is unknown, so replaying an old session cannot throw. Any yaks tool with a custom renderer should do the same.

## Gaps in what was found

In what was read, the trackers bridged to Pi are hosted (Linear, Jira, GitHub, GitLab) and reached through tools, with Beads the one git-native tracker. None of it showed a footer count of work waiting on the person, or the human-versus-agent split of an inbox that `needs: human` and `needs: agent` give us. `@alphacoder-v0/pi-loops` has the nearest idea, an inbox with a "Needs you" section for decisions and tool approvals and a "News" section for reports. These are absences in a limited search, not facts about the ecosystem.
