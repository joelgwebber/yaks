---
id: yaks-4d40
title: Click to position cursor doesn't work on doks and other file types
status: shorn
type: bug
priority: 3
created: '2026-12-01T15:19:41Z'
parent: yaks-cdcb
tags:
- tui
---

But it *does* work on yak-details and comments. I'd like to fix the immediate issue, but perhaps more importantly, I'd like to fix, if possible, whatever lack of code generality / sharing cost us this inconsistency in the first place.

#### 2026-12-01T17:59:07Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T17:59:10Z

*sched-1*

Claim (yakherd `nav-design`), batch 1, [navigation design](/doks/design/navigation.md) §6. Owner: worker `click-1` (claude-sonnet-5-5), base `0b333b9b`.

Scope:

- `LineNav::click(lines, i) -> bool` (snap to a cursor stop, clear the anchor and link, set the line; return true when the line was already under the cursor) in `src/tui/linenav.rs`. `click_detail_line` uses it.
- A `hits.doc` branch in the `Down(Left)` arm of `src/tui/mouse.rs`: a click in the text viewer moves its cursor, and a second click follows the link (`follow_attachment_link`). The dir and commit views get click-to-row through their own cursor.
- `Overlay::Edit` (the full-file dok editor, when not single-line) routes mouse events to edtui, as `mouse_form` does.
- Fold `scroll_doc` and `scroll_detail` into one wheel path on `LineNav`. If cheap, add `App::page_nav_mut()` so mouse code picks the navigator once.

Out of scope: find, `n`/`N` and `Viewport` (worker `find-1`, also in `linenav.rs`: add new functions and keep away from the find ones); the block editor; anything outside `src/tui/`.

Evidence: tests for a click in the viewer (cursor moves; second click follows) and in the dok editor; a headless frame after a click in a dok, showing the cursor on the clicked line (attach it); the gate; fmt. Judge: the yakherd.

#### 2026-12-01T17:59:29Z

*sched-1*

Correction: the find worker is `nfind-1`, not `find-1`.

#### 2026-12-01T18:01:13Z

*click-1*

Start: Tue Dec  1 18:01:08 UTC 2026. Farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/4d/yaks-4d40.md. Checkout: /Users/joel/src/yaks/.delta/worktrees/6pr514p3b5r5/yaks.

![click-dok](yaks-4d40/click-dok.png "Dok viewer after one click on the 'HNSW: fast queries' row: the cursor band sits on the clicked line (frame from a throwaway test driving App::handle_mouse; the headless script has no mouse action)")

[click-dok](yaks-4d40/click-dok.txt "text frame of the same state")

#### 2026-12-01T18:59:33Z

*click-1*

Decision: `LineNav::click` keeps the Tab-targeted link when the click lands on the row the cursor is already on, and drops it when the cursor moves. Rejected: always clearing `link` (as the claim's wording says) — a Tab onto the second link of a row followed by a click would then follow the *first* link, not the highlighted one; the second click of a pair is exactly the one that must follow what is shown.

#### 2026-12-01T18:59:35Z

*click-1*

Decision: one `App::page()` (rows, `Viewport`, width of the viewer, else the detail) plus `App::page_nav_mut()` in `follow.rs`; mouse picks them once for the wheel, the sideways wheel and clicks. `scroll_doc` and `scroll_detail` are gone, replaced by `LineNav::wheel` behind `scroll_page`. Rejected: only `page_nav_mut` (callers would still choose the rows and viewport by subject).

#### 2026-12-01T18:59:36Z

*click-1*

Decision: dir and commit views get `DirView::click(y)` / `CommitView::click(y)` (cursor to the row; true when already there, then the click runs the view's own `dir_enter` / `commit_enter`). Rejected: forcing them onto `LineNav` (they have no `DLine` rows; that is the navigation design's later step).

#### 2026-12-01T18:59:37Z

*click-1*

Decision: `Overlay::Edit` (not single-line) forwards the event unchanged to edtui's `MouseEventHandler`, plus the wheel (edtui scrolls itself). No coordinate translation: unlike the block editor, this editor is rendered straight onto the frame. Rejected: also forwarding for single-line prompts (not asked; the form has its own path).

#### 2026-12-01T18:59:39Z

*click-1*

Decision: the headless script protocol has no mouse action, so the attached frame comes from a throwaway test calling `App::handle_mouse` then `toque::render_to_svg` (not committed). Committed tests use `handle_mouse` directly: viewer click + second click follows a link, click ends a selection, dir view click/open, dok editor click moves the text cursor.

#### 2026-12-01T19:11:13Z

*click-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-01T19:14:02Z

*click-1*

Summary: a click in the text viewer now moves the line cursor (`LineNav::click`, shared with the detail pane) and a second click follows the link; dir and commit views click-to-row and a second click opens; the full-file dok editor takes mouse events through edtui; `scroll_doc`/`scroll_detail` folded into `LineNav::wheel` via `App::page()`/`page_nav_mut()`. Docs (`docs/tui.md` mouse paragraph) and the keymap `EXTRAS` Mouse rows updated. `yaks verify` PASS; `cargo fmt --check` clean. Frame attached.

#### 2026-12-01T19:14:03Z

*click-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAItXK5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T19:14:03Z

*click-1 · kind: change*

Click to position the cursor now works in the doks viewer, the directory and commit views and the dok editor, as it does in a yak's detail

#### 2026-12-01T19:14:40Z

*nav-design · kind: landed · commit: 43789b78933af4803f062b9bac182858584389a7 · source: 28e0efedf5d48bb1e957f79501aad610e632fb5b · branch: main*

landed: [43789b78](https://github.com/joelgwebber/yaks/commit/43789b78933af4803f062b9bac182858584389a7) yaks-4d40: click moves the cursor in doks, dir and commit views and the dok editor; one wheel path

#### 2026-12-01T19:15:22Z

*sched-1*

Yakherd check (nav-design): landed as `43789b78`. I read the diff:

- `LineNav::click` and `LineNav::wheel` are shared by the viewer and the detail pane, and `App::page()`/`page_nav_mut()` pick the subject once.
- `scroll_doc`/`scroll_detail` and the viewer-or-detail branching in `mouse.rs` are gone.
- `Overlay::Edit` now forwards to edtui.

The 19 mouse tests pass and `cargo fmt --check` is clean. One thing I could not check myself: toque's headless script has no mouse action, so the frame comes from a test. A click in a real terminal is the remaining check, and it's Joel's to do with the installed build. The full gate runs after batch 1.

#### 2026-12-02T17:09:59Z

*sched-1*

Joel, 2026-12-02: clicks checked in a real terminal (a dok, a directory view, the dok editor): 'works a charm'.
