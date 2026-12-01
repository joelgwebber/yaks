---
id: yaks-76ce
title: 'Editor: search (n)ext doesn''t update location after edits'
status: shaving
type: bug
priority: 3
created: '2026-11-15T05:06:19Z'
parent: yaks-cdcb
tags:
- tui
- edtui
---

Repro:
- Search for something.
- Edit the text so that the next hit for the search target moves.
- Hit (n)ext.

The cursor will jump to the wrong location -- looks like it's where the next result *would* have been, before the edit.

#### 2026-12-01T19:59:06Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
