---
id: yaks-eb76
title: 'Embedded yaks view: the mouse, a yak to open on, a fallback for non-terminal Pi frontends, and slow writes'
status: hairy
type: feature
priority: 3
created: '2026-12-28T02:29:10Z'
parent: yaks-f43a
depends_on:
- yaks-c82a
tags:
- agent
- tui
---

What the first embedded view ([yaks-c82a](/yaks/yaks/c8/yaks-c82a.md)) does not do yet. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

- **The mouse.** Pi's overlay receives mouse events when mouse reporting is on; the stream already takes `click`, `scroll` and `drag` as actions. Map Pi's events to cells relative to the overlay (it is centred: the host knows the offset).
- **A yak to open on.** `/yaks-view <id>` needs `yaks tui --yak <id>` ([yaks-c701](/yaks/yaks/c7/yaks-c701.md)); until then the link picker's `t` still hands the terminal over. Once it exists, the picker can open the embedded view instead.
- **Non-terminal Pi frontends.** In RPC mode `ctx.ui.custom()` returns `undefined`, so `/yaks-view` says it needs the TUI. A fallback with dialogs and widget lines (a short list of what awaits a human, answered with `ctx.ui.input`) would work anywhere.
- **Replace the picker's detail overlay?** The link picker draws a yak as Markdown with Pi's renderer: lighter, no child process. The embedded view is the real viewer: links, family navigation, editing. Decide after living with both.
- **A terminal when the app needs one.** Anything the TUI would spawn that wants a real terminal (an external editor) should be an event asking the host to hand the terminal over, as `/yaks-tui` does; today the TUI edits in its own editor, so nothing asks.
- **Writes are slow.** An embedded TUI commits synchronously, as `--headless` does (a write waits for its commits, about 0.3 to 0.7 s on this farm), instead of on the worker the full-screen TUI uses. Measure it in the view and see whether the deferred commit can be used safely when the host keeps the process alive.
- **The cursor.** The stream reports `null`: the TUI draws its own cursors. If a yaks input ever sets the hardware cursor, report it.
