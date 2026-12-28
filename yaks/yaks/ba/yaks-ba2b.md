---
id: yaks-ba2b
title: 'Research: embedding TUIs across processes (Pi, Rex blocks, ACP, Neovim UI, PTYs) and what it means for yaks in Pi'
status: shorn
type: spike
priority: 2
created: '2026-12-27T18:03:33Z'
parent: yaks-f43a
tags:
- research
- agent
---

Joel (2026-12-27): how do TUIs get embedded across processes, in Pi, in Rex and in anything else that has tried, and is there one protocol we could aim a yaks view at? This decides how far a Pi extension can take yaks beyond a footer and a handoff, and whether Pi is the right vehicle for a harness that embeds yaks deeper than Delta's native UI can. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md). Context: [yaks-9551](/yaks/yaks/95/yaks-9551.md) (Rex integration), [yaks-af65](/yaks/yaks/af/yaks-af65.md) (Pi and Delta sub-agents).

## Questions

- **Rex blocks.** What are the Rex 1.1 "blocks" Mitchell Hashimoto has been showing, what protocol do they speak, and could yaks draw into one?
- **Pseudo-TUIs over a protocol.** What prior art draws a UI in one process and shows it in another (Neovim's external UI, Zellij plugins, tmux control mode, the Agent Client Protocol's terminals, MCP Apps, terminal-level protocols), and what do they have in common?
- **Pi's lifecycle.** Do sub-agents run async, and can a person act on them directly? Does a run keep going while a handed-off TUI has the terminal? Does Pi have a notion of background terminals? Can a hotkey, not a slash command, start a child process?
- **The bounds.** What can a Pi extension realistically do, and is Pi a better or worse vehicle than Delta's native UI for embedding yaks?

## Done when

A research dok under `doks/research/` with every source saved and cited, the Pi lifecycle questions answered by an experiment where one can be run, and a recommendation for what the Pi extension does next, filed as yaks.

#### 2026-12-27T18:03:33Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-27T18:17:33Z

*pi-yaks*

Research done and written up: [Embedding TUIs across processes: Pi, Rex blocks and the prior art](/doks/research/embedding-tuis-across-processes.md). Left shaving for Joel to read; the follow-ups are filed, so shear once it has been discussed.

## What was found

- **Five levels, one frame model.** Everything researched crosses the process boundary at one of five levels (hand over the terminal, a PTY byte stream, a cell grid, semantic widgets, data and methods). They will not unify into one protocol; the shared denominator is the styled cell grid plus input events, which yaks already has in toque.
- **Rex 1.1 blocks** are plugin processes that draw a grid, declare typed methods, react to events and keep saved state, over "just JSON over HTTP" (Mitchell's post and slides, read by OCR; the protocol is undocumented and 1.1 was not run). A block is a pane, so it sits beside Pi, never inside it.
- **Measured in a real Pi** (a mock model streaming for 20 s, hotkeys that hand a child the terminal): an async handoff keeps the agent run going (59 heartbeats, 102 ms longest gap in 6 s; 120 in 12 s with the real `yaks tui`); `spawnSync`, which our extension uses, froze Pi for the whole handoff (0 heartbeats, a 6.1 s gap). Pi's own `ctrl+g` handoff is async.
- **A PTY embed is not "too hacky"**: `pi-interactive-shell` ships one (zigpty, xterm headless, about 2,700 lines). It is the wrong layer for an app we control.
- **A proof of concept** drew the real yaks TUI in a Pi component through toque's headless mode: first frame 391 ms, 1 to 27 ms key to frame, resize works, monochrome.
- **Delta's extension API (v0.1)** reviews and blocks tool calls and adds slash commands; it has no UI surface. Pi is the richer host for a yaks view.

## Filed

- [yaks-367c](/yaks/yaks/36/yaks-367c.md): hand the terminal over asynchronously (small, and worth doing now).
- [yaks-28d3](/yaks/yaks/28/yaks-28d3.md): open a yak beside Pi in a multiplexer pane, over it otherwise.
- [yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md): a toque embed stream; [yaks-c82a](/yaks/yaks/c8/yaks-c82a.md): the yaks TUI in a Pi overlay over it.
- [yaks-be9f](/yaks/yaks/be/yaks-be9f.md): a Rex 1.1 board block, under [yaks-9551](/yaks/yaks/95/yaks-9551.md), after 1.1.

Evidence (the probe extension, mock server, analysis script, the proof of concept, and the numbers) is attached to this yak under `pi-research/`.

#### 2026-12-28T02:30:08Z

*pi-yaks*

Follow-up round (2026-12-27 to 28), all recorded in [the dok](/doks/research/embedding-tuis-across-processes.md):

- **Rex 1.1 preview, run in isolation** beside the live Rex (not touched): Mitchell's slides run as shown, a yaks board block took about 80 lines of Lua, typed methods and cross-block events work, and `open` claims are not yet supported for Lua blocks ([yaks-be9f](/yaks/yaks/be/yaks-be9f.md), shorn; shipping it is [yaks-cbc4](/yaks/yaks/cb/yaks-cbc4.md)).
- **Has anyone proposed a common protocol?** No neutral, adopted one: in-band block protocols (DomTerm, iTerm2, `tui-protocol`, a one-maintainer prototype that has even tried Pi's stock UI) solve revisable content; the protocols in use are owned by their host (Neovim, mosh, Zellij, Rex). So: no standard, a frame model with thin adapters.
- **Built**: the async handoff ([yaks-367c](/yaks/yaks/36/yaks-367c.md)), the toque embed stream and `yaks tui --embed` ([yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md)), and the yaks TUI in a Pi overlay ([yaks-c82a](/yaks/yaks/c8/yaks-c82a.md)); the gaps are [yaks-eb76](/yaks/yaks/eb/yaks-eb76.md).

The deliverables of this spike are in. Shorn; regrow it if more research is wanted.

#### 2026-12-28T02:30:08Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-28T02:30:08Z

*pi-yaks · kind: change · section: none*

No user-facing change.
