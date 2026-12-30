---
id: yaks-28d3
title: 'Pi extension: open a yak beside Pi in a multiplexer pane, and over Pi when there is none'
status: shorn
type: feature
priority: 3
created: '2026-12-27T18:15:35Z'
parent: yaks-f43a
depends_on:
- yaks-367c
- yaks-c701
tags:
- agent
---

Open a yak or dok *beside* Pi when there is a multiplexer to ask, and *over* Pi (the terminal handoff) when there is not. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md); findings in [Embedding TUIs across processes](/doks/research/embedding-tuis-across-processes.md).

- **Beside:** the Pi ecosystem's `pi-terminal-mux` shows the common verbs (create a split surface, send a command, read the screen, close, wait for exit) over tmux, zellij, wezterm and five others; Rex's CLI has the same (`rex split`, `send`, `capture`, `wait`) and is not among them. A small backend table, picked from the environment (`TMUX`, `ZELLIJ`, `WEZTERM_UNIX_SOCKET`, `REX_BLOCK`), then `yaks tui --yak <id>` in the new pane.
- **Over:** the async handoff of [yaks-367c](/yaks/yaks/36/yaks-367c.md).
- In Rex, `session.open_items` and floating layers are the native forms of "open beside" and "a big popup"; a yaks block flavor that claims farm documents would make a link click open a real viewer. That waits for the Rex block protocol ([yaks-be9f](/yaks/yaks/be/yaks-be9f.md)).

Needs `yaks tui --yak <id>` ([yaks-c701](/yaks/yaks/c7/yaks-c701.md)), which does not exist yet; until then the pane opens the full TUI.

#### 2026-12-28T21:19:03Z

*pi-yaks*

Findings that sharpen this one (design dok, "Placement"): a multiplexer pane is the only placement that reflows the conversation. Pi's overlay covers it: tried a right-anchored 38% overlay in real Pi, and long assistant lines are cut off mid-sentence at the overlay's edge (target/pi-research/sidebar/side-overlay-frame.txt on yaks-eb76).

Rex: `rex split --split=right --ratio 40 --focus=false -b "$REX_BLOCK" -- yaks tui --yak <id>`; $REX_BLOCK is set in Pi's environment, so no detection beyond reading it. tmux: `split-window -h -l 40%`, detected by $TMUX. Read from `rex split --help`, not run: a split changes the live Rex. Open question: reuse one pane for successive yaks (close the block and split again, or a way to tell a running `yaks tui` to navigate), or one pane per yak.

#### 2026-12-28T23:20:58Z

*pi-yaks*

Joel (2026-12-28): worth exploring, and the choice must be configurable, "so users aren't stuck with just our fallback order". Design for it now rather than hard-code the order: a user setting, an ordered list of placements the extension tries, the first that applies winning: `pane` (a multiplexer split, when `$REX_BLOCK` or `$TMUX` is set), `overlay` (the in-Pi view, centred or side), `fullscreen` (the terminal handoff, as `/yaks-tui` is), plus `off`. Default `pane, overlay, fullscreen`. Where it lives: Pi's own settings are not ours to extend, so an env var as the other `YAKS_PI_*` are (`YAKS_PI_PLACEMENT=overlay,fullscreen`), and a per-call override on the command (`/yaks <id> --in pane`). The multiplexer command itself should be overridable too (a template such as `rex split --split=right --ratio 40 -- {cmd}`), since people run zellij, wezterm, kitty, or their own. The single-yak view this needs exists now: `yaks tui --open <link>` (yaks-c701).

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

[side-overlay-frame](yaks-28d3/side-overlay-frame.txt)

#### 2026-12-29T19:20:28Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T19:20:28Z

*pi-yaks · kind: change*

Pi can open the yaks TUI in a split beside it (tmux, Rex, or your own command), over the conversation, or full-screen, in the order you set with `YAKS_PI_PLACEMENT` (default pane, overlay, fullscreen); a split reflows the conversation and the overlay is now a side panel by default (`YAKS_PI_OVERLAY=center` for the old shape).

#### 2026-12-30T16:08:18Z

*pi-yaks*

Rex confirmed by Joel (2026-12-30): `/yaks ... --in pane` splits beside Pi in Rex and works; he is using it. The unverified item in the earlier note is closed. Still true: a Rex open splits again each time (tmux reuses its pane), and zellij or wezterm via `YAKS_PI_PANE_CMD` is untested ("good enough for now").

What a Rex reuse would take, from the CLI's own help (nothing run): `rex split --label TEXT` names the block, `--json` prints the creation result, `rex block ls --json` lists blocks with `block_id`, `label`, `window_id` and `placement`, and `rex block close` closes one. So the same behaviour as tmux's respawn is: find our labelled block in Pi's window and close it, then split again (or send the new command to it).

Edge cases found while auditing the extension (also in the umbrella Pi simplification yak): a target that does not exist opens a split that is gone in under 1.5 s with the error unseen (checked in tmux); the pane runs whichever `yaks` is first on the multiplexer's PATH, which may not be the one Pi probed; Rex gets no `--cwd`.
