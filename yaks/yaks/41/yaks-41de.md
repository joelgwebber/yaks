---
id: yaks-41de
title: 'Lens core: one comparator per sort key, built-in views as one table, Inbox grouped by needs'
status: shaving
type: feature
priority: 3
created: '2026-12-01T19:58:02Z'
parent: yaks-fe9e
tags:
- tui
- cli
---

Phase A of [yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md) ([navigation design](/doks/design/navigation.md) §2, §3).

- **Library.** `Lens { scope, arrange, sort, family }` and `SortKey` with one typed comparator per key (Modified, Created, Priority, Due, Title, Key, Rank, Star), ties falling back to the key. Untimed documents sort as newest everywhere. A tree orders each subtree by its best descendant. The status order in `cmp_child` becomes the tiebreak of the default tree sort.
- **TUI.** Built-in views become rows of one table that one row builder reads, replacing the `view.key ==` branches in `viewmodel.rs`, `render.rs`, `actions.rs`, `doks_tab.rs`, `detail_nav.rs` and `tree.rs` (including the hidden Shorn sort). `is_flat()` stops meaning "has a sort".
- **Inbox** is `Group(needs)`: awaiting a human first, then awaiting an agent, a dim header row before each group, newest first within each.
- **CLI.** `list`/`search` `--sort` accept every key, using the same comparators. The duplicate status-then-id orders in `farm.rs` and the twin of `recur::due_rows` are replaced by them.

#### 2026-12-01T19:59:03Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
