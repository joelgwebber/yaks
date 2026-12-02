---
id: yaks-41de
title: 'Lens core: one comparator per sort key, built-in views as one table, Inbox grouped by needs'
status: shorn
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

#### 2026-12-01T19:59:06Z

*sched-1*

Claim (yakherd `nav-design`), batch 2. Owner: worker `lens-1` (claude-opus-5-5, top tier: the shared core that later phases build on), base `d56ab979`.

Scope: as the description says. Anchors:

- the new library module for `Lens` and `SortKey` (beside `src/filter.rs`);
- `src/tui/view.rs` (`View`, `default_views`, `is_flat`) and `views_store.rs` (saved views keep the sort);
- the dispatch in `src/tui/viewmodel.rs` (`view_rows`, `flat_rows`, `build_rows`, `row_kind`, `cycle_family_scope`);
- `tree.rs` (`build_with` root order, `cmp_child`), `tui.rs` (`sort_key`), and the view-key branches in `render.rs`, `actions.rs`, `doks_tab.rs`, `detail_nav.rs`;
- `src/farm.rs` list orders, `recur::due_rows`, and the `--sort` handling for `list`/`search` in `src/main.rs`.

Out of scope:

- phase B ([yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md): document trees, Sheds as a group, `--tree`/`--family`/`--group`);
- a TUI sort picker (key choice not decided: leave a `Cmd` stub out, ask if needed);
- [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md) (`switch_tab`);
- `src/tui/fuzzy.rs` (worker `pick-2`);
- the pane headers in `follow.rs`, `dirview.rs` and `commitview.rs` (worker `name-1`).

Evidence:

- Tests pin each built-in view's lens: one per row of the table, plus each comparator.
- Inbox frame showing the two groups (attach).
- `list --sort priority|due|title` on a scratch farm.
- Snapshot changes named.
- The `view.key ==` count before and after; the line delta, aiming net negative outside tests.
- Gate and fmt.

Judge: the yakherd.

#### 2026-12-01T19:59:59Z

*lens-1*

Start: Tue Dec  1 19:59:52 UTC 2026

- yak file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/41/yaks-41de.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/zqr1813nsr2w/yaks (base d56ab979)

#### 2026-12-01T21:46:44Z

*lens-1*

Plan (read the claim, the parent and navigation.md §2, §3, §7).

- `src/lens.rs` (library): `SortKey` (8 keys, clap `ValueEnum`, `star` skipped on the CLI), `Sort { key, dir }`, `Arrange { Flat, Tree, Group(GroupBy::Needs) }`, `Scope { Kinds(&[Kind]), Starred, Sheds }`, `FamilyScope` (moved from `tui/view.rs`), `Lens`, and `Facts`, the typed sort facts of any row (yak, document, place) that `compare(sort, a, b)` reads: one match arm per key, then the kind group, then the key.
- `View` keeps `spec` (the editable filter) and gains `lens`; `sort_by`/`sort_dir`/`is_flat` go. `default_views` becomes one table of `(key, name, pinned, spec, lens)`.
- `App::view_rows` dispatches on `lens.scope` then `lens.arrange`; the tree takes the lens sort and orders by best descendant.
- Inbox: `Arrange::Group(Needs)` with a dim `Item::Header` row per group.

Before: 26 non-test sites match `\.key == (view::|")`, `on_(doks|sheds)_tab()`, `is_flat()` or `statuses == [Status::Shorn]` (asserts, comments, `position(|v| ...)` lookups excluded).

#### 2026-12-02T02:14:26Z

*lens-1*

Resumed 02:14Z after the network drop: tree clean (no edits were made before it), starting the code from the 21:46Z plan.

#### 2026-12-02T02:28:41Z

*lens-1*

Progress 02:28Z: `src/lens.rs` (SortKey, Sort, Arrange, Scope, FamilyScope, Lens, Facts, compare) in; built-in views are one table in `view.rs`; `view_rows` dispatches on the lens (Flat/Tree/Group); tree orders by best descendant; Inbox groups with header rows; farm/recur/tick/main use the comparators. Binary builds; fixing tests next.

![inbox](yaks-41de/inbox.png "Inbox grouped by needs: a dim header per group, awaiting a human then an agent, newest first in each; cursor opens on the first yak (scratch farm copy, yaks-41de asked there only)")

![inbox](yaks-41de/inbox.svg "The same Inbox frame as SVG (tui --headless --size 130x30)")

[inbox](yaks-41de/inbox.txt "The Inbox frame as text: state header shows view=Inbox cursor=1 sel=yaks-41de")

[cli](yaks-41de/cli.txt "list --sort priority|due|title on a scratch farm (own release binary)")

#### 2026-12-02T02:38:09Z

*lens-1*

Decision: `yaks list` (no `--sort`) now orders shaving, hairy, shorn, dead, then id: the one status order (`lens::status_rank`, what `cmp_child` used), replacing `farm.rs`'s hairy-first `rank`.

Rejected: keeping hairy-first for the CLI, which would leave two status orders, the duplication the claim removes.

Snapshot changes this causes: `tests/snapshots/cli__list.snap`, `cli__list_all.snap`, `cli__list_filtered.snap`, `cli__list_json.snap` (the shaving yak `fix-0002` moves first), and `farm::tests::backrefs_find_children_deps_and_mentions_but_not_lookalikes` (the shaving `yak-0003` moves first, because backrefs follow `list` order).

#### 2026-12-02T02:38:09Z

*lens-1*

Decision: when two rows tie on a key, they fall back to the kind of row (yak, dok, source, session, place), then the id or path. Without an index this changes All: its documents now come by path (`doks/other.md` before `doks/plan.md`). Before, they kept the Doks load order. `tui::tests::query::the_all_view_lists_dead_yaks_then_doks_and_sources` is updated to match.

Rejected: a stable sort that keeps load order on ties. That would mean the order depends on how rows were loaded, which the claim's "ties fall back to the key" rules out.

#### 2026-12-02T02:38:10Z

*lens-1*

Decision: an Inbox group's header is a row of its own, `tree::Item::Header(&'static str)`, with `Loc::Header` and `Key::Group`. The tab count skips it, it matches no query, and yak keys find nothing on it. `set_view` opens a grouped view on the first real row, not on the header.

Rejected:

- Rendering headers outside the row list (as a frame decoration). Cursor, scroll and mouse hit-testing all index rows, so every one of them would need offsets.
- Reusing ghost yak rows as headers. A header has no yak.

#### 2026-12-02T02:38:11Z

*lens-1*

Decision: `Lens` has three parts, `{ scope, arrange, sort }`. The family scope stays a per-view override in the UI cache (`App::family_scope`), and `FamilyScope` moves to `lens.rs`. `Lens::takes_family()` answers "is this a tree of yaks", which replaces the `is_flat() || key == ...` checks in `cycle_family_scope` and in the tab row.

Rejected: putting a `family` field in `Lens` (the design sketch). The override already lives in the cache, so a second copy in the view would need a rule for which one wins. Phase B can move it into the lens once views save a family.

#### 2026-12-02T02:38:11Z

*lens-1*

Decision: the scopes are `Scope { Yaks, All, Docs, Starred, Sheds }`. Sheds keeps its own builder (`shed_rows_under`) behind `Scope::Sheds` and is `Flat` in the table. Phase B turns it into `Group(actor, Tree)` ([yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md)), which the claim leaves out of scope.

`SortKey::Star` is skipped on the CLI (`#[value(skip)]`): the CLI has no star order to sort by.

Rejected: a `Kinds(&[Kind])` scope. Only the All, Doks and yak views need a kind set today, and the three named scopes say that without a slice to compare.

#### 2026-12-02T02:38:12Z

*lens-1*

Decision: a saved view now stores its `scope`, `arrange` and `sort_status` beside `sort_by`/`sort_dir` (`views_store`). A file from before this change reads as follows: a `sort_by` means flat, none means the default tree. So an old saved view looks exactly as it did.

Rejected: bumping the views file `VERSION`. Old files still read correctly, so there is nothing to migrate.

`search` defaults to `--sort rank`, and the `rank` comparator now breaks ties by id. It used to be a stable sort over `list` order, so equal-rank yaks were in status order; now they are in id order.

#### 2026-12-02T02:44:25Z

*lens-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-02T02:44:50Z

*lens-1*

Done: gate `yaks verify yaks-41de` PASS (`cargo test --workspace`), and `cargo fmt --check` is clean.

- `src/lens.rs` holds `SortKey` (8 keys), `Sort`, `Arrange { Flat, Tree, Group(Needs) }`, `Scope`, `FamilyScope`, `Lens`, `Facts`, and one `compare` with a single arm per key. Ties fall back to the kind of row, then the key. An untimed document is the newest.
- TUI: the built-in views are one 9-row table (`view::default_views`). `App::view_rows` dispatches on `lens.scope` and `lens.arrange`. The tree places each family by its best match, and its default order is `Sort::TREE` (status, then priority, then created: the old `cmp_child`). The hidden Shorn branch, `sort_key`, `working_set_rows`, `is_flat`, `on_doks_tab` and `on_sheds_tab` are gone.
- Inbox is `Group(Needs)`: a dim header row per group, awaiting a human first, the cursor opening on the first yak.
- CLI: `list`/`search --sort` take modified, created, priority, due, title, key and rank, all through `lens::sorted`. `farm.rs`'s two copies of `rank` and the sorts in `recur::due_rows` and `tick` use the comparators.
- Branch sites: 26 before, 1 after (`render::query_chip` finds the All view by key to count its matches, a lookup rather than a branch).
- Lines outside tests: +402 net. `lens.rs` is +478 including its docs, `view.rs` -150, everything else +74. Not net negative: see the final report.

#### 2026-12-02T02:44:56Z

*lens-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIvrjJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-02T02:44:56Z

*lens-1 · kind: change*

Views are lenses: one comparator per sort key, built-in views as one table, the Inbox grouped by who it waits on, and list/search --sort take modified, created, priority, due, title and key

#### 2026-12-02T15:23:44Z

*nav-design · kind: landed · commit: 70973bbc6140281414dbb40775a7a5d798653450 · source: f7cc4847c8ee5ac6c48da32787bb1a4b73098c95 · branch: main*

landed: [70973bbc](https://github.com/joelgwebber/yaks/commit/70973bbc6140281414dbb40775a7a5d798653450) yaks-41de: lens core: one comparator per sort key, built-in views as one table, Inbox grouped by needs, --sort with every key

#### 2026-12-02T17:10:00Z

*sched-1*

Joel, 2026-12-02: the new default `yaks list` order (shaving, hairy, shorn, dead) is fine; one status order everywhere stands.
