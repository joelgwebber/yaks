---
type: topic
title: 'Embedding TUIs across processes: Pi, Rex blocks and the prior art'
created: '2026-12-27T18:15:53Z'
tags:
- research
- agent
- tui
sources:
- /sources/2026/12/2026-12-27-7a22ab0d-mitchell-hashimoto-custom-blocks-in-pure-lua-and.md
- /sources/2026/12/2026-12-27-e3a243cd-slide-1-of-mitchell-hashimotos-post-custom.md
- /sources/2026/12/2026-12-27-a6a9cf2f-slide-2-of-mitchell-hashimotos-post-blocks-react.md
- /sources/2026/12/2026-12-27-f9a50255-slide-3-of-mitchell-hashimotos-post-blocks.md
- /sources/2026/12/2026-12-27-11a14e97-rex-docs-server-api-methods-reference-blocks.md
- /sources/2026/12/2026-12-27-77b1effd-rex-docs-whats-rex-libghostty-core-sessions.md
- /sources/2026/12/2026-12-27-9e62f0ed-neovim-ui-protocol-api-ui-events-external-uis.md
- /sources/2026/12/2026-12-27-b604e61b-tmux-wiki-control-mode-a-text-protocol-for.md
- /sources/2026/12/2026-12-27-35154f7f-agent-client-protocol-terminals-client-hosted.md
- /sources/2026/12/2026-12-27-6b43bb16-zellij-user-guide-rendering-a-ui-plugins-print.md
- /sources/2026/12/2026-12-27-c39b22c3-zellij-user-guide-plugin-lifecycle-load-update.md
- /sources/2026/12/2026-12-27-d1cea41a-mcp-apps-interactive-uis-in-sandboxed-iframes-a.md
- /sources/2026/12/2026-12-27-28770417-delta-docs-extensions-experimental-api-v01-tool.md
- /sources/2026/12/2026-12-27-9a01be07-readme-of-pi-interactive-shell-0180-agent-and.md
- /sources/2026/12/2026-12-27-61dc13bd-readme-of-pi-terminal-mux-069-one-surface-api.md
- /sources/2026/12/2026-12-06-af8d75de-rex-custom-ui-rexuiinput-and-rexuipick.md
- /sources/2026/12/2026-12-28-28b930f3-readme-of-tui-protocol-a-protocol-for-mutable.md
- /sources/2026/12/2026-12-28-39a17a3d-tui-protocol-prior-art-and-project-evidence.md
- /sources/2026/12/2026-12-28-eff75576-domterm-wire-byte-protocol-osc-72-and-721-html.md
- /sources/2026/12/2026-12-28-881ce246-mosh-the-mobile-shell-the-state-synchronization.md
stale_after: P3M
description: 'How a UI built in one process is shown by another (hand over the terminal, PTY, cell grid, semantic widgets, data), what Rex 1.1 blocks are, what Pi does while a child holds the terminal (measured), what the prior art shares, and what to build for yaks in Pi: read before designing any embedded or cross-process yaks view.'
---

# Embedding TUIs across processes: Pi, Rex blocks and the prior art

Joel asked on 2026-12-27 ([yaks-ba2b](/yaks/yaks/ba/yaks-ba2b.md)) how a TUI gets embedded across processes, in Pi, in Rex and in anything else that has tried, and whether one protocol could unify them. This dok answers from primary sources (all saved and cited), two experiments in a real Pi, and a proof of concept. It builds on [Pi integration](/doks/design/pi-integration.md), [Rex terminal integration](/doks/research/rex-terminal-integration.md) and [Pi sub-agents, Delta sub-agents, and where yaks fits](/doks/research/pi-and-delta-subagents.md). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

What is measured, what is read from docs, and what is inference is said at each point. The list of what was not checked is at the end.

## The short version

- **Five ways to put another process's UI in front of a person**, in rising order of integration: hand over the terminal; forward a byte stream (a PTY and an emulator); forward a cell grid (frames out, input events back); forward semantic widgets (the host draws them); forward data and typed methods (the host builds its own UI). Everything researched sits at one of these ([the table](#the-levels)).
- **Rex 1.1 "blocks" are levels 2 to 4 in one thing**: a plugin *process*, not a terminal, that draws a cell grid, declares typed methods, subscribes to events (including other blocks' program-status changes) and keeps persisted state, over a protocol Mitchell Hashimoto calls "just JSON over HTTP". It is preview-only and its protocol is not yet documented. The picture comes from three slides read by OCR and, since 2026-12-27, from running the preview in isolation and writing a yaks board block against it, which worked ([Rex blocks](#rex-blocks)).
- **There is no common protocol to aim at, and the evidence says there won't be one**: every host defines its own envelope. What they share is the **frame model**, a styled cell grid plus input events. yaks already has it, in toque. What is missing is a styled stream format, not a protocol ([can they unify?](#can-they-unify)). A search for proposals found only single-maintainer prototypes for in-band terminal content, none adopted ([has anyone proposed one?](#has-anyone-proposed-a-common-protocol)).
- **In Pi, an agent run keeps going while a child holds the terminal, if the handoff is async.** Measured: a 6 s async handoff had 59 heartbeats and a 102 ms longest gap; a `spawnSync` handoff had none and froze Pi for 6.1 s. Pi's own `ctrl+g` editor handoff is async. Ours uses `spawnSync` and should change ([Pi's lifecycle](#pis-lifecycle)).
- **Embedding the yaks TUI in a Pi overlay already works** through toque's headless mode, in monochrome: first frame in 391 ms, 1 to 27 ms from key to frame, resize works, no PTY and no native dependency ([the proof of concept](#proof-of-concept-the-yaks-tui-in-a-pi-overlay)).
- **Pi is the richer host for a yaks view today.** Delta's extension API (v0.1) can review and block tool calls and add slash commands, and nothing else; Pi can put a view in the footer, a widget, an overlay, a hotkey or a handed-over terminal. Pi's limits are terminal limits ([Pi against Delta](#pi-against-delta)).

## The levels

| Level | What crosses the boundary | Who draws | Seen in | Fit for yaks |
|---|---|---|---|---|
| 0. Hand over the terminal | the terminal itself | the child | Pi's `ctrl+g` editor; our `/yaks-tui`; `/yaks-links` `t` | done; make it async |
| 1. Byte stream | the bytes of a PTY | the host's terminal emulator | `pi-interactive-shell` (PTY and xterm), ACP `terminal/create` (the client hosts it), tmux control mode `%output`, libghostty (Rex's core) | heavy, and the wrong layer for an app we control |
| 2. Cell grid | frames of styled cells out; key, mouse and resize events back | the host paints the cells | Neovim `ext_linegrid`, Zellij `render` (ANSI to stdout), Rex `Block:draw(frame)`, toque's `Buffer` | the shared denominator |
| 3. Semantic widgets | components: list, table, input, dialog | the host themes and draws | Zellij built-in components (a DCS extension), Neovim's externalized cmdline, popupmenu, messages and tabline, Rex `rex.ui.pick` and `frame:list`, Pi RPC `extension_ui_request`, MCP Apps (HTML) | portable, with a small vocabulary |
| 4. Data and methods | JSON, typed methods, events | the consumer | the yaks `--json` contract, Rex `rex block call`, MCP tools, ACP | already ours |

Sources: [Neovim](/sources/2026/12/2026-12-27-9e62f0ed), [Zellij rendering](/sources/2026/12/2026-12-27-6b43bb16), [tmux control mode](/sources/2026/12/2026-12-27-b604e61b), [ACP terminals](/sources/2026/12/2026-12-27-35154f7f), [MCP Apps](/sources/2026/12/2026-12-27-d1cea41a), [pi-interactive-shell](/sources/2026/12/2026-12-27-9a01be07), and Pi's own `docs/rpc-extension-ui.md`.

## Rex blocks

### What is public

- Rex is "a native terminal app, built around the libghostty core, with a powerful multiplexer". A session holds windows, which hold blocks, and "today a block is always a terminal" ([Rex: What's Rex](/sources/2026/12/2026-12-27-77b1effd)).
- The published server API (Rex 1.0.x) already has the block machinery ([Rex Server API](/sources/2026/12/2026-12-27-11a14e97)):
  - `block_creator.list` lists **creators** with reverse-DNS names (`com.superlogical.terminal`, `com.superlogical.fs`) and their **flavors** (`com.superlogical.terminal.shell`), each with an `options_schema` and the **typed methods** its blocks provide (`args_schema`, `output_schema`);
  - `block.method` calls one, `block.event` delivers `key`, `paste`, `mouse`, `wheel` and `focus` events, `help.all` and `GET /api/help` (and `/llms.txt`) describe everything the server offers;
  - a creator can come from a **block plugin**, with `plugin_restart`, an `availability` of `plugin_crashed`, and `plugins_changed` events: the plugin is a supervised process;
  - `session.open_items` "opens files or directories in a new block beside another; the server chooses the block by their type", trying flavors whose `open` list claims the type (the doc's example flavor is `com.example.table.grid`);
  - floating layers (`session.new_layer`, `float_block`) exist.
- `rex.ui.input` and `rex.ui.pick` are the only native UI today: palette prompts, mirrored on every connected client ([Rex custom UI, saved 2026-12-06](/sources/2026/12/2026-12-06-af8d75de-rex-custom-ui-rexuiinput-and-rexuipick.md)).

### What Mitchell showed (2026-12-21, Rex Server 1.1 preview)

From [his post](/sources/2026/12/2026-12-27-7a22ab0d) and its three slides, read by OCR ([slide 1](/sources/2026/12/2026-12-27-e3a243cd), [2](/sources/2026/12/2026-12-27-a6a9cf2f), [3](/sources/2026/12/2026-12-27-f9a50255); the transcriptions are noisy and the images are authoritative):

- **The protocol:** "just JSON over HTTP, so you can create a block in any language (with some custom binary protocols for certain data streams)". Documentation and SDKs in several languages are promised. A Lua block is "a separate process that speaks the block protocol and owns the Lua VM", so it is an ordinary external plugin that happens to be Lua. It is in Rex Server 1.1, not released, available on the preview channel.
- **A whole plugin in Lua** (slide 1, "a live board of your coding agents in under 20 lines"): one line in `init.lua` (`rex.plugin { name = "board", module = "board" }`), a `rex.block_type { name = "demo.mini.board", title = "Agents" }`, an event handler (`Board.on["terminal.program_status_changed"]`, so a block reacts to *another block's* OSC 7501 status), and `function Board:draw(frame)` that calls `frame:print(x, y, ...)`. `self.state` is saved with the block and survives a server restart; `rex config reload` swaps the code under open blocks.
- **Input** (slide 2): `function Board.keys:r()` binds a key; `self:input{ title = ... }` asks the person *for this block only*; `rex.block(id):input{ parts = { { paste = text }, { key = "enter" } } }` types into another block (an agent's terminal), "pasted and submitted in one write".
- **Typed methods** (slide 3): `Notes.methods.add = { description, args = { text = "string" }, run = function(self, args) ... end }`, checked by Rex before the code runs; listed by `rex block inspect`, callable as `rex block call -b notes add '{"text": ...}'` from a shell, an agent or another block, and a method without arguments appears in the command palette, ready for a key binding. `frame:list{ items = ... }` is a built-in widget.

### What running the preview showed (2026-12-27)

Rex 1.1.0-preview.4 (published 2026-12-23 on the `preview` channel, API revision 69) is a standalone `rex` binary on the channel's manifest. It was downloaded (checksum verified) and run **in isolation** beside the live Rex: its own `HOME`, state and socket, `REX_SERVER` unset, the live server untouched, everything removed afterwards. All of it was headless, through the CLI and the server's API; no GUI client was attached. Evidence: attached to [yaks-be9f](/yaks/yaks/be/yaks-be9f.md) (`rex-preview/`).

- **Mitchell's slides run as shown.** The Notes and Board examples, typed from the OCR, load unchanged: `rex.plugin`, `rex.block_type`, `Block:draw(frame)` with `frame:print` and `frame:list`, `Block.methods.<name> = { description, args, run }`, `Block.on[...]`. Each plugin is a supervised process (the server log names its pid) and is restarted on `rex config reload` after its Lua files change.
- **A non-terminal block's content is a server-hosted cell grid with the terminal's method set**: `format` (the screen as text, HTML or escape sequences), `input`, `resize`, `modes`. The built-in file viewer and file browser have it, and so do Lua blocks. So an agent or a script can read a block's screen through the API with no client attached.
- **Typed methods are real.** Declared with a one-line argument shorthand (`args = { text = "string" }`), listed by `rex block inspect`, called with `rex block call -b <block> <method> '<json>'`, and validated by the server before the code runs (a wrong or missing argument is a 400).
- **A yaks board block took about 80 lines of Lua** (`rex.exec` over `yaks ... --json`). It drew Shaving and Inbox from the real farm and offered `refresh`, `use` and `answer`; `answer` ran the real `yaks answer` (`needs: human` to `agent`) in a scratch farm.
- **Blocks react to other blocks.** The board did not notice a yak shaved behind its back until another block (a terminal) reported an OSC 7501 program status; then its `terminal.program_status_changed` handler re-read the farm. Pi reports a program status (blocked while a dialog waits), so a yaks block beside Pi would refresh when Pi blocks on an ask. That was tested with a stand-in terminal, not with Pi.
- **Protocols seen:** control is `rex.control.v1`, HTTP upgraded to a WebSocket at `/api/control`; block data is carried by `data.connect` tickets on `rex.data.terminal.v1` and `rex.data.bytes.v1`, the only two. Since a block has the terminal's methods and those are the only content streams, a drawn frame most likely travels as a terminal stream (inference). The server documents itself: 170 methods, `rex api list`, `describe`, and `help.all`.
- **Boundaries in preview.4:** a Lua block type cannot yet declare `open` claims (the field is ignored with a warning), so a yaks flavor cannot yet take farm documents over the viewer; an unknown argument shorthand invalidates the whole block type; `rex block stream` is not implemented; a block opened before a plugin reload keeps its old method list.
- **A write from a block inherits the server's environment**: the `answer` note was stamped with this Pi session's actor, so a block that writes should pass `--as`.
- **Not tested:** how the Mac or iOS app draws a block, key bindings (`Block.keys`), saved state across a restart, `frame:list` styling, several clients, a plugin in another language (Mitchell says any language works over the same JSON protocol).

### What it means for yaks (inference)

- A block is a **pane, never nested**: Pi, running in a terminal block, cannot host one, and a Rex block cannot host Pi's UI. The two compose by *adjacency* (a yaks block beside the Pi pane), which a Pi extension can ask for through the `rex` CLI (`REX_BLOCK` names the block it runs in).
- The slide 1 board is nearly **`yaks sheds`**, and slide 2's reply is nearly **`yaks answer`**: a Rex block listing each agent's yak and `needs` state, with a key that answers an ask, is a Lua file over `yaks ... --json`. That is a cheap spike once 1.1 is out.
- The block's value for yaks is mostly **levels 3 and 4**, not drawing: typed methods addressable from `rex block call`, palette actions, events and saved state. A yaks TUI already runs in a Rex terminal pane, with the status and resume protocols of [yaks-9551](/yaks/yaks/95/yaks-9551.md); a block that merely re-draws the TUI adds little.
- **`session.open_items` plus a yaks flavor** is the Rex-native form of "a link opens a real viewer beside": a flavor that claims farm documents. Floating layers are the form of "a big popup".
- **Still unknown:** whether a plugin in another language can draw, and with what styling vocabulary; how a GUI client renders a block.

## Pi's lifecycle

### Sub-agents: async, and steerable

Covered in [Pi sub-agents, Delta sub-agents, and where yaks fits](/doks/research/pi-and-delta-subagents.md), docs-based. In short: a foreground child is a session inside the parent process; a background child is a detached runner. Both are visible in FleetView and `/subagents-fleet`, which also steers or stops a run (`subagent_steer`, `subagent_stop`); `subagent_status` lists child questions; Delta mirrors each child as a subthread and, if the child loads delta-pi, lets a person message it there. The person does not talk to a child in a pane of its own: the inspector and the parent are the routes.

### Does a run continue while a child TUI has the terminal? Measured: yes, if the handoff is async

A mock model server streamed one token a second for 20 s; a probe extension logged a 100 ms heartbeat and each `message_update`; three **hotkeys** (no slash command) handed the terminal to a child 3 to 4 s into the run. Evidence: attached to [yaks-ba2b](/yaks/yaks/ba/yaks-ba2b.md) (`pi-research/lifecycle-probe/`).

| Handoff | Window | Heartbeats | Longest gap | Agent updates in the window |
|---|---|---|---|---|
| async `spawn`, `sleep 6` | 6.0 s | 59 | 102 ms | 6 (5 before, 11 after) |
| `spawnSync`, `sleep 6` | 6.0 s | 0 | 6,114 ms | 0 (5 before, 17 after, in a burst) |
| async `spawn`, the real `yaks tui` (alternate screen) | 12.1 s | 120 | 102 ms | 12 (4 before, 6 after) |

- `tui.stop()` removes Pi's stdin listener, pauses stdin and restores the terminal, but does not block, and Pi skips rendering while stopped (`@earendil-works/pi-tui@1.12.0 dist/tui.js`, `stop()` and the `stopped` guards). So an async child owns the keyboard and the agent loop keeps running, redrawn on `tui.start()`.
- **`spawnSync` freezes everything in the process**: timers, the model stream's reads, tool output. Nothing was lost in the probe (the kernel buffered the stream), but a long handoff would starve a real provider connection and every extension timer.
- **Pi's own idiom is async.** `ctrl+g` ("open in external editor") awaits `spawn(..., { stdio: "inherit" })` and says "Do not use spawnSync here" (`@earendil-works/pi-coding-agent@1.12.0 dist/modes/interactive/external-editor.js:29-45`); in fullscreen mode it also calls `tui.stop({ preserveScreen: true })` and dumps the transcript to the main screen first. Our `/yaks-tui` copied the older `spawnSync` example ([npm/yaks/extensions/yaks.ts](code:npm/yaks/extensions/yaks.ts#L226-L231)).
- So "does the thread keep working" is: **yes, but the person cannot see it** until Pi is back; the output is waiting. Whether to show a status (the footer is not drawn either) is a design choice.

### Hotkeys, not just slash commands: yes

`pi.registerShortcut(key, { handler(ctx) })` receives an `ExtensionContext` with `ctx.ui`, and `ctx.ui.custom` plus a handoff works from it: all three probe hotkeys (`alt+u`, `alt+i`, `alt+t`) opened a child mid-run. Limits: the key must not collide with a built-in (`ctrl+shift+t` is `/tree`); `ctrl+shift+<letter>` needs the Kitty keyboard protocol or `modifyOtherKeys`, which tmux only forwards with `extended-keys on` (Pi warns at startup when it is off). The model can start a child through a tool, and an event handler (`agent_settled`) can too.

### Background terminals: nothing built in, a crowded ecosystem

Pi's docs have no notion of background terminals, jobs or PTYs: the bash tool is synchronous with a timeout. The npm `pi-package` gallery (searched 2026-12-27, listings only unless noted) has at least four families, none agreed upon:

- **PTY in a Pi overlay:** `pi-interactive-shell` (read, below), `@joyanhui/pi-ext-float-term` (node-pty), `pi-persistent-term`, `@ifi/pi-bash-live-view`, `pi-prime` (a native PTY terminal).
- **Background processes and tasks:** `@99percentpeople/pi-background-tasks` ("attachable PTY/TUI sessions"), `pi-async-shell`, `@jalbarrang/pi-processes`, `@artale/pi-procs`, `pi-bg-run`, `realtasks`.
- **Panes in a multiplexer:** `pi-agents-tmux`, `pi-tmux-subagent`, `pi-farm`, `pi-repl`, `@phux/pi`.
- **A mux abstraction:** [`pi-terminal-mux`](/sources/2026/12/2026-12-27-61dc13bd) offers one surface API (`createSurface`, `sendCommand`, `readScreen`, `closeSurface`, `pollForExit`) over muxy, cmux, tmux, zellij, wezterm, herdr, otty and orca, with a headless fallback. **Rex is not among them**, though the `rex` CLI has the same verbs (`split`, `send`, `capture`, `wait`).

Delta has its own terminals; delta-pi syncs "completed tool and shell output" into a thread but adds no terminal concept to Pi.

## What a PTY embed costs

`pi-interactive-shell` 0.18.0 ([README](/sources/2026/12/2026-12-27-9a01be07), source read, not run) is the mature example. Its stack is a PTY from `zigpty` (prebuilt binaries, no `node-gyp`), an `@xterm/headless` emulator, `@xterm/addon-serialize` to read the screen back as ANSI, and an overlay component whose `render(width)` returns those lines and whose `handleInput` forwards keys. About 2,700 lines across the overlay, PTY and key-encoding files, including a resize done through a helper process and 333 lines to translate Pi's key names to terminal bytes. It adds agent control (the model sends input to the same session and the person can take over), dispatch and monitor modes.

- **It works and is maintained**: the "too hacky" worry is answered by its existence. The costs are weight (a native binary per platform, an emulator, key translation, resize) and a failure surface, not feasibility.
- **For a program we control, it is the wrong layer**: it turns our cell grid into bytes so Pi can parse them back into a grid. If someone needs *any* TUI inside Pi, `pi-interactive-shell` exists; we should not rebuild it.
- Pi ships no emulator (`@xterm/headless` is a dev dependency of `pi-tui`), and Node has no built-in PTY.

## What was built (2026-12-28)

The proof of concept became the real thing, in two repositories, uncommitted when this was written.

- **toque** ([yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md)): `Format::Embed` makes a session speak `toque.embed.v1`: a `hello`, a `frame` per action with styled rows (SGR strings), `event` objects, and `error` objects instead of `! …` lines; `HeadlessApp::host_events` lets an app send its own events. The encoder is `src/embed.rs`; the README says it is not a standard. The text format is unchanged.
- **yaks** ([yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md)): `yaks tui --embed`. An embedded TUI asks its host to open a link (an `open` event) instead of launching a viewer on its own machine.
- **Pi** ([yaks-c82a](/yaks/yaks/c8/yaks-c82a.md)): `EmbedView` in `npm/yaks/extensions/embed.ts`, a component over the child, shown by `/yaks-view` and `ctrl+shift+e` in an overlay. It maps Pi's key data (kitty protocol included) to actions, follows the overlay's width, and stops the child on close and at shutdown.
- **Measured** against the real farm: first frame 596 ms, 18, 3 and 224 ms from `j`, `Tab` and `Enter`. In a real Pi, the view drove the real TUI, re-laid out on a resize, closed cleanly with no child left, and **the agent run kept streaming underneath** (296 heartbeats in 30 s, longest gap 108 ms) while the view answered keys.
- **Not done**, filed as [yaks-eb76](/yaks/yaks/eb/yaks-eb76.md): the mouse, a yak to open on, a fallback for non-terminal frontends, slow synchronous writes.
- **One trap on the way:** the toque checkout used for the first edit was seven commits behind `origin/main`, so the stream was re-applied on top of upstream's mouse and `svg` actions before it built against yaks.

## Proof of concept: the yaks TUI in a Pi overlay

[toque](https://github.com/joelgwebber/toque), which drives `yaks tui --headless`, renders the app into a ratatui `Buffer`, takes a line protocol of actions (`key j`, `key C-c`, `type ...`, `click`, `scroll`, `resize`) and prints a framed snapshot after each one. Its encoders today are plain text, SVG and PNG. The probe (`pi-research/embed-poc/`, attached to [yaks-ba2b](/yaks/yaks/ba/yaks-ba2b.md)) runs that as a child, draws each frame as component lines and forwards keys. Run in tmux against this farm (about 700 yaks):

- first frame 391 ms after launch; key to next frame 3, 2, 1, 27 and 2 ms (`j`, `j`, `Tab`, `Enter` opening a detail pane, a resize);
- `j` moved the cursor, `Tab` switched view, `Enter` gave `focus=detail`, a narrower terminal re-laid the child out, `ctrl+]` closed it.

What is missing for a real one, all on the toque side except the last:

- **Colour:** the text channel has none. A styled frame is a second encoder over the same `Buffer` (the SVG encoder already walks the styled cells); an ANSI one turns straight into Pi lines.
- **A stable stream format** (explicit frame boundaries, a version) rather than the text header meant for people and agents.
- **Cursor position, focus and mouse** (`click` and `scroll` exist as actions; Pi's component must forward them).
- **Out-of-band events** from the child to the host: quit, "open this URL", "I want a real terminal for the editor", title and status (the program-status idea of [yaks-ffa3](/yaks/yaks/ff/yaks-ffa3.md) as a message).
- **Wide characters:** emoji widths misaligned some rows in the probe, which counted code units; Pi's width helpers fix it.

## What the prior art has in common

| | Out of process | Host owns focus and forwards events | Returns | Capability negotiation | Restart and state |
|---|---|---|---|---|---|
| Neovim UI | the UI is the client | the client sends input | `grid_line` with a highlight table; opt-in externalized widgets | `nvim_ui_attach` options (`ext_linegrid`, `ext_cmdline`, ...) | one Nvim, many UIs |
| Zellij plugin | WASM plugin | yes | ANSI to stdout every frame, or built-in components over a DCS | permissions, subscribed events | plugin lifecycle: `load`, `update`, `pipe`, `render` |
| Rex block | a plugin process | yes (`key`, `mouse`, `wheel`, `focus`) | `draw(frame)`, typed methods, events | `block_creator.list`, schemas, `llms.txt` | state saved with the block; supervised, restartable plugin |
| tmux control mode | a client | the client sends commands | `%output` bytes and `%window-add` notifications | none | tmux owns the panes; iTerm2 draws them natively |
| ACP terminals | the client hosts the PTY | n/a | a terminal id embedded in a tool call; output by `terminal/output` | `clientCapabilities.terminal` | release, kill, wait for exit |
| MCP Apps | HTML in a sandboxed iframe | the host forwards | a UI resource; a JSON-RPC dialect (`ui/` methods) | `_meta.ui` | host-managed |
| Pi RPC mode | Pi is the agent, a client is the UI | dialogs wait for the client | `select`, `confirm`, `input`, `editor`, `notify`, `setStatus`, `setWidget` as lines | `custom()` returns `undefined` | n/a |

Two patterns recur: **a drawn layer plus a semantic layer** (Neovim's externalized widgets, Zellij's components, Rex's `frame:list`, Pi's dialogs), and **discoverable typed operations** (Rex methods, MCP tools, ACP). Sources: [Neovim](/sources/2026/12/2026-12-27-9e62f0ed), [Zellij lifecycle](/sources/2026/12/2026-12-27-c39b22c3), [Zellij rendering](/sources/2026/12/2026-12-27-6b43bb16), [tmux](/sources/2026/12/2026-12-27-b604e61b), [ACP](/sources/2026/12/2026-12-27-35154f7f), [MCP Apps](/sources/2026/12/2026-12-27-d1cea41a), Pi `docs/rpc-extension-ui.md`.

## Has anyone proposed a common protocol?

Searched on 2026-12-28 with DuckDuckGo and GitHub queries; absence is not proven. **No neutral, adopted one turned up.** What did falls in three families:

1. **In-band blocks over the PTY**: a program marks or mutates regions of terminal content with escape sequences, and a terminal that does not understand falls back to plain text.
   - Deployed: OSC 133 shell integration and iTerm2's blocks (marks, folding), and [DomTerm's OSC 72 and 721](/sources/2026/12/2026-12-28-eff75576) (sanitized HTML inserted into the terminal, with a keyed element that can be replaced).
   - Proposed: [`tui-protocol`](/sources/2026/12/2026-12-28-28b930f3), a 2026 research prototype by one maintainer, "not a standard or a stable protocol", 0 stars: Block and Operation primitives for mutable, identifiable terminal content, with reading anchors. Its only receivers are an xterm.js host and a Tabby plugin, and it records a trial of Pi's stock UI coexisting with protocol-owned history. Its [prior-art table](/sources/2026/12/2026-12-28-39a17a3d) names SpaceTerm's Terminal Block Protocol (MIME blocks with `open`, `patch` and `close`, capability negotiation, plain-text fallback) as the closest design; that repository could not be retrieved on 2026-12-28 (404).
   - These solve *revisable content*, not an interactive foreign UI, and all meet the cold start `tui-protocol` names itself: a terminal has to implement the receiving side.
2. **Screen-state sync between processes** (level 2), each tied to its host: Neovim's external UI (deployed, several GUI clients), [mosh's State Synchronization Protocol](/sources/2026/12/2026-12-28-881ce246) (client and server each keep a snapshot of the screen and synchronize it, "the state of any object": a generic engine with one application), and Zellij and Rex blocks above. WezTerm's `termwiz` has a cell `Surface` with a `Change` model; only its docs listing was seen.
3. **Agent-to-UI protocols** (levels 3 and 4), built for GUIs: A2UI (Google's declarative, streamed generative UI), AG-UI (an event protocol between an agent and a frontend), MCP Apps and ACP above. Hermes Agent splits its agent from its TUI, desktop app and dashboard with a JSON-RPC gateway. A2UI, AG-UI and Hermes were seen only as search results and a summary page.

**What this says.** The protocols in use are owned by their host (Neovim, mosh, Zellij, Rex). The neutral proposals are one person's, and need terminals to adopt them. So a neutral standard is not something to wait for, nor to design: an adapter per host over a shared frame model is.

**For the toque stream** ([yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md)): do not propose a standard. Follow what works: Neovim's line-based grid events with a style table (send changes, name styles once), an ANSI rendering for hosts that just want lines, and capability options in the handshake so semantic widgets can be added later. ratatui's `Backend` trait is the seam: a backend that writes the buffer to a stream is how any ratatui app joins in (`egui_ratatui` draws a ratatui app inside an egui widget, seen as a listing). In-band blocks stay a possible *output* of `yaks tui` as a plain terminal program, if terminals ever adopt one.

## Can they unify?

**Not into one protocol; into one frame model with thin adapters.** (This is judgement from the table above, not a finding.)

- The envelopes differ in ways that do not reconcile: JSON over HTTP with supervised plugins (Rex), msgpack RPC with a highlight table (Neovim), a WASM guest printing ANSI (Zellij), JSON-RPC to an iframe (MCP Apps), Pi's in-process `render(width): string[]`. No one will adopt another's.
- The part they share is level 2: a styled cell grid out, input events in. yaks has it already as toque's `Buffer` and action protocol. An `--embed` mode with a styled stream is the single artifact each host's adapter would read: Pi's `render()` needs ANSI lines; a Zellij plugin prints ANSI; a Rex plugin would translate cells to `frame:print` (if its vocabulary allows); tmux and Rex terminals need nothing, since they run `yaks tui` as a program.
- **Rex blocks may become the richest envelope, but only inside Rex**, and the value for yaks is the typed-method layer more than the drawing ([above](#what-it-means-for-yaks-inference)). Watching it is cheap; designing for it now is premature, since its protocol is unpublished.
- The adapters are small (the Pi one is about 80 lines in the probe). The shared work is on our side: a styled stream, the out-of-band events, and a view that does not assume it owns the terminal (no `$EDITOR` spawns, no `open` on a remote machine).

## Pi against Delta

| | Pi | Delta |
|---|---|---|
| Footer, widgets, overlays, custom components | yes (`setStatus`, `setWidget`, `ui.custom`) | no |
| Hotkeys, slash commands | both | slash commands that inject context |
| Gate or review tool calls | `tool_call` hook | yes, the headline feature; fail-closed with a 60 s limit |
| Hand over the terminal, embed a PTY or a frame stream | yes (measured) | no |
| Sub-agents and their UI | `pi-subagents`, FleetView, an inspector | native subthreads in a thread tree |
| Where it runs | any terminal; RPC mode for other frontends (no custom components) | desktop only; cloud runners and the web do not load extensions |

Delta column from [its extensions overview](/sources/2026/12/2026-12-27-28770417) (API v0.1, "may introduce breaking changes before 1.0"); nothing in it was tried. **Pi is the better vehicle for a harness that deeply embeds yaks**, because it is the one where a yaks view can live inside the agent's own screen, and the two combine (delta-pi runs Pi in a Delta thread). Delta's strengths for yaks are elsewhere: shared threads, isolated worktrees, runners, and a GUI that could one day show a yak view the way MCP Apps shows HTML.

**Pi's bounds**, for the record:

- terminal only: in RPC mode `custom()` returns `undefined`, so a component-based yaks view must have a dialog and widget-lines fallback for any non-terminal frontend;
- hotkeys are what the terminal's keyboard protocol can report;
- the agent shares a process with the extension: a slow or blocking extension stalls the agent (the `spawnSync` result);
- extensions run unsandboxed, and Pi's API changes between releases (`docs/extensions.md`).

## Recommendations

The first four are filed as yaks; the last two are stances, not work.

1. **Make handoffs async**, as Pi's own editor handoff is: `/yaks-tui` and the link picker's `t`. Small, and the measured benefit is that a run is not frozen. Verify the fullscreen redraw with `preserveScreen` while at it. [yaks-367c](/yaks/yaks/36/yaks-367c.md). **Done 2026-12-28**: the handoff awaits an async `spawn`, with a regression test and a real-Pi run (385 heartbeats in 38.8 s, longest gap 113 ms across a 20 s handoff).
2. **Handoff in tiers: beside, then over.** In a multiplexer the extension asks for a split (the `pi-terminal-mux` verbs; in Rex the `rex` CLI) and runs `yaks tui --yak <id>` there ([yaks-c701](/yaks/yaks/c7/yaks-c701.md)); with none it takes the terminal. A Rex route also gets `open_items` and floating layers. [yaks-28d3](/yaks/yaks/28/yaks-28d3.md).
3. **An embeddable frame stream in toque, then a Pi component over it** (the probe, with colour and events). It keeps the view inside Pi, works in a fullscreen overlay, needs no native dependency, and is the artifact other adapters would reuse. toque is ours: fix it there, then `cargo update -p toque`. The stream is [yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md); the Pi component over it is [yaks-c82a](/yaks/yaks/c8/yaks-c82a.md). **Done 2026-12-28**, both: see [what was built](#what-was-built-2026-12-28).
4. **A Rex board block**: done as a spike on 2026-12-27 against the preview ([yaks-be9f](/yaks/yaks/be/yaks-be9f.md)); shipping it waits on the 1.1 release and on file-type claims for Lua blocks ([yaks-cbc4](/yaks/yaks/cb/yaks-cbc4.md)), both under [yaks-9551](/yaks/yaks/95/yaks-9551.md).
5. **Do not build a PTY embed.** Point to `pi-interactive-shell` for "any TUI in Pi".
6. **Watch Delta's extension API** for a UI surface; none today.

## Not checked

- Rex 1.1 was run only headlessly, in isolation, on preview.4 ([above](#what-running-the-preview-showed-2026-12-27)): no GUI client, no key bindings, no restart persistence, no non-Lua plugin. The slides' images were not viewed by the writer, only their OCR, though the examples typed from it ran.
- Delta's extension API is from its docs only.
- `pi-interactive-shell` and `pi-terminal-mux` were read, not run; the other packages are npm listings.
- The Pi experiments ran on macOS, in tmux, in Pi 1.12.0 fullscreen mode, against a mock provider; not in a native terminal app, over SSH, or on Windows. The first `q` to `yaks tui` was dropped again in the async run ([yaks-4f0b](/yaks/yaks/4f/yaks-4f0b.md)).
- The proof of concept is a probe, not shipped code.
