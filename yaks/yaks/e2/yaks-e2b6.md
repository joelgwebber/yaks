---
id: yaks-e2b6
title: 'migrate 10: links to a source''s removed original file are left broken'
status: shorn
type: bug
priority: 2
created: '2026-11-29T21:56:21Z'
tags:
- links
- doks
---

Found on the household farm (hearth-webber, hearth-ab55): after the schema-10 migration, `yaks doctor` reported 99 broken links of the form `/sources/<id>/<Original-Name>.md`.

Cause, in `src/migrate10.rs`: when a source's original is markdown or plain text and identical to `extracted.md`, `plan` deletes the original (`remove.push(f)`) and the text becomes `sources/<id>.md`. But `rewrite_ref` only rewrites `source.md`, `extracted.md` and `files/...`. A link to the original's own name falls through to `_ => return None`, so it is left pointing at a deleted file.

Fix: record each removed original's name on its `Ref`, and rewrite `sources/<name>/<that file>[#frag]` to `sources/<name>.md[#frag]`. Add a test next to `references_follow_and_pins_and_code_stay`. The farm was repaired by hand in hearth-webber 42d6813 (99 links in 6 doks).

#### 2026-12-01T00:50:39Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T00:51:00Z

*herd-unify*

Claim (yakherd `herd-unify`), pre-release: farms still on schema 9 go through `migrate10` on their way to 11, so this fix ships before the release that migrates other people's farms. Owner: worker `m10src-1` (claude-sonnet-5-5), base `4ae99543`.

Scope: `src/migrate10.rs` only (plus its tests). Record each removed original's file name on its `Ref`, and have `rewrite_ref` rewrite `sources/<name>/<that file>[#frag]` (every link form `rewrite_ref` already handles: `/sources/...`, relative, pinned) to `sources/<name>.md[#frag]`, mapping the fragment the way `extracted.md` fragments are mapped.

Out of scope: `migrate11.rs`, `doctor`, any repair command for farms already migrated (hearth-webber was repaired by hand).

Evidence: a test next to `references_follow_and_pins_and_code_stay` with a source whose markdown original is identical to `extracted.md` and a dok linking the original (with and without a fragment), migrated 9 -> 11 through `yaks migrate`, then `doctor` clean. Gate: `cargo test --workspace`, `cargo fmt --check`.

#### 2026-12-01T00:51:23Z

*m10src-1*

Start 2026-12-01T00:51:19Z. yak path: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/e2/yaks-e2b6.md. Checkout: /Users/joel/src/yaks/.delta/worktrees/yj42vqa3ha7v/yaks

#### 2026-12-01T01:08:06Z

*m10src-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-01T01:14:23Z

*m10src-1*

Decision: a removed original's link maps to `sources/<name>.md[#frag]` with the fragment kept verbatim.

Rejected:

- Mapping the fragment through `headings` as for a directory source's `extracted.md`: a file source's text *is* the original, byte for byte, so its anchors are unchanged.
- Rewriting any unknown file name under a converted source: that would also swallow links to originals that are kept (`shot.png`).

Decision: match the link's file name after `percent_decode`, since links to originals with spaces are stored percent-encoded (`percent_encode_path`).

#### 2026-12-01T01:14:24Z

*m10src-1*

Summary: `Ref` in `src/migrate10.rs` now records `removed_original` (the file `plan` pushes to `remove` because it equals the text). `rewrite_ref` rewrites `sources/<name-or-id>/<that file>[#frag]` (`/`, relative and bare-id forms; pinned `@rev` stays) to `sources/<name>.md[#frag]`.

Evidence:

- New unit test `a_link_to_a_removed_original_follows_the_text` (plain, fragment, relative, bare id, pinned, kept image): passes.
- Scratch farm at schema 9 with `file: Original-Name.md` identical to `extracted.md`, a dok linking it with and without `#page`, migrated 9 -> 11 with `./target/release/yaks migrate` (`YAKS_DIR` on the scratch farm): links became `/sources/2026-01-01-aaaaaaaa-page.md` and `...-page.md#page`; `yaks doctor` then printed "All clear: no farm-integrity issues found."
- `cargo fmt --check` clean. `yaks verify yaks-e2b6` PASS.
- A full `cargo test --workspace` run once failed `tests/sources.rs` (`git commit failed (signal: 13 (SIGPIPE)) ... could not read IPC response`, unrelated to migrate); re-run alone passes 2/2.

#### 2026-12-01T01:14:25Z

*m10src-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIpNBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T01:14:25Z

*m10src-1 · kind: change*

Migrating a farm to schema 10 now rewrites links to a source's removed original file (`/sources/<id>/Original-Name.md`, with or without a fragment) to the source's new `.md` file, instead of leaving them broken.

#### 2026-12-01T01:14:44Z

*herd-unify · kind: landed · commit: 2cdc92d69479b608f3a9c666cab7dd97c07e570a · source: 6ccf7536124b9fb22f4e78fba63eaf6a69569e2f · branch: main*

landed: [2cdc92d6](https://github.com/joelgwebber/yaks/commit/2cdc92d69479b608f3a9c666cab7dd97c07e570a) yaks-e2b6: migrate10 rewrites links to a source's removed original file
