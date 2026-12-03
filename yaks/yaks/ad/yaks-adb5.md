---
id: yaks-adb5
title: 'Schema 12: sources move to sources/YYYY/MM/, with every link and citation rewritten'
status: shaving
type: feature
priority: 3
created: '2026-12-03T04:33:30Z'
parent: yaks-0fa8
tags:
- doks
---

Joel, 2026-12-03 on [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md): "Let's go ahead and migrate them on disk. Minor pain, but better than accumulating yet another special case in the display code."

Sources are one flat `sources/` directory today (50 files and 11 attachment directories on this farm, named `YYYY-MM-DD-<hash>-<slug>`). Sessions already nest as `sessions/YYYY/MM/`. Sources should too, so the generic directory tree from [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md) shows them by month with no special case, and GitHub browsing gets the same shape.

**Shape:** a source `sources/2026-11-05-0272f64e-proton.md` (and its directory) moves to `sources/2026/11/2026-11-05-0272f64e-proton.md`. The file name keeps its date, so a file is still identifiable out of context and ids stay unique and unchanged.

**Pattern:** follow [schema 11](/yaks/yaks/48/yaks-48b6.md) (`src/migrate11.rs`): a byte-identical move commit (100% renames), then the link-rewrite commit, then the `schema` marker, each stamped `Mechanical:`. The writer (`source add`) and every reader (`sources::list`, `ref_path`, the `/sources/<id>` resolver, `is_source_path`, `check`'s uncited list, the index) learn the dated path in the same change. Old flat paths are recognised by `migrate` only.

Never run `yaks migrate` on the real farm: that is Joel's call (the skill's rule).

#### 2026-12-03T04:33:43Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
