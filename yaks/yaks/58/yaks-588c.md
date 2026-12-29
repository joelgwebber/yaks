---
id: yaks-588c
title: 'Pi extension: a `/yaks` picker (next, inbox, shaving) and yak-id autocomplete'
status: shorn
type: feature
priority: 3
created: '2026-12-26T19:47:27Z'
parent: yaks-f43a
depends_on:
- yaks-b836
tags:
- agent
---

After the first slice ([yaks-b836](/yaks/yaks/b8/yaks-b836.md)). Pi can show lists and dialogs itself, so a quick look or a one-line action need not leave Pi; anything bigger hands off to `yaks tui` (`/yaks-tui`). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

- **`/yaks`**: `ctx.ui.select` over `yaks next --json`, `yaks inbox --json` and the shaving yaks. Choosing a row shows `yaks show --json` (the freshest note first) with a few actions: shave, add a note, open in the TUI (with `tui --yak` once [yaks-c701](/yaks/yaks/c7/yaks-c701.md) exists).
- **Autocomplete**: `ctx.ui.addAutocompleteProvider` completing the herd prefix (`yaks-`, `schism-`) to the id and title, from `yaks list --json`, the way `examples/extensions/github-issue-autocomplete.ts` does for issues. A distinct trigger character if the prefix collides with prose.
- **Writes** go through the CLI with the session's actor ([yaks-3217](/yaks/yaks/32/yaks-3217.md)), never to files.

Open: whether the picker earns its keep beside `/yaks-tui`. Decide after living with the first slice.

#### 2026-12-26T22:21:41Z

*pi-yaks*

Norms for an interactive footer, found 2026-12-26 (Pi 1.12.0 docs and the `rpiv-todo` and Delta extensions):

- The footer text from `setStatus` is **not** interactive: no click targets, no focus. The line stays a readout.
- Keyboard first is Pi's stated rule ("design every interaction with a keyboard path even when fullscreen mouse input is available", `docs/tui.md`). The pattern: a **registered shortcut** (`pi.registerShortcut`) and a slash command, both opening an overlay (`ctx.ui.custom(..., { overlay: true })`) with a list.
- Mouse exists only in fullscreen mode, through components (`MouseRegion`), so a click needs a **widget** (`setWidget` with a factory), not a status string. `rpiv-todo` does both: an above-editor widget toggled by a configurable shortcut (`ctrl+shift+t`) and by clicking its heading.
- Delta's bar above the editor is a plain `setWidget` text block with `placement: "aboveEditor"`; its actions are slash commands (`/delta-share`, `/delta-resume`, ...). Nothing in it is clickable.

So the likely shape here: keep the footer line as is; add a shortcut and `/yaks` that open one overlay with the three lists behind the counts (shaving, awaiting you, overdue), `Enter` on a row showing `yaks show` and, once [yaks-c701](/yaks/yaks/c7/yaks-c701.md) exists, handing off to the single-yak TUI. Optionally an above-editor widget for "the yaks I am shaving" now that an actor is a session ([yaks-3217](/yaks/yaks/32/yaks-3217.md)).

#### 2026-12-26T23:00:01Z

*pi-yaks*

Two more pieces that belong with this overlay: the keyboard link picker ([yaks-5329](/yaks/yaks/53/yaks-5329.md)) shares its list-and-detail components, and a sub-agent view (what each child is on, and which yak) sits under the editor with Pi's own FleetView, so it should be one overlay, not a second widget ([the sub-agent research](/doks/research/pi-and-delta-subagents.md)).

#### 2026-12-28T21:19:04Z

*pi-yaks*

Direction from Joel's use of the link picker: no TypeScript rendering of yaks. So the `/yaks <id|view>` command is the keyboard path to everything: `getArgumentCompletions` (Pi's own completion UI) lists the ids the conversation mentions first (newest mention first, with titles), then views (inbox, shaving, overdue), then the rest; running it opens the native viewer in the placement the environment allows (a multiplexer pane, else an overlay, else the full-screen handoff). It replaces the `ctrl+shift+y` picker, whose ctrl+shift chord also does not reach Pi in tmux with extended-keys off. Needs yaks-c701 (`--yak`); views need the `--view` yak.

#### 2026-12-28T23:20:58Z

*pi-yaks*

Joel (2026-12-28): placement must be configurable, not only our fallback order (see yaks-28d3, same note). For this command: `/yaks <id|view>` takes an optional `--in pane|overlay|fullscreen`, and the default comes from the same ordered setting. `yaks tui --open <link>` (yaks-c701) is the target the command launches for an id; a view name needs `--view` (yaks-4fd5).

#### 2026-12-29T19:04:10Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-29T19:20:26Z

*pi-yaks*

Done in fa65c4c3 (pushed, installed, CI running). `/yaks [yak | dok | view] [--in pane|overlay|fullscreen]` replaces `/yaks-tui`, `/yaks-view` (both kept as the same command with the placement named) and the link picker (picker.ts deleted, Joel's call: "too awkward to reproduce its rendering in typescript").

**Placement is the person's order**, as Joel asked: `YAKS_PI_PLACEMENT` (default pane, overlay, fullscreen; first that applies wins; one left out is never used; `none` opens nothing) and `--in` for one open. Panes: tmux (`split-window`, a second open `respawn-pane`s the same pane, and splits again once it is closed), Rex (`rex split --split=right --ratio 40 -b $REX_BLOCK -- yaks tui ...`), or `YAKS_PI_PANE_CMD` with `{cmd}` for anything else (zellij, wezterm). tmux wins inside Rex (innermost). `YAKS_PI_PANE_PERCENT`, `YAKS_PI_OVERLAY=center|side`.

**Verified in real Pi 1.12.0 inside tmux** (isolated agent dir, this checkout's extension): `/yaks yaks-c701` split a pane 80 of 200 columns beside a reflowed Pi (the point of a pane: nothing covered); `/yaks inbox` respawned the same pane, showing the Inbox with the narrow-pane tabs and rows from yaks-c686; closing it with `q` and opening again split anew; the completion menu (mentions newest first with titles, then views); the side overlay at 42%; ids left plain where Pi will not draw links. Text captures only (I cannot view images).

**Not verified: Rex.** `rex split` was never run (a split changes the live Rex, which Joel is using). The command is built and unit-tested, and read from `rex split --help`. One line to try by hand from a Pi in Rex: `/yaks yaks-c701 --in pane`. Also: only a shell `echo` tested `YAKS_PI_PANE_CMD`, not zellij or wezterm themselves; and reuse of a Rex pane is not implemented (each open splits again; the block id `rex split` prints is not parsed).

**Two flaws that real use found**, both fixed and tested: the session-start digest names yaks of its own and Pi stores it after the first prompt, so it outranked the yaks you had typed in the completion menu (it no longer counts as a mention); and titles loaded on first use, so the first menu had none (they load at startup, in the background: 0.3 s and 5 MB once).

**One finding for later:** completion matches a title word by prefix from three letters, one word only (a second word would be a second target on the line). An id prefix and a view name match from one letter.

#### 2026-12-29T19:20:28Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T19:20:28Z

*pi-yaks · kind: change*

In Pi, `/yaks [yak | dok | view] [--in pane|overlay|fullscreen]` opens the yaks TUI on what you name, and `/yaks ` completes from the yaks and documents the conversation mentions (newest first, with titles), then views, then any yak by id or a title word. It replaces the link picker (`/yaks-links`, `ctrl+shift+y`).
