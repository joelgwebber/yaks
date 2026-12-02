---
id: yaks-9c3e
title: 'Lens arrangements: documents as a tree by directory, Sheds grouped by actor with family scope, CLI tree/family/group'
status: shaving
type: feature
priority: 3
created: '2026-12-01T19:58:03Z'
parent: yaks-fe9e
depends_on:
- yaks-41de
tags:
- tui
- cli
---

Phase B of [yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md), after phase A. Design: the [navigation design](/doks/design/navigation.md) §2 and §3.

- **Tree of documents.** Doks, sessions and sources nest under their directories, which are rows of their own. This covers [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md).
- **Sheds** becomes `Group(actor, Tree)` with a header provider; `F` works there, defaulting to lone, and empty sheds hide.
- **Family scope** on a documents-only tree offers lone and all.
- **CLI:** `--tree`, `--family` and `--group` on `list` and `search`.

#### 2026-12-02T17:11:01Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
