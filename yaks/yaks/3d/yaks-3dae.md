---
id: yaks-3dae
title: 'Headless TUI: address a tab or follow a link by name, not by counting Tab presses'
status: hairy
type: feature
priority: 3
created: '2026-12-09T03:42:22Z'
tags:
- tui
- toque
---

Friction reported in three session notes in the second reflection round: counting Tab presses to reach a view is fragile, and the count differs per farm.

- [2026-11-19](/sessions/2026/11/herd-files-2026-11-19-0413-files-directories-and-archives-one-seam.md): "headless TUI tab numbers differ per farm (`6` hit Starred, not Doks)".
- [2026-11-22](/sessions/2026/11/herd-files-2026-11-22-0016-changelog-research-design-and-the.md): workers and the coordinator each scripted a loop that searches for the right Tab count via the frame's `doks=` / `viewing` line; two workers reported it. Asked for a "follow link by text" action.
- [2026-11-10](/sessions/2026/11/herd-unlock-2026-11-10-1910-answered-and-starred-yaks-five-shorn-the.md): workers showed evidence through `draw()` / `TestBackend` rather than `yaks tui --headless`, which is the quicker real check.

Ask for headless script actions that name the target: open a view by its name, follow a link by its text. They belong in toque's script verbs (and any yaks-side glue); the existing mouse action (yaks-2e3d) is the model. Then the Verifying-changes text in `AGENTS.md` can say "go to the Doks view", which is true on every farm.
