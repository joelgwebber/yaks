---
id: yaks-ad4c
title: 'Completion into neighbour farms: Tab after a neighbour herd''s prefix or <name>: offers its yaks, doks, files and commits'
status: shorn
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

#### 2026-12-22T01:35:45Z

*nbcomplete-1*

Milestone: implementation compiles; unit tests pass (`cargo test -p yaks linkpick`), docs/tui.md updated.

- `LINK_FORMS` gains `<name>:` and `<neighbour herd>-` rows (the F1 rows and the docs test follow from the one table); `completion_context` takes a `LinkScope` (herds + `Neighbors`) instead of the herd list.
- Rows are read in `link_rows` (`src/tui/linkpick.rs`), once when the picker opens.

Decision: a `<name>:` Tab offers a three-row list (`/`, `code:`, `commit:`) whose pick only completes the typed prefix (a bare row); rejected: chaining straight into the next picker, which hides what was inserted.

Decision: the neighbour's farm is the first of `Farms::by_repo_url` (the listing is sorted by name then path); rejected: asking which of several, there is one farm per repository in practice.

Decision: `App.farms_base: Option<PathBuf>` (None = `Farms::on_machine()`) is the test seam for where this machine's farms are; rejected: `set_var` (forbidden) or a cfg(test) field. follow-1 may want the same seam: merge the two.

Decision: small accessors outside my files, nothing else: `Neighbors::iter` in `src/neighbors.rs` and `Repo::url` in `src/hosting.rs` (the repo's own URL, the key `by_repo_url` takes).

Decision: a neighbour yak is offered only for the herd typed (`other-`), open yaks first, newest first; rejected: all yaks of the farm (a link to another herd of it is not a short form the writer knows).

![nb-yaks-after-herd](yaks-ad4c/nb-yaks-after-herd.svg "Tab after sightmap-d (a neighbour herd): that farm's yaks, read from its checkout")

![nb-code-after-name-code](yaks-ad4c/nb-code-after-name-code.svg "Tab after sightmap:code:src: the neighbour's files and directories")

![nb-forms-after-name](yaks-ad4c/nb-forms-after-name.svg "Tab after sightmap: the neighbour's three link forms (the pick completes the prefix)")

![nb-commit-after-name-commit](yaks-ad4c/nb-commit-after-name-commit.svg "Tab after sightmap:commit: the neighbour's latest commits")

![nb-doks-after-name-slash](yaks-ad4c/nb-doks-after-name-slash.svg "Tab after yaksrepo:/doks/design/ the neighbour's doks with their titles")

![nb-no-docs-message](yaks-ad4c/nb-no-docs-message.svg "A neighbour with nothing to offer: the status line says so, the editor stays")

![nb-no-checkout-message](yaks-ad4c/nb-no-checkout-message.svg "A neighbour not checked out on this machine: the status line says so and Tab does nothing")

[nb-f1-editor-popup-frame](yaks-ad4c/nb-f1-editor-popup-frame.txt)

#### 2026-12-22T01:40:06Z

*nbcomplete-1*

Milestone: evidence attached, gate running.

- Real-farm frames (scratch sightkick farm whose `neighbors:` names the real sightmap and yaks farms, both read-only): picker after a neighbour's `<herd>-`, after `<name>:code:`, `<name>:commit:`, `<name>:` (the three forms), `<name>:/doks/design/`; the no-docs and no-checkout status lines; the F1 editor popup as a text frame from `the_editor_popup_lists_the_neighbour_link_forms`.
- Checks run: `cargo fmt --check`, `cargo clippy --bin yaks --locked -- -A clippy::all -D clippy::disallowed_methods`, `cargo test -p yaks linkpick`.

Decision: the pick for a neighbour's doc is `[Title](<name>:/doks/x.md)` (title as text, as for this farm's own docs); rejected: the path as text, which the writer would keep as noise.

Decision: `CompleteKind::what()` now returns a `String` so the "nothing to complete after sightmap:/" message names the neighbour's own prefix.

Docs: `docs/tui.md` "Completing a link" gains the two rows and one paragraph (checkout lookup, once-per-open, the no-checkout message); the F1 rows come from `LINK_FORMS`.

#### 2026-12-22T01:50:39Z

*nbcomplete-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-22T01:50:47Z

*nbcomplete-1*

Evidence summary: `yaks verify yaks-ad4c` recorded PASS (`cargo test -p yaks`); the full gate `cargo test -p yaks` was run separately first (EXIT 0, 62 suites, 2037 passed, 0 failed). `cargo fmt --check` and the git-boundary clippy lint are clean. Seven SVG frames and the F1 text frame are attached above.

#### 2026-12-22T01:50:47Z

*nbcomplete-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAMUGkJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-22T01:50:47Z

*nbcomplete-1 · kind: change*

Tab after a neighbour herd's <herd>- or <name>: (then /, code:, commit:) in an editor offers that neighbour's yaks, doks, files and commits when it is checked out on this machine

#### 2026-12-22T02:53:59Z

*herd-links · kind: landed · commit: 1e6e7c9ac3f3697f62cf845a9804fb55c64d0a31 · source: 5a592b98d4d9d96974bceb3495672ae9e7326db4 · branch: main*

landed: [1e6e7c9a](https://github.com/joelgwebber/yaks/commit/1e6e7c9ac3f3697f62cf845a9804fb55c64d0a31) yaks-ad4c: Tab completes a neighbour farm's yaks, doks, files and commits
