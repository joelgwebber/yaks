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

Embedding `yaks tui` in a Pi overlay was first set aside. The research of 2026-12-27 reverses part of that ([Embedding TUIs across processes](/doks/research/embedding-tuis-across-processes.md)):

- A pseudo-terminal plus an emulator, which `pi-interactive-shell` ships, works and is maintained, but it is the wrong layer for a program we control: it turns our cell grid into bytes for Pi to parse back.
- `yaks tui --headless` already speaks a line protocol (actions in, frames out). A probe that drew its frames in a Pi component and forwarded keys worked: first frame in 391 ms, 1 to 27 ms from key to frame, resize included. It is monochrome, because toque's text frames carry no colour. A styled stream in toque ([yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md)) and a Pi component over it ([yaks-c82a](/yaks/yaks/c8/yaks-c82a.md)) are the route.
- **A handoff must be async.** `spawnSync`, which this extension used, froze Pi for the whole handoff (0 heartbeats in 6 s); an async `spawn` kept the event loop and the agent run going, as Pi's own `ctrl+g` editor handoff does ([yaks-367c](/yaks/yaks/36/yaks-367c.md)).

## First light (2026-12-26)

The first slice ([yaks-b836](/yaks/yaks/b8/yaks-b836.md)) is `npm/yaks/extensions/yaks.ts`: a footer line and `/yaks-tui`. It was run in a detached tmux session against an isolated Pi (`--agent-dir`), driven with `send-keys` and `capture-pane`.

- **The handoff works under `fullscreen`.** `/yaks-tui` gives the yaks TUI the whole terminal. On `q` Pi redraws its banner, editor and footer, takes input again, and no child process is left.
- **The footer is right and live.** It matched the CLI's own counts on this farm, followed shave, ask, answer, overdue and shorn made from another shell, and re-read on the way back from the TUI.
- **Cost is not a problem.** Three parallel `--json` reads per refresh (0.2 to 0.35 s on a 700-yak farm), off the input path, once a minute and on events.
- **Packaging needed one more edit than the manifest.** `scripts/build-npm.mjs` copies `bin/yaks.js` into the published launcher by hand, so it now copies `extensions/` too; `npm pack --dry-run` on its output lists the extension.
- **A yaks TUI quirk, independent of Pi:** it sometimes ignores a key pressed in its first seconds ([yaks-4f0b](/yaks/yaks/4f/yaks-4f0b.md)).
- **Not exercised live:** the `agent_settled` and `tool_result` triggers, which need a model call. `npm/yaks/test-extension.mjs` covers them against a stub of Pi's API.

## Links and clicks in the transcript (2026-12-26)

Joel asked whether text in the message window can be made "live", so that selecting or clicking a yak or dok link opens its detail. What Pi 1.12.0 allows, from its source and an experiment:

- **What is clickable.** Pi's Markdown renderer makes a link clickable only for `http(s)`, `mailto` and `file:` URLs, and for a relative path that exists (resolved against the cwd, a `:12` or `#L12` suffix dropped). Any other scheme is not rendered as a link at all, so `yaks://open/<id>` is out. The yaks link grammar (`[id](id)`, `/doks/...`, `code:...`) is plain text in Pi today.
- **What a click does.** In fullscreen mode Pi captures the mouse, hit-tests the link itself, and runs a hard-wired opener (`open` on macOS, `xdg-open`, `rundll32`). There is no event or option for an extension to see or replace it. Outside fullscreen the terminal handles the click. Links need OSC 8 support (inside tmux, Pi emits them only if tmux forwards them; `PI_HYPERLINKS=1` or `terminal.hyperlinks` forces it).
- **What an extension can do.** `pi.registerMarkdownTransformer` rewrites Markdown for display only (user, assistant, thinking and custom text; synchronous; it runs on every streaming update). Components an extension renders itself (overlays, widgets, tool and message renderers) get real `click` events (`MouseRegion`) and keys. There is no transcript cursor, so no keyboard way to follow a link in Pi's own text.
- **Proved.** A throwaway extension turned `[yaks-3217](yaks-3217)` and a bare `yaks-b836` into `file://<farm>/yaks/yaks/32/yaks-3217.md` links; a mouse click injected into a tmux-hosted Pi at that cell made Pi run `open file:///.../yaks-3217.md` (logged by a shimmed `open`). It also showed what a real transformer must do: it rewrote an id inside a code span, and must link only ids that exist.

| Option | Works today | Result |
|---|---|---|
| A. Transformer to `file:` links ([yaks-8de1](/yaks/yaks/8d/yaks-8de1.md)) | yes | click opens the farm file in the default app for `.md`, not in Pi |
| B. Keyboard link picker overlay ([yaks-5329](/yaks/yaks/53/yaks-5329.md)) | yes | keyboard first; opens a detail overlay or the single-yak TUI; in-process |
| C. Our own components (cards, overlays) | yes | fully live, mouse and keys; only for what we render, not for the agent's prose |
| D. A custom scheme and an OS URL handler | **no** | the renderer rejects the scheme |
| E. Shadow `open` on `PATH` from the extension | yes, but | a hack: it changes what every command the agent runs resolves; not recommended |
| F. An upstream hook for link schemes and clicks ([yaks-da75](/yaks/yaks/da/yaks-da75.md)) | needs Pi | the clean fix: a click could open our overlay |

Built 2026-12-26: A and B are in the extension (`links.ts`, `picker.ts`; [docs](code:docs/pi.md)), verified in a real Pi. A click on a rewritten link made Pi run `open file:///...`; the picker lists, reads, follows links and hands off to the TUI.

Recommendation: A and B now (cheap, and they serve the mouse and the keyboard), C wherever we render something ourselves, and F as an upstream request. A draft:

> **Let extensions handle link activation.** The Markdown renderer only makes `http(s)`, `mailto`, `file:` and existing relative paths clickable (`resolveLinkUrl`), and fullscreen mode opens them with a hard-wired `openBrowser`. An extension that renders its own link scheme (a task tracker's `task:123`) cannot make it clickable or handle the click. Proposal: `pi.registerLinkHandler(scheme, handler)`; the renderer treats a registered scheme as clickable and the click path calls the handler (with the URL and the extension context) before falling back to the opener. Use case: a task tracker whose references open a detail overlay inside Pi.

## Sub-agents

How `pi-subagents` and Delta's sub-agents work and relate, and where the actor, `yaks ask` and the inbox wake fit: [Pi sub-agents, Delta sub-agents, and where yaks fits](/doks/research/pi-and-delta-subagents.md) ([yaks-af65](/yaks/yaks/af/yaks-af65.md)).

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

## What shipped: the orientation digest (0.0.52)

`yaks context` ([yaks-c720](/yaks/yaks/c7/yaks-c720.md)) is the harness-neutral digest, and the extension puts it in the first prompt of a session ([yaks-d7be](/yaks/yaks/d7/yaks-d7be.md)). Three things the work taught, worth keeping:

- **A digest has to be written against the real farm.** The first version listed `next` in id order: 142 "ready" yaks, the first a p4 idea, the inbox's own yaks repeated under it. The useful form leaves out what the inbox already lists, sorts by priority, says how many there are at each priority, and does not print an overdue yak twice. About 25 lines and 2 KB; the model's copy is about 450 tokens.
- **Run it as the agent.** Pi puts `PI_SESSION_ID` in the bash tool's environment only. An extension that runs `yaks context` with `pi.exec` is the human, and the digest would say so (and its "held" count would be the human's). The extension runs it with the session id in the environment, the same as the agent's own shell.
- **A message, not the system prompt.** A `before_agent_start` message is stored in the session: a resumed session already has its digest (no repeat), the person sees one folded line (`ctrl+o` expands the text the model gets), and nothing in the cached prefix changes. Pi puts it after the user's prompt as a second user-role message. The text says it is information, not instructions, since yak titles are written by people and other agents.

## Placement: where the yaks UI shows in Pi (a proposal, 2026-12-28)

Joel's use of the first slices: the near-full-screen overlay (`/yaks-view`) works but hides the conversation, and the link picker is "hamstrung by its inability to use the native binary": it redraws yaks in TypeScript. The principle that follows: **the extension chooses the placement; yaks draws the content.** The extension passes a yak id or a view name on a command line, and everything visual is the native TUI's.

What was measured (evidence attached to [yaks-eb76](/yaks/yaks/eb/yaks-eb76.md): `target/pi-research/sidebar/`):

- **Pi's overlay is a cover, not a split.** `overlayOptions` has `anchor`, `width` and `maxHeight` as percentages, `margin`, `row`/`col`, `visible(termWidth, termHeight)` and `nonCapturing`, so a right-hand 38% panel is a three-line change (tried: `anchor: "top-right", width: "38%"`; the embedded child resizes to the width it is given). But Pi cannot reflow the conversation around it: with long assistant lines, the left 60% of each line stays readable and each line is cut off mid-sentence. Fine for a glance you dismiss; not for reading beside. Only a real split fixes that.
- **A real split exists in the multiplexers.** `rex split --split=right --ratio 40 --focus=false -- <command>` places a block beside Pi's own (`$REX_BLOCK`), and tmux has `split-window -h -l 40%`: the native binary, mouse and editor included, with the conversation reflowed. This is [yaks-28d3](/yaks/yaks/28/yaks-28d3.md).
- **A widget reflows.** `ctx.ui.setWidget()` puts a few rows above or below the editor and the conversation shrinks to fit: the right construct for a passive "what this thread is working on", not an overlay.
- **`yaks tui` has no launch arguments** (only `--headless`, `--size`, `--diff`, `--embed`). A single yak ([yaks-c701](/yaks/yaks/c7/yaks-c701.md)), a view, or a narrow layout all need the TUI to accept them first.
- **The TUI at sidebar widths** (`yaks tui --headless --size 60x30`): it already becomes single-pane under about 140 columns (Enter shows the detail over the whole area). But the list row spends about 38 columns on `id p2 task 🐑` before the title, so titles get ~15 characters at 60 columns and "…" at 44, and the tab row silently drops tabs (Inbox is gone at 44).
- **A clicked yak link cannot reach the native viewer.** Pi opens `file:` links with the system opener and has no hook ([yaks-da75](/yaks/yaks/da/yaks-da75.md) is the upstream proposal). The keyboard path can: a `/yaks <id|view>` command with argument completion ([yaks-588c](/yaks/yaks/58/yaks-588c.md)), listing the ids the conversation mentions first. That replaces the picker with Pi's own completion UI and no TypeScript rendering.
- **Links print as URLs where Pi cannot draw hyperlinks** (inside tmux without `PI_HYPERLINKS=1`): `yaks-0686 (file:///Users/…/yaks-0686.md)` in the transcript, longer than the id it replaced.

The ladder, from the least to the most room, each with the same `<id|view>` argument: a **widget** (passive: this thread's yaks), a **side or centred overlay** (a glance; the in-Pi fallback), a **multiplexer pane** (to read beside; the default when `$REX_BLOCK` or `$TMUX` is set), and the full-screen **handoff** (`/yaks-tui`, as now). The footer names the commands (`/yaks inbox`) rather than being clickable (not verified: whether Pi hit-tests the footer).

Order of work: `yaks tui --yak <id>` first, since the pane, the overlay and the link path all need it; then `--view` and the narrow layout; then `/yaks` with completions and the placement choice; the widget after [yaks-5d41](/yaks/yaks/5d/yaks-5d41.md) gives it a feed of recent changes. Not verified: `rex split` and tmux from inside an extension (read from `--help`, not run: a split would have changed the live Rex), the footer as a click target, and a light theme.

## State after v0.0.52 (2026-12-30), and the next pass

Shipped and in use: the footer; the async full-screen handoff; session identity (`pi:<id>`); the embedded overlay; clickable links; `yaks context` and its once-per-session digest; `/yaks` with its placements and completion; the held-yaks widget; and, on the yaks side, `tui --open`, `tui --view`, the narrow-pane layout and the dropped-first-key fix. Joel has used the split, single yaks, doks and completion ("works a charm"), and confirmed the Rex split works.

Next is a simplification pass, not more features: [yaks-89b3](/yaks/yaks/89/yaks-89b3.md) holds the proposal (split or full-terminal by default, the overlay opt-in and kept, one command, one settings key, one lookup) and the open questions. What it rests on, measured:

- **Pi settings carry our configuration**: `pi.getSettings().yaks` returns an unknown key, deep-merged across user and project settings, and Pi preserves it. No new mechanism is needed, and a per-project placement is free.
- **The npm launcher costs about 100 ms per call** (a `node` process before the real binary), and the footer makes four calls a refresh. Native `yaks` is 10 ms for a trivial command and 60 to 280 ms once it loads the farm, so a per-keystroke lookup needs a long-lived process or a cache.
- **Rex mirrors tmux** for reusing a pane: a labelled block (`rex split --label --json`), `rex block ls --json`, `rex block close`.
- **Edge cases the code has today**: a target that does not exist opens a split that vanishes in under 1.5 s with the error unseen; the pane runs the multiplexer's first `yaks` on its PATH, not the one Pi probed; Rex gets no `--cwd` and no reuse; a pane's edits are attributed to the person, since it has no `PI_SESSION_ID` (right, but worth saying).

## State after the simplification (the family `yaks-f43a`, `yaks-89b3`)

Joel's answers shaped it: one command, one setting home each, no compatibility shims (two users), a
fast one-shot lookup before any server.

- **`yaks open <target> [--in split|full] [--dir ..] [--size ..] [--json]`** (`yaks-60d4`) decides where the
  TUI goes: a split of tmux or Rex that the next open replaces (a marked pane, or a labelled Rex block),
  your own command, or this terminal. Its settings are the `open:` section of
  `~/.config/yaks/config.yaml`, so a shell, Pi and later Rex blocks behave the same. `--in full --json`
  never takes the terminal: it hands the caller `argv` and `exe`, which is how Pi steps aside.
- **The Pi extension** (`yaks-7088`) is a caller of that: one `/yaks [target] [--in split|full|overlay]
  [--dir ..]`, settings as a `yaks` key in Pi's own `settings.json` (`poll`, `digest`, `widget`, `links`,
  `key`), and the footer and the widget from one `context --json --limit 0` read (four calls became one).
  The overlay stays, opt-in. A target `yaks open` rejects is a notice in Pi in yaks' words.
- **`yaks goto`** (`yaks-95e2`) is `#` as a command: `src/goto.rs` holds the matcher and the order the TUI's
  picker used, so completion in Pi ranks as the TUI does. `/yaks ` is two calls (mentions by `--ids`, the rest
  by one lookup) and the extension no longer keeps a copy of every title and view.
- **Speed.** A lookup over this farm (about 1,100 yaks, 250 documents) is 107-122 ms in a release build, so no
  `--serve` mode (`yaks-d219` stays an idea). It is not goto's own cost: `--kind view` loads almost nothing and takes
  96 ms, `yaks list --json --all` 117 ms, `yaks api --json` 8 ms. The rest is farm discovery, six `git`
  processes at about 8 ms each, paid by every command and the TUI's start (`yaks-2328`).
- **Found on the way:** a yak title with an escaped apostrophe and a ` #` read back empty
  (`yaks-66a8`, fixed in `fields::strip_comment`).
- **Not verified:** Rex reuse of the pane (label, find, close, split) on a live Rex; `yaks open` with the zellij or
  wezterm `command`; the overlay end to end after the rework (its dry-run check is tested, the embed view is
  unchanged since 0.0.52); completion latency through the npm launcher.

## Where each idea lives

| Idea | Yak |
|---|---|
| First slice: footer status and `/yaks-tui` | [yaks-b836](/yaks/yaks/b8/yaks-b836.md) |
| `/yaks` picker and yak-id autocomplete | [yaks-588c](/yaks/yaks/58/yaks-588c.md) |
| A per-session actor name; Pi among the known harnesses | [yaks-3217](/yaks/yaks/32/yaks-3217.md) |
| `yaks context`, one orientation command for any harness (0.0.52) | [yaks-c720](/yaks/yaks/c7/yaks-c720.md), from [yaks-1407](/yaks/yaks/14/yaks-1407.md) |
| The `yaks context` digest, injected once per session (0.0.52) | [yaks-d7be](/yaks/yaks/d7/yaks-d7be.md) |
| Wake on the inbox, answer an ask in place | [yaks-703c](/yaks/yaks/70/yaks-703c.md) |
| Warn on an edit with no shaving yak | [yaks-20d4](/yaks/yaks/20/yaks-20d4.md) |
| A `yaks_note` tool | [yaks-007a](/yaks/yaks/00/yaks-007a.md) |
| Where the extension lives and ships | [yaks-5af4](/yaks/yaks/5a/yaks-5af4.md) |
| Survey of other Pi extensions | [yaks-338d](/yaks/yaks/33/yaks-338d.md) |
| Sub-agents: how they work, and where yaks fits | [yaks-af65](/yaks/yaks/af/yaks-af65.md) |
| Clickable yaks links; a keyboard link picker; an upstream link hook | [yaks-8de1](/yaks/yaks/8d/yaks-8de1.md), [yaks-5329](/yaks/yaks/53/yaks-5329.md), [yaks-da75](/yaks/yaks/da/yaks-da75.md) |
| A `yaks-worker` agent for pi-subagents | [yaks-9ad8](/yaks/yaks/9a/yaks-9ad8.md) |
| Placement: open on one yak; open on a view; the TUI at sidebar widths | [yaks-c701](/yaks/yaks/c7/yaks-c701.md), [yaks-4fd5](/yaks/yaks/4f/yaks-4fd5.md), [yaks-c686](/yaks/yaks/c6/yaks-c686.md) |
| Placement: a pane beside Pi; a passive widget; an upstream docking overlay | [yaks-28d3](/yaks/yaks/28/yaks-28d3.md), [yaks-02cb](/yaks/yaks/02/yaks-02cb.md), [yaks-6ee5](/yaks/yaks/6e/yaks-6ee5.md) |
| Links print as URLs where Pi cannot draw hyperlinks | [yaks-1c40](/yaks/yaks/1c/yaks-1c40.md) |
| Pi session id in session notes and `thread:` | [yaks-f318](/yaks/yaks/f3/yaks-f318.md) |
| `yaks tui --yak <id>`, for a deep-linking `/yaks-tui` | [yaks-c701](/yaks/yaks/c7/yaks-c701.md) |
| Hand the terminal over asynchronously | [yaks-367c](/yaks/yaks/36/yaks-367c.md) |
| Open a yak beside Pi in a multiplexer pane, over Pi otherwise | [yaks-28d3](/yaks/yaks/28/yaks-28d3.md) |
| toque: an embeddable stream (styled frames, events) | [yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md) |
| The yaks TUI in a Pi overlay, over that stream | [yaks-c82a](/yaks/yaks/c8/yaks-c82a.md) |
| The embedded view's gaps: mouse, a yak to open on, a non-terminal fallback | [yaks-eb76](/yaks/yaks/eb/yaks-eb76.md) |
| Rex 1.1 blocks: a sheds and inbox board (spike) | [yaks-be9f](/yaks/yaks/be/yaks-be9f.md) |
| Simplification: `yaks open`, the extension on it, `yaks goto` | [yaks-89b3](/yaks/yaks/89/yaks-89b3.md), [yaks-60d4](/yaks/yaks/60/yaks-60d4.md), [yaks-7088](/yaks/yaks/70/yaks-7088.md), [yaks-95e2](/yaks/yaks/95/yaks-95e2.md) |
| Farm discovery's six git processes; a title that read back empty | [yaks-2328](/yaks/yaks/23/yaks-2328.md), [yaks-66a8](/yaks/yaks/66/yaks-66a8.md) |
