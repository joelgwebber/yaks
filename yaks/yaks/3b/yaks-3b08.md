---
id: yaks-3b08
title: Path-form yak links are invisible to refs, backrefs and rename; rewriters cover different files
status: shorn
type: bug
priority: 1
created: '2026-11-27T02:09:07Z'
updated: '2026-11-29T20:41:16Z'
parent: yaks-7e32
tags:
- links
- cli
---

Found in the design pass for the one document model (the parent). Reproduced in scratch farms by a scout.

## The regression

Schema 9 stores a yak link as `/<herd>/yaks/<id>.md`, and [yaks-ca59](/yaks/yaks/ca/yaks-ca59.md) (`fd35a6e4`, `4f09d2d2`, on local `main`, **not pushed**) makes every writer canonicalise to it. `refs::scan` tokenizes `[a-z0-9.-]`, so `zz-a8f6.md` is one token and never equals the id. With that build, `create --description "see [x](zz-95ad)"` stores the path, and then `refs <target> --incoming` and `refs <src>` both print nothing. The TUI backrefs (`backrefs_in`) and `rename` read the same way. Don't push `main` before this is fixed.

## Rewriter coverage today

- `rename` / `rename-herd`: miss path links and `#slug` note links; scan yak titles and bodies only (not doks, sessions, sources, markdown attachments, or dok `depends_on`/`parent` fields). `rename-herd` leaves the `/<herd>/` segment (`/zz/yaks/qq-ac76/shot.png`) and the herd's `<herd>/doks/`.
- `rename-attachment`: turns `/zz/yaks/A/shot.png` into a relative `A/pic.png` inside another yak's attachment; skips doks and sessions. Its error prints a stale `.yaks/` path (`src/main.rs` around L2909).
- `promote`, `mv`: skip sessions; `mv` also skips markdown attachments and frontmatter link fields (`sources:`).

## Fix

The design's one rewrite engine (section 5 of the dok): `relocate(old, new)` over body links, link-typed fields and the short form, across every document and markdown attachment; and `refs` reading references through `links.rs`, with `refs.rs` kept only for non-markdown text. Gate: a scratch-farm test per rewriter and link form, and `yaks doctor` clean on a copy of this farm after a rename.

#### 2026-11-27T02:36:26Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-27T02:36:57Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `relink-1` (Opus 5.5: it is the shared engine later work builds on), base `4f09d2d2`.

Scope, following [the design, section 5](/doks/design/one-document-model.md#5-links-and-references):

- **References read through links.** `Farm::refs`, `backrefs`/`backrefs_in` (and so the TUI backrefs) count a markdown link that resolves to a yak (short form, path form, `#note`, attachments) in yak bodies as `links::edges` already does for doks. Bare prose mentions keep counting for now (the TUI autolinks them until schema 11), but a path link must never be missed.
- **One rewrite engine** in the farm layer, e.g. `Farm::relocate`: given a renamed yak id, attachment or dok path, rewrite body links (all forms, keeping `@rev` and `#anchor`, canonical output), link-typed frontmatter (`parent`, `depends_on`, dok `sources:`, schema `link` fields) and, for yak ids, bare prose mentions; across every yak, dok, session, source and markdown attachment. `rename`, `rename-herd` (including the `/<herd>/` segment and `<herd>/doks/`), `mv`, `promote`, `rename-attachment` call it; remove their private loops (`rename_many_locked`'s `refs::rewrite` pass, `dok_move`'s `fix`, `rewrite_links_to`, `replace_path_token`/`replace_link`).
- Fix the stale `.yaks/` path in `rename-attachment`'s error.

Out of scope: changing stored formats, prose-to-link conversion, sharding, the TUI beyond what backrefs need. Ask before touching `src/tui/` otherwise.

Evidence: an integration test matrix (each rewriter × each link form × each file kind) in `tests/`, failing before; `refs`/`refs --incoming` on a path link; then on a copy of the real farm (`cp -r $(yaks path) $TMPDIR/f`, `YAKS_DIR=...`): `yaks rename` one well-linked yak and back, `yaks doctor` reports no new broken links. Gate `cargo test -p yaks`, `cargo fmt --check`. Judge: the yakherd, re-running the farm-copy check.

#### 2026-11-27T02:38:21Z

*relink-1*

Started (relink-1).

- `date -u`: Fri Nov 27 02:38:03 UTC 2026
- `yaks path yaks-3b08`: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-3b08.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/9cs3xapk1bba/yaks (HEAD 4f09d2d2)

#### 2026-11-27T12:47:20Z

*relink-1*

Resumed after a network drop: no edits had been made yet (clean tree). Read the four rewriters, `refs`, `backrefs_in` and `links.rs`; design next note, then code.

#### 2026-11-27T14:47:29Z

*relink-1*

Progress: engine in place, unit tests green (`cargo test -p yaks --bin yaks -- farm::tests`: 70 passed).

- New `src/relocate.rs`: `Move` (Yak, Attachment, Promoted, Path), `Relocation` (rewrites one text: links via `links::rewrite_spans`, link-typed frontmatter, prose ids outside link destinations) and `run` (every yak, markdown attachment, dok, session, source; moves the files; writes each document once).
- `links.rs`: `rewrite_spans` (dest, label, image `!`), `dest_ranges`, `yak_mentions` (links resolving to a yak in any form plus bare mentions outside destinations); `rewrite`/`rewrite_kind` now wrap `rewrite_spans`.
- `Farm::refs` and `backrefs_in` read bodies through `yak_mentions`.
- `rename`/`rename-herd`, `mv`, `promote`, `rename-attachment` call `relocate::run`; removed `rewrite_links_to`, `dok_move`'s `fix`, `replace_link`, `replace_path_token`, and the `refs::rewrite` loop in `rename_many_locked`.

Next: integration matrix in `tests/`, docs, farm-copy check.

#### 2026-11-27T15:03:48Z

*relink-1*

Decision: the engine is a new module `src/relocate.rs` (`Move`, `Relocation`, `run`), not methods on `Farm`. `Farm` validates and takes the lock, then calls it. Rejected: one `Farm::relocate` method (`farm.rs` is already 6k lines, and the migration and collision repair will call the engine without a `Farm`); extending `links.rs` (it is the grammar and stays pure).

#### 2026-11-27T15:03:48Z

*relink-1*

Decision: a bare path in prose (`see yaks-1a2b/shot.png`, no link) is no longer rewritten by `rename-attachment`. The old `replace_path_token` did rewrite it. This follows the design: "a reference is a markdown link that resolves". Bare yak *ids* in prose are still rewritten on `rename`. Rejected: keeping a second, text-token rewriter for attachment paths only. The unit test `rename_attachment_moves_file_and_rewrites_links` changed to match.

#### 2026-11-27T15:03:49Z

*relink-1*

Decision: a rewritten attachment link is written canonically (`links::canonical_dest`) when the old form would not resolve from where it sits. A link in another herd's yak, or in a dok, becomes `/<herd>/yaks/<id>/<file>`. Before, `rename` left `yaks-0001/a.png` in a `yak-` herd yak, and `promote --dok` left `<id>/<file>` in the dok. A link already in farm-path form stays a farm path; a bare sibling stays bare. Rejected: always keeping the form as written, which reproduces the bug where `rename-attachment` turned `/zz/yaks/A/shot.png` into a relative `A/pic.png` inside another yak's attachment. Two unit tests changed (`rename_moves_the_attachment_dir_and_fixes_links`, `an_evidence_document_links_its_sibling_attachments_by_bare_name`).

#### 2026-11-27T15:03:49Z

*relink-1*

Decision: a pinned link (`@<rev>`) is never moved, by any command. It names the path as it was at that commit. `mv` used to rewrite the path and keep the `@rev`, which pointed at a path that never existed at that commit. A pinned link inside a moved dok is still rewritten for position (relative to root), rev kept.

#### 2026-11-27T15:03:49Z

*relink-1*

Decision: `rename-herd` moves `<old>/doks/` to `<new>/doks/` (one `Move::Path` for the directory, links following) and refuses when `<new>/doks/` already exists, rather than merging two dok trees. A single `rename` that happens to empty a herd moves no doks.

#### 2026-11-27T15:03:50Z

*relink-1*

Decision: link-typed frontmatter is edited in the raw lines (`Fields::raw`/`set_raw`), replacing only the value text, so quotes, flow lists and a source's `sources:` provenance map keep their exact shape. The keys are `parent`, `depends_on`, `sources`, `part_of`, `superseded_by` and any schema `link` field. Rejected: `Fields::set`, which reflowed the whole entry (it turned a source's provenance map into flow style).

#### 2026-11-27T15:03:50Z

*relink-1*

Decision: `RenamePlan.edits` is now `Vec<relocate::Edit>` (doc, to, yak, fields, lines, refs) instead of the yak-only `RenameEdit`. `rename` can now touch doks, attachments, sessions and sources, and its report lists them. The text output keeps its shape (`id`, `parent`, `body:L1`; non-yak docs show `-> <new path>` when they moved). `rename-attachment` now reports `links rewritten in N document(s)` instead of `yak(s)`.

[farm-copy-check](yaks-3b08/farm-copy-check.txt)

[matrix-on-base-4f09d2d2](yaks-3b08/matrix-on-base-4f09d2d2.txt)

![backrefs-path-link](yaks-3b08/backrefs-path-link.png "TUI B on zz-4800: zz-2c8a links it by path (/zz/yaks/zz-4800.md) and is now listed; yaks 0.0.41 listed only the prose mention zz-2ac6")

#### 2026-11-27T15:08:13Z

*relink-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-11-27T15:08:34Z

*relink-1*

Summary (relink-1).

Shape of the fix:

- **References read through links.** `links::yak_mentions` returns, by line, every markdown link that resolves to a yak (short form, path form, `#note`, attachment, pinned path), plus bare id mentions with link destinations masked out. `Farm::refs` and `backrefs_in` use it, so `refs`, `refs --incoming` and the TUI `B` picker see path links. The TUI code itself is unchanged.
- **One rewrite engine**, `src/relocate.rs`: `Move::{Yak, Attachment, Promoted, Path}`. `run` covers every yak (title, body, `parent`/`depends_on`, schema link fields), markdown attachment, dok, session note and source. It rewrites body links in every form (anchor kept, canonical output, pins never moved), link-typed frontmatter edited in the raw lines, and bare ids for a yak rename. It also moves the files.
- `rename`, `rename-herd` (now also `<herd>/doks/` and the `/<herd>/` segment), `mv`, `promote` and `rename-attachment` all call it. Removed `rewrite_links_to`, `dok_move`'s `fix`, `replace_link`, `replace_path_token` and the `refs::rewrite` loop in `rename_many_locked`. `links::rewrite_spans` is the one span rewriter (dest, label, image `!`); `rewrite`/`rewrite_kind` wrap it.
- The `rename-attachment` error and success lines print `<herd>/yaks/<id>/...` from the farm root (no stale `.yaks/`).

Evidence:

- `tests/relocate.rs`, 6 tests, one per rewriter plus refs, each across every link form and file kind. All 6 fail on base `4f09d2d2` ([matrix-on-base-4f09d2d2.txt](/yaks/yaks/3b/yaks-3b08/matrix-on-base-4f09d2d2.txt)) and pass now. There are also 5 engine unit tests in `relocate::tests`.
- Farm copy ([farm-copy-check.txt](/yaks/yaks/3b/yaks-3b08/farm-copy-check.txt)): `rename yaks-38dc yaks-f0f0` rewrote 31 files, then renamed back. `doctor` shows the same 3 pre-existing issues before, after and after-back. The only leftover `yaks-38dc` text is GitHub blob URLs in a CHANGELOG attachment, which are not farm links.
- TUI `B` frame: ![backrefs](/yaks/yaks/3b/yaks-3b08/backrefs-path-link.png). Yaks 0.0.41 shows 1 match on the same farm; this build shows 2.
- Gate: `cargo test -p yaks` passed (1605 passed, 0 failed), recorded by `yaks verify`. `cargo fmt --check` is clean.
- Docs: `docs/cli.md` gains a "Moving things keeps links right" section and updated `refs`/`rename`/`rename-herd`/`mv`/`promote`/`rename-attachment` text. Also updated: README `refs` row, `yaks` skill Links paragraph, clap `--help` for `refs`, `rename`, `rename-herd`, `mv`.

Follow-ups, not done:

- Collision repair and the migration should call `relocate::run` (design section 5).
- `store::attachment_link` is now unused (a warning only, kept for the TUI worker's area).

#### 2026-11-27T15:08:55Z

*relink-1*

Removed the now-unused `store::attachment_link` (its doc moved onto `attachment_link_titled`) instead of listing it as a follow-up; re-running the gate.

#### 2026-11-27T15:12:21Z

*relink-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-11-27T15:12:32Z

*relink-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIK7O5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-27T15:12:32Z

*relink-1 · kind: change*

refs, refs --incoming and the TUI backrefs see path-form yak links; rename, rename-herd, mv, promote and rename-attachment share one rewrite engine that rewrites every link form and link-typed frontmatter in yaks, attachments, doks, session notes and sources

#### 2026-11-27T15:13:11Z

*herd-unify · kind: landed · commit: 4c91ebbf4a8fa814ed358000e7f541658d861c2f · source: fb8b0cffbf1109c7ab9777852d9e45775153084d · branch: main*

landed: [4c91ebbf](https://github.com/joelgwebber/yaks/commit/4c91ebbf4a8fa814ed358000e7f541658d861c2f) [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md): one rewrite engine (src/relocate.rs) for rename, rename-herd, mv, promote and rename-attachment; refs and backrefs read yak links in every form

#### 2026-11-29T20:41:16Z

*herd-unify*

Landed as `4c91ebbf` (herd-unify). Coordinator check with its own release build: full gate 1668 passed / 0 failed, fmt clean; on a copy of the real farm `refs yaks-7e32 --incoming` lists the dok links, `rename yaks-7e32 yaks-f00d` and back leaves no old-id text and doctor at its 3 pre-existing issues. Installed to ~/.cargo/bin.
