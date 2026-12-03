---
id: yaks-65ef
title: 'Doks tree: a directory row shows a summary in the pane (count, newest change, titles) before Enter'
status: hairy
type: feature
priority: 3
created: '2026-12-03T04:33:31Z'
tags:
- tui
- doks
---

Deferred from [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md) (Joel, 2026-12-03: 'an easy fast follow'). With the cursor on a directory row (`doks/design/`), the pane shows a short listing: how many documents, the newest change, and titles. Today it shows nothing until Enter opens the full directory view. Reuse the directory view's listing and the shared row renderer.
