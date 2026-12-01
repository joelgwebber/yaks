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

#### 2026-12-01T16:52:28Z

*sched-1*

Design pass done (nav-design): the [navigation design](/doks/design/navigation.md).

In one line: a list is a **lens** with four parts: scope, arrangement (flat, tree or grouped), sort, and family scope. The CLI and the TUI evaluate it in one place, and every built-in view is a named lens.

Changes to the family:

- **Filed** [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md): the TUI's parent facet is a no-op, and its counts disagree with its rows.
- **Filed** [yaks-977b](/yaks/yaks/97/yaks-977b.md): `--ready`/`--tangled` ignore status, and `next`, `tangled` and `inbox` drop `--status` without saying so.
- **Filed** [yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md): the lens, the view table, and one comparator per sort key.
- **Moved in** [yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md), [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md) (starred → pinned), [yaks-d794](/yaks/yaks/d7/yaks-d794.md) (`path --all`, still broken) and [yaks-7ed9](/yaks/yaks/7e/yaks-7ed9.md) (one display key for places).
- **Sheared** [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md).
- **Picked up** [yaks-6905](/yaks/yaks/69/yaks-6905.md) and [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md): both answers are recorded in the dok.

Considered and left where they are: [yaks-c43b](/yaks/yaks/c4/yaks-c43b.md) (dirty marker, a row badge in section 5), [yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md) (where saved views live), [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md), [yaks-b7f4](/yaks/yaks/b7/yaks-b7f4.md), [yaks-07bd](/yaks/yaks/07/yaks-07bd.md) and [yaks-a131](/yaks/yaks/a1/yaks-a131.md).
