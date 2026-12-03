---
id: yaks-cdcb
title: Unified yak/dok navigation display, search, filtering, ordering.
status: shorn
type: feature
priority: 3
created: '2026-12-01T12:37:20Z'
tags:
- tui
- cli
---

As we shave this family, let's be sure to:
- carefully consider any changes to the CLI to ensure it has the same affordances as in the TUI,
- ensure the CLI/TUI code is sharing the same implementations,
- if any of those implementations are slow/gross/hacky, either fix them as we go, or file follow-up yaks,
- ensure we're updating doks (and docs) as we go to reflect any changes we make to the CLI/TUI, and
- look out for opportunities to generally share/simplify existing code, as we harmonize behaviors across contexts.

On updates to README, docs, et al: Let's capture everything we identify in [yaks-8697](/yaks/yaks/86/yaks-8697.md).

And while it's not something we should dive into for this arc, I've captured the idea of global in-repo file search in [yaks-a131](/yaks/yaks/a1/yaks-a131.md), for us to consider as we work on this design.

#### 2026-12-01T13:15:21Z

*sched-1 · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-01T16:28:52Z

*nav-design*

Design pass started (nav-design): surveying the family, the related open yaks across the farm, and the current TUI/CLI code for views, ordering, filtering, family scope, search and row rendering. Output will be a design dok under `doks/design/` linked from here, with the asks on the yaks they concern.

#### 2026-12-01T16:52:28Z

*sched-1*

Design pass done (nav-design): the [navigation design](/doks/design/navigation.md).

In one line: a list is a **lens** with four parts: scope, arrangement (flat, tree or grouped), sort, and family scope. The CLI and the TUI evaluate it in one place, and every built-in view is a named lens.

Changes to the family:

- **Filed** [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md): the TUI's parent facet is a no-op, and its counts disagree with its rows.
- **Filed** [yaks-977b](/yaks/yaks/97/yaks-977b.md): `--ready`/`--tangled` ignore status, and `next`, `tangled` and `inbox` drop `--status` without saying so.
- **Filed** [yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md): the lens, the view table, and one comparator per sort key.
- **Moved in** [yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md), [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md) (starred → pinned), [yaks-d794](/yaks/yaks/d7/yaks-d794.md) (`path --all`, still broken) and [yaks-7ed9](/yaks/yaks/7e/yaks-7ed9.md) (one display key for places).
- **Sheared** [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md).
- **Picked up** [yaks-6905](/yaks/yaks/69/yaks-6905.md) and [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md): both answers are recorded in the dok.

Considered and left where they are: [yaks-c43b](/yaks/yaks/c4/yaks-c43b.md) (dirty marker, a row badge in section 5), [yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md) (where saved views live), [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md), [yaks-b7f4](/yaks/yaks/b7/yaks-b7f4.md), [yaks-07bd](/yaks/yaks/07/yaks-07bd.md) and [yaks-a131](/yaks/yaks/a1/yaks-a131.md).

#### 2026-12-01T16:52:33Z

*sched-1 · kind: ask · needs: human*

asked: needs human

Questions on the [navigation design](/doks/design/navigation.md). Each has my lean; "leans" is a fine answer to any of them.

1. **The lens as the core.** Arrangement (flat, tree or grouped) is chosen separately from sort. In a tree, each subtree is ordered by its best descendant. Lean: yes. That also settles [yaks-728e](/yaks/yaks/72/yaks-728e.md)'s "should layout be part of the sort choice?" with a no.
2. **Document trees by directory.** Doks, sessions and sources nest under their directories. Directories are rows, and opening one shows the existing directory view. Lean: yes, and the Doks tab becomes a tree by default.
3. **Widening search.** A key from any list jumps to All, keeps the query, and arranges the results as a tree. Clicking the chip's `N in All` does the same. Lean: `s` (free in lists today).
4. **Starred → Pinned** ([yaks-a14b](/yaks/yaks/a1/yaks-a14b.md)). Lean: rename the view and the help text, keep `*` as the key, and show a ⭐/📌 marker in the pane header ([yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md)).
5. **Due with regrows** ([yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md)). Lean: shorn recurring yaks appear in Due at their next occurrence, dimmed, mixed in by date, and `list --due` matches.
6. **Display keys for documents** ([yaks-60ad](/yaks/yaks/60/yaks-60ad.md)). The key goes first for every kind. A source drops its date-and-hash prefix. Long keys are cut in the middle with `…`. Key width is fixed per view. Lean: yes.
7. **Named views in the CLI** (`yaks list --view <name>`). This means views move from the TUI's config dir to per-user state ([yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md)). Lean: yes, but after the lens lands.
8. **Order of work** (dok section 8): bugs first, then the pane navigator, then the lens, then trees and search, then rows, then the picker, then the property editor. Lean: start bugs and the pane navigator now, in parallel, since none of them wait on these answers.

#### 2026-12-01T17:13:54Z

*sched-1 · kind: answer · needs: agent*

1. If there's a coherent way to decide which tree nodes to show, for any search ordering, then that's groovy.
2. Great, SGTM.
3. That SGTM. See my comment below about making view-search more consistent as well.
4. Agreed. We'd just want to shift that consistently to 📌, right?
5. I dig it. The dimming affordance is perfect for situations like this.
6. Yeah, I think that's the best solution. We should leave room, at least in the code, to ensure we can choose to expand this column easily later if we like.
7. In this approach, would we also end up giving the CLI a mechanism for creating and editing saved views? More below.
8. All SGTM -- let's start knocking out bugs, and aim for parallel work as much as possible.

On named views in the CLI: In [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md), we had discussed the idea of allowing agents to "communicate" with the TUI in order to show things to the user (eg, here's the yak I was talking about; this view captures the yaks we just completed; etc). As it stands, agents often emit yak/dok links into the chat context, that their UIs can't actually open. Perhaps this would be a first step towards a bit more useful back and forth with the user. This is a complex design space -- why don't we file a yak for it to come back to later, after the lens lands?

I was also thinking (perhaps for another yak) that it would be useful to stop filtering rows out *entirely* for the per-view `/` search. I often find myself wanting to back out to see the full view, even while I'm keeping the detail open, and there's no good way to do that (I usually end up starring one so I can `esc` out to get back to the full view). But now that we support search continuation across yak details, might we also deal with view-search rendering with just highlighting? Then we could have a similar next/prev affordance that's consistent with search across multiple details.

#### 2026-12-01T17:48:18Z

*sched-1*

Joel's answers to the ask (from chat, 2026-12-01), recorded by nav-design:

- **Q1 (the lens):** yes, especially if it lets us drop redundant code.
- **Q3 (widening key):** `s`.
- **Q2 and Q4–Q8:** not answered yet.

Follow-ups, now in the [navigation design](/doks/design/navigation.md):

- **Family on doks:** there is no invented status. Family scope asks whether a node is *finished*, and only a lifecycle kind (a yak) can be. A tree of documents only, therefore, offers lone and all. Archive works like dead: it is a scope exclusion.
- **What Sheds generalizes to:** `Group(field, inner)` over any index field, multi-valued included: grouping by tag, type, herd, kind or priority, plus `--group` in the CLI. Sheds adds only a header provider for the group row. Note authors become an index field.
- **[yaks-4d69](/yaks/yaks/4d/yaks-4d69.md):** deferred to the top level. It depends on [yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md), with a design constraint recorded so narrowing stays cheap later.

#### 2026-12-01T17:55:20Z

*sched-1 · kind: pickup*

picked up

Answers read (all eight, 2026-12-01T17:13); folding them into the navigation design and starting the bug work.

#### 2026-12-01T17:55:20Z

*sched-1*

Correction (nav-design): the note above says Q2 and Q4–Q8 were unanswered. That is wrong: Joel answered all eight in the 17:13 answer note, and I missed it. Decisions, as now recorded in the [navigation design](/doks/design/navigation.md):

1. **Lens: yes.** The nodes a tree shows never depend on the sort: matches, plus ancestors (dimmed), plus whatever the family scope adds. The sort only orders siblings. Now stated in §2.
2. **Document trees by directory: yes.**
3. **`s` widens.** View search consistency is filed as [yaks-32d1](/yaks/yaks/32/yaks-32d1.md): highlight matches instead of hiding rows, `n`/`N` across rows, and narrowing as a toggle.
4. **Pinned, 📌 everywhere:** the tab, row badge, pane header, help and docs. Goes in [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md) and [yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md).
5. **Due shows upcoming regrows, dimmed** ([yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md)).
6. **Display keys as proposed.** The key-column width is a parameter, so it can be widened later.
7. **Named views in the CLI: yes**, including creating and editing them (`yaks view list|show|save|rm`, §7). Showing a view to the user in a running TUI is filed as [yaks-5ac3](/yaks/yaks/5a/yaks-5ac3.md), under [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md), after the lens.
8. **Order as proposed.** Start with the bugs, in parallel where possible.

#### 2026-12-01T18:01:15Z

*sched-1*

Batch 1 (yakherd `nav-design`), base `0b333b9b`, all on claude-sonnet-5-5 (mid tier: each is one outcome with a file and symbol scope):

- `cli-1` → [yaks-977b](/yaks/yaks/97/yaks-977b.md), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAItPZ5IBxBCA0aLJyrhJPreUvVwLftHG`
- `scope-1` → [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAItRD5IBxBCA0aLJyrhJPreUvVwLftHG`
- `nfind-1` → [yaks-8a9d](/yaks/yaks/8a/yaks-8a9d.md), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAItS45IBxBCA0aLJyrhJPreUvVwLftHG`
- `click-1` → [yaks-4d40](/yaks/yaks/4d/yaks-4d40.md), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAItXK5IBxBCA0aLJyrhJPreUvVwLftHG`
- [yaks-d794](/yaks/yaks/d7/yaks-d794.md): the yakherd, directly.

Held for later: [yaks-76ce](/yaks/yaks/76/yaks-76ce.md) (edtui fork; needs a fork commit plus a `Cargo.lock` bump) and [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md) (touches `switch_tab`, next to `scope-1`'s files). Both go in batch 2, together with the lens ([yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md)) once `scope-1` lands.

#### 2026-12-01T19:42:43Z

*sched-1*

Batch 1 landed on `main` (`0b333b9b..d56ab979`) and installed with `cargo install --path .` (nav-design):

| Yak | Worker (model) | Landed |
|---|---|---|
| [yaks-d794](/yaks/yaks/d7/yaks-d794.md) | yakherd | `cef8cf25` |
| [yaks-977b](/yaks/yaks/97/yaks-977b.md) | `cli-1` (claude-sonnet-5-5) | `f2403fc6` |
| [yaks-4d40](/yaks/yaks/4d/yaks-4d40.md) | `click-1` (claude-sonnet-5-5) | `43789b78` |
| [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md) | `scope-1` (claude-sonnet-5-5) | `1860690c` |
| [yaks-8a9d](/yaks/yaks/8a/yaks-8a9d.md) | `nfind-1` (claude-sonnet-5-5) | `d56ab979` |

Gate on the combined tree: `cargo test --workspace`, 1819 passed and 0 failed; `cargo fmt --check` clean. I checked each change against its frame or with my own build (notes on each yak). No rework was needed.

Worker friction:

- The gate takes 15–20 minutes with four builds on one machine and hits the 15-minute foreground cap, so it has to run in the background.
- toque's headless scripts have no mouse action (filed as [yaks-2e3d](/yaks/yaks/2e/yaks-2e3d.md)).
- `</dev/null` together with a `--note -` heredoc empties the note.

#### 2026-12-01T20:00:36Z

*sched-1*

Batch 2 (yakherd `nav-design`), base `d56ab979`:

- `lens-1` → [yaks-41de](/yaks/yaks/41/yaks-41de.md), lens core (claude-opus-5-5: the shared core later phases build on), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAIvrjJIBxBCA0aLJyrhJPreUvVwLftHG`
- `pick-2` → [yaks-1b9e](/yaks/yaks/1b/yaks-1b9e.md), `#` over attachments, directories and sheds (claude-sonnet-5-5), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAIvsq5IBxBCA0aLJyrhJPreUvVwLftHG`
- `name-1` → [yaks-7ed9](/yaks/yaks/7e/yaks-7ed9.md), one display name for places (claude-sonnet-5-5), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAIvujZIBxBCA0aLJyrhJPreUvVwLftHG`
- `edtui-1` → [yaks-76ce](/yaks/yaks/76/yaks-76ce.md), in a local edtui clone, unpublished (claude-sonnet-5-5), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAIvxqZIBxBCA0aLJyrhJPreUvVwLftHG`

[yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md) is split into phases [yaks-41de](/yaks/yaks/41/yaks-41de.md) (core), [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md) (arrangements: document trees, Sheds as a group, CLI `--tree`/`--family`/`--group`) and [yaks-c2db](/yaks/yaks/c2/yaks-c2db.md) (named views in the CLI). [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md), [yaks-728e](/yaks/yaks/72/yaks-728e.md) and [yaks-60ad](/yaks/yaks/60/yaks-60ad.md) depend on phase B, and [yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md) on phase A.

Waiting for batch 3, because they touch `switch_tab`, the views or the find code that `lens-1` owns: [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md), [yaks-32d1](/yaks/yaks/32/yaks-32d1.md), [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md) and [yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md).

#### 2026-12-02T15:36:09Z

*sched-1*

Batch 2 landed on `main` (`d56ab979..70973bbc`) and installed (nav-design):

| Yak | Worker (model) | Landed |
|---|---|---|
| [yaks-7ed9](/yaks/yaks/7e/yaks-7ed9.md) | `name-1` (claude-sonnet-5-5) | `d1a1f6b8` |
| [yaks-1b9e](/yaks/yaks/1b/yaks-1b9e.md) | `pick-2` (claude-sonnet-5-5) | `562708ba` |
| [yaks-76ce](/yaks/yaks/76/yaks-76ce.md) | `edtui-1` (claude-sonnet-5-5); fork published with Joel's OK | `d410c0fb` |
| [yaks-41de](/yaks/yaks/41/yaks-41de.md) | `lens-1` (claude-opus-5-5) | `70973bbc` |

Gate on the combined tree: `cargo test --workspace`, 1847 passed and 0 failed; `cargo fmt --check` clean. The 6 compiler warnings predate the arc (same at `v0.0.43`).

`lens-1` died once to a network outage, before it had written any code, and resumed from its plan note in the same thread.

Lines in `src/` since `v0.0.43`, outside tests and `lens.rs`: +1987/−1042. The view-key branches went from 26 to 1. The large deletions are expected in [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md), when Sheds and Doks move onto the shared tree.

Joel's local test is next, then a release when he says so.

#### 2026-12-02T17:11:46Z

*sched-1*

Batch 3 (yakherd `nav-design`), base `477857b8` (Joel's `origin/main`, which adds his `yaks-eafd` test fix to batches 1 and 2):

- `arrange-1` → [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md), phase B: document trees, Sheds as `Group(actor, Tree)`, CLI `--tree`/`--family`/`--group` (claude-opus-5-5: it reshapes the shared row builders). Thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJCJO5IBxBCA0aLJyrhJPreUvVwLftHG`.
- `tabs-1` → [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md): with the pane open, tab switching follows the subject (claude-sonnet-5-5). Thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJCLCpIBxBCA0aLJyrhJPreUvVwLftHG`.

Joel tested batches 1 and 2 locally (2026-12-02): "looking good". Clicks work in a real terminal, and the new `list` order is fine. The release waits.

[yaks-a14b](/yaks/yaks/a1/yaks-a14b.md) (Pinned) has an open ask: "pinned" already means a tabbed view and a commit-pinned link.

#### 2026-12-02T21:00:04Z

*sched-1*

Batch 3 landed on `main` (`477857b8..8fc771d7`, which also carries [yaks-06b1](/yaks/yaks/06/yaks-06b1.md)'s `mv` fix) and is installed. [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md) (`tabs-1`, sonnet) landed as `a7b397cc`; [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md) (`arrange-1`, opus) as `8fc771d7`. Full gate 1866 passed, 0 failed. Lines in batch 3 outside tests: +779 net (generic tree, group and CLI arrangement code). The old tree builder, the Sheds focus rule, cursor restore and the flat Doks path are deleted.

#### 2026-12-02T21:18:52Z

*sched-1*

Batches 1–3 pushed to `origin/main` (`477857b8..8fc771d7`) with Joel's go-ahead (2026-12-02: "love seeing these hierarchical views in the doks and sheds. The tab navigation is nice too").

Batch 4 (yakherd `nav-design`), base `21318005`. That is `8fc771d7` plus the yakherd's [yaks-c4a8](/yaks/yaks/c4/yaks-c4a8.md) natural key and title sort; it is unpushed and goes out with this batch's gate.

- `pin-1` → [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md) + [yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md): Starred becomes Pinned (📌), and the pane header shows the marker (claude-sonnet-5-5). Thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJLjZpIBxBCA0aLJyrhJPreUvVwLftHG`.
- `widen-1` → [yaks-728e](/yaks/yaks/72/yaks-728e.md): `s` widens a search to All as a tree (claude-sonnet-5-5). Thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJLoBJIBxBCA0aLJyrhJPreUvVwLftHG`.
- `rows-1` → [yaks-60ad](/yaks/yaks/60/yaks-60ad.md): one row renderer for every kind, in the CLI and the TUI (claude-opus-5-5: shared rendering and truncation judgement). Thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJLriZIBxBCA0aLJyrhJPreUvVwLftHG`.
- `due-1` → [yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md): Due shows upcoming regrows, dimmed (claude-sonnet-5-5). Thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJLvnpIBxBCA0aLJyrhJPreUvVwLftHG`.

Asked Joel: [yaks-32d1](/yaks/yaks/32/yaks-32d1.md) (highlight instead of hide: which key narrows, and the default mode).

Left after this batch:

- [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md): source hierarchy and a directory summary pane.
- [yaks-c2db](/yaks/yaks/c2/yaks-c2db.md): named views in the CLI.
- [yaks-befd](/yaks/yaks/be/yaks-befd.md): the property editor.
- [yaks-6905](/yaks/yaks/69/yaks-6905.md): the decision record, shearable once [yaks-32d1](/yaks/yaks/32/yaks-32d1.md) lands.
- [yaks-2e3d](/yaks/yaks/2e/yaks-2e3d.md): toque mouse actions.

#### 2026-12-03T00:13:16Z

*sched-1*

Batch 4 landed on Joel's local `main` (`8fc771d7..5e48975c`, not yet on origin) and installed: [yaks-c4a8](/yaks/yaks/c4/yaks-c4a8.md) natural sort (yakherd), [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md)+[yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md) Pinned (`pin-1`), [yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md) Due regrows (`due-1`), [yaks-728e](/yaks/yaks/72/yaks-728e.md) widening (`widen-1`), [yaks-60ad](/yaks/yaks/60/yaks-60ad.md) one row (`rows-1`, opus). Gate 1886 passed, 0 failed. Landing `rows-1` took a fix-up commit (`5e48975c`): my first conflict resolution committed markers into snapshots and SVGs and dropped the Pinned glyph and the regrow date. Both are restored, and the regrow date is now a shared row badge.

#### 2026-12-03T00:40:15Z

*sched-1*

Batch 4: Joel tested and approved it (2026-12-03). It is on his local `main` at `5e48975c`, not yet pushed to origin.

He on the red: "worth keeping an eye out for, but no need to do backflips to eliminate code."

Batch 5 (yakherd `nav-design`), base `5e48975c`:

- `hl-1` → [yaks-32d1](/yaks/yaks/32/yaks-32d1.md): highlight instead of hide, `z` narrows, `n`/`N` across rows (claude-opus-5-5). Thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJQBXJIBxBCA0aLJyrhJPreUvVwLftHG`.
- `views-1` → [yaks-c2db](/yaks/yaks/c2/yaks-c2db.md): the views store moves into the library; `yaks view list|show|save|rm` and `list --view` (claude-sonnet-5-5). Thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJQCp5IBxBCA0aLJyrhJPreUvVwLftHG`.

Docs follow-ups filed under [yaks-8697](/yaks/yaks/86/yaks-8697.md):

- [yaks-73ca](/yaks/yaks/73/yaks-73ca.md): one concept page for finding and arranging.
- [yaks-baaa](/yaks/yaks/ba/yaks-baaa.md): the vocabulary: view vs tab, three meanings of pinned, `yak.star` → `yak.pin`.

Left in this family after batch 5:

- [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md): source hierarchy and a directory summary pane. Judge whether it is still wanted.
- [yaks-befd](/yaks/yaks/be/yaks-befd.md): the property editor.
- [yaks-2e3d](/yaks/yaks/2e/yaks-2e3d.md): toque mouse actions.
- [yaks-6905](/yaks/yaks/69/yaks-6905.md): the decision record. Shear it with [yaks-32d1](/yaks/yaks/32/yaks-32d1.md).

#### 2026-12-03T02:37:27Z

*sched-1*

Batches 4 and 5 pushed to `origin/main` (`8fc771d7..ca51198b`), with Joel's go-ahead after testing both. Installed. Gate: 1905 passed, 0 failed.

#### 2026-12-03T02:41:09Z

*sched-1*

Remaining in this family (nav-design, 2026-12-03), after batches 1–5 were pushed:

- [yaks-9f3d](/yaks/yaks/9f/yaks-9f3d.md): the filter chip names every facet. Done by the yakherd as `7de4d7ad`; the gate is running.
- [yaks-2e3d](/yaks/yaks/2e/yaks-2e3d.md): toque headless mouse actions. Worker `mouse-1` (claude-sonnet-5-5), thread `ksQQBZrtk39kTSCys8m9fFvH2ZLOAJTHTpIBxBCA0aLJyrhJPreUvVwLftHG`. It is unpublished, and publishing toque's shared `main` needs Joel's OK.
- [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md): asked Joel about source grouping (lean: virtual month directories) and the directory summary pane (lean: defer).
- [yaks-befd](/yaks/yaks/be/yaks-befd.md): asked Joel whether the property editor becomes its own arc (lean: yes, which lets this one close).

[yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md) (the lens) is shorn.

#### 2026-12-03T17:33:23Z

*sched-1*

Joel, 2026-12-03: on the sources display, file it, no migration ([yaks-66af](/yaks/yaks/66/yaks-66af.md), back-burner). Build `yaks sync` catching up to a migrated farm ([yaks-07ff](/yaks/yaks/07/yaks-07ff.md)) now; then cut a release.

#### 2026-12-03T17:45:53Z

*sched-1*

Done (nav-design): every child is shorn. The arc delivered one lens (scope, arrangement, sort, family as data, built-in views as one table), one comparator per sort key with natural sort, shared yak/dok rows for the CLI and TUI, search that highlights (z narrows, s widens into All), Pinned, Due with regrows, named views from the CLI, headless mouse actions, schema 12 (sources by month) and sync catching up a migrated farm. Follow-ups outside the arc: [yaks-befd](/yaks/yaks/be/yaks-befd.md) (property editor, its own arc), [yaks-65ef](/yaks/yaks/65/yaks-65ef.md), [yaks-66af](/yaks/yaks/66/yaks-66af.md), and the docs restructure under [yaks-8697](/yaks/yaks/86/yaks-8697.md) ([yaks-73ca](/yaks/yaks/73/yaks-73ca.md), [yaks-baaa](/yaks/yaks/ba/yaks-baaa.md)).

#### 2026-12-03T17:45:54Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T17:45:54Z

*sched-1 · kind: change · section: none*

No user-facing change.
