---
id: yaks-28d3
title: 'Pi extension: open a yak beside Pi in a multiplexer pane, and over Pi when there is none'
status: hairy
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
