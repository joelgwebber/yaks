---
id: yaks-8a9d
title: Scroll minimum amount necessary to keep [n]ext search result in-view
status: shorn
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

#### 2026-12-01T18:53:39Z

*nfind-1*

Progress: implemented in `src/tui/linenav.rs` (`Viewport::scroll_into_view` takes a `margin`; `find_step`, `find_edge`, `find_key` take a `Viewport`; one `land_on_match` sets cursor, match and scroll). `dirview.rs` and `commitview.rs` now call the shared function. Docs (`docs/tui.md`) and the `n`/`N` help lines in `keymap.rs` updated. Frames attached (PNG, SVG, text). Full gate running.

Decision: margin is a constant `FIND_MARGIN = 3`, passed per call, clamped inside `scroll_into_view` to `page / 3`. Rejected: a margin stored on `Viewport` (the dir/commit/cursor-step callers must keep 0, and the design doc's signature is `scroll_into_view(line, margin)`); a per-pane setting (nobody asked).

Decision: `n`/`N` step from the cursor only when `matched` is stale. If `matched` still names a match on the cursor row, keep stepping from that index (so two matches on one row are both visited). Otherwise `n` = first match on a row below the cursor, `N` = last match on a row above it. Before any match is landed on (`matched == None`) the cursor row counts for `n`, so the first `n` still finds a match on row 0. Rejected: always comparing columns (the cursor has no column); clearing `matched` on every cursor move (many call sites, and it would hide the match highlight).

Decision: as-you-type starts at the cursor from before `/` opened (`find_origin`), wrapping to the first match when none lies below, like vim incsearch. Rejected: starting from the current match index as typing narrows it (jumps around while typing).

Decision: `find_step` keeps its bool contract; the "arrive in the next matching yak" case in `detail_find_jump` used to call `find_step` on the fresh page, which now would step from the cursor, so it calls a new `find_edge(first|last)` instead. Rejected: relying on `to_top` + `matched = None` (would skip a match on row 0 for `N`, and mis-pick for `N` which must land on the last match).

Decision: `find_matches_cycle...` test changed: `N` from the top without wrap now has nothing above it (was: last match); with wrap it goes to the last. That is the cursor-relative rule. The `detail_find_overlay` insnap changed because the find now scrolls less (the match was already in view, so the pane stays at the top instead of putting the match at row 0).

Decision: dir and commit views pass margin 0 and keep their current behaviour; the shared function also clamps the scroll to the content. Rejected: giving them a margin (out of scope, would change j/k feel).

#### 2026-12-01T19:21:52Z

*nfind-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-01T19:24:31Z

*nfind-1*

Summary: `yaks verify` PASS (gate `cargo test --workspace`: 1804 passed, 0 failed across all test binaries); `cargo fmt --check` clean. New unit tests (written against the new signatures, so the pre-change failure is a compile error plus the behaviour asserts): `scroll_into_view_keeps_a_margin_of_context`, `find_step_scrolls_the_least_that_shows_the_match_with_context`, `find_step_steps_from_the_cursor_not_the_last_match`, `find_as_you_type_starts_from_the_cursor`. Existing tests that asserted "match at the top line" were updated to assert "match in view".

#### 2026-12-01T19:24:32Z

*nfind-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAItS45IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T19:24:32Z

*nfind-1 · kind: change*

n/N and / scroll the pane only as far as shows the match with three rows of context, and step from the cursor instead of the last match

#### 2026-12-01T19:25:16Z

*nav-design · kind: landed · commit: d56ab97958eff8627ffdd751e561cd053eb1c87e · source: d9ebef034c3a0c58bb7a1c23886a832ed7662477 · branch: main*

landed: [d56ab979](https://github.com/joelgwebber/yaks/commit/d56ab97958eff8627ffdd751e561cd053eb1c87e) yaks-8a9d: n/N and / keep the match in view with context, stepping from the cursor

#### 2026-12-01T19:25:54Z

*sched-1*

Yakherd check (nav-design): landed as `d56ab979`. I looked at the attached frame: match 5/15 for 'lens' sits mid-page with context below it, not on the top line. `dirview` and `commitview` now use the shared `scroll_into_view`. `find_edge` keeps the move into the next matching yak landing on that yak's first or last match. `cargo fmt --check` is clean; the full combined gate is running.
