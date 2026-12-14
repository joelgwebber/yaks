---
id: yaks-f8f7
title: 'yaks log: filter by note kind or text, so a review reads Decision and shear notes only'
status: shorn
type: feature
priority: 4
created: '2026-12-09T03:44:18Z'
parent: yaks-5f7d
tags:
- cli
- skills
---

The review procedure ("Reading the yak notes too", yaks-ecdf) says to read the `Decision:` notes and shear notes of the window and skip moves and heartbeats, but `yaks log` can filter only by `--since`, `--by` and the yak filters. A week of this farm is 372 notes and 220 KB; I filtered it with a throwaway script (notes whose body contains `Decision`), which found 14.

Add `--kind <kind>` (the note's `kind:` meta: `change`, `move`, `landed`, ...; a plain progress note has none) and `--grep <text>` to `yaks log`, both repeatable and ANDed with the rest. Then the skill can say the command instead of "skip moves and heartbeats". Found in the second review round, memory-1, 2026-12-09.

#### 2026-12-14T02:43:51Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T21:23:51Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T21:23:51Z

*memory-1 · kind: change · section: added*

`yaks log` takes `--kind <kind>` (a note's kind, `plain` for a note with none) and `--grep <text>`, so a review can read decisions and shear accounts without the moves and pickups.
