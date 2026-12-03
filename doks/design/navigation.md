---
type: topic
title: 'Navigation: one model for finding, arranging and showing farm documents'
created: '2026-12-01T16:50:38Z'
tags:
- tui
- cli
- design
description: 'How scope, arrangement (flat, tree, grouped), sort and family scope become one lens shared by the CLI and TUI, with views as named lenses; read before changing views, sorting, filtering, search, the # picker or row rendering'
---

# Navigation: one model for finding, arranging and showing farm documents

Status: proposal, 2026-12-01 (nav-design), for [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md). Builds on [tui-model](/doks/design/tui-model.md) (views, pane, history, query) and [one-document-model](/doks/design/one-document-model.md) §8 and §10 (one matcher, one row identity). Questions are asked on [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md).

## The finding in one paragraph

The farm's lists are built from four things: **which documents** (a scope), **how they are arranged** (flat, a tree, or grouped), **in what order** (a sort key), and **how much family comes along** (lone, remaining, all). Today each of those is decided in code, per view, and differently in the CLI and the TUI. The TUI hard-codes about 25 `view.key == ...` branches across 8 files; tree-or-flat is implied by whether a view has a sort; there are four row renderers in the TUI and five row formats in the CLI, none shared; the farm is ordered at least four different ways. Most of the open yaks in this family are symptoms of that. The proposal: make those four things data (a **lens**), evaluate them in one place that the CLI and the TUI both call, and make every built-in view a named lens.

## 1. What is wrong today

Surveyed on `main` at v0.0.43 (code read, CLI and headless TUI run).

### Bugs (filed as children)

- The TUI drawer's `parent` facet does nothing: nothing in `src/tui` reads `filter.parent`; the CLI's `--parent-of` works, through `filter::mask`, which the TUI bypasses.
- `list --ready` / `--tangled` return shorn and shaving yaks (725 shorn on this farm), though the help says "hairy only": `Rel::Ready`/`Rel::Tangled` do not check status, and only `next` sets it.
- `next`, `tangled` and `inbox` silently overwrite `--status`.
- Tab counts disagree with rows: rows use the live filter, counts the view's saved spec; the Doks count counts only doks and ignores the facets; All drops its doks when any facet changes while its count keeps them; `spec_eq` ignores herd, needs, where and path, so toggling those never marks the view modified and `Esc` does not revert them.
- `yaks path --all` prints the farm root ([yaks-d794](/yaks/yaks/d7/yaks-d794.md)).
- In-pane: click does nothing in the text viewer or the full-file editor ([yaks-4d40](/yaks/yaks/4d/yaks-4d40.md)); `n` puts the match on the top line and steps from the last match, not the cursor ([yaks-8a9d](/yaks/yaks/8a/yaks-8a9d.md)); the editor's `n` uses matches cached before an edit ([yaks-76ce](/yaks/yaks/76/yaks-76ce.md), in the edtui fork).
- Tab switching with the pane open replaces the subject with the new view's first row ([yaks-abdc](/yaks/yaks/ab/yaks-abdc.md)).

### Duplication behind them

| Concern | Copies today |
|---|---|
| Status scope ("not dead", the view's statuses) | `filter::NON_DEAD`/`admits_status`, the `eff` list in `tree::build_with`, `Rel::Live` |
| Family membership | `filter::descendant_ids` (CLI, reparent) and `tree::family_descendants` (TUI) |
| Tangled | `Rel::Tangled`, `filter::unresolved_deps`, the TUI's `blocked_ids` |
| Order | CLI status-then-id (twice in `farm.rs`); TUI roots priority-then-id, Shorn roots by modified (a hidden `eff == [Shorn]` branch); `cmp_child`; children by id in three more places; Due twice (`recur::due_rows`, the TUI's string `sort_key`); modified twice, with untimed files at opposite ends |
| Rows | TUI: yak `list_item`, doc `entry_row`, place row, `shed_item`, picker row. CLI: `fmt_row`, `fmt_plain_row`, `tangled`'s inline row, `render_mixed`, `print_dok_rows`. Tags are `[a,b]` in one, `#a #b` in the other; a doc is path-first in the CLI, title-first in the TUI |
| Keep a line in view | `Viewport::scroll_into_view`, copies in `dirview` and `commitview`, find setting `scroll` directly in three places, edtui's own |
| Sheds | its own focus rule, `by_id`, cursor restore and count, repeated again in `busy_sheds_count` |

### Missing affordances

- **No sort can be chosen in the TUI**: `SortField` has six keys, but only the built-ins and a hand-edited views file set one.
- **No tree in the CLI**, no family scope in the CLI, no tree of doks anywhere ([yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md)).
- **No global search with context** ([yaks-728e](/yaks/yaks/72/yaks-728e.md)): `/` filters the current view inside its status scope (as [yaks-c7ba](/yaks/yaks/c7/yaks-c7ba.md)'s design intended: the query is global, the view is not). Seeing matches across kinds means switching to All, which is flat, so the parent chain that names a child is lost. The chip's `14 in All` is the only hint, and it does nothing.
- **`#` lacks** attachments, places, sheds and code files ([yaks-1b9e](/yaks/yaks/1b/yaks-1b9e.md), [yaks-a131](/yaks/yaks/a1/yaks-a131.md)), any way to narrow by kind or status besides typing `kind:` ([yaks-4d69](/yaks/yaks/4d/yaks-4d69.md)), and recency in its ranking; it stops at 20 rows.
- **Due** shows nothing about recurring yaks that will regrow ([yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md)); neither does `list --due`.
- **CLI-only**: `--where`, `--path`, `--source`, `--run-on` have no drawer rows, and saved views drop `wheres` and `paths`.

## 2. The model: a lens

A lens is four parts, all data:

```rust
struct Lens {
    scope: Scope,        // kinds + FilterSpec (the one query tree) + the live query
    arrange: Arrange,    // Flat | Tree | Group(GroupBy, Box<Arrange>)
    sort: SortKey,       // Modified | Created | Priority | Due | Title | Key | Rank | Star
    family: FamilyScope, // Lone | Remaining | All; only a Tree reads it
}
```

- **Scope** is evaluated by one function, `filter::mask` (scope + content: status, parent-of, relations), for the CLI and the TUI alike. The TUI stops calling `spec.matches` + `admits_status` + its own `eff`. Status scope has one definition; `ready`/`tangled` imply `status: hairy` in the query tree, not in each command.
- **Arrange** is chosen independently of sort:
  - `Flat`: rows in sort order.
  - `Tree`: each document under its **parent**: a yak's `parent:`; a dok, session or source under its **directory** (`doks/design/`, `sessions/2026/12/`), directories being rows of their own that open as a listing (the directory view that already exists). This one rule gives [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md) its dok tree and makes a mixed All tree possible. Matches keep their ancestors, dimmed, as tree views do now.
  - `Group(by)`: one header row per group value, then the inner arrangement under it. Sheds is `Group(actor, Tree)`, Inbox `Group(needs, Flat)`. A group key is any field the index can answer per document, single- or multi-valued; a multi-valued key puts a document under each of its values (a yak touched by two actors appears under both, as Sheds does now). So the same mechanism gives grouping by tag, type, herd, kind or priority for free, in the TUI and as `--group <field>` in the CLI. One thing Sheds needs that grouping does not provide: the group header carries its own data (liveness, last write, checkpoint branch). That is a **header provider** per group key: by default the value and a count; for `actor`, today's shed summary. A group header is a row with a subject, so Enter opens the shed in the pane as now. Actors become an index field (note authors), which is also what `log --by` and `undo --by` need.
- **Sort in a tree** orders siblings by the key, and orders a subtree by its **best descendant** (newest modified, soonest due, highest priority). So "tree, newest first" means: the families with the latest activity on top, and within each the newest child first. Which nodes show never depends on the sort: a tree shows the matches, their ancestors (dimmed) and the descendants the family scope adds; the sort only orders siblings. That answers [yaks-728e](/yaks/yaks/72/yaks-728e.md)'s worry that modified time does not fit a hierarchy, without making layout a property of the sort.
- **Family** works on any tree, Sheds included (the [yaks-6905](/yaks/yaks/69/yaks-6905.md) answer), and on search results. It needs no `status:` on documents. Family scope asks one question of each node: is it **finished**? Only a kind with a lifecycle (`Cap::Lifecycle`, today yaks alone) can be finished (shorn or dead). Every other document is never finished, so on a tree that holds only documents, `remaining` and `all` mean the same thing, and the `F` cycle offers only lone and all. Lone means a match plus its ancestor directories; all means a match plus its whole subtree. Archived documents are a matter of scope, not family: like dead yaks, they are left out unless the scope asks for them (`--all`, an archived chip). No fake status is invented for doks.

### One comparator per key

`SortKey` gets one typed comparator in the library (`src/order.rs`, or beside `filter.rs`), used by `list --sort`, the TUI and `recur::due_rows`; ties always fall back to the key (yak id, or path). Untimed documents (uncommitted, unindexed) sort as newest in both. `cmp_child`'s shaving-then-hairy-then-shorn becomes the status tiebreak of the default tree order, written once.

## 3. Views are named lenses

Every built-in view becomes a row of one table (the [yaks-6905](/yaks/yaks/69/yaks-6905.md) proposal, with Joel's answers), read by one row builder and one counter, replacing the `v.key ==` branches.

| View | Scope | Arrange | Sort | Family default |
|---|---|---|---|---|
| Hairy / Shaving / Shorn | yaks, that status | Tree | status, priority, created (Shorn: modified) | remaining |
| All | every kind, every status | Flat (Tree on request) | modified | remaining |
| Pinned (today's Starred; 📌 everywhere: tab, row badge, pane header, help, docs) | the working set | Flat | star order (yaks, documents, places) | n/a |
| Inbox | yaks with `needs` | Group(needs: human, then agent) | modified | n/a |
| Due | open yaks with `due:`, plus shorn yaks with `every:` (their next occurrence) | Flat | next due, soonest first | n/a |
| Sheds | yaks each actor touched | Group(actor, Tree) | actor by attention, then modified | lone; sheds with no rows under the scope hide |
| Doks | doks, sessions, sources | Tree (by directory) | key | n/a |

A user view is a lens with a name, saved with all four parts (and every facet, `wheres` and `paths` included). The tab count is the row builder's count, from the same memoised rows, never a second dispatch.

## 4. Search and opening

Three affordances, three different jobs; they share the one matcher and the one scope evaluator.

- **`/` (the query) marks what you are looking at** ([yaks-32d1](/yaks/yaks/32/yaks-32d1.md), built 2026-12-03). Global across views, part of a location, cleared by `Esc`. Matching titles are highlighted and every row stays; `z` narrows to matches only and back; All starts narrowed (it is too big to scan), and so does a widened search. The mode resets to the view's default on a view switch, and history keeps it within a view. `n`/`N` step through matching rows, continuing from the pane's own text matches by the same rule. Tab counts are the matches in either mode.
- **Widening to everything** ([yaks-728e](/yaks/yaks/72/yaks-728e.md)): one key from any list (proposed: `s`, free in every list today, and a click on the query chip's `N in All`) switches to All with the query kept and the arrangement set to **Tree**, so each match shows its parent chain. That is the "global search abusing All" Joel described, with the hierarchy that All lacks today.
- **`#` jumps to one thing.** One picker over every addressable subject: yaks, doks, sources, sessions (today), plus attachments, directories, sheds and, with [yaks-a131](/yaks/yaks/a1/yaks-a131.md), code files from `git ls-files`. Ranking adds recency as the tiebreak. Narrowing ([yaks-4d69](/yaks/yaks/4d/yaks-4d69.md)): typed scopes (`kind:dok status:hairy tag:tui`) keep working, a path prefix (`doks/`, `sources/`, `src/`) narrows to that kind as it does for completion, and a chip line under the input shows the active narrowing and the scopes on offer, so it is discoverable from insert mode in both key families. Completion in editors and `D`/`R`/`B` use the same picker with a fixed kind. The last row reads `N more · Enter on this row: show all in All`, which is the widening above.

## 5. Rows: one column model, CLI and TUI

[yaks-60ad](/yaks/yaks/60/yaks-60ad.md). A row is the same columns for every kind, rendered by one function per surface from one column builder in the library:

```
<key>  <meta>  <title>  <tags>  <badges>
yaks-9033   p3 task     🐑 Poppy protocol core …        #poppy        ⭐
voyager-agent-first…    topic   Agent-first Voyager …   #design
```

- **Key first, for every kind**, in a key column whose width is fixed per view (a parameter of the column, not a constant, so a view or user setting can widen it later) (computed once from the view's whole source, clamped to about 24 cells), so it never jumps while scrolling a lazy tree.
- **A document's key is its display key**: in a tree, its file name without `.md`; flat, its path minus the kind's root (`design/voyager-agent-first`); a source drops its date-and-hash prefix (`personal-agent-protocol-draft-04-operations-text`). Too long, it is cut in the middle with `…` (`verna…overy`), not at the end. The same display key heads the pane ([yaks-7ed9](/yaks/yaks/7e/yaks-7ed9.md): one naming rule for places).
- **Meta**: a yak's priority, type and status glyph; a document's kind. Tags one style (`#a #b`) on both surfaces. Badges (needs, due, pinned, dirty from [yaks-c43b](/yaks/yaks/c4/yaks-c43b.md)) one ordered list.
- The CLI prints the same columns: unpadded when piped, fitted to the terminal on a tty. `--json` already shares its document shape.

## 6. The pane: one navigator

The pane bugs share a cause: the yak detail and the text viewer share `LineNav`, but every caller still chooses which one, and the dir and commit views copy the scroll rule.

- `App::page_nav_mut()` returns the navigator of whatever subject is showing; mouse, find, `n`/`N` and wheel call it once.
- `LineNav::click` (snap to a cursor stop; a second click follows) serves the detail and the viewer ([yaks-4d40](/yaks/yaks/4d/yaks-4d40.md)); `Overlay::Edit` routes clicks to edtui as the forms do.
- One keep-in-view rule with a margin (`Viewport::scroll_into_view(line, margin)`) for find, the dir and commit views; `n`/`N` step from the cursor ([yaks-8a9d](/yaks/yaks/8a/yaks-8a9d.md)). The editor gets the same rule in the edtui fork: recompute matches on each step, step from the cursor ([yaks-76ce](/yaks/yaks/76/yaks-76ce.md)). Sharing the search register with the editor is a later step.
- Tab switching with the pane open follows the subject ([yaks-abdc](/yaks/yaks/ab/yaks-abdc.md), option 1, agreed): `}`/`{` go to the next view holding it; views without it are dimmed.

## 7. The CLI's twins

The CLI gains what the lens gives it, through the same code:

- `--tree` and `--family lone|remaining|all` on `list` and `search` (and `--group needs|actor` if wanted; `inbox` and `sheds` are those).
- `--sort modified|created|priority|due|title|key` on every listing command (`list`, `search`, `next`, `tangled`, `inbox`, `log`), not only `modified`.
- `--kind` takes one vocabulary everywhere (`find --kind doks` today, `list --kind dok`): accept both, print singular.
- `list --due` lists upcoming regrows as Due does.
- A named view is usable from the CLI: `yaks list --view <name>` reads the same saved lens, and `yaks view list|show|save|rm` manages them (`save <name>` takes the same filter, `--sort`, `--tree`/`--group` and `--family` flags as `list`), so an agent can build a view for you. Showing one in a running TUI is a later step (filed after the lens). (Where the views file lives is [yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md).) This is also what [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md) (an agent showing you a search) would push.

## 8. Order of work

1. **Correctness, no new surface**: the bugs in section 1 (one scope evaluator for the TUI, status in `ready`/`tangled`, no silent `--status` overwrite, counts from rows, `spec_eq` from `PartialEq`, `path --all`). Each deletes a copy.
2. **The pane navigator**: [yaks-8a9d](/yaks/yaks/8a/yaks-8a9d.md), [yaks-4d40](/yaks/yaks/4d/yaks-4d40.md), then [yaks-76ce](/yaks/yaks/76/yaks-76ce.md) in the fork; [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md).
3. **The lens and one comparator**: `Lens` in the library, views as a table ([yaks-6905](/yaks/yaks/69/yaks-6905.md)), Sheds and Inbox as groupings, Due with regrows ([yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md)), the CLI's `--sort`/`--tree`/`--family`.
4. **Trees of documents** ([yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md)) and **widening search** ([yaks-728e](/yaks/yaks/72/yaks-728e.md)), which need 3.
5. **Rows** ([yaks-60ad](/yaks/yaks/60/yaks-60ad.md), [yaks-7ed9](/yaks/yaks/7e/yaks-7ed9.md)), easier once trees shorten document keys.
6. **The picker**: [yaks-1b9e](/yaks/yaks/1b/yaks-1b9e.md) (attachments, directories, sheds; doks, sources and sessions already landed). Narrowing ([yaks-4d69](/yaks/yaks/4d/yaks-4d69.md)) is deferred out of this arc (Joel, 2026-12-01), with one constraint so it stays cheap later: the picker's candidates are a lens **scope** (kinds plus the query), ranked by the shared matcher and drawn with the shared row (section 5). Narrowing is then chips that edit that scope, not a picker-only filter. Code files follow with [yaks-a131](/yaks/yaks/a1/yaks-a131.md).
7. **The property editor** ([yaks-befd](/yaks/yaks/be/yaks-befd.md)): editing rather than navigation, but it rests on the one field renderer; last.

Docs for each step go to [yaks-8697](/yaks/yaks/86/yaks-8697.md)'s restructure as they land.

## Rejected

- **Layout as part of the sort choice** (728e's suggestion): it doubles the sort list and still needs a rule for a tree sorted by time; "order subtrees by their best descendant" gives every key a tree meaning.
- **A separate Search view**: it would be All with a query; widening to All keeps one list.
- **Keeping per-view code with a shared helper** instead of a table: the branches exist because each view is code; a helper keeps them.
