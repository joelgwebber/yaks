---
id: yaks-9c3e
title: 'Lens arrangements: documents as a tree by directory, Sheds grouped by actor with family scope, CLI tree/family/group'
status: shorn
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

#### 2026-12-02T17:11:02Z

*sched-1*

Claim (yakherd `nav-design`), batch 3. Owner: worker `arrange-1` (claude-opus-5-5: it reshapes the row builders that the rest of the arc renders through), base `477857b8`.

Scope, the description plus these anchors:

- `src/lens.rs`: `Arrange::Tree` over documents (parent = directory; directories as rows); `Arrange::Group(GroupBy)`, generalized from `Needs` to any field the scope can answer, multi-valued (a document goes under each value), with a header provider per key (default: value plus count; `actor`: the shed summary); `family` moves into `Lens` if that is now the simplest (`lens-1` left it in the UI cache; say which in a `Decision:`).
- **TUI.** The Doks view becomes a tree by directory, collapsible with the existing collapse machinery, with directory rows opening the existing directory view. This covers [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md)'s core; shear that one too if it is fully done, otherwise leave a note on it. Sheds becomes `Group(actor, Tree)`: `F` works there (default lone), sheds with no rows under the scope hide, and the header row opens the shed pane as today. Retire `shed_rows_under`'s own focus rule, `by_id`, its cursor restore and count, and the flat `doks_rows` path, in favour of the shared builder.
- **Family on a documents-only tree:** only lone and all (a node is finished only if its kind has a lifecycle: `Cap::Lifecycle`). Archived documents are excluded by scope, like dead yaks.
- **CLI.** `--tree`, `--family lone|remaining|all` and `--group <field>` on `list` and `search` (and `inbox`/`sheds` if they become thin wrappers over a group: `Decision:`), through the same lens code. The text tree indents as the TUI does; `--json` gains `depth`/`parent` (or `group`) fields without breaking existing keys.

Out of scope: `switch_tab` and the tab-strip dimming (worker `tabs-1`); the Pinned rename (waiting on Joel); row rendering and display keys ([yaks-60ad](/yaks/yaks/60/yaks-60ad.md)); widening search ([yaks-728e](/yaks/yaks/72/yaks-728e.md)).

Evidence:

- tests per arrangement and per group key, the multi-valued case included;
- frames of the Doks tree, Sheds with `F` on lone and on remaining, and an arbitrary group (e.g. `--group tags` in the CLI, and in the TUI if a view can choose it);
- CLI `list --tree --family remaining` and `--group tags` output on a scratch farm;
- snapshots named; the line delta (Joel wants red: Sheds and Doks lose their own builders);
- gate and fmt.

Judge: the yakherd.

#### 2026-12-02T17:11:47Z

*arrange-1*

Start: Wed Dec  2 17:11:29 UTC 2026

- yak file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/9c/yaks-9c3e.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/e7kebj0nv75k/yaks (base 477857b8)

#### 2026-12-02T18:07:49Z

*arrange-1*

Plan (read the claim, the parent, yaks-41de's decisions, yaks-0fa8, navigation.md §2, §3, §7).

- `src/lens.rs`: one generic tree, `Forest` (nodes by parent index; `arrange(focus, finished, family, sort, facts)` returns placed rows: matches, ancestors as context, family-scoped descendants, siblings by the sort, subtrees by best descendant). It replaces `tree.rs`'s yak-only `build_with`, `best_match`, `family_descendants`, `flatten`. `Arrange::{Flat, Tree, Group(GroupBy, Inner)}`, `GroupBy::{Needs, Actor, Field(key)}` with a header provider; `lens::group` puts a multi-valued item under each value. `Lens` gains `family` (the view's default).
- TUI: `view_rows` is one Flat/Tree/Group path over scoped items. Doks = `Tree` by directory (`Item::Dir` rows, collapsible, Enter opens the directory view). Sheds = `Group(actor, Tree)`, family lone by default, empty sheds hidden. One cursor keeper (by row key under its group) replaces the three restores; one count.
- CLI: `--tree`, `--family`, `--group <field>` on `list` and `search` through the same `Forest`/`group`.

#### 2026-12-02T18:39:39Z

*arrange-1*

Progress 18:5xZ: TUI side done and `cargo test --bin yaks tui::` green (752 passed).

- `src/lens.rs`: `Forest` + `forest(nodes)` (one tree for yaks and documents: parent or directory), `Arrange::Group(GroupBy, Inner)`, `GroupBy::{Needs, Actor, Field}`, `group()` (multi-valued), header provider, `Lens.family`.
- Doks is a tree by directory (`Item::Dir` rows, collapsible, Enter opens the directory view); Sheds is `Group(actor, Tree)`, family lone, empty sheds hidden, `F` works.
- Deleted: `tree::build_with`/`best_match`/`family_descendants`/`flatten`, `shed_rows_under`, `Row::shed`/`shed_yak`, `doks_rows`/`doks_rows_under`, the two cursor restores (one `keeping_cursor`).

CLI next.

![doks](yaks-9c3e/doks.png "Doks as a tree by directory: directory rows (blue), documents under them, opens on the first document (scratch farm copy, own release binary, tui --headless 130x30)")

![doks](yaks-9c3e/doks.svg "The Doks tree frame as SVG")

![doks_collapsed](yaks-9c3e/doks_collapsed.png "Doks: Space on a directory row collapses it, with its hidden-row count")

![sheds_lone](yaks-9c3e/sheds_lone.png "Sheds as Group(actor, Tree), F on lone (the default): each shed's yaks as a tree, ancestors dimmed; sheds with no yak hide")

![sheds_lone](yaks-9c3e/sheds_lone.svg "Sheds lone as SVG")

![sheds_remaining](yaks-9c3e/sheds_remaining.png "Sheds after F: family remaining brings each yak's open descendants along, dimmed (yaks-c2db, yaks-60ad, yaks-0fa8 under yaks-9c3e/cdcb)")

![sheds_remaining](yaks-9c3e/sheds_remaining.svg "Sheds remaining as SVG")

[cli](yaks-9c3e/cli.txt "CLI on a scratch farm: list --tree --family remaining|lone, --group tags (multi-valued), --kind dok --tree, --group actor, --tree --json")

![doks_design_collapsed](yaks-9c3e/doks_design_collapsed.png "Doks: k onto design/, Space collapses it (design/ ▶ 11); the earlier doks_collapsed.png shows a document row selected, no collapse")

[doks_collapsed](yaks-9c3e/doks_collapsed.txt "Text frame of the collapse: design/ ▶ 11")

#### 2026-12-02T18:51:48Z

*arrange-1*

Decision: `family` moves into `Lens` (the view's default); the UI cache keeps only a per-view override, and the family in effect is `Lens::family_in_effect(override)`.

Rejected: leaving it only in the cache (what [yaks-41de](/yaks/yaks/41/yaks-41de.md) did). Sheds needs a default of lone and the Doks a default of all, which a single global default cannot give. A saved view now stores `family` too, and an old file reads as remaining.

#### 2026-12-02T18:51:49Z

*arrange-1*

Decision: one generic tree, `lens::Forest` + `lens::forest(nodes)` + `lens::tree(items, pool, ...)`, over any item: a yak hangs under its `parent:`, anything else under its directory (`Up::Dir`, a directory a node of its own). The TUI's `tree::tree_of` and the CLI's `--tree` are both thin adapters over it. It replaces `tree::build_with`, `best_match`, `family_descendants` and `flatten`.

Rejected: a second, documents-only tree builder next to the yak one. That is the per-view helper Joel asked to remove, and it would keep two copies of family scope and best-descendant ordering.

#### 2026-12-02T18:51:50Z

*arrange-1*

Decision: `Arrange::Group(GroupBy, Inner)` with `Inner::{Flat, Tree}`, and `GroupBy::{Needs, Actor, Field(key)}`. `Field` reads `Subject::values` (multi-valued; none is `(none)`, last). The header provider: `GroupBy::header` gives the value plus a count, Needs gives its label, and Actor's header is the `Item::Shed` row (the shed summary), with the sheds in attention order. Arrangement names: `group:<key>[/tree]`.

Rejected: `Group(GroupBy, Box<Arrange>)` from the design sketch. A group inside a group has no user and would cost `Copy` and allocation for nothing. Also rejected: actors as an index field. The sheds scan already has the actors, and `--group actor` reads note authors directly; indexing actors is left to `log --by`.

#### 2026-12-02T18:51:51Z

*arrange-1*

Decision: Sheds is `Scope::Sheds` + `Group(actor, Tree)` with family lone, its scope being every yak (the view's spec lists all four statuses, so the drawer's status chips narrow it). A shed with no yak under the scope and filter hides. A shed whose name matches the search stays, as before. Siblings sort shaving first, then newest change first (`Sort { status_first, ..Modified }`). This keeps the old "claimed first" order without the hand-written `Shed::rows` order.

Rejected:

- Keeping each shed's yaks in `Shed::rows` order. That needs a per-group comparator outside the lens.
- Listing a shed with no yaks in this farm. The claim says empty sheds hide. `sheds_tab::tests::a_yak_the_farm_lacks_is_not_listed` and `tab_count_is_sheds_wanting_a_look` are updated to that rule.

#### 2026-12-02T18:51:52Z

*arrange-1*

Decision: a directory in a tree of documents is a row, `tree::Item::Dir(&'static str)` (`Loc::Dir`, `Key::farm(path)`, collapse key `dir:<path>`, `RowKind::Doc`). Directory paths are interned (`lens::intern`), as group header labels are. Enter opens the existing directory view, and `y` copies the path. Directory rows are never counted. A view opens on its first yak or document, past headers and directories. The Doks' `h`/`l`/Space/`F` are bound for `RowKind::Doc`, so the keymap tests that pinned "`h`/`l` do nothing on a dok row" now pin `TreeLeft`/`TreeRight`.

Rejected:

- An owned `String` in `Item`. `Item` is `Copy` and every row builder relies on that.
- Rendering directories as decoration outside the rows. Cursor, collapse and mouse hit-testing all index rows (the same reason as the Inbox header decision in yaks-41de).

#### 2026-12-02T18:51:53Z

*arrange-1*

Decision: one cursor keeper, `App::keeping_cursor(change)`. It finds the row by its key, under the same group header if the row is listed in several groups, else anywhere, else that group's header, else clamped. The sheds snapshot swap, the doks entry swap and `reload_preserving_selection` all use it, replacing their three separate restores.

Rejected: keeping the per-tab restores. They were the duplication the claim asks to remove.

#### 2026-12-02T18:51:54Z

*arrange-1*

Decision: CLI `--tree`, `--family` and `--group` live in one `ArrangeFlags` set, flattened into `list` and `search` only. `--family` without `--tree` is an error, and `--due` refuses them. `inbox` and `sheds` stay as they are, not thin wrappers: `inbox` has `--audience` and its replied marks, and `sheds` prints a liveness table with counts of idle sheds. `list --group needs` and `list --group actor` give the grouped views through the lens. `--json` keeps every key and adds `depth`, `parent` and `context` (tree) and `group`; a directory row is `{kind: dir, path}`.

Rejected: rewriting `inbox` and `sheds` over the group. Their extra output would need options of its own in the lens, and the claim left this to judgement.

#### 2026-12-02T18:52:01Z

*arrange-1*

Correction: the first Decision note's link should read [yaks-41de](/yaks/yaks/41/yaks-41de.md).

#### 2026-12-02T18:57:46Z

*arrange-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-02T18:58:17Z

*arrange-1*

Done: the gate `yaks verify yaks-9c3e` passed (the farm's verify command, `cargo test -p yaks`, the only package in the workspace), and `cargo fmt --check` is clean.

- **Library** (`src/lens.rs`): one tree for yaks and documents (`Forest`, `forest`, `tree`); `Arrange::Group(GroupBy, Inner)` with `Needs`, `Actor` and `Field(key)`, a document under each of its values; a header provider per key; `Lens.family`, with the families a lens offers (lone and all on documents).
- **TUI**: the Doks is a tree by directory (`Item::Dir` rows: collapse, Enter opens the directory view, `y` copies the path). The Sheds is `Group(actor, Tree)`: `F` works there, lone by default, and a shed with no yak hides. One row builder (`view_rows`), one count, one cursor keeper.
- **Deleted**: `tree::build_with`, `best_match`, `family_descendants`, `flatten`, `build` (tests use a local helper), `Row::shed`, `Row::shed_yak`, `App::shed_rows_under`, its `by_id`/focus rule and the cursor restore in `apply_sheds_snapshot`, `App::doks_rows`/`doks_rows_under`, the cursor restore in `set_doks_entries`, `arrange_name`. `FilterSpec::matches` is now test-only.
- **CLI**: `--tree`, `--family` and `--group` on `list` and `search` (`ArrangeFlags`, through `lens::tree`/`lens::group`); `--json` adds `depth`, `parent`, `context` and `group`.
- **Tests**: `lens::tests` (document tree, family on yaks and documents, best descendant, multi-valued group, arrangement names), `doks_tab::tests::{the_doks_are_a_tree_by_directory, a_directory_row_collapses_and_enter_opens_the_directory_view, family_on_the_doks_cycles_lone_and_all}`, `sheds_tab::tests::f_cycles_the_family_of_each_sheds_yaks`, `views_store` round-trip of group and family, `tests/cli.rs` `list_tree_family` and `list_group_tags`.
- **Snapshots**: changed `doks_tab_list`, `doks_tab_dok`; new `sheds_tab_family_remaining`, `cli__list_tree_remaining`, `cli__list_tree_lone_hairy`, `cli__list_group_tags`, `cli__list_group_tags_json`. Docshots refreshed: `tui-doks*` (5), `tui-sheds*` (3), plus `tui-inbox`, `tui-status-below-tabs`, `tui-yak-peek`, `session-0.svg` and `session.txt`, which were already stale.
- **Lines outside tests**: +779 net. `lens.rs` +485, `main.rs` +326 (the CLI arrangement), `viewmodel.rs` +118, `doks_tab.rs` +43, `tree.rs` -171, `sheds_tab.rs` -62, the rest +40. Not net red; see the final report.

#### 2026-12-02T18:58:19Z

*arrange-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJCJO5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-02T18:58:19Z

*arrange-1 · kind: change*

The Doks is a tree by directory and the Sheds groups yaks by actor with F family scope; list and search take --tree, --family lone|remaining|all and --group <field>

#### 2026-12-02T20:51:13Z

*nav-design · kind: landed · commit: 8fc771d751a0903d4c37629b813c086ee765e4db · source: 0dbacf4b7eec3bc492a68c2233c5f2fea16cb901 · branch: main*

landed: [8fc771d7](https://github.com/joelgwebber/yaks/commit/8fc771d751a0903d4c37629b813c086ee765e4db) yaks-9c3e: lens arrangements: one tree for yaks and documents, Doks as a tree by directory, Sheds as Group(actor, Tree) with F, generic --group; list/search --tree --family --group

#### 2026-12-02T21:00:03Z

*sched-1*

Yakherd check (nav-design): landed as `8fc771d7`. The cherry-pick conflicted in `viewmodel.rs` (`put_cursor_on` / `expand_around` from [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md), next to the old open-row code this commit deletes). I kept `tabs-1`'s side. The `follow_tabs`, `sheds_tab` and `doks_tab` tests pass with both changes.

On a copy of the real farm:

- `list --tree --family remaining --parent-of yaks-cdcb` prints the family tree with the parent as `(context)`.
- `list --group tags` puts a yak under each of its tags.
- The Doks tab is a tree by directory, and Sheds on `F` remaining nests each yak's open family, dimmed.

Full gate: 1866 passed, 0 failed; fmt clean. Pushed to Joel's local `main` and installed.

Noticed: release doks sort as text (`v0.0.10` before `v0.0.2`). The key comparator wants a natural (numeric-aware) order; that goes in the next batch.
