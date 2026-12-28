---
id: yaks-c82a
title: 'Pi extension: the yaks TUI in an overlay, fed by the toque embed stream'
status: shaving
type: feature
priority: 3
created: '2026-12-27T18:15:35Z'
parent: yaks-f43a
depends_on:
- yaks-ca1b
tags:
- agent
- tui
---

The yaks TUI inside a Pi overlay, over the embed stream of [yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md): no PTY, no emulator, no native dependency. A proof of concept ran against this farm (monochrome): first frame 391 ms, key to frame 1 to 27 ms, resize works ([evidence](/doks/research/embedding-tuis-across-processes.md#proof-of-concept-the-yaks-tui-in-a-pi-overlay)). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

- A component whose `render(width)` returns the frame as ANSI lines (Pi's width helpers, so emoji align) and whose `handleInput` forwards Pi's key data as actions; `resize` follows the overlay.
- A command and a hotkey to open it; `ctrl+]` (or the app's own quit) closes it; the child dies with the session (`session_shutdown`).
- The app's out-of-band events: "open this URL" goes to the host's opener, "I need a terminal" falls back to the handoff of [yaks-367c](/yaks/yaks/36/yaks-367c.md).
- In `rpc` mode (no `custom()`), say so and offer the dialog and widget-lines fallback.

Open: whether it replaces the link picker's detail overlay (which draws Markdown with Pi's renderer) or sits beside it. The real viewer is richer (links, family navigation, editing); the Markdown view is lighter and needs no child process.

#### 2026-12-28T02:08:45Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

![yaks-view-overlay](yaks-c82a/yaks-view-overlay.png "The yaks TUI's detail pane in a Pi overlay: Pi's banner shows through at the margins")
