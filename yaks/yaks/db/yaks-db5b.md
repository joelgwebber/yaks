---
id: yaks-db5b
title: 'Neighbour links: one farm listing on App, a hint without refused keys, links inside a neighbour''s documents'
status: shorn
type: task
priority: 3
created: '2026-12-22T02:55:04Z'
parent: yaks-50df
tags:
- tui
- links
verify: cargo test -p yaks
---

Left over from landing [yaks-38ed](/yaks/yaks/38/yaks-38ed.md) and [yaks-ad4c](/yaks/yaks/ad/yaks-ad4c.md), which ran in parallel:

- `App` has two handles on this machine's farms: `neighbor_farms` (a `OnceCell<Farms>`, loaded when a neighbour link is followed) and `farms_base` (an `Option<PathBuf>` test seam; completion lists the farms again on every picker open). Make it one: completion reads the same cached listing, and tests set the base once.
- On a neighbour's document the bottom hint still offers `E edit` and `O take out`, which refuse there; drop them from the hint for that view.
- Links written inside a neighbour's documents (`/doks/x.md`, a yak id of its own) are not followed from the pane; following them needs the openers to take the neighbour's roots. The TUI peek pane and a neighbour's images do not read locally either.

#### 2026-12-22T03:09:28Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-22T03:09:30Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `nbclean-1` (claude-sonnet-5-5), base `1e6e7c9a`.

Scope: the three items in the description.

- One handle on this machine's farms on `App`: completion (`src/tui/linkpick.rs`) reads the same cached listing following uses (`neighbor_farms`), and the test seam (`farms_base`) sets where that listing comes from, once.
- On a neighbour's document the bottom hint (`help_hint`, generated from `BINDINGS`) does not offer keys that refuse there (`E`, `M`, `O`); keep it generated, not hand-written.
- Links written inside a neighbour's document resolve against that neighbour (its farm root and code checkout) and open as neighbour views, so a dok in sightmap that links `/doks/x.md` or `sightmap-1d13` follows into sightmap, not this farm. Images and the TUI peek pane on a neighbour's document read from the neighbour too. If any of this turns out to need a wider change to the openers than the views carrying their `Foreign` (as [yaks-38ed](/yaks/yaks/38/yaks-38ed.md) did), do the first two items, land them, and `yaks ask` about the third with what it would take.
- Docs: `docs/tui.md`.

Out of scope: the CLI and `yaks inbox` (worker `xinbox-1`, `src/main.rs`, inbox code, `src/farms.rs` lookups only by reading).

Evidence: tests for each item; headless frames of a sightmap dok opened from a sightkick note (scratch clone, real sightmap read-only) with the hint bar, and of following a link inside it into sightmap, attached as SVG and looked at as PNG. Gate `cargo test -p yaks`, fmt. Judge: the yakherd.

#### 2026-12-22T03:13:05Z

*nbclean-1*

Start (worker `nbclean-1`).

- start: 2026-12-22T03:09:50Z
- farm file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/db/yaks-db5b.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/y7eame80fs27/yaks`

Plan, after reading the code:

- Item 1: one `MachineFarms` (listing plus test base) on `App`, replacing `neighbor_farms` and `farms_base`.
- Item 2: the viewer's bottom hint is hand-written in `render.rs`, not in `BINDINGS`; generate it from the table with custom hints for `E`, `M`, `O` that drop out on a neighbour's document.
- Item 3: a neighbour's document is rendered with the neighbour's yak ids, and links in it are turned into `Foreign` of the same repository (peek and images read the neighbour's root).

#### 2026-12-22T03:20:09Z

*nbclean-1*

Milestone: all three items implemented, unit tests for each pass (`cargo test -p yaks --bin yaks follow:: linkpick`).

- One listing: `follow::MachineFarms` on `App` (`farms`), read lazily once; completion (`linkpick::neighbor_rows`) and following (`neighbor_home`) both use it; `farms_base` and `neighbor_farms` are gone.
- Hint: the text viewer's bottom bar was hand-written text in `render.rs`; its bindings now carry hint labels and the bar is `help_hint` like the others. `E:edit` and `O:take out` are custom hints (`WRITES_HINT`, `TAKE_OUT_HINT`) that `hint_for` drops when the open document is another farm's (also the directory and commit views' `O`).
- Links inside a neighbour's document: laid out with the neighbour's yak ids (`MachineFarms::yak_ids`), `Foreign::of_local` turns a link in its own vocabulary into a `Foreign` of the same repository, `place_of` opens it, peek (`peek_foreign`) and inline pictures (`ImageSlot::root`) read from the neighbour.

Next: headless frames against the real sightmap farm (read only), docs (`docs/tui.md`, `docs/cli.md` done), gate.

Decision: one `MachineFarms` listing for the session, so completion no longer re-lists the farms at every picker open.

- Rejected: keeping completion's per-open listing (two truths about where the farms are; a hot path for a picker); a farm cloned while the TUI runs is found by the next session, which the docs say.

Decision: a link inside a neighbour's dok is turned into a `Foreign` of the same repository (`Foreign::of_local`, the inverse of `local_link`) and opened as `Place::Foreign`.

- Rejected: making each opener (`open_farm_doc`, `open_dir`, `goto_task`, ...) take roots, the wider change [yaks-38ed](/yaks/yaks/38/yaks-38ed.md) feared: the one `Place::Foreign` reader already reads every kind against the neighbour's `Home`, so no opener changed and I did not need to ask about the third item.

Decision: the hint is generated with `Hint::Custom` tags for the keys that refuse on a neighbour's document.

- Rejected: a second `Ctx` for neighbour views (a whole duplicated table of bindings); filtering the finished string in `render.rs` (hand-written again).

![e1-hint-on-neighbour-yak](yaks-db5b/e1-hint-on-neighbour-yak.svg)

![e2-cursor-on-link-in-neighbour-yak](yaks-db5b/e2-cursor-on-link-in-neighbour-yak.svg)

![e3-followed-inside-sightmap](yaks-db5b/e3-followed-inside-sightmap.svg)

![e4-yak-id-inside-sightmap](yaks-db5b/e4-yak-id-inside-sightmap.svg)

![e5-peek-of-attachment-in-neighbour-yak](yaks-db5b/e5-peek-of-attachment-in-neighbour-yak.svg)

[e2-hint-text-frame](yaks-db5b/e2-hint-text-frame.txt)

#### 2026-12-22T03:22:42Z

*nbclean-1*

Evidence: frames from a scratch sightkick farm (`neighbors: sightmap`; the real sightmap farm and checkout read only), a sightkick yak linking `sightmap-68cc` and `sightmap-ba02`, headless `--size 120x40`, rasterized and looked at as PNG.

- `e1-hint-on-neighbour-yak.svg`: [sightmap-68cc](https://github.com/sightmap/sightmap/blob/yaks/sightmap/yaks/68/sightmap-68cc.md) opened from the sightkick note; the bottom hint is `Esc:close  j/k:move  Tab:link  Enter:follow  i/o:fwd/back  v:select  /:find  p:peek  q:quit`, with no `E:edit` and no `O:take out` (text copy: `e2-hint-text-frame.txt`).
- `e2-cursor-on-link-in-neighbour-yak.svg`: the cursor on the `go/cmd/sightmap/extension_extract.go` link written inside that yak; the peek pane reads it from the sightmap checkout (`peek: sightmap:code:go/cmd/...`).
- `e3-followed-inside-sightmap.svg`: Enter on it opens `sightmap:code:go/cmd/sightmap/extension_extract.go` in sightmap, not a file of the sightkick farm.
- `e4-yak-id-inside-sightmap.svg`: Enter on `sightmap-1bde`, a yak link written inside sightmap's yak, opens that sightmap yak.
- `e5-peek-of-attachment-in-neighbour-yak.svg`: in [sightmap-ba02](https://github.com/sightmap/sightmap/blob/yaks/sightmap/yaks/ba/sightmap-ba02.md) the attachment `range-signals-design` peeked from sightmap's farm; Enter opens it.

The sightmap farm has no doks, so the `/doks/x.md` form is covered by the unit test (`a_link_inside_a_neighbours_document_is_followed_in_that_neighbour`), with a dok-relative link, a code range, a yak id and a picture test (`a_picture_in_a_neighbours_dok_is_the_neighbours_file`).

Gate running: `cargo test -p yaks`.

#### 2026-12-22T03:35:39Z

*nbclean-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-22T03:35:59Z

*nbclean-1*

Summary: all three items done, gate green.

- `cargo test -p yaks` (every target, architecture ratchet included): exit 0; `yaks verify yaks-db5b`: PASS; `cargo fmt --check` clean; `cargo clippy --bin yaks --locked -- -A clippy::all -D clippy::disallowed_methods` clean.
- Item 1: `follow::MachineFarms` is the one machine listing on `App`; test `completion_reads_the_one_listing_of_the_machines_farms`.
- Item 2: the text viewer's bottom bar is generated from `BINDINGS` (`hint_for` takes `foreign`); `E:edit` and `O:take out` (also the directory and commit views' `O`) are left out on a neighbour's document; tests `each_contexts_hint_is_what_it_was` (viewer row now has a hint) and `the_hint_on_a_neighbours_document_offers_no_key_that_refuses`. The image viewer's bar is still fixed text (out of scope), noted in `docs/tui.md`.
- Item 3: `Foreign::of_local` (test in `neighbors.rs`), `place_of`, peek, images; tests `a_link_inside_a_neighbours_document_is_followed_in_that_neighbour`, `a_picture_in_a_neighbours_dok_is_the_neighbours_file`. No ask was needed: the third item did not need a wider change to the openers.
- Docs: `docs/tui.md` (neighbour paragraph, completion paragraph, key-overrides note), `docs/cli.md` (links paragraph); `docs/assets` frames that drew the old viewer hint (`tui-archive-member`, `tui-code-missing`, `tui-code-viewer`, `tui-doks-dok`, `tui-doks-notes`, `tui-line-range`) have just their hint line updated; `snapshots/..doks_tab_dok.snap` likewise.

Follow-up (not done): `cargo test -p yaks docshots -- --ignored` also rewrites `tui-doks*.svg` for fixture drift unrelated to this yak (source paths `sources/2026/10/...`); I kept those files as they were and patched only the hint line. Someone should regenerate them in their own commit.

Decision: a narrow terminal truncates the viewer's hint at the right, so `E:edit  O:take out  q:quit` can fall off below about 115 columns; the old hand-written bar was as long. Rejected: shortening labels (they are the table's labels, shared with the other panes).

#### 2026-12-22T03:36:00Z

*nbclean-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAMVgKZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-22T03:36:00Z

*nbclean-1 · kind: change*

TUI: neighbour farms share one machine listing; the viewer's hint is generated and omits keys that refuse on a neighbour's document; links inside a neighbour's documents (yak ids, doks, code, attachments) open in that neighbour, with peek and pictures read from it

#### 2026-12-22T17:09:00Z

*herd-links · kind: landed · commit: e5f1b5cd224f32a843af2fcba31cd6153154a340 · source: 680f6e00184a756cf50d3e72a5450705024fc177 · branch: main*

landed: [e5f1b5cd](https://github.com/joelgwebber/yaks/commit/e5f1b5cd224f32a843af2fcba31cd6153154a340) yaks-db5b: one machine farm listing, a viewer hint without refused keys, links inside a neighbour's documents follow into it
