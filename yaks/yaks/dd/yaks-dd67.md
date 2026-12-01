---
id: yaks-dd67
title: Organize the docs around the CLI's functional groups
status: shorn
type: task
priority: 3
created: '2026-11-30T14:37:12Z'
updated: '2026-11-30T18:21:51Z'
parent: yaks-7e32
depends_on:
- yaks-da00
tags:
- docs
---

Joel, 2026-11-30 (answer 1 on [yaks-da00](/yaks/yaks/da/yaks-da00.md)): organize the user docs around the CLI's new functional taxonomy (Yaks, Find, Documents and links, Coordinate, Farm) so they are easier to follow. Today `docs/cli.md` is one long reference in roughly historical order, `docs/README.md` an index, `docs/tui.md` separate.

Sketch: `docs/cli.md` sections follow the help groups in the same order, with the shared flag sets (filter, output, write, global) documented once at the top and linked from each command; `README.md`'s command table grouped the same way; the `yaks` skill's command map likewise. Check that a reader looking for "how do I move a dok" or "how do I find every yak about X" lands in one place.

After [yaks-da00](/yaks/yaks/da/yaks-da00.md) lands.

#### 2026-11-30T18:08:21Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T18:21:51Z

*herd-unify*

Done by the yakherd (`herd-unify`), commits `f3e4635b` and the follow-up after a cold read:

- `docs/cli.md` now follows the five help groups: a **Common to many commands** section first (which farm, shared filter flags and queries, multi-line text, attribution, every change commits, modified time, the JSON contract), then **Yaks**, **Find**, **Documents and links**, **Coordinate**, **Farm**, each one command table plus its detail sections. Content checked line for line against the old file (only headings changed, plus clearer state-move rows); every `cli.md#...` anchor across docs, skills and code still resolves.
- `README.md`'s command table is five tables under the same group names (52 rows kept, archive and peek/url added).
- The `yaks` skill's command map is grouped the same way; its filter list matches the docs.

Cold read by a Haiku scout reading only those three files: all 10 scenario questions answered (move a dok, search dead yaks, newest doks by tag, rename a dok attachment, attribute with `--as`, bulk preview and apply, the dok JSON keys and `api`, where shared flags live, archive, regrow/slaughter --family); one needed combining flags. Its findings (sections misplaced, commands missing from the skill and README) are fixed in the follow-up. Left as is: `inbox` stays under Find (as `yaks --help` has it) though its detail is coordination; `update`'s dok half is described where `update` is, with Documents linking it.

#### 2026-11-30T18:21:51Z

*herd-unify · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T18:21:51Z

*herd-unify · kind: change · section: none*

No user-facing change.
