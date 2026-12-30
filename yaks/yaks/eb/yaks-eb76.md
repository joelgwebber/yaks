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

#### 2026-12-28T21:19:03Z

*pi-yaks*

Joel, on the first slices: the near-full-screen overlay works but hides the conversation, and the link picker's TypeScript redraw of yaks is the wrong place to keep working: "it's too awkward to reproduce its rendering and behaviours in typescript". That answers the bullet "Replace the picker's detail overlay?": yes, the picker should stop rendering yaks and hand a yak id to the native viewer (yaks-c701, then a pane or overlay).

Measured, for the sidebar idea (target/pi-research/sidebar/, text frames; the model cannot view images):
- A right-anchored 38% overlay is a three-line change and the embedded view resizes to it (76 columns on a 200-column terminal: list titles and tags fit). But Pi has no split: the overlay covers the conversation, and each long line is cut mid-sentence. Fine for a glance.
- `yaks tui --headless --size 60x30`: single pane already (Enter = detail over the whole area), but the list row spends about 38 columns before the title: titles of ~15 characters at 60 columns, "…" at 44. The tab row drops tabs (Inbox is gone at 44).

[side-overlay-frame](yaks-eb76/side-overlay-frame.txt)

[list-60x30](yaks-eb76/list-60x30.txt)

[list-44x30](yaks-eb76/list-44x30.txt)

[detail-60x30](yaks-eb76/detail-60x30.txt)

[README](yaks-eb76/README.txt)

#### 2026-12-28T23:21:17Z

*pi-yaks*

Unblocked: `yaks tui --open <link>` exists (yaks-c701, committed locally, not yet landed), so `/yaks-view <id>` can pass it. Note the option for the overlay (`--embed --open`) and for a pane beside Pi (`--open`), both from the same flag.

#### 2026-12-29T19:34:01Z

*pi-yaks*

Closed from this list since the note above: "a yak to open on" (`/yaks <id>` passes `--open`, in a pane, overlay or full-screen) and the picker question (the picker is gone; completion plus the native TUI replace it). Still open here: the mouse in the overlay, a fallback for non-terminal Pi frontends (RPC mode: `/yaks` says it needs the TUI, except a pane, which needs no Pi UI at all), writes being slow in an embedded TUI, an external editor asking the host for the terminal, and the cursor.

#### 2026-12-30T16:08:19Z

*pi-yaks*

Joel (2026-12-30): the overlay stays, as an experiment, not the default: lean on the person's own multiplexer first (split or full terminal). The toque embed code (`tui --embed`, EmbedView) is kept on purpose: he wants to explore other uses of it, in Pi and in Rex blocks. So nothing here is removed; the overlay becomes opt-in and its remaining gaps (list above) wait.
