---
id: yaks-ad4c
title: 'Completion into neighbour farms: Tab after a neighbour herd''s prefix or <name>: offers its yaks, doks, files and commits'
status: shaving
type: feature
priority: 3
created: '2026-12-22T00:47:29Z'
parent: yaks-50df
depends_on:
- yaks-9cbd
tags:
- tui
- links
verify: cargo test -p yaks
---

The `<neighbour>:` row of [the completion table](/doks/design/writing-links.md#4-completion-tab-after-any-link-prefix), left out of [yaks-c636](/yaks/yaks/c6/yaks-c636.md) until [yaks-1588](/yaks/yaks/15/yaks-1588.md) landed.

- Tab after a neighbour herd's `<herd>-` offers that farm's yaks; after `<name>:` offers `/` (its doks), `code:` (its repo's files) and `commit:` (its commits), then the same pickers as this farm's, read from the neighbour's checkout.
- Candidates need the neighbour checked out on this machine, found the same way [yaks-38ed](/yaks/yaks/38/yaks-38ed.md) finds it (origin URL through the farms catalog, [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md)). With none, the status line says so and Tab does nothing.
- The pick inserts the short form; the writer stores the host URL as it does today.
- F1 and `docs/tui.md` gain the row from the one trigger table.

#### 2026-12-22T01:28:35Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-22T01:28:38Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `nbcomplete-1` (claude-sonnet-5-5), base `3602750a`.

Scope: the description. Add the neighbour forms to the one trigger table (`LINK_FORMS` in `src/tui/editor.rs`) so `completion_context`, the F1 rows and the `docs/tui.md` list all gain them:

- `<herd>-` of a neighbour herd (`neighbors:` in `config.yaml`, read through `farmconfig`/`src/neighbors.rs`) offers that farm's yaks;
- `<name>:` then `/`, `code:` or `commit:` offers its doks/sources/sessions, its repo's files and directories, its recent commits;
- candidates come from the neighbour's checkout on this machine, found with `farms::Farms::on_machine()` + `by_repo_url` (`src/farms.rs`), read once when the picker opens (as `code:` and `commit:` are today in `src/tui/linkpick.rs`);
- the pick inserts the short form (`[potemkin-30c8](potemkin-30c8)`, `[x](potemkin:code:path)`, …); the writer already stores the host URL;
- no checkout here: the status line says so and Tab does nothing (as a form with nothing to offer does today).

Out of scope: following and peeking neighbour links ([yaks-38ed](/yaks/yaks/38/yaks-38ed.md), worker `follow-1`, in `src/tui/follow.rs`, `src/locate.rs`, `src/links.rs`, `src/neighbors.rs` resolution and peek), the writer.

Evidence: unit tests per new trigger (including one with no checkout); headless frames of the picker after a neighbour's `<herd>-` and after `<name>:code:`, using a scratch farm whose `neighbors:` points at a real farm on this machine (read-only for that farm), attached as SVG and looked at as PNG, and F1 showing the new rows. Gate `cargo test -p yaks`, fmt. Judge: the yakherd.

#### 2026-12-22T01:29:14Z

*nbcomplete-1*

Start (worker `nbcomplete-1`): 2026-12-22T01:29Z.

- farm path: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/ad/yaks-ad4c.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/yzz78j4chtqp/yaks`
