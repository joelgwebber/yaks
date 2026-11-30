---
id: yaks-dd67
title: Organize the docs around the CLI's functional groups
status: shaving
type: task
priority: 3
created: '2026-11-30T14:37:12Z'
updated: '2026-11-30T18:08:21Z'
parent: yaks-7e32
depends_on:
- yaks-da00
tags:
- docs
---

Joel, 2026-11-30 (answer 1 on yaks-da00): organize the user docs around the CLI's new functional taxonomy (Yaks, Find, Documents and links, Coordinate, Farm) so they are easier to follow. Today `docs/cli.md` is one long reference in roughly historical order, `docs/README.md` an index, `docs/tui.md` separate.

Sketch: `docs/cli.md` sections follow the help groups in the same order, with the shared flag sets (filter, output, write, global) documented once at the top and linked from each command; `README.md`'s command table grouped the same way; the `yaks` skill's command map likewise. Check that a reader looking for "how do I move a dok" or "how do I find every yak about X" lands in one place.

After yaks-da00 lands.

#### 2026-11-30T18:08:21Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
