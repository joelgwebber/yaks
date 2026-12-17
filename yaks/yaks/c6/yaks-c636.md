---
id: yaks-c636
title: 'Completion: Tab after any link prefix (every herd, code:, commit:, attachments, anchors), listed in F1'
status: shorn
type: feature
priority: 3
created: '2026-12-17T03:14:06Z'
parent: yaks-50df
tags:
- tui
- links
verify: cargo test -p yaks
---

Section 4 of [the plan](/doks/design/writing-links.md#4-completion-tab-after-any-link-prefix). Today Tab completes after the default herd's prefix only (`App::ref_prefix = cfg.prefix`, so `fullstory-` in the joel farm does nothing) and after `/doks/`, `/<herd>/doks/`, `/sources/`, `/sessions/`; the F1 row says only "Complete a link to a yak or document".

- One trigger table in `src/tui/editor.rs` drives `completion_context`, one F1 row per prefix, and the `docs/tui.md` list.
- Prefixes: every known herd's `<herd>-`; `/`; `code:` (files and directories from `git ls-files`, the linking half of [yaks-a131](/yaks/yaks/a1/yaks-a131.md)); `commit:` (recent commits with subject and date, the yak's recorded ones first); `<id>/` attachments; `#` after a destination (headings, or a yak's notes).
- `<neighbour>:` joins after [yaks-1588](/yaks/yaks/15/yaks-1588.md).
- Narrowing with chips stays in [yaks-4d69](/yaks/yaks/4d/yaks-4d69.md).

Evidence: rendered frames of the picker for `code:` and `commit:`, and of F1 listing the prefixes.

#### 2026-12-17T03:39:26Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-17T03:39:28Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `complete-1` (claude-sonnet-5-5), base `ebb8db10`.

Scope: [section 4 of the plan](/doks/design/writing-links.md#4-completion-tab-after-any-link-prefix), all in the TUI.

- One trigger table in `src/tui/editor.rs` (prefix → `CompleteKind` → candidate source) drives `completion_context`, one F1 row per prefix in `src/tui/keymap/editor.rs`, and the list in `docs/tui.md` "Completing a link".
- Prefixes: every herd of the farm (`config_herds`, not only `ref_prefix`); `/` farm paths (today's); `code:` (files and directories from `git ls-files` in the code checkout, inserted as `[path](code:path)`, a directory as `code:dir/`); `commit:` (recent commits, subject and date, the yak's recorded commits first, inserted as `[short](commit:sha)`); `<id>/` (that yak's attachments); `#` right after a link destination (that document's headings, or that yak's notes, inserting the anchor).
- Candidate rows in `src/tui/fuzzy.rs` alongside today's `candidates`; keep `#` goto and `D`/`R`/`B` as they are.

Out of scope: `src/links.rs`, `src/locate.rs`, `src/hosting.rs` (worker `codedir-1`), `src/markdown_lint.rs` and CLI writers (worker `lint-1`), neighbour `<name>:` completion ([yaks-1588](/yaks/yaks/15/yaks-1588.md), later), narrowing chips ([yaks-4d69](/yaks/yaks/4d/yaks-4d69.md)).

Evidence: unit tests per trigger (including `fullstory-` in a two-herd farm); toque headless frames of the picker after `code:` and after `commit:`, and of F1 listing the prefixes, attached as SVG and checked as PNG. Gate `cargo test -p yaks`, `cargo fmt --check`. Judge: the yakherd at landing, by looking at the frames.

#### 2026-12-17T03:42:57Z

*complete-1*

Started at 2026-12-17T03:39:53Z (`date -u`).

- farm file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/c6/yaks-c636.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/zmj0g13pyqyp/yaks`
- release binary built (`cargo build --release`).

Plan: one `LinkForm` table in `src/tui/editor.rs` (prefix, kind, F1 text, docs text) drives `completion_context`, the F1 rows and the `docs/tui.md` list; a second picker row source (`FuzzyPick::picks`, beside the tag rows) carries the rows that are neither yaks nor doks (code files, commits, attachments, anchors).

#### 2026-12-17T04:06:14Z

*complete-1*

Milestone: implementation compiles and `cargo test -p yaks` is green (1614 unit tests plus the integration suites, no snapshot changed).

- One table, `LINK_FORMS` in `src/tui/editor.rs` (prefix, form, what it offers), drives `completion_context` (`detect`), the F1 group "Tab after a link prefix completes" (`src/tui/keymap/editor.rs`, listed last in every table that has the Tab row) and the `docs/tui.md` list (a test fails when a prefix is missing from F1 or the docs).
- Rows that are neither yaks nor doks live in the new `src/tui/linkpick.rs` (`FuzzyPick::rows`, beside the tag rows): `git ls-files` and `git log` through `crate::git::command`, read once per picker open.

Decision: a `<id>/` or `#` form with nothing to offer (no attachments, no checkout) leaves the editor untouched and says so on the status line, instead of opening an empty picker. Rejected: opening the empty picker (Tab would feel swallowed).

Decision: the `<id>/` trigger is by shape (`<known herd>-<rest>/`), not by whether the yak exists; the existence check would need the yak set cloned per keypress. A relative path under a directory named like an id just gets the status message.

Decision: `#` completes only right after `](<dest>`, with a farm path (`/…md`) or a yak id/file as destination; `code:` files, relative links and URLs do not. Rejected: any `#` after a path token (it fires in prose and in `/doks/x#top` typing, which an existing test pins as a plain Tab).

Decision: a bare `/` completes only right after `](`; in prose it is a slash. Today's `/doks/…`, `/<herd>/doks/…`, `/sources/…`, `/sessions/…` keep working anywhere.

Decision: F1 rows are one extra group at the end of the popup, not rows spliced into the "Change the text" group, so the popup keeps "Save and leave" visible in a 24-row terminal (an existing test pins that).

![code](yaks-c636/code.svg "Picker after typing [the file](code:src/m and Tab: one row from git ls-files, seeded src/m")

![commit](yaks-c636/commit.svg "Picker after commit: and Tab: recent commits, the yak's recorded commit first")

![f1](yaks-c636/f1.svg "F1 in the editor lists one row per link prefix (group Tab after a link prefix completes)")

[code](yaks-c636/code.txt "Text frame of the code: picker (toque)")

[commit](yaks-c636/commit.txt "Text frame of the commit: picker (toque)")

![code](yaks-c636/code.svg "Picker after [the file](code:src/m and Tab: one row from git ls-files")

#### 2026-12-17T05:02:02Z

*complete-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-17T05:02:17Z

*complete-1*

Done. Evidence recorded: `yaks verify yaks-c636` PASS.

- Gate: `cargo test -p yaks` (1614 unit tests plus every integration suite) green, `cargo fmt --check` clean, `cargo clippy --bin yaks --locked -- -A clippy::all -D clippy::disallowed_methods` clean, `tests/architecture.rs` unchanged (no allowlist moved).
- Attached frames (SVG, checked as PNG): `code.svg` (picker after `](code:src/m`), `commit.svg` (picker after `commit:`, the recorded commit first), `f1.svg` (F1 listing the prefixes), plus the toque text frames. No insta snapshot changed.
- Docs: `docs/tui.md` "Completing a link" rewritten as a list per prefix; a unit test fails when a `LINK_FORMS` prefix is missing from F1 or from that section.

Friction: toque's headless protocol cannot press F1 (`parse_key` maps `F1` to `KeyCode::Null`, and the editor then panics in edtui `input.rs:146`: not implemented), so the F1 frame comes from a throwaway in-process test with `toque::render_to_svg`, not a headless script.

#### 2026-12-17T05:02:19Z

*complete-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAL64T5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-17T05:02:19Z

*complete-1 · kind: change*

Tab completes after any link prefix: every herd's <herd>-, /, code: (git ls-files), commit:, <id>/ attachments and # anchors, listed in F1

#### 2026-12-17T05:02:54Z

*herd-links · kind: landed · commit: f99a240c5b38669d72ea7058233426885c5a2504 · source: ad0117f54461728552a9b43bb0f66bb0ab01700b · branch: main*

landed: [f99a240c](https://github.com/joelgwebber/yaks/commit/f99a240c5b38669d72ea7058233426885c5a2504) yaks-c636: Tab completes after any link prefix (every herd, code:, commit:, attachments, anchors), listed in F1

#### 2026-12-17T05:17:32Z

*herd-links*

Landing check (yakherd `herd-links`), landed as `f99a240c`:

- `cargo test -p yaks` on my build of the landed tree: exit 0, every suite ok; `cargo fmt --check` clean.
- Looked at the worker's frames as PNG: `code:` picker, `commit:` picker (recorded commit first), F1 with the "Tab after a link prefix completes" group.
- My own headless runs against the real farm: `code:src/tui/edi` + Tab offers `src/tui/editor.rs`; `commit:` + Tab lists commits; `](/doks/design/writing-links.md#` + Tab lists the dok's ten headings with slugs.
- Found, not caused by this change (0.0.47 does it too): after a pick the comment editor is scrolled out of view; filed as a sibling bug.
- Nit for later: the F1 prefix rows are sorted alphabetically (`](dest#` first); the plan's order (herd, `/`, `code:`, `commit:`, `<id>/`, `#`) reads better.
