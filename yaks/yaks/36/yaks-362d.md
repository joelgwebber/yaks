---
id: yaks-362d
title: Kind registry, schemas for every kind, one farm-wide tag vocabulary
status: shorn
type: feature
priority: 2
created: '2026-11-27T02:38:24Z'
updated: '2026-11-30T03:15:40Z'
parent: yaks-7e32
depends_on:
- yaks-8fb0
tags:
- doks
---

Sections 2 and 6 of [the design](/doks/design/one-document-model.md#2-principles): kinds registered in Rust (yak, dok, session, source, release) with path rule, identity, capabilities and default views; a field with behaviour on a kind without the capability warns, never silently inert. Schemas for every kind (built-in yak fields documented; session and source schemas applied to their files). One farm-wide tag vocabulary (its own schema file, descriptions for agents), normalized and warned for every kind, one display style (closes [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md)), `yaks tags` to print it.

#### 2026-11-30T01:30:58Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T01:30:59Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `kindreg-1` (claude-sonnet-5-5), base `1a1bed82`.

Scope: [design sections 2 and 6](/doks/design/one-document-model.md#2-principles).

- A kind registry in Rust (new `src/kinds.rs`): yak, dok, session, source, release; each with its path rule, identity, capabilities (lifecycle, notes, deps, recurrence and needs, table rows, provenance) and the special fields those capabilities give meaning to. `doctor` warns when a document carries a field with behaviour its kind lacks (`due:`/`needs:`/`parent:`/`depends_on:` on a dok, `stale_after:` on a yak, and so on), instead of the field sitting silently inert. Session and source schemas are applied to their files; `dok set --set` of a built-in that has behaviour elsewhere warns.
- One farm-wide tag vocabulary: move the `tags:` map out of `schemas/yak.md` into its own file (pick the name, e.g. `schemas/tags.md`; read the old location too until schema 11), applied to every kind: `model::normalize_tags` on dok/session tags too (`dok set --set tags=a,b` splits), the known-tag warning on every write that sets tags, `yaks tags` prints the vocabulary with descriptions (`--json`). One display style for tags in the TUI (list rows, the detail pane, the dok viewer's field rows, the Doks tab column): pick one and use it everywhere; closes [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md).
- `schemas/yak.md` may document built-in yak fields (advisory; Rust stays the source of truth).

You own: `src/kinds.rs`, `src/schemas.rs`, tag functions in `src/model.rs`, `warn_unknown_tags` and the new `tags` command in `src/main.rs`, doctor/check's schema and capability checks in `src/farm.rs`/`src/check.rs`, tag rendering in `src/tui/render.rs`, `detail.rs`, `doks_tab.rs`, `handlers.rs::frontmatter_rows`. Not: the query engine (`qtree-1` owns `filter.rs`, `find.rs`, `doks.rs`'s `--where` matcher), the index. Migrating this farm's tag map is a hand edit of the farm by the yakherd after landing: don't edit the real farm; ship reading both locations.

Evidence: tests; a TUI frame of a yak row, a yak detail and a dok in the viewer showing the one tag style (attach); doctor output on a scratch farm with misplaced fields; docs (`docs/cli.md`, `docs/tui.md`, the `yaks`, `yaks-research` and `yaks-upkeep` skills where they describe tags or schemas, clap help). Gate, fmt. Judge: the yakherd, by the frame.

#### 2026-11-30T01:31:39Z

*kindreg-1*

Started 2026-11-30T01:31:35Z. Farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-362d.md. Checkout: /Users/joel/src/yaks/.delta/worktrees/b3kt6kgkttzm/yaks.

![1-yak-list](yaks-362d/1-yak-list.png "Yak list rows: tags as #tag at the right edge")

![2-yak-detail](yaks-362d/2-yak-detail.png "Yak detail pane: Tags row as #cli #tui")

![3-doks-tab](yaks-362d/3-doks-tab.png "Doks tab: tags column as #tag")

![4-dok-viewer](yaks-362d/4-dok-viewer.png "Dok viewer: tags: field row as #design #tui")

[frames](yaks-362d/frames.txt)

[doctor-and-tags](yaks-362d/doctor-and-tags.txt "doctor on a scratch farm with a misplaced due: on a dok, and yaks tags")

#### 2026-11-30T02:55:04Z

*kindreg-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-30T02:55:31Z

*kindreg-1*

Decision: the vocabulary file is `schemas/tags.md` (`type: Dok Type`, a `tags:` map), read before `schemas/yak.md`'s old map; a tag in both takes the first description. Rejected: `schemas/tag-vocabulary.md` (longer, no gain) and migrating the real farm's map (the brief says the yakherd hand-edits it). `check`'s `similar-kinds` skips `tags` so the vocabulary is not a dok kind.

#### 2026-11-30T02:55:32Z

*kindreg-1*

Decision: one tag display style is `#tag` joined by a space (`model::tags_display`), one style in `palette::tag()` (dim magenta), on yak list rows, the detail `Tags:` row, the dok viewer's `tags:` row and the Doks tab column. Rejected: `[a, b]` (what yak rows had; looks like a YAML list) and plain `a, b`. `#` matches what the Doks tab already did, and the typed form in editors stays `a, b`. Closes the intent of [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md) (the yakherd shears it).

#### 2026-11-30T02:55:33Z

*kindreg-1*

Decision: capabilities are a flat `Cap` enum with a `BEHAVIOUR` table (field -> capability) in `src/kinds.rs`, not per-kind field lists of "forbidden" keys. A field warns only when it has behaviour somewhere and the kind lacks that capability: `parent`/`depends_on` (deps), `due`/`every`/`wake`/`regrown`/`needs` (recurrence), `verify`/`prs` (lifecycle), `stale_after`/`verified` (freshness). Generic names (`status`, `priority`, `source`) stay plain data on every kind, so no false positives; the real farm's `doctor` gained no findings. Rejected: warning on every key a kind does not "own" (the dok schema mechanism already does that for undeclared fields).

#### 2026-11-30T02:55:34Z

*kindreg-1*

Decision: `dok set --set tags=...` and `dok new` normalize through `farm::normalize_tags_field` (split on comma and whitespace, dedupe, written as a list of strings); only the `tags` key. The known-tag warning on dok writes runs in the CLI (`print_schema_warnings`) when the write set `tags`, like yak writes, not in the Farm method. Rejected: normalizing inside `Fields::set` (that would change every key's parse) and warning on every dok write (noise for an old unknown tag).

#### 2026-11-30T02:55:35Z

*kindreg-1*

Decision: sessions and sources are checked by `kinds::documents` + `schemas::check_document`: a session note against `schemas/session-review.md`, a source against `schemas/source.md`, each with its kind's own fields exempt from the "does not list" warning. Sources enter as `Dok`s built from `sources::list`'s fields (the directory listing, so the sibling dirs are not walked). The yak check now passes `t.fields` (not `t.extra()`) with `YAK.own_fields`, so `schemas/yak.md` may document a built-in like `priority`; before, built-ins were never checked.

#### 2026-11-30T02:55:36Z

*kindreg-1*

Done. Shape: `src/kinds.rs` (registry, capabilities, `inert_fields`, `documents`); `schemas::vocabulary`/`check_document`; `Farm::doctor` checks every kind and malformed tags on every kind; `normalize_tags_field` on dok writes; `yaks tags [--json]`; `model::tags_display` + `palette::tag` on every TUI surface. Docs: `docs/cli.md` (tags, kinds, doctor, tag warning, schemas), `docs/tui.md` (one tag style, Doks tab, tag picker), skills `yaks` and `yaks-research`, clap help for `tags` and the tag flags.

Evidence attached to this yak: four rendered frames (yak list row, yak detail, Doks tab, dok viewer; `.png` plus `frames.txt`) and `doctor-and-tags.txt` (doctor on a scratch farm with `due:` on a dok and an unknown tag; `yaks tags`). Tests: `tests/kinds.rs` (6 integration tests), unit tests in `kinds.rs`, `schemas.rs`, `model.rs`; three TUI snapshots and `tests/snapshots/cli__headless_session.snap` updated for `#tag`; `tests/relocate.rs` used `depends_on` on a dok, now `superseded_by`; `tests/tag_warn.rs` wording. `cargo test --workspace` and `cargo fmt --check` clean; `yaks verify` PASS. Not done: `yaks-bd59` is not shorn (not mine); the real farm's tag map is untouched (still read from `schemas/yak.md`).

#### 2026-11-30T02:55:45Z

*kindreg-1 · kind: ask · needs: human*

asked: needs human

Work is committed and verified (PASS). [yaks-362d](/yaks/yaks/36/yaks-362d.md) cannot be shorn while its child [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md) (tag display consistency, which this change delivers: #tag everywhere) is hairy, and the brief forbids me to shear another yak. Please shear [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md) (or tell me to), then yaks shorn [yaks-362d](/yaks/yaks/36/yaks-362d.md) --change '...' (my suggested line is in my last-but-one note).

#### 2026-11-30T02:56:17Z

*herd-unify · kind: landed · commit: 3aa6bed5952234cceac3c6f89105eb7c2d64bebe · source: a1bd21b9d98dc852aeae9d5cc4cd14cea8d4f37f · branch: main*

landed: [3aa6bed5](https://github.com/joelgwebber/yaks/commit/3aa6bed5952234cceac3c6f89105eb7c2d64bebe) [yaks-362d](/yaks/yaks/36/yaks-362d.md): kind registry, schemas for every kind, one farm-wide tag vocabulary, one tag style

![k](yaks-362d/k.png "Yakherd check: the Hairy view on a copy of the real farm with the one #tag style")

#### 2026-11-30T03:15:30Z

*herd-unify*

Landed as `3aa6bed5` (herd-unify). Coordinator check with its own build: full gate 1697 passed / 0 failed, fmt clean; on a copy of the real farm `yaks tags` lists the vocabulary with use counts across yaks and doks, doctor finds nothing new, and the Hairy view shows `#tag` on every row (frame attached). Answering kindreg-1's ask: [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md) is what this yak did, so both shear together.

Follow-up for the yakherd: move this farm's tag map from `schemas/yak.md` to `schemas/tags.md` (both are read until schema 11).

#### 2026-11-30T03:15:31Z

*herd-unify · kind: answer · needs: agent*

Yakherd: shearing [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md) with it (this yak did that work).

#### 2026-11-30T03:15:32Z

*herd-unify · kind: pickup*

picked up

Yakherd shears it with [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md).

#### 2026-11-30T03:15:40Z

*herd-unify · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T03:15:40Z

*herd-unify · kind: change*

Tags work the same on every kind: one farm-wide vocabulary with descriptions (`schemas/tags.md`, `yaks tags`), split and checked on doks too, and shown as `#tag` everywhere in the TUI; doctor warns when a dok carries a field only a yak acts on, and checks sessions and sources against their schemas.
