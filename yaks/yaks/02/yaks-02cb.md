---
id: yaks-02cb
title: 'Pi extension: a passive widget for the yaks this thread is working on'
status: shaving
type: idea
priority: 3
created: '2026-12-28T21:19:28Z'
parent: yaks-f43a
tags:
- agent
---

A passive display of what this thread is working on, as a Pi **widget** (`ctx.ui.setWidget()`, a few rows above the editor), not an overlay: a widget reflows the conversation, an overlay covers it (design dok, "Placement"). Like the todo extensions: three to five lines, e.g. `yaks-d7be shaving · note 2m ago · 1 awaiting you`, one per yak this actor holds, plus the latest change on each.

Needs a feed: an actor's recent changes, capped per yak, as JSON. That is the reverse-chronological shed row proposed in [yaks-5d41](/yaks/yaks/5d/yaks-5d41.md); build the feed there, in yaks, and keep the widget to rendering a line per yak. Off by default or on? Decide with Joel after trying it; the footer already carries the counts. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

#### 2026-12-29T19:20:55Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
