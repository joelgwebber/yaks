---
id: yaks-9f3d
title: 'TUI: the filter chip describes every facet (parent, herd, path, where, source, due, run-on show as (all) today)'
status: shorn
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

#### 2026-12-03T02:48:13Z

*sched-1*

Done (nav-design), commit `7de4d7ad`, pushed to origin.

- `render::filter_summary` names every facet: `under <id>`, `herd …`, paths, `--where` predicates, `source …`, `due`, `run-on`.
- `query::Where::arg` is now the one `--where` spelling, used by the chip and by `views::as_flags`, which had its own copy of the operator table.

Evidence: test `the_filter_chip_names_every_facet`; the views tests round-trip `--where`; full gate 1906 passed, 0 failed; `docs/tui.md` gains a "Filter chip" line.

#### 2026-12-03T02:48:14Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T02:48:14Z

*sched-1 · kind: change*

TUI: the filter chip names every facet in force (parent, herd, path, --where, source, due, run-on) instead of reading (all)
