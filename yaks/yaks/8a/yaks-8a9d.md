---
id: yaks-8a9d
title: Scroll minimum amount necessary to keep [n]ext search result in-view
status: shaving
type: feature
priority: 3
created: '2026-11-30T23:35:26Z'
parent: yaks-cdcb
tags:
- tui
---

It currently moves the next search result to the top line regardless, making it difficult to see the surrounding context. I think it would be better to scroll the view the minimum amount necessary to ensure the result is in-viewport, with perhaps a few lines extra above/below.

#### 2026-11-30T23:38:40Z

*sched-1*

Also consider making (n)ext (and [N]prev) match relative to the current cursor position, rather than the last match. These are equivalent immediately after the last search/next/prev, but when the user moves the cursor, we should no longer consider the last match the starting point for the next/prev, using the actual cursor instead.

#### 2026-12-01T17:59:07Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T17:59:10Z

*sched-1*

Claim (yakherd `nav-design`), batch 1, [navigation design](/doks/design/navigation.md) §6. Owner: worker `find-1` (claude-sonnet-5-5), base `0b333b9b`.

Scope (`src/tui/linenav.rs`, plus the callers that set scroll for a match):

- `Viewport::scroll_into_view` gains a context margin: a few rows, clamped to about a third of the page. `find_step`, the `/` Enter path and the as-you-type path use it instead of `self.scroll = <match line>`.
- `n`/`N` step from the cursor: if `matched` is on the cursor line, keep stepping from it; otherwise go to the first match after (or last before) `line`. As-you-type starts from the cursor, like vim's incsearch. Keep `find_step`'s return contract, so the detail pane still continues into the next matching yak.
- `dirview.rs` and `commitview.rs` call the shared `scroll_into_view` instead of their copies.

Out of scope: mouse handling and `LineNav::click` (worker `click-1`, who is also adding to `linenav.rs`: touch only the find and viewport functions); the edtui editor ([yaks-76ce](/yaks/yaks/76/yaks-76ce.md)); anchors that deliberately put the target at the top (`follow.rs` `#anchor`, block jump).

Evidence: unit tests for the margin and for cursor-relative stepping (before: fail); a headless frame after `n` in a long dok, showing the match with context above it (attach it); the gate; fmt. Judge: the yakherd, by the frame.

#### 2026-12-01T17:59:28Z

*sched-1*

Correction to the claim: the worker is `nfind-1` (`find-1` is already used in this farm). Elsewhere in the claim, read `find-1` as `nfind-1`.

#### 2026-12-01T18:00:56Z

*nfind-1*

Start: 2026-12-01T18:00:51Z. Farm path: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/8a/yaks-8a9d.md`. Checkout: `/Users/joel/src/yaks/.delta/worktrees/syzq8zxa58rz/yaks`.

![nfind-n](yaks-8a9d/nfind-n.png "After /lens Enter then n x4 in design/navigation.md (page 19 rows, peek 7): the cursor row (shaded heading) has 3 rows of context below it before the peek border; the view scrolled only as far as needed, not to the top")

![nfind-n](yaks-8a9d/nfind-n.svg "SVG of the same frame")

[nfind-frame](yaks-8a9d/nfind-frame.txt "Text frame: /lens Enter then n x4 (match 5/15): match row followed by 3 context rows before the peek border; scroll moved just enough")
