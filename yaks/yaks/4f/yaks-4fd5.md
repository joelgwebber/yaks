---
id: yaks-4fd5
title: 'yaks tui --view <name>: open on a view (inbox, shaving, due, sheds)'
status: shaving
type: feature
priority: 3
created: '2026-12-28T21:19:27Z'
tags:
- tui
---

`yaks tui` takes no launch argument but the debug flags. Let it open on a named view: `yaks tui --view inbox|shaving|due|sheds|...` (the built-in tabs, by name), so a harness can link to a list the way [yaks-c701](/yaks/yaks/c7/yaks-c701.md) links to one yak.

Why now: the Pi footer reads `yaks 7 shaving · 7 for agents · 4 overdue`, and Joel wants each part to lead to its list: a `/yaks inbox` command (see [yaks-588c](/yaks/yaks/58/yaks-588c.md)) opens the TUI on that view, in a multiplexer pane or an overlay. The saved session must not override it, and (as in c701's design questions) it should not be saved over by it.

Design dok: "Placement: where the yaks UI shows in Pi" in `/doks/design/pi-integration.md`. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

#### 2026-12-29T18:47:02Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
