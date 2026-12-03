---
id: yaks-60ad
title: Consistent yak/dok row rendering
status: shorn
type: task
priority: 3
created: '2026-12-01T14:34:05Z'
parent: yaks-cdcb
depends_on:
- yaks-9c3e
tags:
- tui
- cli
- doks
---

Examples - yak:
```
potemkin-9033 p3 task     🐑 Poppy protocol core: signing and verifying Session JWTs, delegations and client assertions (shared/poppy)  #poppy
```

dok:
```
Agent-first Voyager: design (draft)             topic    #agent-first #voyager #design  potemkin/doks/design/voyager-agent-first.md
```

This poses a little bit of a design challenge -- They both have keys and titles, but a yak's key is guaranteed to be short (even a large herd is unlikely to get beyond 24-bit ids), while some of the dok ids can be fairly long slugs, making it somewhat difficult to shove at the front of the row like yaks do.

They do at least share many of the basic fields in common -- id, title, type, tag; yaks also have status/priority, but those are short. But the id remains the tricky one for doks. We could solve part of this with an explicit directory hierarchy, as discussed in [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md), which would at least get individual doks down to their slugs, which could also be truncated. But some (eg, source `30ba3d99-personal-agent-protocol-draft-04-operations-text.md`) are still quite long. So I think we'd really need a better truncation mechanism. Some ideas on that front:
- Internal truncation so that:
  `verna-end-of-feature-discovery.md` becomes something like
  `verna...overy.md` rather than
  `verna-end-...`.
- Use the unicode ellipsis to get a couple of cells back.
- Make them type-aware, so that we can special-case hashing. Eg:
  `sources/2026-11-10-30ba3d99-personal-agent-protocol-draft-04-operations-text.md` becomes
  `personal...text.md`
- Consider dynamically sizing ids based on content. But this is tricky because:
  in a lazily-rendered tree, we won't *know* all the id widths in advance, and
  it can look pretty weird to have the whole thing jump around as you scroll
  (maybe not terrible, but worth being careful about).

#### 2026-12-02T21:17:15Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-02T21:17:18Z

*sched-1*

Claim (yakherd `nav-design`), batch 4. Owner: worker `rows-1` (claude-opus-5-5: shared rendering across the CLI and TUI, with judgement on truncation), base `21318005`. Design: [navigation design](/doks/design/navigation.md) §5 (Joel agreed Q6; the key-column width is a parameter, not a constant).

Scope:

- **One column model in the library**: key, meta, title, tags, badges, built once per row from `lens::Facts` or the documents themselves.
- **One display key per document**, in a tree its file name without `.md`; flat, its path minus the kind's root; a source drops its `YYYY-MM-DD-<hash>-` prefix. Too long means cut in the middle with `…`.
- **TUI**: one row renderer replaces `render::list_item` (yaks), `doks_tab::entry_row` (documents), the place row, and the `#` picker's row in `fuzzy.rs`. Sheds' header row stays its own, because it is a group header (`lens` header provider). The key column width is fixed per view (from the view's whole source, clamped near 24, a parameter), so it never jumps while scrolling. Tags in one style (`#a #b`); badges in one ordered list, using `pin-1`'s badge constant for the pin.
- **CLI**: `fmt_row`, `fmt_plain_row`, `tangled`'s inline row, `render_mixed`'s document rows and `print_dok_rows` use the same columns. Unpadded when piped, fitted to the terminal on a tty. `--json` unchanged.
- Delete what it replaces. This is where the arc should show red: report the line delta.

Out of scope: the Pinned rename (`pin-1`); widening (`widen-1`); Due (`due-1`); the property editor. `pin-1` touches the badge glyph constant, and `widen-1` touches keymap and viewmodel: stay off those.

Evidence:

- tests for display keys (dok, source with a hash prefix, session, long names cut in the middle) and the fixed key width;
- frames of All mixing yaks and doks with aligned columns, the Doks tree, and a long source name (attach);
- CLI `list`, `list --kind dok` and `next` before and after;
- snapshots named;
- gate and fmt.

#### 2026-12-02T21:18:46Z

*rows-1*

Started (rows-1).

- `date -u`: Wed Dec  2 21:18:29 UTC 2026
- yak file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/60/yaks-60ad.md`
- top-level: `/Users/joel/src/yaks/.delta/worktrees/hden8ec4s21n/yaks`
- base commit: `21318005`

#### 2026-12-02T22:19:23Z

*rows-1*

Survey (rows-1). The renderers this replaces, at base `21318005`:

- TUI: `render::list_item` (yaks, 172 lines), `doks_tab::entry_row` + `DocCols` (documents), `doks_tab::place_item` (Starred places), the `#` picker's row loop in `fuzzy::render_fuzzy_results`.
- CLI: `fmt_row`, `fmt_plain_row` (`next`), `tangled`'s inline `(waiting on: …)` row, `render_mixed`'s document rows, `render_arranged`'s document rows, `print_dok_rows`; `recur::due_mark` only feeds them.
- `pin-1`'s pin badge constant is not at my base: the star is `"\u{2b50}"` literal in four places. I define `columns::PIN_BADGE` in the column model; `pin-1` can point its constant at it (or the reverse) when landing.

Plan: a library module `src/columns.rs` (key, meta, title, tags, badges; display keys; middle cut; key width; the CLI renderer), and one TUI renderer in a new `src/tui/row.rs`, so the edit to `render.rs`/`doks_tab.rs`/`fuzzy.rs` is mostly deletion (less to collide with `widen-1`, `due-1`).

#### 2026-12-02T22:19:24Z

*rows-1*

Decision: the CLI's piped document key is the full farm path in a flat listing (`doks/design/navigation.md`), the display key (`design/navigation`, middle-cut) only on a tty and in a tree.

- Why: piped output is what agents and scripts read, and the display key is not addressable (`yaks show design/navigation` fails: "not a yak id or the farm path of a document"). A row an agent cannot act on is a regression. The tree already printed bare file names, so a tree keeps them.
- Rejected: the display key everywhere (the design's letter, but it breaks `dok list` as the agents' index); making display keys resolvable (a new address form, out of scope, [yaks-7ed9](/yaks/yaks/7e/yaks-7ed9.md)'s naming question).

#### 2026-12-02T22:19:25Z

*rows-1*

Decision: "unpadded when piped" is taken literally: a piped row is its non-empty fields joined by two spaces (`  fix-0001  p2 task [H]  Alpha task  #core`), nothing aligned, nothing cut; on a tty the key column is fixed (widest key, capped at `columns::KEY_W` = 24, a document key cut in the middle), meta padded, and the title cut so the row fits the terminal.

- Rejected: keeping the old piped alignment (`{:8}` type, widest-path column): it pads every yak row of a mixed listing to the longest document path, and the claim says unpadded.

#### 2026-12-02T22:19:26Z

*rows-1*

Decision: one badge list, in this order: note (view context: a shed's part, a find-references tag), needs (awaiting a human), agent (answered/requested), due, waiting (unresolved dependencies of a hairy yak), pinned. Each surface draws each badge its way.

- TUI: `⏳`, `✅`, the due day (red when overdue), `⭐`; "waiting" stays the `*` gutter it always was.
- CLI: `⚠ needs:human`, `✓ answered (needs:agent)`, `due 2026-11-15 overdue`, `waiting on: a, b`. `next` loses its own `✓ answered, awaiting pickup` wording for the shared `✓ answered (needs:agent)`, and `list` shows unresolved dependencies (`waiting on:`) rather than every `(deps: …)`, which is `tangled`'s rule and the TUI's `*`.
- Rejected: per-command badge texts (the duplication this yak removes); listing resolved dependencies (noise: a shorn dependency waits on nothing).

#### 2026-12-02T22:37:21Z

*rows-1*

Decision (revises the badge note): dependencies are one badge, `Deps { ids, waiting }`. A row built from the yak alone lists its `depends_on` (`deps: a, b`, as `list` did); `tangled` passes the unresolved ones and it reads `waiting on: a, b`; the TUI draws a waiting row's badge as the `*` gutter it always had.

- Why: `list` does not hold the farm's statuses for the yaks a row depends on, and loading the farm a second time to say "waiting" doubles the cost of `list`.
- Rejected: two badges (deps, waiting) for one fact; a second farm load in `list`.

#### 2026-12-02T22:53:19Z

*rows-1*

Decision: a due badge on every yak with a readable `due:` (overdue only while hairy or shaving), the CLI's rule, on both surfaces. The TUI used to hide it on a shorn or dead yak.

- Why: `list --due` lists shorn recurring yaks soonest first, and without the date on the row it orders them by something it does not show.
- Rejected: the TUI's open-only rule (makes `list --due` unreadable); two rules (this yak exists to remove the second copy).

#### 2026-12-02T22:53:19Z

*rows-1*

Decision: display keys by kind.

- dok `doks/design/navigation.md`: flat `design/navigation`, tree `navigation`; a herd dok `yaks/doks/tui-layout.md` is `yaks/tui-layout` flat (its herd kept, so it does not read as a farm dok).
- source `sources/2026-11-10-30ba3d99-personal-agent-protocol.md`: `personal-agent-protocol` (flat and tree); a slugless `sources/2026-10-22-1a2b3c4d.md` keeps `2026-10-22-1a2b3c4d`.
- session `sessions/2026/10/herd-2026-10-23-0915-pick-an-index.md`: `herd-2026-10-23-0915-pick-an-index`. The kind's root is `sessions/YYYY/MM/`: the month is in the name already.
- Too wide: cut in the middle with `…` (`verna-end-of-feature-discovery` at 12 is `verna-…overy`), head gets the odd cell.
- Rejected: `sessions/` as the root (every key starts `2026/11/`, the part a middle cut keeps); dropping the herd of a herd dok (two rows named alike in All).

#### 2026-12-02T23:20:14Z

*rows-1*

Progress (rows-1): library column model `src/columns.rs` written with its tests; the CLI is on it (`list`, `list --kind`, `search`, `next`, `tangled`, `inbox`, `rollup`, `tick`, `--tree/--group`, `dok list`, `dok query`); `fmt_row`, `fmt_plain_row`, `recur::due_mark` and the inline/document row formats deleted. Next: the TUI renderer `src/tui/row.rs`.

#### 2026-12-02T23:20:15Z

*rows-1*

Decision: the TUI's key and meta column widths come from the view's rows before collapsing, computed with the memoized rows (one more field on `memo::RowsCache`), so collapsing or expanding a subtree never moves the columns, and a frame costs no extra row build.

- Rejected: widths from the visible rows (the old yak rule: a collapse moved every title); a second `view_rows` per frame (a full row build, 1.5-3.5 ms on this farm per `memo`'s notes).
- The cap is `columns::KEY_W` (24), passed as a parameter, so a setting can widen it later.

![all-mixed](yaks-60ad/all-mixed.png "All with /changelog: yaks and doks in one column layout, key column fixed at 24 (after)")

![all-mixed](yaks-60ad/all-mixed.svg "All mixing yaks and doks (SVG)")

![tab5](yaks-60ad/tab5.png "Doks tree: file names as keys, middle cuts, kind column (after)")

![tab5](yaks-60ad/tab5.svg "Doks tree (SVG)")

![long-source](yaks-60ad/long-source.png "Long source names: date-hash prefix dropped, cut in the middle (after)")

![long-source](yaks-60ad/long-source.svg "Long source names (SVG)")

#### 2026-12-02T23:30:14Z

*rows-1*

Progress (rows-1): TUI renderer `src/tui/row.rs` in; `render::list_item`, `due_chip`, `doks_tab::{entry_row, DocCols, place_item, dir_item, pad}` and the picker's row loop (and `Candidate::status`) deleted. Frames attached (All mixed, Doks tree, long sources). First gate run: 34 failures, all expected snapshot re-layouts plus two wrong expectations in my own column tests; snapshots reviewed and accepted, full suite re-running.

Decision: the TUI's picker draws the same row (key, meta, title, tags, badges); find-references' relation is a `Note` badge (`[body:L1]`) at the right rather than a yellow chip before the title. Rejected: keeping the chip inline (a second row format, the one this yak removes).

[before-list](yaks-60ad/before-list.txt "CLI before (base 21318005, piped): list")

[after-list](yaks-60ad/after-list.txt "CLI after (piped): list")

[before-list-dok](yaks-60ad/before-list-dok.txt "CLI before (base 21318005, piped): list-dok")

[after-list-dok](yaks-60ad/after-list-dok.txt "CLI after (piped): list-dok")

[before-next](yaks-60ad/before-next.txt "CLI before (base 21318005, piped): next")

[after-next](yaks-60ad/after-next.txt "CLI after (piped): next")

[before-tangled](yaks-60ad/before-tangled.txt "CLI before (base 21318005, piped): tangled")

[after-tangled](yaks-60ad/after-tangled.txt "CLI after (piped): tangled")

[before-dok-list](yaks-60ad/before-dok-list.txt "CLI before (base 21318005, piped): dok-list")

[after-dok-list](yaks-60ad/after-dok-list.txt "CLI after (piped): dok-list")

[tty-list-dok](yaks-60ad/tty-list-dok.txt "CLI after on an 80-column tty: list --kind dok,source --search agent (display keys, fitted)")

[tty-next](yaks-60ad/tty-next.txt "CLI after on an 80-column tty: next")

#### 2026-12-02T23:45:05Z

*rows-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-02T23:45:37Z

*rows-1*

Decision: on both surfaces the tags give way before a title is cut below 20 cells (`columns::MIN_TITLE`); the badges stay. Rejected: always showing tags (a split Doks pane cut titles to `V…`, an 80-column `yaks list` to 12 cells); dropping badges first (they carry state: needs, due, pinned).

#### 2026-12-02T23:45:38Z

*rows-1*

Done (rows-1). `yaks verify yaks-60ad`: PASS (`cargo test --workspace`, 54 test binaries ok); `cargo fmt --check` clean.

- **Library**: `src/columns.rs`, the one column model (`Columns`: key, meta, title, tags, badges; `Badge` in one order), display keys (`display_key`: tree name, flat path minus the kind's root, source without date-hash, session without `YYYY/MM/`), `cut_middle`, `key_width` (cap a parameter, default `KEY_W` = 24), the CLI `Layout` (piped: unpadded; tty: fitted). `PIN_BADGE` lives here, since `pin-1`'s constant was not at my base.
- **TUI**: `src/tui/row.rs`, one renderer for yak, document, directory, starred-place and `#`-picker rows; key and meta widths per view from all its rows before collapse, memoized with the rows (`App::column_widths`). Sheds headers and group headers keep their own rows.
- **CLI**: `list`, `search`, `next`, `tangled`, `inbox`, `rollup`, `tick`, `--tree`/`--group`, `dok list`, `dok query` print the same columns; `--json` untouched.
- **Deleted**: `fmt_row`, `fmt_plain_row`, `tangled`'s inline row, `render_mixed`'s and `render_arranged`'s document rows, `print_dok_rows`' padding, `recur::due_mark`, `render::list_item`, `render::due_chip`, `doks_tab::{entry_row, DocCols, place_item, dir_item, pad}`, the picker's row loop, `Candidate::status`, `App::build_rows`.
- **Line delta outside tests**: existing code files +272 −577; new `src/columns.rs` 471 (plus 130 of tests) and `src/tui/row.rs` 346. So the existing renderers lost 305 net lines; the new shared code is 817.
- **Tests**: display keys (dok, herd dok, source with a hash prefix and without a slug, session, middle cut, wide characters), key width clamp and cap, a yak key never cut, badge order, piped and fitted CLI rows, `the_key_column_holds_its_width_when_a_subtree_folds`.
- **Snapshots changed**: TUI 34 (`doks_tab_list`, `doks_tab_dok`, `sheds_tab_list`, `sheds_tab_family_remaining`, the pickers `dep`/`reparent`/`backrefs`/`goto_*`/`dok_picker_over_editor`, every list frame); CLI `cli__list`, `list_all`, `list_filtered`, `list_group_tags`, `list_tree_lone_hairy`, `list_tree_remaining`, `next`, `parent_of`, `rollup`, `search`, `tangled`, `headless_session`. Docshots: 32 `docs/assets` files re-rendered (all list frames: `tui-list`, `tui-doks*`, `tui-sheds*`, `tui-inbox`, `tui-surfaces`, `session-*`, and every frame with a list beside the pane).
- **Docs**: `docs/cli.md` gains "Rows" (and `next`, `tangled`, `request`, `dok list`, `list --kind` lines updated); `docs/tui.md` gains "Rows" under the list pane, Doks and Starred rows updated.
- **Landing**: `due-1`'s regrow marker belongs in `Badge` (a new variant ranked beside `Due`), drawn in `row::right_spans` and `Badge::text`; `pin-1` should point its constant at `columns::PIN_BADGE` (or move it), the only star in the row code.

#### 2026-12-02T23:45:39Z

*rows-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJLriZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-02T23:45:39Z

*rows-1 · kind: change*

Yak and document rows are one five-column row (key, meta, title, tags, badges) in every TUI list and CLI listing; documents show short display keys cut in the middle, columns hold still while scrolling, and piped CLI rows are unpadded.

#### 2026-12-03T00:00:06Z

*nav-design · kind: landed · commit: 880ed67e2ade50e816a6d9670a8f795d7bfa5c59 · source: 3a0d5071f83a13a039cfe2e5a03326b6fce0800e · branch: main*

landed: [880ed67e](https://github.com/joelgwebber/yaks/commit/880ed67e2ade50e816a6d9670a8f795d7bfa5c59) yaks-60ad: one row for yaks and documents: a library column model (key, meta, title, tags, badges) drawn by one TUI renderer and one CLI layout; display keys cut in the middle; fixed key column per view

#### 2026-12-03T00:13:15Z

*sched-1*

Yakherd (nav-design): landed as `880ed67e`, plus fix-up `5e48975c`.

The cherry-pick conflicted with [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md) (Pinned) and [yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md) (regrows). My first resolution picked this side wholesale, which lost two things and committed conflict markers in 28 snapshots and 27 docshot SVGs. The fix-up:

- re-renders the snapshots and docshots;
- makes the pin glyph one constant again (`columns::PIN_BADGE` = 📌, with `render::PIN` an alias of it), where this commit had reintroduced ⭐;
- carries the Due regrow date as a row badge, `Badge::Regrows`, set by `Columns::regrows`, the one builder that both the TUI row and `list --due` call;
- removes the dead `recur::regrows_mark`.

Full gate: 1886 passed, 0 failed; fmt clean. I looked at `all-mixed.png`: yaks and doks share one column layout and the key column is fixed. CLI `list`, `list --kind dok`, `list --kind source` and `next` are unpadded when piped, as the Decision notes say.

#### 2026-12-03T00:40:10Z

*sched-1*

Joel tested on his machine (2026-12-03): approved. On the shared rows and the due date on shorn yaks: 'OMG, this looks so much better!' On widening: 'works beautifully'. The CLI output, Pinned, Due regrows and natural sort: LGTM.
