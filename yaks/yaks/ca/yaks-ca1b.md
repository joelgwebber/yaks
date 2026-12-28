---
id: yaks-ca1b
title: 'toque: an embeddable stream (styled frames, explicit framing, cursor, events) so a yaks view can live in another process'
status: shaving
type: feature
priority: 3
created: '2026-12-27T18:15:23Z'
tags:
- toque
- tui
---

Today `yaks tui --headless` (toque) prints a text frame after each action, with no colour; the SVG and PNG encoders already walk the styled `Buffer`. To embed a yaks view in another process (a Pi overlay, a Zellij plugin, a Rex block), the missing piece is a **styled, stable stream**, not a new protocol. Findings and a working probe: [Embedding TUIs across processes](/doks/research/embedding-tuis-across-processes.md#proof-of-concept-the-yaks-tui-in-a-pi-overlay).

In toque ([the crate](https://github.com/joelgwebber/toque); fix it there, then `cargo update -p toque`):

- **A styled frame encoder** over the same `Buffer`: ANSI lines (what Pi's `render()` and Zellij's `render` take) and/or a cell list with a style table (what a Rex or Neovim-style host wants).
- **An `--embed` stream**: explicit frame boundaries and a version, instead of the text header meant for people.
- **Cursor position and focus** in each frame; `click`, `scroll` and `resize` already exist as actions.
- **Out-of-band events from the app to the host**: quit, open a URL, "I need a real terminal" (an external editor), a title, a status (the program-status idea of [yaks-ffa3](/yaks/yaks/ff/yaks-ffa3.md) as a message). In yaks: a view that does not assume it owns the terminal.

Done when `yaks tui --embed` emits styled frames a host can paint and takes the existing actions on stdin, with a test over the stream, and `docs/tui.md` and `--help` say so.

#### 2026-12-28T02:08:45Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
