---
id: yaks-ba2b
title: 'Research: embedding TUIs across processes (Pi, Rex blocks, ACP, Neovim UI, PTYs) and what it means for yaks in Pi'
status: shaving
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
