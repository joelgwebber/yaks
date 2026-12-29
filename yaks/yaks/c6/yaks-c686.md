---
id: yaks-c686
title: 'The TUI at sidebar widths (40-60 columns): one-line list rows, tabs that do not vanish'
status: shorn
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

#### 2026-12-29T19:03:59Z

*pi-yaks*

Done in 7d1c2623 (pushed). Two changes, both found by measuring `yaks tui --headless --size 60x30`: rows under 72 columns drop the type and cap the key (title: 15 → ~37 columns at 60, "…" → ~24 at 44; under 46 columns no key, the tree's indent moves onto the title); the tab row shrinks the tabs farthest from the active one to their icon until it fits (it used to clip: Inbox was just gone at 44).

Joel's idea was to lean on the "collapsed" view; he meant the single-pane layout the TUI already has under ~140 columns, which this builds on.

**It is not only for panes.** The split terminal's list is narrower than 72 columns up to a 191-column terminal (list = w − the pane's 48..120), so people with a pane open in a 140–190-column terminal see compact rows too. That is a visible change for them (the type column is gone from the list beside an open pane). I think the titles are worth it; flagging it for Joel.

**Review of 47 snapshot changes**, by script: every changed line classified as row, tab strip or other. "Other" was documents' key and kind cells, where my first caps were too blunt (`rel…se`, `ful…ch`, `sessi…`), so a documents-only list gets a third of the width and its kinds up to 8 cells. One existing test's premise moved: it expected the overdue chip to be gone at 100 columns because the tabs used the row; the tabs now shrink first, so it checks the chip is there at 100 and gone at 44.

Not done: the tab strip is still clipped when even all-icons will not fit (under ~45 columns); a `--view` start with no tab row at all (my first idea) was not needed once the row shrinks.

#### 2026-12-29T19:04:00Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T19:04:00Z

*pi-yaks · kind: change*

The TUI is readable in a narrow pane: under 72 columns a yak row gives its width to the title (no type column, a capped key, none under 46 columns), and a tab row that does not fit shrinks the tabs farthest from the active one to their icon instead of clipping them. The list beside an open pane on a 140-190-column terminal is compact too.
