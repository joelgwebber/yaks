---
type: topic
title: 'Pi integration: yaks and the Pi coding agent'
created: '2026-12-26T19:48:13Z'
tags:
- design
- agent
description: 'What yaks and the Pi coding agent each offer an integration, the terminal-handoff finding, the layering and decisions so far, and a map of the yak family: read before building or changing the Pi extension.'
---

# Pi integration: yaks and the Pi coding agent

Pi (`@earendil-works/pi-coding-agent`, 1.12.0 when this was written) already runs the yaks skills and the `yaks` CLI through its bash tool. What it lacks is anything of the farm in its own UI, and anything that enforces what the skills only ask. This dok records what each side offers, where the seams are and what is worth building. The work is the family [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

Other extensions in this area, and what to take from them: [Pi extensions in our area](/doks/research/pi-extension-landscape.md).

Written 2026-12-26 from a read of the Pi extension docs and examples, the yaks CLI and docs, and measurements on the schism farm (190 yaks); the first slice has been built and tried since (see First light). A claim marked *untested* is an inference.

## The shape: three layers

1. **Glue in the extension** (Pi-specific, thin): status, commands, hooks, identity.
2. **Harness-neutral facts in yaks** (the CLI): anything any harness would want, as a command with a stable `--json` shape.
3. **The farm's files**: authoritative, but read only as a change signal.

The rule that keeps them apart is yaks' own design test ([docs/skills.md](code:docs/skills.md), "The design test"): if a thing is expressible as a CLI query or mutation over the task files, it belongs in the tool, and the extension only presents it.

## What yaks offers an integration

- **A stated JSON contract.** `yaks api --json` prints `{version, contract}` (contract 6 today; the shapes only gain keys). `list`, `show`, `next`, `inbox`, `tick` and `find` are contract shapes. `sheds`, `status` and `stats` are diagnostic and may change in any release ([docs/cli.md](code:docs/cli.md), "JSON contract").
- **Safe concurrent writes.** Every writer takes the farm lock and commits itself, so Pi, a human's TUI and other agents can write at once.
- **A wake primitive.** `yaks wait --for human|agent [--new] [--timeout]` blocks until the inbox has rows (exit 0; exit 2 on timeout).
- **The farm's location.** `yaks path`. The farm is one git worktree shared by every checkout of the repo.
- **Actor resolution.** `--as`, then `$YAKS_ACTOR`, then a harness variable (`HARNESSES` in [src/actor.rs](code:src/actor.rs), Delta's today), then the git user.
- **Speed.** Measured 2026-12-26 on the schism farm: `list`, `next`, `inbox` and `sheds` take 0.17 to 0.2 s each; `tick --dry-run` takes 0.9 s. Fine on events, not on a keystroke.

## What Pi offers

From `docs/extensions.md` and `examples/extensions/` in the Pi install.

- **Hooks:** `session_start` and `session_shutdown`, `before_agent_start` (inject a message or patch the system prompt), `tool_call` (block or mutate a call), `tool_result`, `agent_settled`, `user_bash`.
- **UI:** `ctx.ui.setStatus` (footer), `setWidget`, `select`, `confirm` and `input` dialogs, `custom` components and overlays, autocomplete providers, `notify`.
- **Commands and tools:** `pi.registerCommand`, `pi.registerTool`, `pi.registerShortcut`; `pi.exec` for child processes.
- **Distribution:** extensions autoload from `~/.pi/agent/extensions/`, and packages are listed in `settings.json`, and a package declares its extensions under a `pi` key in `package.json` (`docs/packages.md`). This one ships inside the `@j15r/yaks` launcher package, so one release carries both ([yaks-5af4](/yaks/yaks/5a/yaks-5af4.md)).
- **Constraints:** extensions run in-process with full permissions. In `print` and `rpc` modes there is no TUI (`ctx.mode`, `ctx.hasUI`). Background work starts from `session_start`, never from the extension's factory function, and ends at `session_shutdown`.

## The terminal question

Can another process get part of Pi's terminal? Not part, but all of it, briefly. `examples/extensions/interactive-shell.ts` in the Pi install suspends Pi's TUI (`tui.stop()`), runs a child with `stdio: "inherit"` and resumes (`tui.start()`, then `requestRender(true)`). So `/yaks-tui` can hand the whole terminal to the real `yaks tui`, at full fidelity and with nothing reimplemented. Tried on 2026-12-26 under `tuiMode: fullscreen`, in tmux: it works (see [First light](/doks/design/pi-integration.md#first-light-2026-12-26)).

Embedding `yaks tui` in a Pi overlay was considered and set aside:

- `yaks tui --headless` takes actions on stdin (`key`, `type`, `click`, `scroll`, `resize`) and prints text frames. The text frames carry no colour (an `svg` action renders colour), and the mode exists for scripted tests, not as a stable surface.
- A pseudo-terminal plus an emulator in Node would give full fidelity, at the price of a native dependency (`node-pty`), a build step and a new failure mode.

Neither beats a handoff, which costs about twenty lines.

## First light (2026-12-26)

The first slice ([yaks-b836](/yaks/yaks/b8/yaks-b836.md)) is `npm/yaks/extensions/yaks.ts`: a footer line and `/yaks-tui`. It was run in a detached tmux session against an isolated Pi (`--agent-dir`), driven with `send-keys` and `capture-pane`.

- **The handoff works under `fullscreen`.** `/yaks-tui` gives the yaks TUI the whole terminal. On `q` Pi redraws its banner, editor and footer, takes input again, and no child process is left.
- **The footer is right and live.** It matched the CLI's own counts on this farm, followed shave, ask, answer, overdue and shorn made from another shell, and re-read on the way back from the TUI.
- **Cost is not a problem.** Three parallel `--json` reads per refresh (0.2 to 0.35 s on a 700-yak farm), off the input path, once a minute and on events.
- **Packaging needed one more edit than the manifest.** `scripts/build-npm.mjs` copies `bin/yaks.js` into the published launcher by hand, so it now copies `extensions/` too; `npm pack --dry-run` on its output lists the extension.
- **A yaks TUI quirk, independent of Pi:** it sometimes ignores a key pressed in its first seconds ([yaks-4f0b](/yaks/yaks/4f/yaks-4f0b.md)).
- **Not exercised live:** the `agent_settled` and `tool_result` triggers, which need a model call. `npm/yaks/test-extension.mjs` covers them against a stub of Pi's API.

## Decisions so far

- **Read through the CLI's `--json`, not the files.** The files are authoritative, but notes are never written by hand and the JSON contract is the stable surface. Files are at most an invalidation signal.
- **Writes go through the CLI**, with the session's actor in the environment.
- **Harness-neutral things go into yaks** ([yaks-c720](/yaks/yaks/c7/yaks-c720.md), `yaks context`); the extension stays glue.
- **No native yaks UI in Pi.** Pi shows a status line and short pickers; anything larger is `/yaks-tui`. The yaks TUI docs alone run to about 1,450 lines.
- **No MCP server and no tool per command, for now.** The CLI plus the skills already do the job. The first reason given here, that a tool's schema is sent on every request, holds only for `exposure: "direct"`: Pi also has `deferred` and `codemode` exposure, and other extensions ship dozens of tools that way ([the survey](/doks/research/pi-extension-landscape.md#4-pi-can-carry-many-tools-without-paying-for-them-a-correction)). The question that remains is whether a typed tool beats the CLI plus the skills for the model ([yaks-007a](/yaks/yaks/00/yaks-007a.md)).
- **Fail quiet.** No `yaks` on PATH, no farm for the directory, or no UI: the extension does nothing and says nothing. A yaks older than the contract it reads is the one case it says out loud, once.

## Risks and unknowns

- Pi's extension API may change between versions: the extension should name the Pi version it was built against.
- A gate on edits ([yaks-20d4](/yaks/yaks/20/yaks-20d4.md)) is a soft guard, since bash can still write files, and its false positives cost more than its misses.
- Session identity ([yaks-3217](/yaks/yaks/32/yaks-3217.md)): built in yaks from `PI_SESSION_ID`, so a resumed session (same session file, same id) keeps its actor and a fork is a new one. Not yet tried with sub-agent sessions.
- Several Pi sessions on one farm each run their own watcher and footer refresh, so polling cost multiplies.
- The skill is large (the `yaks` skill is about 35 KB). An extension cannot shrink it, but the session digest ([yaks-d7be](/yaks/yaks/d7/yaks-d7be.md)) can replace its session-start checklist.

## Where each idea lives

| Idea | Yak |
|---|---|
| First slice: footer status and `/yaks-tui` | [yaks-b836](/yaks/yaks/b8/yaks-b836.md) |
| `/yaks` picker and yak-id autocomplete | [yaks-588c](/yaks/yaks/58/yaks-588c.md) |
| A per-session actor name; Pi among the known harnesses | [yaks-3217](/yaks/yaks/32/yaks-3217.md) |
| `yaks context`, one orientation command for any harness | [yaks-c720](/yaks/yaks/c7/yaks-c720.md), from [yaks-1407](/yaks/yaks/14/yaks-1407.md) |
| The `yaks context` digest, injected once per session | [yaks-d7be](/yaks/yaks/d7/yaks-d7be.md) |
| Wake on the inbox, answer an ask in place | [yaks-703c](/yaks/yaks/70/yaks-703c.md) |
| Warn on an edit with no shaving yak | [yaks-20d4](/yaks/yaks/20/yaks-20d4.md) |
| A `yaks_note` tool | [yaks-007a](/yaks/yaks/00/yaks-007a.md) |
| Where the extension lives and ships | [yaks-5af4](/yaks/yaks/5a/yaks-5af4.md) |
| Leave the yaks skills out of the catalog where there is no farm | [yaks-ad5e](/yaks/yaks/ad/yaks-ad5e.md) |
| Survey of other Pi extensions | [yaks-338d](/yaks/yaks/33/yaks-338d.md) |
| `yaks tui --yak <id>`, for a deep-linking `/yaks-tui` | [yaks-c701](/yaks/yaks/c7/yaks-c701.md) |
