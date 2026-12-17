---
id: yaks-6f42
title: Comment editor scrolls out of view after a link pick (picker changes detail_scroll, return does not restore it)
status: shorn
type: bug
priority: 3
created: '2026-12-17T05:17:31Z'
parent: yaks-50df
tags:
- tui
- links
verify: cargo fmt --check && cargo test -p yaks --bin yaks tui::tests::block_edit
---

Found while checking [yaks-c636](/yaks/yaks/c6/yaks-c636.md) at landing; also in the installed 0.0.47, so not new.

In a yak's in-place comment editor, opening the link picker scrolls the detail pane (`detail_scroll` 30 → 21 in a 100x40 headless run) and committing a pick returns to the editor without scrolling back: the editor, with the inserted link, is below the visible pane, and only the `INSERT` status line shows you are still editing.

Repro (headless, any yak with a long body):

```sh
printf 'key M\ntype see yaks-1588\nkey Tab\nkey Enter\nquit\n' | yaks tui --headless --size 100x40
```

Frame 4 shows `overlay=block-edit` but no editor lines. Fix: returning from the picker restores the scroll it had (or scrolls the editor's cursor into view).

#### 2026-12-17T06:00:38Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-17T06:00:43Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `scroll-1` (claude-sonnet-5-5), base `53ecd381`.

Scope: the bug as described: returning from the link picker (`FuzzyPick` with `return_to`) to an in-place editor (block-edit, comment, description) restores the detail scroll it had, or scrolls the editor's cursor into view, so the editor and the inserted link are on screen. Code: where the picker opens and commits (`src/tui/handlers.rs`, `src/tui/fuzzy.rs`, `src/tui/linkpick.rs`) and the detail scroll (`detail_scroll`).

Out of scope: everything else; completion behaviour itself.

Evidence: a test that fails before (editor off-screen after a pick) and passes after; the headless repro from the description before and after, the after frame attached as SVG and looked at as PNG. Gate `cargo test -p yaks`, fmt. Judge: the yakherd.

#### 2026-12-17T06:03:47Z

*scroll-1*

Start `Thu Dec 17 06:01:26 UTC 2026`.

- farm path: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/6f/yaks-6f42.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/a4xyntdtjn83/yaks`

![editor-after-pick-before-fix](yaks-6f42/editor-after-pick-before-fix.svg)

![editor-after-pick-after-fix](yaks-6f42/editor-after-pick-after-fix.svg)

![editor-after-pick-after-fix](yaks-6f42/editor-after-pick-after-fix.png)

![editor-after-pick-before-fix](yaks-6f42/editor-after-pick-before-fix.png)

[editor-after-pick-before-fix](yaks-6f42/editor-after-pick-before-fix.txt)

[editor-after-pick-after-fix](yaks-6f42/editor-after-pick-after-fix.txt)

#### 2026-12-17T06:10:47Z

*scroll-1*

Decision: the yak had no `verify:` command, so I set one on it: `cargo fmt --check && cargo test -p yaks --bin yaks tui::tests::block_edit`, the editor tests including the new regression test. The full gate (`cargo test -p yaks`) runs separately, so the recorded PASS does not wait 15 minutes.

Decision: the fix lives in `handle_key` (`src/tui/handlers.rs`): after any key, while the in-place editor is open, `show_block_editor` keeps all of it on screen. It does not hand-patch the pick path (`finish_insert`) and the cancel path in `handle_overlay_key` separately; both return the editor the same way, and a third way back would need no new code.

Cause: while the picker is open the overlay is not `BlockEdit`, so the detail pane lays the block out without the editor's rows and clamps `detail_scroll` to the shorter content (30 → 21 in the headless repro). The editor came back after that, and only the editor's own keys called `show_block_editor`.

#### 2026-12-17T06:10:57Z

*scroll-1*

Fix in, evidence attached.

- Test `tui::tests::block_edit::returning_from_the_link_picker_shows_the_editor_again` (pick and Ctrl-C cancel): fails before the fix (editor off-screen after the pick), passes after.
- Headless repro from the description at 100x40: before the fix `detail_scroll` is 30 with the editor open, 21 after the pick and the frame has no editor rows; after the fix it is 25 and the frame ends with the `scroll-1 · now` editor holding `see [yaks-1588](/yaks/yaks/15/yaks-1588.md)`. I looked at the after frame as a PNG.
- Attached: `editor-after-pick-before-fix` and `editor-after-pick-after-fix` as `.svg`, `.png` and the text frame.
- `cargo fmt --check` clean; the full gate is running.

#### 2026-12-17T06:11:11Z

*scroll-1 · kind: verify · result: pass*

verify: `cargo fmt --check && cargo test -p yaks --bin yaks tui::tests::block_edit` -> PASS (exit 0)

#### 2026-12-17T14:50:02Z

*scroll-1*

Done. `yaks verify` recorded PASS; full gate `cargo test -p yaks`: EXIT 0, 1994 passed, 0 failed across all test binaries; `cargo fmt --check` clean.

Changed files: `src/tui/handlers.rs` (`handle_key` keeps the open in-place editor on screen after every key, so a link pick or its cancel brings it back into view), `src/tui/tests.rs` (regression test). No docs or help change: no key or behaviour a user reads about changed.

#### 2026-12-17T14:50:03Z

*scroll-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAL-GlZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-17T14:50:03Z

*scroll-1 · kind: change*

The in-place comment and description editor stays on screen after you pick a link (or cancel the picker) instead of scrolling out of view.

#### 2026-12-17T14:50:23Z

*herd-links · kind: landed · commit: 1c8417e573b8b01060a0e945a80d218a74dcc39b · source: de95ded516a31545cc608500463d2e6f04951ee5 · branch: main*

landed: [1c8417e5](https://github.com/joelgwebber/yaks/commit/1c8417e573b8b01060a0e945a80d218a74dcc39b) yaks-6f42: keep the in-place editor on screen after the link picker returns
