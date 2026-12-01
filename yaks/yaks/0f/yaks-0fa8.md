---
id: yaks-0fa8
title: Hierarchical display for doks
status: hairy
type: feature
priority: 3
created: '2026-12-01T14:10:24Z'
parent: yaks-cdcb
depends_on:
- yaks-9c3e
tags:
- tui
---

The flat view just isn't all that useful, and no choice of sorting makes much of a difference.

A few ideas to explore:
- Perhaps a tree view, as with yak families.
- Doks already have an explicit hierarchy; sessions have an implicit date-based hierarchy; sources probably *should* have one, but are yyyy-mm-dd prefixed instead.
- If we choose to make dirs selectable with details (like sheds/yak-parents), we could render a simple listing or summary (like sheds).

I'm open to other ideas on handling doks hierarchy, but I do like the idea that a simple collapsible tree should allow us to reuse existing constructs, and open the door to mixed yaks/doks/attachment hierarchy views in the future.
