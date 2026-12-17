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
verify: cargo test -p yaks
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
