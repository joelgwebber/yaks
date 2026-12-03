---
id: yaks-9f3d
title: 'TUI: the filter chip describes every facet (parent, herd, path, where, source, due, run-on show as (all) today)'
status: shaving
type: bug
priority: 3
created: '2026-12-03T02:38:11Z'
parent: yaks-cdcb
tags:
- tui
---

Seen checking [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md): with the drawer's parent facet set, the tab row reads `filter: (all)`. `render::filter_summary` lists only search, type, priority, tags, ready, tangled and inbox. Every `FilterSpec` facet should appear, so the chip never claims (all) while rows are filtered.

#### 2026-12-03T02:38:12Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
