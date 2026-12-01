---
id: yaks-2ebe
title: 'Write side: bulk and filter-driven mutations'
status: shorn
type: feature
priority: 2
created: '2026-08-30T19:34:21Z'
updated: '2026-09-06T22:45:20Z'
parent: yaks-3901
tags:
- cli
---

Bulk label and metadata edits by id-list or dynamic filter. Bulk state transitions. Filter-driven mutations with a --dry-run guardrail. Umbrella over [yaks-5fae](/yaks/yaks/5f/yaks-5fae.md), [yaks-8d53](/yaks/yaks/8d/yaks-8d53.md), [yaks-9ccc](/yaks/yaks/9c/yaks-9ccc.md), [yaks-de85](/yaks/yaks/de/yaks-de85.md).

#### 2026-09-04T17:32:37Z

*coordinator*

Bulk mutation by explicit ID-LIST landed ([yaks-5fae](/yaks/yaks/5f/yaks-5fae.md)): 'yaks update a b c ...' and 'yaks reparent a b c --parent P' apply one edit across many ids (per-id result, exit non-zero on any miss, single-id unchanged). TUI multi-select landed ([yaks-de85](/yaks/yaks/de/yaks-de85.md)): 'm' marks/unmarks the cursor yak (Space=collapse and v=view were taken; v-vs-view rebind deferred), a '●' gutter marker, and a selection-aware 'S' that bulk-transitions the marked set via existing herd.transition. Both via a 2-lane parallel run; 226 bin + 23 cli green; doctor clean. FILTER-DRIVEN mutation is the only piece left and is BLOCKED on the human decision [yaks-7cc8](/yaks/yaks/7c/yaks-7cc8.md) (in inbox).

#### 2026-09-06T22:45:20Z

*coordinator*

DELIVERED. Bulk mutation done: multi-id transitions (9ccc), multi-id update/reparent (5fae), TUI multi-select + bulk action (de85) with slaughter child-guard (5c51), and filter-driven field mutation with dry-run-default (a11b, per the 7cc8 decision). Only filter-driven STATE transitions (slaughter-by-filter) deferred as the scariest footgun.