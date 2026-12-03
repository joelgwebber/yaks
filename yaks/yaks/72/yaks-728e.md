---
id: yaks-728e
title: Global search affordance
status: shorn
type: feature
priority: 3
created: '2026-12-01T14:55:40Z'
parent: yaks-cdcb
depends_on:
- yaks-9c3e
tags:
- tui
- cli
---

I often fake this by searching/filtering on `All`, but this is a little hacky. Even if a global search/filter just _abuses_ the `All` view for rendering, it would be nice to be able to kick off a search from anywhere, that works across doks/yaks.

Worth noting: "searching" in the `All` view won't show you hierarchy, but that's often what you want from a global search, so that you can better understand the parent-chains of results (eg, this is important in cases where children's titles assume their parents for naming context). In these cases, I often end up going to the status view I suspect holds what I'm looking for, and search/filter there. But this is also annoying and error-prone.

Perhaps we should consider making flat/hierarchical part of the sorting options (in both TUI/CLI), so that presentation is just an output option (see also: [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md)). I suggest making it part of the sorting choice, simply because some sortings like "modified date" don't clearly work with hierarchy (or are at least confusing). But open to ideas on how we want to approach this.

#### 2026-12-01T15:08:55Z

*sched-1*

I just noticed we claimed in yaks-c7ba to have implemented the standard `/` as a global search. But that doesn't seem to be true in the current `main`. Might we have failed to commit that part?

#### 2026-12-01T16:52:26Z

*sched-1*

On the earlier question about [yaks-c7ba](/yaks/yaks/c7/yaks-c7ba.md) (nav-design, 2026-12-01): nothing was lost in a commit. `cd753ad8` is on `main`, and what it built is still there. `/` is one global *query* that every view applies and that persists across tabs, and the chip shows `N in All`. What it never did was show matches outside the current view's scope, or show them with their parents. The query is global, but the view you see it through is not.

The [navigation design](/doks/design/navigation.md#4-search-and-opening) proposes the missing piece: one key from any list widens to All, keeping the query, and arranges the results as a tree. Sort and arrangement are independent; a tree sorted by time puts the most recently active families first.

#### 2026-12-02T21:17:15Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-02T21:17:18Z

*sched-1*

Claim (yakherd `nav-design`), batch 4. Owner: worker `widen-1` (claude-sonnet-5-5), base `21318005`. Design: [navigation design](/doks/design/navigation.md) §4, "Widening to everything"; Joel chose `s`.

Scope:

- A new command (`view.widen` or similar) on `s` in lists, and in the pane if free there (check `BINDINGS`).
- With a query set, it jumps to All with the query kept and the arrangement set to Tree, so each match shows its parent chain (dimmed ancestors), mixing yaks and documents. It is one history jump, so `o` returns.
- With no query, it opens `/` first, then widens on Enter.
- Clicking the query chip's `N in All` does the same.
- The tree arrangement on All is a per-location override, not a change to the saved All view, so switching back to All by Tab shows it flat as before. Say how in a `Decision:`.
- Help line, the `?` popup group, and `docs/tui.md`.

Out of scope: the highlight-vs-narrow change ([yaks-32d1](/yaks/yaks/32/yaks-32d1.md), awaiting Joel; today's query narrows, so widening narrows too); row rendering (`rows-1`); the Pinned rename (`pin-1`); the lens and builders beyond what Tree-on-All needs (ask if you must change `view_rows`).

Evidence: tests (`s` with a query lands in All as a tree with the query kept; `o` returns; Tab back to All shows it flat); a frame of a widened search showing a child under its dimmed parent, a dok among them (attach); gate; fmt.

#### 2026-12-02T21:24:59Z

*widen-1*

Start (widen-1).

- `date -u`: Wed Dec  2 21:18:10 UTC 2026
- farm file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/72/yaks-728e.md`
- top-level: `/Users/joel/src/yaks/.delta/worktrees/jm05d75vspqz/yaks`
- base commit: `213180052fcdd176ef44bcb7785d0c6300d0451e`

Read the claim note and design §4. Nothing undecided so far; `s` is unbound in every context of `BINDINGS`.

#### 2026-12-02T21:59:21Z

*widen-1*

Decision: the Tree on All is `App.widened: Option<view::View>`, a copy of All with `Arrange::Tree` and family `lone`, read by `App::active_view`; `App.views` is never touched.

- `active_view()` returns it only while its key is the saved active view's key. `set_view` clears it, so `Tab`, the picker and a click on a tab all land on the saved flat All.
- A `history::Location` carries `widened: bool`; `restore` rebuilds it, so `o`/`i` return to the tree.
- Rejected: writing the Tree into the saved All view. `Tab` back would show a tree, and `persist_views` would save it.
- Rejected: a separate `arrange` override map like `family_scope`. It would persist across `Tab` (the opposite of the claim) and needs a second cache key.
- No change to `view_rows`: the memo key already holds the lens, so the override gets its own cache entries.

#### 2026-12-02T21:59:22Z

*widen-1*

Decision: widening starts at family `lone` (a match, its ancestors, nothing below).

- A search answers "where is this and what is above it". `remaining` or `all` would pull in every open descendant of a hit, which is the noise the Shaving and Hairy tabs already show.
- `F` still cycles it. `family_scope` is keyed by view key, so a user's `F` choice on All is kept across widenings.
- Rejected: the lens default `remaining`.

#### 2026-12-02T21:59:23Z

*widen-1*

Decision: `s` with no query is a flag on the search box (`SearchBox.widen`), and `Enter` calls `App::widen` once the query is non-empty.

- Esc cancels without widening, an empty Enter clears as before, and a plain `/` never widens.
- Rejected: a pending-widen field on `App`. It would outlive the overlay and need clearing on every exit path.
- Rejected: widening live on every keystroke. The jump would push one history entry per letter.

#### 2026-12-02T21:59:24Z

*widen-1*

Decision: `s` is bound in `List` (every row kind) and in `Detail`, one `Cmd::ViewWiden` ("view.widen"), group Find.

- `s` is free in every context of `BINDINGS`. It looks and moves, so it is lowercase; `writes` is false.
- Both families get it: it is not in `VIM_ONLY` or `STANDARD_ONLY`.
- Not bound in the viewers, image, directory and commit views: those close to the list first.
- With the pane focused, the pane stays open on its subject (same mechanism as `}`/`{`, now `moving_with_pane`); with the list focused, the cursor goes to the row it was on when the tree lists it, else the first match.

#### 2026-12-02T21:59:26Z

*widen-1*

Decision: the chip is two spans and the hit map has a `widen` rect, rather than the whole chip being one button.

- `query_chip` returns `(/"query", " · N in All ")`; `render_tabs` records the second part's rect in `HitMap::widen`, and `handle_mouse_inner` checks it after the tabs.
- Rejected: the whole chip clickable. A click on the query text suggests editing it, and `/` does that.

![widen](yaks-728e/widen.png "Widened search: /widening in Shaving, then s. All as a tree, the query kept: yaks-9c3e under its dimmed parent yaks-fe9e, a dok and a source among the yaks")

![widen](yaks-728e/widen.svg "Same frame as SVG")

[widen](yaks-728e/widen.txt "Text frame of the same run (last frame: the widened All)")

#### 2026-12-02T21:59:49Z

*widen-1*

Progress: the feature is in the tree and `yaks verify yaks-728e` (the gate) is running.

- Built: `Cmd::ViewWiden` on `s` (List and Detail), `App::widen`, `App.widened` (the per-location All tree), `Location.widened` for `o`/`i`, `SearchBox.widen` for the no-query case, `HitMap::widen` for the chip click.
- Tests (module `tui::tests::query`): `s` with a query lands in All as a tree with the query kept, `o` returns, `i` goes forward; Tab back to All is flat; `s` with no query opens `/` and widens on Enter, Esc does not; a click on `N in All`; `s` from the pane. All 14 pass, 765 tui tests pass.
- Snapshots changed by the new `view.widen` row: `keys_popup` and the help-overlay scroll offset (54 to 55; the test's content did not change).
- Docs: `docs/tui.md` (chip, key table, family table, Search & filter), `README.md`, the `yaks` skill's query bullet.

#### 2026-12-02T22:11:49Z

*widen-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-02T22:12:03Z

*widen-1*

Summary: `s` widens a search to All as a tree; `yaks verify yaks-728e` PASS (the yak's configured `cargo test -p yaks`, 2026-12-02 21:59 to 22:11 UTC).

- `s` (list and pane) and a click on `N in All`: one `App::jump` to All, query kept, Tree with family `lone`, parents dimmed, doks and sources among the yaks. With no query, `/` opens first and `Enter` widens.
- The tree is `App.widened`, not the saved All view: `Tab` to All is flat; `o`/`i` restore the tree through `Location.widened`.
- Help line (`view.widen`, group Find), `?` popup snapshot, `docs/tui.md`, `README.md` and the `yaks` skill's query bullet updated.
- Not done, by scope: highlight-vs-narrow ([yaks-32d1](/yaks/yaks/32/yaks-32d1.md)), so a widened search still narrows; no change to `view_rows`.

#### 2026-12-02T22:12:04Z

*widen-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJLoBJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-02T22:12:04Z

*widen-1 · kind: change*

Press s in a list to widen a search to everything: All with the query kept, as a tree with each match under its dimmed parents and the doks it matched among the yaks (o goes back; with no query it opens / first; clicking the chip's N in All does the same).

#### 2026-12-02T23:56:27Z

*nav-design · kind: landed · commit: 26b02832de570afabac704aed1f6de3aedad0c27 · source: a09da10c383ed7335715c421caf3731acb3086d2 · branch: main*

landed: [26b02832](https://github.com/joelgwebber/yaks/commit/26b02832de570afabac704aed1f6de3aedad0c27) yaks-728e: s widens a search to All as a tree (query kept, one jump; chip click too)

#### 2026-12-03T00:13:16Z

*sched-1*

Yakherd (nav-design): landed as `26b02832` (a `src/tui.rs` field-comment conflict with [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md), resolved to the Pinned wording). I looked at `widen.png`: `/widening`, then `s`, puts All as a tree, matches under dimmed parents, with doks and sources under their directories. The full batch-4 gate passed (1886).

#### 2026-12-03T00:40:10Z

*sched-1*

Joel tested on his machine (2026-12-03): approved. On the shared rows and the due date on shorn yaks: 'OMG, this looks so much better!' On widening: 'works beautifully'. The CLI output, Pinned, Due regrows and natural sort: LGTM.
