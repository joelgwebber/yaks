---
id: yaks-c686
title: 'The TUI at sidebar widths (40-60 columns): one-line list rows, tabs that do not vanish'
status: shaving
type: feature
priority: 3
created: '2026-12-28T21:19:28Z'
tags:
- tui
---

The TUI as a sidebar or a narrow pane (40 to 60 columns), the way Pi will show it beside a conversation. Measured with `yaks tui --headless --size 60x30` against this farm (frames on [yaks-eb76](/yaks/yaks/eb/yaks-eb76.md)):

- It is single-pane already: under about 140 columns Enter shows the detail over the whole main area, and the detail reads well at 60 columns.
- The list row is the problem: `id`, `pN`, type and the status emoji take about 38 columns before the title, so a title gets ~15 characters at 60 columns and "…" at 44. A narrow layout wants one line per yak: priority and title first, the id and type dimmed or dropped.
- The tab row silently drops tabs when it does not fit (Inbox is gone at 44 columns). In a narrow pane it should fold to the current view's name with a way to change it (`Tab` already cycles), or open on a view with no row at all (the `--view` yak).

Joel's idea is to lean on the existing "collapsed" view for this. What exists today is the single-pane layout above, and tree-row collapsing (`Space`); if he means another mode, this yak should name it. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md); needs nothing from Pi, and benefits the Zellij and Rex embeds as well.

#### 2026-12-29T18:48:49Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
