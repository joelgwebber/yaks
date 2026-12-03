---
id: yaks-bdfb
title: Extend "Due" view to show yaks that will regrow in the future
status: shorn
type: feature
priority: 3
created: '2026-11-25T04:45:04Z'
parent: yaks-cdcb
depends_on:
- yaks-41de
tags:
- tui
---

It would be useful to be able to see yaks that aren't currently "[over]due", but will eventually regrow. Maybe just an extension of the "due" view?

#### 2026-12-02T21:17:16Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-02T21:17:19Z

*sched-1*

Claim (yakherd `nav-design`), batch 4. Owner: worker `due-1` (claude-sonnet-5-5), base `21318005`. Design: [navigation design](/doks/design/navigation.md) §3 (Due row) and Q5, agreed by Joel ("the dimming affordance is perfect").

Scope:

- The Due view also lists **shorn yaks with `every:`**, at their next occurrence (the date `regrow-due` would reopen them at; reuse `recur`'s calculation, don't copy it). They are dimmed like a tree's context rows, mixed in by date with the open dated yaks, and soonest first.
- Their row shows the next date (`regrows 2026-12-08`, or similar).
- `yaks list --due` (and `--before`) includes them the same way, marked in text and as a field in `--json` (`next_due` or `regrows`; say which in a `Decision:`).
- One predicate for both, in the library (`lens`/`filter`/`recur`), not one per surface.

Out of scope: row layout (`rows-1`; use the existing row and add only the regrow marker); keymap; the Pinned rename; widening.

Evidence: tests (a shorn weekly yak appears at its next date, a shorn yak without `every:` does not, an open one stays as is); a frame of Due with a dimmed regrowing yak (attach); `list --due` output on a scratch farm; `docs/tui.md`, `docs/cli.md` and the scheduling skill's mention of Due; gate; fmt.

#### 2026-12-02T21:18:47Z

*due-1*

Start (due-1).

- date: Wed Dec  2 21:18:44 UTC 2026
- yak path: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/bd/yaks-bdfb.md`
- top-level: `/Users/joel/src/yaks/.delta/worktrees/xcknqempjg3z/yaks`
- base commit: `213180052fcdd176ef44bcb7785d0c6300d0451e` (main)

#### 2026-12-02T22:08:39Z

*due-1*

Decision: the predicate is `Rel::Due` itself, fed by a precomputed map.

- `Rel::Due` (query.rs) becomes "open with a readable `due:`, or in `Ctx::regrows`". `Ctx` gains `regrows: &recur::Regrows` (yak id to its next occurrence).
- `recur::upcoming` builds that map from `recur::plan`, so the date is exactly the one `regrow-due` reopens at: `Verdict::Waiting` now carries the occurrence it waits for; an occurrence that has arrived but has not been regrown yet is `Plan::occurrence`.
- Rejected: a loose `Rel::Due` (shorn with any `every:`) plus a per-surface precise filter, which is two predicates. Also rejected: copying `plan`'s anchor rules to compute a date.

Decision: `list --due` sets `spec.due_only` like the Due view does.

- Before, the CLI filtered with `due_rows` after listing, so it also listed shorn yaks that merely had a `due:`. The TUI never did. One predicate means a shorn yak with no `every:` leaves `list --due`; the TUI behaviour is unchanged.
- Rejected: keeping the CLI wider than the TUI.

Decision: JSON field is `regrows`, not `next_due`.

- `list --due --json` rows of a shorn recurring yak carry `"regrows": "<occurrence as When::render>"`. Absent on every other row.
- It is a different fact from `due` (a shorn yak's `due:` may be the deadline of the round just shorn, in the past). `next_due` would read as a second `due`; the text mark and the TUI label say `regrows` too.

Decision: a regrowing row is a ghost row in the Due view.

- It is dimmed like a tree's context rows, and so not counted in the tab count (the count stays "open dated yaks"), and it carries the label `regrows 2026-12-08` where the date goes.
- Rejected: a new row style or badge (out of scope: row layout).

![due-regrows](yaks-bdfb/due-regrows.svg "Due view (headless, 130x32, copy of the real farm): open dated yaks and two shorn recurring yaks dimmed with 'regrows DATE', mixed by date")

![due-regrows](yaks-bdfb/due-regrows.png "The same frame rasterized (yaks render): the regrowing rows are dim, the open ones are not")

[due-regrows](yaks-bdfb/due-regrows.txt "Text frame of the Due view (the last frame is the view)")

[list-due-scratch](yaks-bdfb/list-due-scratch.txt "yaks list --due, --before, --json and regrow-due --dry-run on a scratch farm (UTC, dates relative to 2026-12-02)")

#### 2026-12-02T22:28:02Z

*due-1*

Milestone: implemented, targeted tests pass, frames and CLI output attached. Gate running next.

- Library: `recur::{Regrows, upcoming, regrow_at, next_due, regrows_mark}`. `Verdict::Waiting` now carries the occurrence, so the date is `plan`'s own, not a second calculation. `Rel::Due` reads `Ctx::regrows`; `filter::mask_with` and `Farm::regrows` feed it. `lens::Facts::due_at` orders by the occurrence.
- CLI: `list --due` sets `spec.due_only` (the Due view's flag), then `recur::due_rows`; rows carry ` regrows DATE`, `--json` carries `regrows`.
- TUI: `App::regrows_of` (Due filter only), flat rows of a regrowing yak are ghosts (dimmed, not counted), `due_chip` says `regrows DATE`.
- Tests: `recur` units (shorn weekly at its next date; shorn without `every:` absent; open ones unchanged; arrived-not-regrown occurrence equals `regrow-due`'s), TUI Due view + snapshot, `tests/recur.rs` through the binary (text, `--before`, `--json`).
- Docs: `docs/tui.md`, `docs/cli.md`, `README.md`, clap help of `list --due/--before`, `yaks` and `yaks-scheduling` skills.

#### 2026-12-02T22:35:19Z

*due-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-02T22:38:27Z

*due-1*

Done: `yaks verify yaks-bdfb` PASS (`cargo test --workspace`), `cargo fmt --check` clean.

- The Due view and `list --due` (and `--before`) list shorn yaks with `every:` at the date `regrow-due` reopens them, by one predicate (`Rel::Due` over `recur::next_due`).
- TUI rows are dimmed and say `regrows DATE`; CLI rows say ` regrows DATE`; `--json` has `regrows`.
- Behaviour change to note: `list --due` no longer lists a shorn yak that has a `due:` but no `every:` (it used to, the TUI never did).
- Not done, out of scope: row layout, keymap, Pinned, widening.

#### 2026-12-02T22:38:28Z

*due-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJLvnpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-02T22:38:28Z

*due-1 · kind: change*

The Due view and `list --due` also list shorn recurring yaks at the date they will regrow (`regrows DATE`; `regrows` in `--json`)

#### 2026-12-02T22:39:14Z

*nav-design · kind: landed · commit: a7a0fc8854308115e4835e8a3d043738c49ea3fd · source: 25e5a218137a68a71a63dac356f82971c1e1246e · branch: main*

landed: [a7a0fc88](https://github.com/joelgwebber/yaks/commit/a7a0fc8854308115e4835e8a3d043738c49ea3fd) yaks-bdfb: Due view and list --due list shorn recurring yaks at their next regrow date

#### 2026-12-02T22:41:15Z

*sched-1*

Yakherd check (nav-design): landed as `a7a0fc88`. There was a prose-only conflict in `docs/tui.md` with [yaks-a14b](/yaks/yaks/a1/yaks-a14b.md)'s Pinned rename; I merged both.

I looked at `due-regrows.png` (a scratch farm with two recurring yaks sheared): the shorn ones are dim and read `regrows 2026-12-05` / `2026-12-14`, mixed by date with the open ones. On the real farm, `list --due` is unchanged because all four recurring yaks are open now. fmt is clean.

User-visible change to flag in the changelog: `list --due` no longer lists a shorn yak that has `due:` but no `every:`. The TUI never did; one predicate now serves both.

#### 2026-12-03T00:40:11Z

*sched-1*

Joel tested on his machine (2026-12-03): approved. On the shared rows and the due date on shorn yaks: 'OMG, this looks so much better!' On widening: 'works beautifully'. The CLI output, Pinned, Due regrows and natural sort: LGTM.
