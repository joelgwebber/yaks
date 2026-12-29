---
id: yaks-28d3
title: 'Pi extension: open a yak beside Pi in a multiplexer pane, and over Pi when there is none'
status: shaving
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
