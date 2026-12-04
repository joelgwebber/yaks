---
id: yaks-fb02
title: Navigating backrefs in the TUI + CLI
status: shorn
type: feature
priority: 3
created: '2026-12-04T14:51:16Z'
tags:
- tui
- cli
---

ISTR we have fast affordances for finding backrefs among yaks, doks, et al in our index, but I don't believe we've exposed this anywhere in the TUI. It would be super useful!

Maybe we already do in the CLI? If so, we should be able to leverage that; if not, we should ensure we solve these at the same time.

#### 2026-12-04T14:56:20Z

*herd-backrefs · kind: move · from: hairy · to: shaving · thread: ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJma45IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-04T14:58:21Z

*herd-backrefs*

Claim (herd-backrefs, coordinator). Worker: `tuirefs-1`.

Survey: the CLI already does this: `yaks refs <id> --incoming` (yaks, doks and session notes, through `Farm::backrefs`) and `yaks refs <dok> --incoming` (`Farm::links_to`), both narrowed by the index (`index::lookup::{mentions, links_to}`). The TUI has half of it: `B` (`Cmd::YakBackrefs`, `App::open_backrefs_picker` in `src/tui/handlers.rs`) opens a picker over the *yaks* that point at the selected yak, through `farm::backrefs_in` over `App.all`. It misses:

- the doks and session notes that link a yak (`TaskBackRefs.docs`), which the CLI lists;
- backrefs of a dok, source or session note: `B` is bound on yak rows and the yak pane only, not on Doc rows or in the text viewer.

Scope: `src/tui/handlers.rs` (`open_backrefs_picker`), `src/tui/fuzzy.rs` (`FuzzyPick.only`, `offers_docs`, `rank`, the row badge), `src/tui/keymap.rs` (bind `B` for Doc rows and `Ctx::Viewer`; rename the command if it is no longer yak-only), `src/tui/tests.rs` + snapshots, docs (`docs/tui.md`, `?` help via the binding), and a small shared helper in `src/farm.rs` or `src/index/lookup.rs` if the TUI needs one. Reuse `Farm::backrefs` / `Farm::links_to`; never a second implementation of which files refer to what.

Out of scope: CLI output of `refs` (yaks-bda5 owns `run_dok_refs`); peek-pane changes; going to a reference's exact line unless the existing `Goto` path already supports it cheaply.

Evidence: a toque frame of the `B` picker on a yak that lists a dok row and a session row, and one opened from a dok in the viewer, attached to this yak; a test for each that fails before. Gate `cargo test -p yaks`. Judge: the coordinator at landing.

#### 2026-12-04T14:59:03Z

*tuirefs-1*

Start: Fri Dec  4 14:59:03 UTC 2026
- yaks path yaks-fb02: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/fb/yaks-fb02.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/qw0a2f3h68qr/yaks

#### 2026-12-04T15:22:48Z

*tuirefs-1*

Decision: the TUI calls `Farm::backrefs(id, None)` / `Farm::links_to(path, None)` as a scan, not with the `index::lookup::{mentions,links_to}` narrow.

Measured on the real farm (~1200 md files), release binary, `yaks refs <x> --incoming`, wall clock, 3 runs each:
- yak, indexed: 1.09s (first run, refresh), then 0.21 0.21; scan (`YAKS_NO_INDEX=1`): 0.35 0.25 0.28
- dok, indexed: 0.18 0.20 0.21; scan: 0.20 0.21 0.21

The narrow saves ~0.05s at best and nothing for a dok. `lookup::mentions` opens and refreshes the on-disk index itself (seconds on a cold build), which on the UI thread would contend with the refresh `App::settle_index` runs on its thread. Rejected: a new `Narrow` built from the app's idle `Index` (needs `Narrow`'s private fields or a change in `src/index/lookup.rs`, outside my scope and next to yaks-bda5's work). Follow-up if a bigger farm makes `B` slow: build the narrow off the UI thread.

Decision: renamed `Cmd::YakBackrefs` ("yak.backrefs") to `Cmd::Backrefs` ("refs.incoming"), matching the CLI `refs --incoming`. Rejected: keeping the yak-only name (it would be wrong on a dok), and `find.refs` (nothing else in the table is named for the CLI, but this one is the CLI's twin). No other file names the dotted `yak.backrefs`; a user's `keys:` override of it would now be reported once at startup as "no such command" (the existing unknown-command path). I did not add an alias.

Decision: one `B` command, picker rows come from `FuzzyPick.only` (now yak ids AND document paths), action `FuzzyAction::Goto`, `offers_docs` true for any `Goto`. Rejected: a second picker type or a new `FuzzyAction` (Enter must be exactly `#`'s: yak -> pane, document -> viewer via `open_farm_doc`).

Decision: a link from a yak's attachment to a dok shows as the owning yak's row tagged `<file>:L<n>` (not the attachment). Rejected: dropping them (`refs --incoming` lists them) and listing the attachment as a row (the picker has no attachment rows in this view).

Decision: tags are `L<line>` as `Farm::backrefs`/`links_to` give them (the CLI prints the same number: body-relative, frontmatter not counted); a note link is `note:<ts>`. A row that refers twice is one row with joined tags (`child, depends`), as before.

Decision: `B` was already an accepted exception for `Cmd::writes` (it reads, stays false); I added it to the global set in `run_cmd` so the viewer's own dispatch (`run_viewer_cmd`) does not swallow it.

![b-yak](yaks-fb02/b-yak.svg "B on yak yaks-64c4 (real farm): yak rows plus dok and session rows tagged [L..]/[note:<ts>]")

[b-yak](yaks-fb02/b-yak.txt "text frames for b-yak.svg")

![b-viewer](yaks-fb02/b-viewer.svg "B from the viewer showing doks/design/changelog.md (real farm): the yaks and documents that link it")

[b-viewer](yaks-fb02/b-viewer.txt "text frames for b-viewer.svg")

#### 2026-12-04T15:33:05Z

*tuirefs-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-04T15:42:38Z

*tuirefs-1*

Summary (tuirefs-1): `B` is now the TUI's one find-references command (`Cmd::Backrefs`, "refs.incoming").

- On a yak (list row or pane): the yaks that point at it plus the doks and session notes that link it, from `Farm::backrefs`. Doc rows are tagged `[L16]`, or `[note:<ts>]` when the link names one of its notes.
- On a Doks row (dok, source, session) and in the text viewer showing a farm document: the yaks and documents that link it, from `Farm::links_to`, tagged `[L16]`.
- Enter = `FuzzyAction::Goto`: yak -> pane, document -> viewer.
- `FuzzyPick.only` now holds yak ids and document paths; `offers_docs` is true for any `Goto`; `rank` filters doc rows by `only`. `TaskBackRefs`/`DocBackRef`/`BackRef` untouched; no change in `src/farm.rs` or `src/main.rs`.
- The tag moved from a right-edge `Badge::Note` to a prefix of the title: the badge is dropped by `row::line` unless the whole title fits, which hid `[L..]` on every long-titled row on the real farm (seen in the first frames).
- Bindings: `B` in `Ctx::List` (Yak and Doc rows), `Ctx::Detail` (Yak) and `Ctx::Viewer`; `run_cmd` treats `Backrefs` as global so the viewer's own dispatch does not swallow it. `Cmd::writes` is false. Both key families keep `B` (`every_command_stays_bound_in_standard_mode` passes).
- Docs: `docs/tui.md` `B` paragraph. The `?` help lines come from `BACKREFS_YAK`/`BACKREFS_DOC`. `.agents/skills`, `README.md`, `docs/cli.md` do not mention `B`.

Evidence:
- New tests in `src/tui/tests.rs`: `b_on_a_yak_also_lists_the_doks_and_session_notes_that_link_it`, `b_on_a_dok_row_lists_the_yaks_and_documents_that_link_it`, `b_in_the_viewer_lists_what_links_the_open_dok_and_enter_opens_a_document`. All 5 `tui::tests::b_*` tests FAIL with the source files stashed (0 passed, 5 failed: the 3 new ones, and the two old ones as the message "no yak refers to" became "nothing refers to") and pass with them.
- Frames, attached: `b-yak.svg` (B on yaks-64c4 of the real farm: yak, dok and session rows), `b-viewer.svg` (B from the viewer showing doks/design/changelog.md), each with its `.txt` frame. Rasterized with `yaks render` and looked at.
- Not exercised: a source (`sources/...`) row or a herd dok; they take the same `links_to` path but have no test of their own.
- `cargo fmt --check`: clean. `cargo test -p yaks`: exit 0. `yaks verify yaks-fb02`: PASS.

#### 2026-12-04T15:42:39Z

*tuirefs-1 · kind: move · from: shaving · to: shorn · thread: ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJmlRZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-04T15:42:39Z

*tuirefs-1 · kind: change*

B in the TUI now finds references to anything: on a yak it also lists the doks and session notes that link it, and on a dok, source or session note (a Doks row, or the viewer) it lists the yaks and documents that link it; Enter goes to the pick like # does

#### 2026-12-04T15:43:12Z

*herd-backrefs · kind: landed · commit: ecebda4e63d3738062ec5a3841cc933c499161d4 · source: 74517b82005cbf8d77be406f07171ee038e68c83 · branch: main*

landed: [ecebda4e](https://github.com/joelgwebber/yaks/commit/ecebda4e63d3738062ec5a3841cc933c499161d4) yaks-fb02: B finds references to any farm document in the TUI (yaks, doks, session notes)

#### 2026-12-04T16:04:14Z

*herd-backrefs*

Review (herd-backrefs, coordinator): landed as ecebda4e (from 74517b82, tuirefs-1, claude-sonnet-5-5).

- Gate re-run on main: `cargo test -p yaks` all ok (lib 1575 passed); `cargo fmt --check` clean.
- Reproduced with my own `target/debug/yaks tui --headless` on the real farm: `B` on yak rows (yaks-64c4, yaks-a4d8) lists child/depends/mention yaks plus doks and session notes; `B` on a Doks-tab session row lists the one session linking it, matching `yaks refs <path> --incoming` exactly; Enter on a yak row opens its pane.
- Diff read: reuses `Farm::backrefs` / `Farm::links_to` (scan, no narrow); docs/tui.md and `?` lines updated. The command rename `yak.backrefs` -> `refs.incoming` has no alias: a user `keys:` override of the old name warns once at startup (accepted; no such override in this machine's config).
