---
id: yaks-fe9e
title: 'Lens: scope, arrangement, sort and family as data; built-in views as one table; one comparator per sort key'
status: shorn
type: feature
priority: 3
created: '2026-12-01T16:51:34Z'
parent: yaks-cdcb
tags:
- tui
- cli
---

Sections 2, 3 and 7 of the [navigation design](/doks/design/navigation.md): the core of this family.

- `Lens { scope, arrange: Flat|Tree|Group, sort, family }` in the library, evaluated once for the CLI and the TUI.
- Built-in views become rows of one table read by one row builder and counter, replacing the ~25 `view.key ==` branches (absorbs the implementation of [yaks-6905](/yaks/yaks/69/yaks-6905.md)'s decisions).
- One typed comparator per `SortKey` (replacing `sort_key`'s strings, `cmp_child`, the hidden Shorn branch, the duplicate status-then-id orders, `recur::due_rows`' twin); a tree orders subtrees by their best descendant.
- TUI: a sort and arrangement picker (keys to be decided); saved views keep all four parts and every facet.
- CLI: `--sort` with every key on every listing command, `--tree`, `--family`, one `--kind` vocabulary, `list --view <name>`.

#### 2026-12-01T19:21:38Z

*sched-1*

From the [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md) check: the tab-row filter chip summary omits the `parent` facet (it shows `filter: (all)` with a parent set). When the lens describes its scope, make the chip use that one description.

#### 2026-12-01T19:59:03Z

*sched-1 · kind: move · from: hairy · to: shaving · child: yaks-41de · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-03T02:37:35Z

*sched-1*

Done (nav-design): all three phases are built and pushed. [yaks-41de](/yaks/yaks/41/yaks-41de.md) is the core (comparators, view table, grouped Inbox), [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md) the arrangements (document trees, Sheds grouped, CLI `--tree`/`--family`/`--group`), [yaks-c2db](/yaks/yaks/c2/yaks-c2db.md) named views from the CLI, and [yaks-c4a8](/yaks/yaks/c4/yaks-c4a8.md) the natural sort. The filter chip that leaves out `parent` (noted from [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md)) is still open and moves to [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md)'s remaining list.

#### 2026-12-03T02:37:49Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T02:37:49Z

*sched-1 · kind: change · section: none*

No user-facing change.
