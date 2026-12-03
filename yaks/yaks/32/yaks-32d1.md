---
id: yaks-32d1
title: / in a list highlights matches instead of hiding rows; n/N step through matching rows
status: shorn
type: feature
priority: 3
created: '2026-12-01T17:55:05Z'
parent: yaks-cdcb
tags:
- tui
---

Joel, 2026-12-01 (answer on [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md)): while the query is set, the list hides every non-matching row. There is no way to see the whole view again with the pane still open. The workaround is to star the yak and `Esc` out.

## Proposal (nav-design)

- **Highlight by default.** `/` in a list keeps every row and highlights the matches, the way the pane highlights text matches. In a tree, the ancestors of matches stay as they are.
- **One stepping rule across list and pane.** `n`/`N` move to the next or previous matching row, and open it if the pane is open. In the pane, `n` past the last match already continues into the next matching yak, so the two become one rule.
- **Narrowing becomes an explicit toggle.** One key narrows the list to matches only, today's behaviour. That keeps "show only matches" for large views such as All and for `s` (widening, which narrows and switches to a tree). The chip shows which mode is on, and tab counts show the number of matches in either mode.
- **The query is still one thing.** It stays global across views and part of a location. Only its effect on the list changes.

This changes [tui-model](/doks/design/tui-model.md) §4 ("every tab's list applies the query"). Record it in the [navigation design](/doks/design/navigation.md) when decided.

#### 2026-12-02T21:16:28Z

*sched-1 · kind: ask · needs: human*

asked: needs human

Ready to build once you've confirmed two choices (yakherd `nav-design`). The proposal in the description stands: `/` highlights matching rows instead of hiding the others, `n`/`N` step through matching rows (opening each if the pane is open), and the query stays global and part of a location.

1. **The narrow toggle key.** Free lowercase keys in lists are `b`, `e`, `t`, `x` and `z` (`s` is taken by widening). Lean: **`z`**, which reads as "zoom to matches" and matches vim's folding (`zM`). It toggles between highlight and narrow, and the chip shows `/"widget" · narrowed` when narrowed.
2. **Which mode `/` starts in.** Lean: **highlight everywhere**, with All's huge list as the one exception: highlight there would mean scrolling 1000 rows to find a match. Alternatively, highlight everywhere with no exception, and `z` is one key away on All.

If you're happy with both leans, "leans" is enough.

#### 2026-12-03T00:10:31Z

*sched-1 · kind: answer · needs: agent*

Yup, that SGTM. I hadn't considered the "narrow" idea, but it seems worthwhile.

#### 2026-12-03T00:39:21Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-03T00:39:22Z

*sched-1 · kind: pickup*

picked up

Joel agreed both leans (z narrows; highlight by default everywhere but All). Building it in batch 5, worker hl-1 (nav-design).

#### 2026-12-03T00:39:22Z

*sched-1*

Claim (yakherd `nav-design`), batch 5. Owner: worker `hl-1` (claude-opus-5-5: it changes what the query does in every view, and touches the row builder, the tree's ghost logic and stepping), base `5e48975c`.

Decided (Joel, 2026-12-03):

- `/` highlights matching rows instead of hiding the others, in every view but All. All starts narrowed.
- `z` toggles between highlight and narrow. The chip shows `/"widget" · narrowed` when narrowed.
- `n`/`N` in a list step through matching rows, opening each if the pane is open. In the pane, stepping past the last match continues to the next matching row by the same rule.
- `s` (widen) narrows, as today, since a widened All is a search result.
- The query stays global and part of a location (`Location` gains the mode). Tab counts show the number of matches in either mode.

Scope: the query's effect in `view_rows`/the lens builder (narrow is today's path; highlight keeps rows and marks matches); one "matches the query" mark per row (`tree::Row` gains a flag, drawn by `tui/row.rs` as a highlight style); stepping in `handlers.rs`/`detail_nav.rs`; keymap (`z` in lists; check `BINDINGS` and the case rule); the chip in `render.rs`; history; `docs/tui.md` §Search & filter; the `?` group.

Then record the decision in the [navigation design](/doks/design/navigation.md) §4. That is mine, the yakherd's: write a `Decision:` note on this yak and I'll edit the dok.

Out of scope: views storage and the CLI (worker `views-1` on [yaks-c2db](/yaks/yaks/c2/yaks-c2db.md)); row columns beyond the highlight style.

Evidence:

- tests: highlight keeps every row and marks matches; `z` narrows and back; All starts narrowed; `n` steps across rows and into the pane; the mode survives `o`/`i`; counts;
- frames: Hairy with a highlighted query, the same after `z`, and All (attach);
- gate and fmt.

#### 2026-12-03T00:39:52Z

*hl-1*

Started: Thu Dec  3 00:39:47 UTC 2026. Farm file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/32/yaks-32d1.md`. Top-level: `/Users/joel/src/yaks/.delta/worktrees/q9vcxgnyat8g/yaks`. Base commit `5e48975c44cb57f235061af61bb123b08e6959d2`.

![hl-hairy](yaks-32d1/hl-hairy.png "Hairy with /tui: every row kept, matching titles black-on-yellow (cursor row bold); chip /\"tui\" · 602 in All")

![hl-hairy](yaks-32d1/hl-hairy.svg "SVG of the Hairy highlight frame")

![hl-narrowed](yaks-32d1/hl-narrowed.png "Same after z: only matches (ghost ancestors dimmed), chip /\"tui\" · narrowed, notification")

![hl-narrowed](yaks-32d1/hl-narrowed.svg "SVG of the narrowed frame")

![hl-all](yaks-32d1/hl-all.png "Tab to All with /tui: starts narrowed (only matches, no highlight), chip says narrowed")

![hl-all](yaks-32d1/hl-all.svg "SVG of the All frame")

#### 2026-12-03T01:10:32Z

*hl-1*

Progress: implemented and the TUI tests pass (777). Frames attached (Hairy highlighted, the same after `z`, All). Full gate (`yaks verify`) running.

Shape: `App::view_rows(v, filter, narrow)` is still the one row builder. Narrowed, it passes the query into the scope (today's path). Highlighted, it builds without the query and marks each non-ghost, non-header row that `App::matches_query` accepts (`tree::Row::matched`, carried through `memo::CachedRow`). Counts always build narrowed, so a tab shows the matches in either mode. `App.narrowed` holds the live mode, reset by `set_view` to `starts_narrowed(v)` (All). `Location.narrowed` restores it on `o`/`i`, and `RowsKey` keys the caches on it.

#### 2026-12-03T01:10:33Z

*hl-1*

Decision: the mode is per view switch, not global. `set_view` resets it to the view's default (All narrowed, the rest highlight), so `z` on Hairy does not follow you to Shaving, and `Esc` (clear query) resets it too. Rejected: a global sticky mode, because Tab-ing into All would then highlight among 600 rows, or carry All's narrowing to Hairy, which is the opposite of what the decision asked for. Rejected: a per-view remembered mode, which adds state for no asked-for gain. Inside one view the mode is part of the location, so `o`/`i` bring it back.

#### 2026-12-03T01:10:34Z

*hl-1*

Decision: the highlight style is the row's title black on yellow and bold (the pane's own text-match colours, `palette::list_match`). Only the title, not the whole row, so key/meta/tag colours still read. Under the cursor the band resets fg/bg, but bold stays, so the cursor's match still shows. Narrowed, no row is highlighted (every row is a match). Rejected: a gutter mark (the gutter already carries `●` marked and `*` blocked), and whole-row reverse video (it clashes with the cursor band).

#### 2026-12-03T01:10:34Z

*hl-1*

Decision: while you type a `/` (highlight mode) the cursor jumps to the next matching row (`App::seek_match`, wrapping), and `z` into narrow does the same, so the cursor is never left on a row you cannot tell from the rest. Narrowed typing just clamps, as before. Rejected: leaving the cursor where it was, because with every row kept, Enter on a non-match after `/x` would surprise.

#### 2026-12-03T01:10:35Z

*hl-1*

Decision: in the yak pane, `n`/`N` with no pane find (no register) but a list query step the query's matching rows and show each (the claim: "opening each if the pane is open"). With a register, the pane keeps stepping its own text matches first, then the next row whose yak matches the register (unchanged), both through one `App::step_row`. Rejected: making the pane's `n` use the list query always, because it would break the register's in-yak stepping (yaks-c215). In the text viewer `n`/`N` still wrap inside the dok, unchanged.

#### 2026-12-03T01:10:37Z

*hl-1*

Decision: `z` is `search.narrow` in the Find group, a List binding only (lowercase looks, no write), in both families (plain `z`). The overrides test that used `z` as a free key now uses `x`. Rejected: binding it in the pane too, because the pane cannot see the list, and `}`/`{` already dim views.

#### 2026-12-03T01:16:03Z

*hl-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-03T01:16:20Z

*hl-1*

Done: `yaks verify yaks-32d1` PASS (`cargo test --workspace`, exit 0; the bin's suite 1558 passed, 0 failed). `cargo fmt --check` is clean.

- `/` now highlights the matching rows' titles and keeps every row, in every view but All. All starts narrowed, and so does `s` (widen).
- `z` toggles highlight and narrow; the chip reads `/"tui" · narrowed`.
- `n`/`N` in the list step through matching rows. In the yak pane with no find of its own they show each matching yak, through the same `App::step_row` the register's cross-yak step uses.
- The mode is in `Location` (`o`/`i`). Tab counts are the matches in either mode.

Tests are new in `tui::tests::highlight` (8). Older tests that read narrowed rows now press `z` or set narrowed. Snapshots changed only where expected: the `?` popup and help gain `z`, and a search-commit frame now keeps its row.

Docs: `docs/tui.md` (Search & filter, the list key table, the query chip, the families table, Pinned, following links), `README.md`, and the `yaks` skill's query line.

For the yakherd's dok edit of the [navigation design](/doks/design/navigation.md) §4: the Decision notes above (per-view mode, the highlight style, the cursor seeks a match, the pane's `n`, the `z` binding).

#### 2026-12-03T01:16:20Z

*hl-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJQBXJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T01:16:20Z

*hl-1 · kind: change*

TUI: / highlights matching rows instead of hiding the rest (All starts narrowed); z narrows to the matches and back; n/N step through matching rows, into the pane

#### 2026-12-03T01:39:41Z

*nav-design · kind: landed · commit: 1755a1b50fcc49f92dd311435e450e4d611c7efa · source: fba7454a1b6dc7ff19e1fdea6292d37cb2ff0ee4 · branch: main*

landed: [1755a1b5](https://github.com/joelgwebber/yaks/commit/1755a1b50fcc49f92dd311435e450e4d611c7efa) yaks-32d1: / highlights matching rows (All narrows), z toggles narrow, n/N step through matches

#### 2026-12-03T01:40:24Z

*sched-1*

Yakherd check (nav-design): landed as `1755a1b5` with no conflicts. I looked at `hl-hairy.png`: `/tui` on Hairy keeps the whole tree, with matching titles in bold on yellow and the tab counts showing matches. The decisions are recorded here: the mode resets per view switch, only the title is highlighted, the cursor seeks the next match while you type, and pane `n`/`N` steps rows when no pane find is set. fmt is clean; the full gate runs with [yaks-c2db](/yaks/yaks/c2/yaks-c2db.md).

#### 2026-12-03T02:37:27Z

*sched-1*

Joel tested it (2026-12-03): 'works a charm'. Pushed to origin in `ca51198b`.
