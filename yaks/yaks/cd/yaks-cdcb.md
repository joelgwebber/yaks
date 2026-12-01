---
id: yaks-cdcb
title: Unified yak/dok navigation display, search, filtering, ordering.
status: shaving
type: feature
priority: 3
created: '2026-12-01T12:37:20Z'
tags:
- tui
- cli
---

As we shave this family, let's be sure to:
- carefully consider any changes to the CLI to ensure it has the same affordances as in the TUI,
- ensure the CLI/TUI code is sharing the same implementations,
- if any of those implementations are slow/gross/hacky, either fix them as we go, or file follow-up yaks,
- ensure we're updating doks (and docs) as we go to reflect any changes we make to the CLI/TUI, and
- look out for opportunities to generally share/simplify existing code, as we harmonize behaviors across contexts.

On updates to README, docs, et al: Let's capture everything we identify in [yaks-8697](/yaks/yaks/86/yaks-8697.md).

And while it's not something we should dive into for this arc, I've captured the idea of global in-repo file search in [yaks-a131](/yaks/yaks/a1/yaks-a131.md), for us to consider as we work on this design.

#### 2026-12-01T13:15:21Z

*sched-1 · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-01T16:28:52Z

*nav-design*

Design pass started (nav-design): surveying the family, the related open yaks across the farm, and the current TUI/CLI code for views, ordering, filtering, family scope, search and row rendering. Output will be a design dok under `doks/design/` linked from here, with the asks on the yaks they concern.
