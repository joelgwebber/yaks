---
id: yaks-6f42
title: Comment editor scrolls out of view after a link pick (picker changes detail_scroll, return does not restore it)
status: shaving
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
