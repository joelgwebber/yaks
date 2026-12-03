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
needs: agent
---

The flat view just isn't all that useful, and no choice of sorting makes much of a difference.

A few ideas to explore:
- Perhaps a tree view, as with yak families.
- Doks already have an explicit hierarchy; sessions have an implicit date-based hierarchy; sources probably *should* have one, but are yyyy-mm-dd prefixed instead.
- If we choose to make dirs selectable with details (like sheds/yak-parents), we could render a simple listing or summary (like sheds).

I'm open to other ideas on handling doks hierarchy, but I do like the idea that a simple collapsible tree should allow us to reuse existing constructs, and open the door to mixed yaks/doks/attachment hierarchy views in the future.

#### 2026-12-02T18:58:17Z

*arrange-1*

From [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md) (arrange-1): the core of this yak shipped there. The Doks is a collapsible tree by directory: `doks/` and each herd's `doks/`, `sources/`, and `sessions/YYYY/MM/` as directory rows. Enter on a directory opens the directory view, `F` is lone or all, and the CLI has `list --kind dok --tree`.

Not covered, so this yak is left open for the yakherd to judge: sources are still one flat `sources/` directory of date-prefixed names (the description's "sources probably *should* have one" hierarchy), and a directory row has no summary pane of its own beyond the directory view.

#### 2026-12-03T01:57:43Z

*sched-1 · kind: request*

requested: needs agent

It would be nice to have the sources scoped as well, rather than the flat yyyy-mm-dd prefixes. But I also realize this will require another migration. I think it's worth it, but if there are any other potential migrations brewing we should consider rolling them together.
