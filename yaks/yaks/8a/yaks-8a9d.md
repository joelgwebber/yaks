---
id: yaks-8a9d
title: Scroll minimum amount necessary to keep [n]ext search result in-view
status: shaving
type: feature
priority: 3
created: '2026-11-30T23:35:26Z'
parent: yaks-cdcb
tags:
- tui
---

It currently moves the next search result to the top line regardless, making it difficult to see the surrounding context. I think it would be better to scroll the view the minimum amount necessary to ensure the result is in-viewport, with perhaps a few lines extra above/below.

#### 2026-11-30T23:38:40Z

*sched-1*

Also consider making (n)ext (and [N]prev) match relative to the current cursor position, rather than the last match. These are equivalent immediately after the last search/next/prev, but when the user moves the cursor, we should no longer consider the last match the starting point for the next/prev, using the actual cursor instead.

#### 2026-12-01T17:59:07Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
