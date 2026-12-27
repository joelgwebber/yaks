---
type: topic
title: Pi sub-agents, Delta sub-agents, and where yaks fits
created: '2026-12-26T22:59:35Z'
tags:
- research
- agent
- delta
description: How pi-subagents runs children (in-process and detached), what Pi shows for them, how they relate to Delta sub-agents (they meet in Delta's thread tree), and where the actor, yaks ask and the inbox fit; docs-based, with the experiments still to run; read before designing the sub-agent side of the Pi extension.
sources:
- /sources/2026/12/2026-12-26-4e94cff3-readme-of-pi-subagents-0910-subagents-for-pi-the.md
- /sources/2026/12/2026-12-26-9e146d86-pi-subagents-0910-docs-observability-where.md
- /sources/2026/12/2026-12-26-70afc7c0-readme-of-zed-industriesdelta-pi-020-delta-for.md
stale_after: P3M
---

# Pi sub-agents, Delta sub-agents, and where yaks fits

Written 2026-12-26 for [yaks-af65](/yaks/yaks/af/yaks-af65.md), from the docs and source of `pi-subagents` 0.91.0 (the version Joel installed that day), `@zed-industries/delta-pi` 0.2.0 and Pi 1.12.0. **Nothing here was run**: the `subagent` tool is not loaded in the thread until a `/reload`. What remains to try is at the end.

## `/tree` is not a sub-agent tree

`/tree` navigates the session's own branching history. Pi stores entries as a tree, so returning to an earlier point does not erase the branch you leave: `/tree` moves within the current session file, `/fork` makes a new session from an earlier user message, `/clone` copies the active branch (Pi's `docs/sessions.md`, "Choose how to branch"). A turn you edit and resubmit becomes a sibling branch. Sub-agents are a separate mechanism, from a separate package.

## How `pi-subagents` works

Sources: [README](/sources/2026/12/2026-12-26-4e94cff3), [Observability](/sources/2026/12/2026-12-26-9e146d86).

- **The model.** The Pi session you talk to is the parent. A sub-agent is a child Pi session with its own job and its own context window, started by the model calling the `subagent` tool with an `agent` and a `task` (or several in parallel, as a chain, or as a workflow script). The result comes back to the parent as the tool result. The person can just ask in plain language ("use reviewer to review this diff"); Pi decides whether to delegate.
- **Foreground and background.** A foreground child is a session created **inside the parent Pi process**, not a second `pi` process; it streams into the conversation, and `Esc` in the parent stops it. A background child runs in a **detached runner process**, keeps working after control returns, and wakes the parent when it finishes.
- **Builtin agents.** `scout` (recon), `researcher`, `evidence-auditor`, `worker` (implements, edits files, escalates decisions instead of guessing), `reviewer` (read-only), `oracle` (second opinion), `delegate`. Agents are markdown files with YAML frontmatter, in `~/.pi/agent/agents` or a project's `.pi/agents`.
- **Tools** the model sees (about 2,300 tokens per request, measured by the package): `subagent`, `subagent_agents`, `subagent_status`, `subagent_steer`, `subagent_resume`, `subagent_stop`, `subagent_wait`, `subagent_reply`, `subagent_workflow`, plus `contact_supervisor` for a child to ask or report to its parent.
- **Extensions in a child.** Foreground children do **not** load the parent's extensions; `extensions` or `subagentOnlyExtensions` on an agent, or `subagents.defaultSubagentOnlyExtensions` in settings, name what they load. Background children normally load the installed ones.
- **Checkout.** A child works in the parent's checkout unless given an isolated one (a separate worktree).

### What the UI shows

- Foreground runs: live progress in the conversation (the current tool, recent output, tokens, cost, duration); `Ctrl+O` expands the full stream.
- A persistent **FleetView** under the editor keeps active work visible; `/subagents-fleet` opens a live inspector (browse children, read transcripts, steer or stop a run).
- An under-editor widget for background runs; `subagent_status` lists runs and **child questions**; `/subagent-cost` totals parent and child spend (`/session` shows it by model).
- A terminal that supports OSC 7501 is told each background run's state (working, waiting on you, finished, failed).

So the surface is: the transcript, a widget under the editor, an inspector overlay, and a few slash commands. Our footer and any widget of ours share that space.

## Delta's two kinds of sub-agent

1. **Delta-native sub-agents**, the ones Joel has used heavily. In a Delta thread the lead spawns each worker as a **subthread with its own clone**, seeded from a snapshot of the lead's working tree, titled `<name>: <task>`; the lead wakes one with `send_agent_message` to its thread id, and its commits come back by `yaks land <sha>` ([yaks-coordinating](code:.agents/skills/yaks-coordinating/SKILL.md), section 9). The `delta` CLI has `thread tree` (the tree a thread sits in) and `thread send` ("send a message to a thread's agent on behalf of another thread's agent").
2. **Pi sub-agents seen from Delta.** [delta-pi's README](/sources/2026/12/2026-12-26-70afc7c0) ("Record subagents live") says Delta syncs each local `pi-subagents` child's conversation to a **subthread under the branch that launched it**. If the child loads the Delta extension it syncs live and "you or a teammate can send messages to the subagent in its Delta thread"; otherwise Delta imports the saved conversation when the child finishes. A child in your checkout syncs its edits with yours; one in an isolated checkout needs live recording to land in a separate Delta worktree.

delta-pi registers no tools (checked in its source), so a Pi session inside Delta has **no** Delta-native spawn tools: in Pi the only way to start a sub-agent is `pi-subagents`.

## Do they map cleanly?

Not one to one. They meet in one place, Delta's thread tree, where Pi's children appear as subthreads.

| | Pi sub-agent (`pi-subagents`) | Delta-native sub-agent |
|---|---|---|
| What it is | a session inside the parent process, or in a detached runner | a thread of its own |
| Started by | the `subagent` tool, or a plain-language request | the lead's spawn tool, with a title and a model |
| Checkout | the parent's by default; an isolated worktree on request | always its own clone, from a snapshot |
| Results | the tool result; edits already in place in a shared checkout | commits, brought back with `yaks land <sha>` |
| Wake or steer | `subagent_steer`, `subagent_resume`, `subagent_reply`; a background run wakes the parent | `send_agent_message` to the thread id |
| A question | `contact_supervisor` to the parent agent | the thread, or `yaks ask` to the human |
| Seen in the UI as | FleetView, `/subagents-fleet`, the transcript | the thread tree in Delta |
| Actor in yaks | `pi:<8 hex>` from `PI_SESSION_ID` ([yaks-3217](/yaks/yaks/32/yaks-3217.md)), or a name the brief pins | `delta:<name>` from the title's leading `<name>:` |
| Dies how | with the parent session (foreground), or the runner (background) | silently, often when the thread moves machines; `yaks sheds` shows `stale` |

The practical consequence: a coordination pattern written for Delta threads (`yaks-coordinating`: claim, brief, fan out, land, reconcile) carries over to Pi with two changes. Landing mostly disappears in a shared checkout (there is nothing to land), and the child's identity comes from its session id unless the brief pins a name.

## Where our affordances fit

- **Identity** ([yaks-3217](/yaks/yaks/32/yaks-3217.md)): each child session should be its own actor; `yaks brief --as <name>` still pins a readable name (`YAKS_ACTOR=<name>` on every command), which is better for a worker you will read about later.
- **Asking the human** ([yaks-703c](/yaks/yaks/70/yaks-703c.md)): a child has no UI of its own. `contact_supervisor` reaches the parent agent; `yaks ask` reaches the person, and outlives the run. The parent's extension is the place to show it, and `subagent_resume` the way to continue.
- **Tracking** ([yaks-588c](/yaks/yaks/58/yaks-588c.md)): FleetView already says what each child is doing; what it cannot say is which yak. A yaks overlay or widget can: `yaks sheds` groups yaks by actor ([yaks-5d41](/yaks/yaks/5d/yaks-5d41.md) is reshaping it to show recent changes per shed).
- **Briefing** ([yaks-9ad8](/yaks/yaks/9a/yaks-9ad8.md)): a `yaks-worker` agent definition that claims, notes, asks and shears.

## To try after a `/reload`

1. **Done 2026-12-26.** A foreground `delegate` child ran `echo $PI_SESSION_ID; yaks whoami`: its bash tool carried its own `PI_SESSION_ID` (`...90e81b2886a7`, not the parent's `...32bdd76260b2`) and yaks said `pi:1b2886a7`, a different actor from the parent's `pi:d76260b2`, with no configuration. `PI_SUBAGENT_CHILD` was unset in its bash environment.
2. The same with a background child.
3. Do children load our extension or delta-pi with no `subagents` setting? (Expected: no.)
4. What Delta shows for a child (a subthread? live or after the run?), and what its title and actor read like.
5. A `worker` told to `yaks ask`: does the parent's footer count it under "awaiting you", and what does FleetView say meanwhile?
6. An isolated worktree child: does the farm resolve (it should: the farm is shared by every checkout of the repo), and what is left to land?
7. How our footer and a widget sit with FleetView under the editor.
