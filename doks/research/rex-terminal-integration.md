---
type: topic
title: 'Rex terminal integration: what yaks can use from Rex'
created: '2026-12-06T03:12:42Z'
tags:
- research
- tui
stale_after: P3M
description: What the Rex terminal offers a program in it (status and resume protocols, rex open, actions and palette prompts) and what yaks takes from each; read before working on yaks-9551 or its children.
sources:
- sources/2026/12/2026-12-06-9b3f32f6-rex-program-status-protocol-osc-7501.md
- sources/2026/12/2026-12-06-bc84790c-rex-program-resume-protocol-osc-7577.md
- sources/2026/12/2026-12-06-9531de24-rex-session-restore-and-resume-trust-rules.md
- sources/2026/12/2026-12-06-af8d75de-rex-custom-ui-rexuiinput-and-rexuipick.md
---

What Rex (Superlogical's terminal and multiplexer) offers a program running in it, and what yaks takes from it. Read before working on any child of [yaks-9551](/yaks/yaks/95/yaks-9551.md). Checked against Rex 1.0.1 on 2026-12-05.

## Rex in one paragraph

A **Rex server** runs the shells and keeps every terminal's screen and history, so sessions survive a closed app; **clients** (Rex for Mac, iOS, Windows, and the `rex` CLI) connect to one or more servers over a Unix socket, SSH or Tailscale. A **session** holds **windows** (tabs), which hold **blocks** (panes; today always a terminal). Each has a stable id and an optional label. Every terminal gets `REX_BLOCK` (its block id) and `REX_SERVER` in its environment, and `BROWSER=rex-open` unless `BROWSER` is already set. Configuration and actions are Lua in `init.lua`.

## Program Status Protocol (OSC 7501)

Spec: [sources/2026/12/2026-12-06-9b3f32f6-rex-program-status-protocol-osc-7501.md](/sources/2026/12/2026-12-06-9b3f32f6-rex-program-status-protocol-osc-7501.md). Generic, not Rex-specific; terminals that don't know it ignore it.

- `ESC ] 7501 ; key=value:key=value ESC \`. Keys: `state` (`idle`, `working`, `done`, `blocked`, `error`, or `clear`), `kind` (`permission`, `question`, `auth`, with `blocked`), `progress` (0 to 100), `app`, and base64 `title` and `msg` (one line each).
- Records are per terminal, keyed by an optional `id` path (`sync`, `build/test`); no `id` is the root record. Each report replaces its record whole, so repeat `app` every time. `clear` with an `id` removes that subtree.
- Lifetime: no heartbeat. `working` and `blocked` drop when the process exits or the next shell prompt starts; `done` and `error` stay until the user has seen them.
- Optional detection: `OSC 7501 ; ?` gets a reply, but a program may just send reports.

**Tested on 2026-12-05** with a throwaway session. Rex stored each report on the block and emitted `program_status_changed` / `program_status_removed` events, with the decoded `msg`, `title`, `progress` and the owner pid. The block's `program_status` method (`rex block call -b <block> program_status`) reads the current records.

Where Rex for Mac shows them, each configurable per state under Settings > Notifications > Program Activity:

- on the tab: a working dot, a progress pie, and an attention dot plus a scrolling `msg` for blocked and error (blocked tabs bounce);
- in the **Activity** sidebar and popup, every tab needing you across sessions, by session or by priority;
- a marker in the session picker;
- in the background: a macOS notification (clicking opens the tab), a Dock badge count and a sound.

**Decision:** the TUI reports the inbox (`blocked`, `kind=question`, when yaks await a human) and background work as child records; `verify` and `wait` report their own runs. A `yaks ask` from inside an agent's tool call does not: the agent owns its terminal's status, and a tool subprocess usually has no tty.

## Program Resume Protocol (OSC 7577)

Spec: [sources/2026/12/2026-12-06-bc84790c-rex-program-resume-protocol-osc-7577.md](/sources/2026/12/2026-12-06-bc84790c-rex-program-resume-protocol-osc-7577.md). Rex's side: [sources/2026/12/2026-12-06-9531de24-rex-session-restore-and-resume-trust-rules.md](/sources/2026/12/2026-12-06-9531de24-rex-session-restore-and-resume-trust-rules.md).

- A program reports `pid`, `time`, `argv` (base64 elements; a bare name or absolute path first), an optional absolute `cwd`, then `mac`: the SHA-256 of the body, `:` and the token from `OSC7577_TOKEN`. No token in the environment means no support: don't report. `clear=1` removes the record.
- No environment is carried: the command must hold what it needs. It may run more than once, or never.
- Report again when the command changes and after getting the terminal back (after a suspended `$EDITOR` exits). Never send `clear` on SIGHUP or SIGTERM: that is the restart the record exists for.
- Remove `OSC7577_TOKEN` from children: a reporting program's children would replace its record, and a less-trusted child (a sandbox, a command from data) could register a command that later runs with the user's rights.
- State files: per instance, in the user's state dir, safe to load twice, start normally when missing, prune by age (around 30 days).

**Rex trusts nothing by itself.** A reported command resumes only when a trust rule in `init.lua` names it: `rex.set("resume.trust.<name>", { command = {...}, flags = {...}, dir = ... })`, with matchers such as `rex.match.id`. Rex ships rules for seven agent CLIs, not for yaks. `rex block call -b "$REX_BLOCK" program_resume_records` shows what a restart would run, and why a record isn't trusted.

Without any yaks code, a detect rule brings back a plain `yaks tui` after a server restart: `rex.set("resume.trust.yaks", { command = { "yaks", "tui" }, detect = true })`. Reporting only adds value once the TUI restores its place.

**Decision:** the TUI saves its session state, and a bare `yaks tui` restores the last one, in any terminal. OSC 7577 then adds per-instance resume (`yaks tui --resume <instance>`) after a Rex server restart.

## Opening on the client

`rex open URL|FILE` opens a URL in the client machine's browser, or downloads a file to the client and opens it there; localhost URLs are forwarded first. Rex sets `BROWSER=rex-open` in its terminals. The TUI's `os_open` always runs `open` or `xdg-open` on the machine yaks runs on, which is wrong when that machine is a remote Rex server.

## Scripting, actions and palette prompts

- The `rex` CLI: `run` and `split` (with `--label`, `--cwd`, `--focus=false`, `--wait`, `--env`), `send` and `send-key` (type into a pane), `capture` (read its screen), `wait`, `events --json`, `do <action>`. `rex block call -b <block> process` gives a pane's foreground process: name, path and `cwd`.
- **Actions** are Lua in `init.lua`, run by the server that loaded the file. Rex for Mac and Windows run every action on the client machine, from their bundled server's config, even for a remote session; `rex.exec` runs there too. Rex for iOS runs an action on the server that owns the session, from that server's config. An action's `ctx` has `session_id`, `block_id` (the focused pane), `client_id` and `origin`: nothing names a farm.
- **Palette prompts** ([sources/2026/12/2026-12-06-af8d75de-rex-custom-ui-rexuiinput-and-rexuipick.md](/sources/2026/12/2026-12-06-af8d75de-rex-custom-ui-rexuiinput-and-rexuipick.md)): `rex.ui.input` (a line of text) and `rex.ui.pick` (a filterable list of at most 2,000 items, with icons, subtitles, multi-select and typed answers). They are the only native UI; anything else is a terminal pane. "Which apps are asked" means Rex's own client apps: one prompt mirrored on every connected client (Mac, phone), first answer wins.

## Tab icons

Checked on 2026-12-08 against Rex for Mac 1.0.1.

- **Not documented or configurable.** No page, setting, Lua call or CLI flag sets a pane's icon. The settings only choose colour, the shell icon's theme and how many icons a tab shows. The 16 Lua icon names (`folder`, `terminal`, ...) are for `rex.ui.pick` items and `rex.host`, not tabs.
- **A fixed table in the app.** The app bundle holds about 175 glyphs (`block-glyph-claude`, `-python`, `-node`, `-pnpm`, `-cargo`, `-lazygit`, `-neovim`, ...; no yaks), chosen by a hardcoded table of foreground process names (`python3.12`, `kubectl`, `lazygit`, ...). That table also lists `claude-code`, which is the `app` id Claude Code sends in OSC 7501, not a binary name.
- **The protocol's hook.** OSC 7501 revision 0.4 says `app` is "a key for grouping, filtering, icons", and Rex stores it (`appName`, `effectiveAppName`). So the protocol expects terminals to pick icons by `app`, from their own artwork: a program names itself, it can't send an image. Whether Rex 1.0.1 already uses `app` for the tab icon is untested.
- **Why yaks shows a Node icon:** the npm launcher keeps `node` as the foreground process ([yaks-fbed](/yaks/yaks/fb/yaks-fbed.md)).

## Agents in Rex

`rex skill setup` installs a skill and a session hook for Claude Code and Codex (the hook tells the agent its session and block). The docs' examples are an agent running things beside you (servers, tests, psql). The product expects many agents side by side, each in its own tab, watched through Activity, but never describes one agent managing others through Rex.

#### 2026-12-27T18:17:34Z

*pi-yaks*

2026-12-27: "Today a block is always a terminal" is true of Rex 1.0 only. Rex Server 1.1 (preview) adds non-terminal blocks: plugin processes, in Lua or any language over JSON over HTTP, that draw a cell grid, declare typed methods, react to events and keep saved state. The published 1.0.x API already has the machinery (block creators and flavors, `block.method`, `block.event`, `session.open_items`, floating layers). Details, sources and what it means for yaks: [Embedding TUIs across processes](/doks/research/embedding-tuis-across-processes.md#rex-blocks); the spike is [yaks-be9f](/yaks/yaks/be/yaks-be9f.md).
