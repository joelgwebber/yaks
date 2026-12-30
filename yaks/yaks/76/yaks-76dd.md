---
id: yaks-76dd
title: 'Rex command-palette actions: open a project''s TUI, and a cross-farm inbox'
status: hairy
type: feature
priority: 3
created: '2026-12-06T03:13:39Z'
parent: yaks-9551
depends_on:
- yaks-9cbd
- yaks-c701
- yaks-01ba
tags:
- tui
---

Two Rex actions (Lua in `init.lua`), shipped as a documented snippet first (maybe `yaks rex setup` later). Rex prompts in the command palette with `rex.ui.pick`, and the prompt shows on every connected Rex client, including the phone. Findings: [Rex terminal integration](/doks/research/rex-terminal-integration.md#scripting-actions-and-palette-prompts). Shaped with Joel on 2026-12-05.

Depends on two CLI pieces that are useful without Rex: [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md) (`yaks farms`, a cross-farm inbox) and [yaks-c701](/yaks/yaks/c7/yaks-c701.md) (`yaks tui --yak <id>`).

## Finding the farms: the cwds of open tabs

An action's `ctx` names the session and focused pane, never a farm. The farms you are working in right now are the cwds of your open tabs: list every session's blocks, call `process` on each, take the foreground `cwd` (and its ancestors' `cwd`, for a program run from a shell), then resolve them with `yaks farms <dir>...`. Tested by hand on 2026-12-05: Joel's seven `yaks tui` panes resolved to seven farms in a few seconds, and an `nvim` pane in a non-farm directory resolved to none.

## Action 1: "Yaks: open TUI for…"

Pick a farm from the open tabs' farms. If a pane already runs `yaks` for that farm (foreground `name: yaks` in that checkout), focus it; otherwise open a new tab running `yaks tui` in the checkout. So you can jump to a project's TUI from a claude, codex or lazygit tab without opening a tab, `cd`ing and typing.

## Action 2: "Yaks: inbox (all farms)"

`yaks farms --inbox --json` (or whatever [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md) settles on) over the same farms, shown in `rex.ui.pick`: farm and title as the row, the question as the subtitle. Picking one opens a zoomed split running `yaks -C <checkout> tui --yak <id>`, which has the yak's full context and expands into the full TUI. The answer is given there, not in the palette: a question usually needs the whole yak.

## Limits

- **Where commands run.** On Mac and Windows the action runs on the client machine, even for a remote session, so `rex.exec{"yaks", ...}` only resolves local panes' cwds. Opening a pane still works for a remote session (a new pane runs on its session's server). Remote farms need an extra step; leave them out at first.
- **The picker.** `rex.ui.pick` filters a flat list of at most 2,000 items: fine for farms and an inbox, not for picking from a whole farm.
- **Driving an open TUI** (push the yak into the TUI you already have instead of opening a split) is [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md) / [yaks-5ac3](/yaks/yaks/5a/yaks-5ac3.md). The TUIs aren't needed for listing: running `yaks` per farm reads the same files.

#### 2026-12-30T16:08:19Z

*pi-yaks*

Unblocked by the v0.0.52 work: `yaks tui --open <link>` (a yak, dok, note, commit) and `yaks tui --view <name>` exist, so a Rex palette action can open a project's TUI on one thing or on a list. Joel runs Pi in Rex and the Pi side (`/yaks --in pane`) already uses `rex split --split=right ... -- yaks tui --open ...`, which works.
