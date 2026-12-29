---
id: yaks-4fd5
title: 'yaks tui --view <name>: open on a view (inbox, shaving, due, sheds)'
status: shorn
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

#### 2026-12-29T19:03:59Z

*pi-yaks*

Done in bae40b84 (pushed). `yaks tui --view <name>`: a name or key, any case, with or without a built-in's icon (`inbox`, `Hairy`, `status:hairy`, or a saved view), resolved by `views::find` (the one resolver `yaks view` and `yaks list --view` already use, so nothing new to keep in step). Unknown: error listing the views, exit 1, before the terminal. With `--open` it is the list `e` expands into. Tests: a unit test and one against the real binary; a mutation of `find` (ignore keys) is caught. This is what a Pi footer segment or `/yaks inbox` will open.

#### 2026-12-29T19:03:59Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T19:03:59Z

*pi-yaks · kind: change*

`yaks tui --view <name>` starts on that view (`inbox`, `shaving`, `due`, `sheds`, `all`, or one you saved), so a link can lead to a list.
