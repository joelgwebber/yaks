---
id: yaks-fe9b
title: 'TUI: one row type, one pane shell, one field renderer and tag style; mixed All list'
status: shorn
type: feature
priority: 2
created: '2026-11-27T02:38:25Z'
parent: yaks-7e32
depends_on:
- yaks-8fb0
- yaks-362d
tags:
- tui
---

Section 10 of [the design](/doks/design/one-document-model.md#10-tui): one row type keyed by link destination (replacing the Yak/Doc splits in `Item`, `RowKind`, `RowKey`, `Star`, `PaneAt`, `DocKind`), one pane shell, one field-row renderer (`detail::build_at` vs `frontmatter_rows`), one tag style. The All list mixes every kind by modified time ([yaks-7183](/yaks/yaks/71/yaks-7183.md)) and Recent merges into it ([yaks-7350](/yaks/yaks/73/yaks-7350.md), decided 2026-11-27); the remaining view rules settle in [yaks-6905](/yaks/yaks/69/yaks-6905.md).

#### 2026-11-30T04:23:54Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T04:23:57Z

*herd-unify*

Claim, first slice (yakherd `herd-unify`). Owner: worker `onerow-1` (claude-opus-5-5: a cross-cutting TUI refactor), base `6f71fda4`.

Scope ([design section 10](/doks/design/one-document-model.md#10-tui), [tui-model](/doks/design/tui-model.md), [files-directories-archives](/doks/design/files-directories-archives.md)):

- **One row identity.** Replace the Yak/Doc splits in `tree::Item`, `RowKind`, `history::RowKey`, `actions::Star`, `PaneAt` and `handlers::DocKind` with one subject keyed by its link destination (`links::dest`), plus the kind from `src/kinds.rs` ([yaks-362d](/yaks/yaks/36/yaks-362d.md)). Keys that belong to one kind stay bound to that kind (`keymap` `Binding::kind`), but the row and history machinery is one path.
- **One pane shell and one field renderer.** A header the kind supplies, the body, then notes when the kind has them; `detail::build_at`'s field rows and `handlers::frontmatter_rows` become one renderer (tags already share `model::tags_display`).
- **Recent merges into All** ([yaks-7350](/yaks/yaks/73/yaks-7350.md), decided by Joel 2026-11-27, overriding tui-model decisions 3 and 7): one All view, no 50-row cap, newest first. Sort it by yak `updated:` for now and doks after yaks as today; mixing every kind by modified time ([yaks-7183](/yaks/yaks/71/yaks-7183.md)) is the next slice, after the index is wired (worker `index-2`).
- **[yaks-59be](/yaks/yaks/59/yaks-59be.md):** drop the fourth state of the remaining/lone/all cycle.

Out of scope: [yaks-6905](/yaks/yaks/69/yaks-6905.md) and [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md) (open design questions for Joel), the index, CLI. Note the design rule in AGENTS.md: keys live in `keymap.rs` `BINDINGS`; docs and in-app help change in the same commit.

Evidence: insta snapshots (update only where the change is intended, and say which), a headless frame of All with yaks and doks, a dok open in the pane and a yak open in the pane (attach PNGs); `o`/`i` history across a yak and a dok; the docshots (`cargo test -p yaks docshots -- --ignored`) still render. Gate, fmt. Judge: the yakherd, by the frames.

#### 2026-11-30T04:24:35Z

*onerow-1*

Started Mon Nov 30 04:24:35 UTC 2026. Farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-fe9b.md. Checkout: /Users/joel/src/yaks/.delta/worktrees/3xy77adz1dwf/yaks, base 6f71fda4.

#### 2026-11-30T04:47:08Z

*onerow-1*

Plan for the slice (onerow-1):

- **Views:** Recent merges into All (pinned, in Recent's place, no cap, yaks by `updated:` then doks); a saved `recent` entry reconciles to All. `F` cycles lone → remaining → all, the default kept as no override (`~remaining`), no fourth state.
- **One row identity:** `tree::Key` (a farm document's `links::dest`, a yak being its id; a shed its name) replaces `history::RowKey`; `PaneAt` becomes one struct keyed by it; `actions::Star` goes (`resolve_star` returns the row `Item`); `Item::doc_kind()` gives the `kinds.rs` kind; `DocKind`'s Dok/Source/File become one farm-file case carrying `kinds::of_path`.
- **One field renderer:** `handlers::frontmatter_rows` moves to `detail` and also draws a yak's unmodeled fields.
- **One pane shell:** a fixed header row the kind supplies, for a yak and a document alike, replacing the yak's `Task:` row and its scrolled-only pinned header.

#### 2026-11-30T05:09:43Z

*onerow-1*

Checkpoint: code done, `cargo test --workspace` green (1449 unit tests pass). Still to do: new tests for the family cycle and the row key, the docs and help pass, frames, docshots.

Snapshots updated, all intended (each diff read):

- tab strip: `🕒 Recent (n)` becomes `🧺 All (n)`, its count now including dead yaks and doks (most frames, `cli__headless_session` too);
- yak pane: the `Task: <id>` row and the blank under it become the shell's header row (`🦬 t0  task  p3  <title>`), one row shorter;
- every viewer header (dok, attachment, commit, image, shed): drawn by the same `pane_header` on the band (a column of padding moves);
- `detail_find_overlay`: the pinned header's `───` rule is gone;
- `view_picker_overlay`: no Recent row; All pinned in its place;
- `source:` lines in 4 picker snapshots now say `src/tui/tests.rs` (insta rewrote stale metadata, no content change).

![all](yaks-fe9b/all.png "All (pinned, where Recent was): yaks newest-updated first, then doks; no cap")

![yak-pane](yaks-fe9b/yak-pane.png "A yak in the pane: the shell's header row, then field rows (unmodeled fields through the shared field renderer)")

![dok-pane](yaks-fe9b/dok-pane.png "A dok in the pane: the same header row and field rows as the yak")

![history-back](yaks-fe9b/history-back.png "o from the dok, then o again: back on the yak's row in All (notifications: ← All · doks/design/one-row.md, ← All · yak-c9c4)")

[session](yaks-fe9b/session.txt "headless session text: All, yak pane, dok pane, o o, i i across them")

#### 2026-11-30T05:17:30Z

*onerow-1*

Decision: one row identity is `tree::Key { Dest(links::dest) | Shed(name) }`, carried by the existing `tree::Item` (`Item::key()`, `Item::doc_kind()` from `kinds.rs`). `RowKind` stays, because keys bind by it, but it is now derived from the registry kind (lifecycle means yak keys), not from the variant.

Rejected:

- collapsing `Item` into one struct: its variants hold borrowed data the list renders per kind (yak columns, doc columns, shed tree), and that is the next slice with the mixed All;
- keying a shed by a fake destination (`shed:<name>`): a shed is no farm document, and a fake destination would leak into stars and links.

#### 2026-11-30T05:17:30Z

*onerow-1*

Decision: `history::PaneAt` is one struct keyed by `tree::Key` (line, scroll, from, under, folds), restored through `place_of_dest` for every non-yak destination. `history::RowKey` and `actions::Star` are gone: a star resolves to the row `Item` itself, and `App::key_exists` is the one "still there" test (moved vs gone).

Rejected: keeping `PaneAt::Yak/Doc/Shed` with a shared key field, because then the three restore arms stay three.

#### 2026-11-30T05:17:31Z

*onerow-1*

Decision: one pane shell is `render::pane_shell` + `PaneHeader`: a fixed header row the kind supplies, at every scroll, for a yak, text file, image, directory, commit and shed. It replaces the yak's `Task: <id>` row and the pinned-only-when-scrolled header plus rule ([yaks-66a3](/yaks/yaks/66/yaks-66a3.md)), so the yak viewport rule is the viewer's (page less one header row) and `Viewport::pinned` is gone.

Rejected: keeping the pin-when-scrolled header. It is a second header that exists only for yaks, with its own scroll arithmetic.

This changes what [yaks-66a3](/yaks/yaks/66/yaks-66a3.md) settled; the judge may disagree.

#### 2026-11-30T05:17:32Z

*onerow-1*

Decision: one field renderer is `detail::field_rows(&Fields)`, used for a dok's, a session's or a source's frontmatter and for a yak's unmodeled fields ("Other fields:"), which now read `key:  value` like a dok's instead of raw YAML lines. A yak's modeled fields (Title, Status, ...) keep their own rows, because they carry links, edit targets and relative dates that plain frontmatter has none of.

`DocKind`'s Dok, Source and File cases become `DocKind::Farm(kinds::of_path(...))`.

Rejected: rendering a yak's built-in fields through `field_rows`, because it would lose the edit targets (`E` on a row) and the dep/parent links.

#### 2026-11-30T05:17:32Z

*onerow-1*

Decision ([yaks-7350](/yaks/yaks/73/yaks-7350.md)): All takes Recent's place: pinned, 4th tab, no cap, yaks by `updated:` desc then doks (the mixed sort is the next slice, [yaks-7183](/yaks/yaks/71/yaks-7183.md)). A saved views file naming `recent` reconciles to All in that place, keeping its rename and pin; there is no separate Recent view and no `RECENT_LIMIT`.

Rejected: keeping Recent as an alias view, which would be two views with one list.

#### 2026-11-30T05:17:33Z

*onerow-1*

Decision ([yaks-59be](/yaks/yaks/59/yaks-59be.md)): `F` cycles lone → remaining → all from the scope in effect. Landing on the default clears the override (shown `~remaining`), so there is no separate `auto` state beside `remaining`.

Rejected: storing an explicit `remaining`, which would bring back two indistinguishable states.

#### 2026-11-30T05:21:06Z

*onerow-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-30T05:33:50Z

*onerow-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-30T05:33:51Z

*onerow-1*

Slice 1 done (onerow-1); [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md) stays open for the next slices.

Shape:

- **One row identity:** `tree::Key` (a farm document's `links::dest`, a yak's id; a shed's name) via `Item::key()`, with `Item::doc_kind()` from `kinds.rs` deciding `RowKind`. `history::RowKey` and `actions::Star` are gone, and `PaneAt` is one struct keyed by `Key`. `DocKind`'s Dok, Source and File cases become `Farm(kinds::of_path)`.
- **One pane shell:** `render::pane_shell` + `PaneHeader`, a fixed header row per kind for a yak, text file, image, directory, commit and shed. It replaces the yak's `Task:` row and the scrolled-only pinned header; `Viewport::pinned` is gone.
- **One field renderer:** `detail::field_rows` draws dok, source and session frontmatter and a yak's unmodeled fields.
- **[yaks-7350](/yaks/yaks/73/yaks-7350.md):** All replaces Recent (pinned, 4th, no cap); a saved `recent` reconciles to All.
- **[yaks-59be](/yaks/yaks/59/yaks-59be.md):** `F` cycles lone, remaining and all, with the default kept as no override (`~remaining`).

Evidence:

- the frames attached here (All, yak pane, dok pane, `o`/`o` back across a dok and a yak) and the headless session text;
- tests `every_row_is_keyed_by_its_link_destination`, `o_and_i_cross_a_yak_and_a_dok_in_the_all_list`, `f_cycles_three_scopes_with_the_default_as_no_override` and `a_saved_recent_view_becomes_all_in_its_place`;
- the snapshot changes listed in the checkpoint note;
- docshots re-rendered (15 pass);
- `cargo test --workspace` and `cargo fmt --check` green, and `yaks verify` PASS.

Docs: `docs/tui.md` (views, the pane shell, the `F` cycle, the scrolled header, the history notification example) and the `F` help line in `keymap.rs`.

#### 2026-11-30T05:34:49Z

*herd-unify · kind: landed · commit: d37633cab2fe0bcd1510567f37c9696866c8b0d7 · source: 0aa6d72759bf8133c5d6e7d2b05944d4e0e9b31e · branch: main*

landed: [d37633ca](https://github.com/joelgwebber/yaks/commit/d37633cab2fe0bcd1510567f37c9696866c8b0d7) [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md): one row identity keyed by link destination, one pane shell and field renderer; All replaces Recent ([yaks-7350](/yaks/yaks/73/yaks-7350.md)); F cycles three scopes ([yaks-59be](/yaks/yaks/59/yaks-59be.md))

![all](yaks-fe9b/all.png "Yakherd check: All (pinned, 4th tab) on a copy of the real farm")

![yak](yaks-fe9b/yak.png "Yakherd check: a yak scrolled, with the one fixed header row")

#### 2026-11-30T05:40:26Z

*herd-unify*

Slice 1 landed as `d37633ca` (herd-unify). Coordinator check with its own build: full gate 1741 passed / 0 failed, fmt clean; on a copy of the real farm All is the pinned 4th tab with 987 rows, and a scrolled yak keeps its one header row (frames attached).

On decision 3 (one fixed header row replacing [yaks-66a3](/yaks/yaks/66/yaks-66a3.md)'s pinned summary that appeared on scroll): accepted. It is the same information, always in the same place, which is what the pane shell is for.

Noticed, not caused by this slice: the All tab's 🧺 icon and the dead-yak glyph draw as missing-glyph boxes in the SVG/PNG renderer (toque's embedded font); a real terminal draws them. Filed separately.

Next slice: the All list mixes every kind by modified time ([yaks-7183](/yaks/yaks/71/yaks-7183.md)), after index-2 lands `--sort modified`.

#### 2026-11-30T06:37:44Z

*herd-unify*

Claim, second slice (yakherd `herd-unify`). Owner: worker `mixall-1` (claude-sonnet-5-5), base `f31857f1`.

Scope:

- **[yaks-7183](/yaks/yaks/71/yaks-7183.md):** the All list mixes every kind, newest first, by the index's modified time (`src/index/`, `Index::modified` or the lookup index-2 added; `list --sort modified` is the CLI twin, use the same source of truth). Yaks no longer come first and doks after. Fallback when the index can't open: today's order (yak `updated:` then doks), silently.
- **TUI `/` through the index:** the query narrows candidates through the index as `search` does (`src/query.rs`, `index/lookup.rs`), with the same "narrow only, evaluate yourself" rule, so as-you-type stays fast on a big farm. Measure on a `scripts/gen-farm.py` 10k farm: keystroke-to-frame before and after.
- The TUI must not block on a cold index build at startup: build or refresh it off the UI thread (the existing background scan pattern, as the Sheds scan does) and redraw when it arrives; until then All uses the fallback order.

Out of scope: [yaks-6905](/yaks/yaks/69/yaks-6905.md), [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md) (design questions for Joel), the CLI.

Evidence: a headless frame of All on a copy of the real farm with doks and yaks interleaved by time (attach); a test that All's order matches `yaks list --sort modified --kind all` (or the equivalent) on a scratch farm; the 10k timings; snapshots updated only where intended. Gate, fmt. Judge: the yakherd, by the frame.

![mixall-all](yaks-fe9b/mixall-all.png "All on a copy of the real farm (988 rows): the dok 'One document model' sits between yaks, ordered by the index's modified time")

[mixall-all-frame](yaks-fe9b/mixall-all-frame.txt)

#### 2026-11-30T07:52:29Z

*mixall-1*

Started 2026-11-30T06:38Z (mixall-1). Farm file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-fe9b.md`. Checkout: `/Users/joel/src/yaks/.delta/worktrees/m34h5z64kc3v/yaks`, base `f31857f1`.

Slice 2 shape ([yaks-7183](/yaks/yaks/71/yaks-7183.md) and the `/` through the index):

- New `src/tui/indexed.rs`: `IndexTab` on `App`, `request_index_refresh` (a thread calling `index::lookup::refreshed`), `settle_index` (collected on the event loop tick, and blocking in headless `settle`), `modified_at`, `index_skips`, `matches_query`.
- All (`flat_rows`) sorts every kind by `modified_at` once an index has answered; before that, and when it cannot be used, today's order (yaks by `updated:`, then doks), silently.
- Every view's query now goes through `App::matches_query` (index narrows, `tree::query_matches` decides): `query_keeps`, `tree::build_with`, working set, doks, sheds count.

Decision: the index is a field of `App` that is *out on the refresh thread* while it refreshes, so nothing narrows during a refresh (stale index can never hide a file) but the last times still order All. Rejected: sharing the index behind a mutex (a reader would wait on a multi-second build) and reopening it per keystroke (open is cheap, but it would read the cache dir on the UI thread).

Decision: the refresh is requested from `reload_doks`, which every reload path already calls, so one hook covers edits, the watcher and `r`. Rejected: a separate hook in each reload path.

Decision: a path the index has not seen sorts as newest (`i64::MAX`) and is never skipped by `/`. Rejected: oldest (a file you just created would sink).

Decision: `App::with_farm` turns indexing on only outside `cfg(test)`; a test that wants it sets `app.index.scan` and `app.index.dir`. Rejected: indexing in every test (writes the user's cache).

Decision: `matches_query` keeps the answers for the latest query (per path, keyed by `data_gen`). A frame asks each row's question once per tab count plus once for the rows; without this the Sheds count alone cost 150 ms per frame at 10k.

Found while measuring: `busy_sheds_count` bypassed the shared rule and called `self.task(id)` (a linear scan) per touched yak. It now goes through `matches_query` with an id map.

#### 2026-11-30T07:56:34Z

*mixall-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-30T07:56:46Z

*mixall-1*

Timings, slice 2 (release build, `scripts/gen-farm.py` 10k yaks plus 300 doks, All view, 200x60 frame, keystroke = `handle_key` + full draw; a throwaway bench, removed):

| typing `/parser` | before (base `f31857f1`) | after (index on) |
|---|---|---|
| each keystroke after `/` | 190-280 ms | 75-90 ms for the first letters, 19 ms once the index has narrowed to nothing |
| `/zzzq` (no candidates) | 230-250 ms | 16 ms |
| `/parser filter` (second word) | 270-300 ms | 15-17 ms |
| first frame of All | 37 ms | 45 ms |
| index refresh on the thread | n/a | cold 0.22-0.87 s, warm 0.12 s |

Where the time went: the index alone saved about 50 ms of ~230; the rest was the tab counts re-asking the query of every yak for every tab, per frame (48k `query_matches` calls per keystroke), and the Sheds count's per-yak linear `task(id)`. `matches_query` now keeps the latest query's answers per path and the sheds count uses an id map; with both off `YAKS_NO_INDEX`-style (no index) the cost is 28-75 ms, so the cache is most of the win and the index the rest on selective queries.

`first_frame_of_a_big_farm_is_prompt` (ignored bench, 10k): 344 ms, within its bound.

#### 2026-11-30T07:57:32Z

*herd-unify · kind: landed · commit: ee96dfa006d3e75b200b252cb1cfd4411ecbd846 · source: f6510a28c66ebf2d20f8cd9c1064dd7de4d96123 · branch: main*

landed: [ee96dfa0](https://github.com/joelgwebber/yaks/commit/ee96dfa006d3e75b200b252cb1cfd4411ecbd846) [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md): All mixes every kind newest first by the index's modified time; / narrows through the index; the index is built off the UI thread ([yaks-7183](/yaks/yaks/71/yaks-7183.md))

#### 2026-11-30T08:06:02Z

*herd-unify*

Slice 2 landed as `ee96dfa0` (herd-unify), with [yaks-7183](/yaks/yaks/71/yaks-7183.md). Coordinator check with its own build: full gate 1754 passed / 0 failed, fmt clean, no cache dirs written. On a fresh clone of the real farm with an index, All (988 rows) puts the first dok ("One document model") at row 24 between yaks, then "Farm layout and links" at 43; with `YAKS_NO_INDEX=1` the old order (doks from row 866) as designed. Installed. ([yaks-7183](/yaks/yaks/71/yaks-7183.md)'s change line was mangled by shell backticks; re-recorded.)

Left on this yak: nothing from the design's section 10 except what waits on Joel ([yaks-6905](/yaks/yaks/69/yaks-6905.md) view rules, [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md) tab switching in detail mode). It stays open for those.

#### 2026-12-01T16:52:05Z

*sched-1*

Closing (nav-design, 2026-12-01), confirming Joel's read. What design section 10 asked for is landed: one row identity, one pane shell, one field renderer, and All mixing every kind ([d37633ca](https://github.com/joelgwebber/yaks/commit/d37633cab2fe0bcd1510567f37c9696866c8b0d7), [ee96dfa0](https://github.com/joelgwebber/yaks/commit/ee96dfa006d3e75b200b252cb1cfd4411ecbd846)). The open questions it waited on, [yaks-6905](/yaks/yaks/69/yaks-6905.md) and [yaks-abdc](/yaks/yaks/ab/yaks-abdc.md), now sit under [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md).

Left over, and filed there: rows still have four TUI renderers and five CLI formats ([yaks-60ad](/yaks/yaks/60/yaks-60ad.md)), and `tree::Item` keeps its per-kind variants (onerow-1's decision). See the [navigation design](/doks/design/navigation.md).

#### 2026-12-01T16:52:06Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T16:52:06Z

*sched-1 · kind: change · section: none*

No user-facing change.
