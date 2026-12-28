---
id: yaks-c82a
title: 'Pi extension: the yaks TUI in an overlay, fed by the toque embed stream'
status: shorn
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

#### 2026-12-28T02:29:10Z

*pi-yaks*

Done, **uncommitted**, over the stream of [yaks-ca1b](/yaks/yaks/ca/yaks-ca1b.md).

- **`npm/yaks/extensions/embed.ts`**: `EmbedView`, a Pi component over a `yaks tui --embed` child. It imports nothing from Pi (the TUI helpers come in as an argument), so node tests it. It checks the handshake, draws each frame's styled rows (`truncateToWidth` pads them to Pi's width), maps Pi's key data to toque actions (`keyToAction`), follows the overlay's width with `resize`, hands an `open` event to the host's opener, and stops the child on close, on `exit` and at session shutdown.
- **`/yaks-view`** and **`ctrl+shift+e`** (`YAKS_PI_KEY_VIEW`, `none` to turn off), an overlay 94% wide. With a yaks that has no `tui --embed` it says so and opens the full-screen TUI. `docs/pi.md` has a section.
- **Keys:** `parseKey` ids, so the kitty protocol works: `shift+j` arrives as `J`, a key release is dropped, `ctrl+]` closes the view without asking yaks, a paste is typed, alt combinations are not forwarded. The mapping test also runs against Pi's own `parseKey` when Pi is installed.

## Run in a real Pi (1.12.0, fullscreen, tmux; the real farm)

- `j`, `Tab` and `Enter` drove the real TUI; the detail pane of a real yak rendered in the overlay; a terminal resize re-laid it out; `q` closed it on the first try with no child left; colour arrives (22 distinct SGR sequences in the captured frame).
- **The hotkey works** in a tmux with `extended-keys on` (without it, as in Joel's tmux, `ctrl+shift+…` does not reach Pi at all).
- **The agent run is not frozen**: with a mock model streaming under the open view, `j` still moved the cursor, the run finished underneath, and the view kept answering: 296 heartbeats in 30 s, longest gap 108 ms.
- The text, the svg and a png of the frame, and a transcript, are attached. The writer cannot view images, so the colour was checked in the escape codes.

Not done, filed as [yaks-eb76](yaks-eb76): the mouse, opening on a given yak, a fallback for non-terminal Pi frontends, whether this replaces the link picker's Markdown detail.

#### 2026-12-28T02:29:29Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-28T02:29:29Z

*pi-yaks · kind: change*

The Pi extension opens the yaks TUI in an overlay with `/yaks-view` (`ctrl+shift+e`): Pi stays on screen around it and an agent run carries on underneath. It needs a yaks with `tui --embed`.

#### 2026-12-28T16:42:40Z

*pi-yaks · commit: c1f7e33b33261d90b7813372df56e1a861aba712*

Landed on main in [c1f7e33b](commit:c1f7e33b) with the rest of the Pi extension; needs yaks 0.0.51 for `tui --embed` (older yaks: it says so and opens the full-screen TUI).
