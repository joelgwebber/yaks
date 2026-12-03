---
id: yaks-0fa8
title: Hierarchical display for doks
status: shorn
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

#### 2026-12-02T18:58:17Z

*arrange-1*

From [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md) (arrange-1): the core of this yak shipped there. The Doks is a collapsible tree by directory: `doks/` and each herd's `doks/`, `sources/`, and `sessions/YYYY/MM/` as directory rows. Enter on a directory opens the directory view, `F` is lone or all, and the CLI has `list --kind dok --tree`.

Not covered, so this yak is left open for the yakherd to judge: sources are still one flat `sources/` directory of date-prefixed names (the description's "sources probably *should* have one" hierarchy), and a directory row has no summary pane of its own beyond the directory view.

#### 2026-12-03T01:57:43Z

*sched-1 · kind: request*

requested: needs agent

It would be nice to have the sources scoped as well, rather than the flat yyyy-mm-dd prefixes. But I also realize this will require another migration. I think it's worth it, but if there are any other potential migrations brewing we should consider rolling them together.

#### 2026-12-03T02:40:13Z

*sched-1 · kind: ask · needs: human*

asked: needs human

Most of this shipped with [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md) (yakherd `nav-design`): the Doks tab and `list --kind dok --tree` are a collapsible tree by directory. Enter on a directory opens the directory view, and `F` is lone or all. Two pieces of the description are left. Keep, defer, or drop each?

1. **A hierarchy for sources.** `sources/` is one flat directory of 50 date-prefixed files on this farm (with [yaks-60ad](/yaks/yaks/60/yaks-60ad.md) the row already hides the date-and-hash prefix). Options:
   - (a) group them in the tree by month, as virtual directories (`2026-11/`), with no files moved;
   - (b) move to `sources/YYYY/MM/` on disk, as sessions do. That changes the farm layout and needs a migration and link rewrites;
   - (c) leave them flat.

   Lean: **(a)**: one line in the tree's parent rule and no format change, and (b) can follow if it's ever wanted for GitHub browsing.
2. **A summary pane for a directory row**: when the cursor is on `doks/design/`, the pane shows a short listing (count, newest change, titles) instead of nothing until Enter. Lean: **defer**, as its own small yak. Enter already opens the full directory view, so this is polish, not a gap.

If you take the leans, I'll build (a), file (2) on its own, and shear this.

#### 2026-12-03T04:19:14Z

*sched-1 · kind: answer · needs: agent*

1. Let's go ahead and migrate them on disk. Minor pain, but better than accumulating yet another special case in the display code.
2. SGTM, that's an easy fast follow.

#### 2026-12-03T04:32:40Z

*sched-1 · kind: pickup*

picked up

Joel chose to move sources on disk to dated directories, and to defer the summary pane as a fast follow. Scoping the move next (nav-design).

#### 2026-12-03T04:33:43Z

*sched-1 · kind: move · from: hairy · to: shaving · child: yaks-adb5 · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-03T17:45:52Z

*sched-1*

Done (nav-design): the Doks tree covers the hierarchy; sources are filed by month on disk (schema 12, [yaks-adb5](/yaks/yaks/ad/yaks-adb5.md)), and Joel migrated this farm on 2026-12-03. The directory summary pane is its own fast follow, [yaks-65ef](/yaks/yaks/65/yaks-65ef.md); titled source links in field rows are [yaks-66af](/yaks/yaks/66/yaks-66af.md).

#### 2026-12-03T17:45:53Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T17:45:53Z

*sched-1 · kind: change · section: none*

No user-facing change.
