---
id: yaks-b2d6
title: 'yaks open in Rex: a reopen swapped the split''s direction because it closed the pane and re-resolved the side from Pi''s narrower pane'
status: shorn
type: bug
priority: 2
created: '2026-12-31T01:19:42Z'
tags:
- pi
---

Reported by Joel: in Rex, opening the yaks pane a second time can flip it from beside to below. Cause: the replace was close-then-split-Pi-again, and `--dir auto` resolves from the shape of the pane it runs in, which the first split made narrower. Fix: split from the OLD yaks block and close it afterwards (verified on an isolated Rex server that the new block takes the old one's slot: direction, ratio, place, whatever side the temporary split uses), report direction null for an in-place replace (tmux respawn too), and keep the old pane if the new split fails. Also: --dir/--size apply to the first open only, now documented.

#### 2026-12-31T01:19:43Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-31T01:20:15Z

*pi-yaks*

Fixed (see the commit). Verified on an isolated Rex server (new block takes the old one's slot at any --dir), 5 mutations caught. To try: yaks open <yak> in Rex twice, then once with --dir below: it stays put.

#### 2026-12-31T01:20:15Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-31T01:20:15Z

*pi-yaks · kind: change*

yaks open in Rex replaces the pane in place: a reopen keeps its side and share (direction null in --json)
