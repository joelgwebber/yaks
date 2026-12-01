---
id: yaks-48b6
title: 'Schema 11: sharding, growing ids, sources as links, prose mentions to links, updated retired'
status: shorn
type: task
priority: 2
created: '2026-11-27T02:38:26Z'
parent: yaks-7e32
depends_on:
- yaks-3b08
- yaks-8fb0
- yaks-da00
tags:
- git
---

Section 12 of [the design](/doks/design/one-document-model.md#12-migration-and-order-of-work): the one format change. Sharding by id cascading with id length (section 4, closes [yaks-0f3a](/yaks/yaks/0f/yaks-0f3a.md)), ids growing with the herd, `sources:` as links, prose yak mentions converted to inline links and TUI autolinking dropped, the converged writer (quoting, key order), `updated:` retired, the mechanical-commit trailer. Rehearsed on a clone of this farm, applied here in place, other farms at the next release. Last; a human picks the moment (the coordinating skill's schema-bump order).

#### 2026-11-30T20:38:48Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T20:38:48Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `schema11-1` (claude-opus-5-5: the one format migration), base `b2b9c256`.

Read first: [design section 4 (ids and sharding)](/doks/design/one-document-model.md#4-ids-and-sharding), [section 5 (links)](/doks/design/one-document-model.md#5-links-and-references), [section 9 (modified time)](/doks/design/one-document-model.md#9-the-index-and-modified-time), [section 12](/doks/design/one-document-model.md#12-migration-and-order-of-work), [farm-layout-and-links](/doks/design/farm-layout-and-links.md) (how schema 9 did its layout move and link rewrite: two commits, a pure move then the rewrite, so git pairs renames at 100%), `src/migrate.rs` and `src/migrate10.rs` (the existing migrations), and the howto [/doks/howto/migrate-a-farm.md](/doks/howto/migrate-a-farm.md).

## What schema 11 changes

1. **Sharding (closes [yaks-0f3a](/yaks/yaks/0f/yaks-0f3a.md)).** A yak lives at `<herd>/yaks/<s1>/[<s2>/…]<id>.md`, the shards successive pairs of the id's hex tail, depth `floor((L-2)/2)` for an L-digit tail (one level for 4- and 5-digit ids, two for 6 and 7). Attachments stay beside the file (`.../<s1>/<id>/`). One function computes the path from the id (`store::task_path`, `artifact_dir`); every place that assumes `<herd>/yaks/<id>.md` at a fixed depth goes through it or a matching classifier: `yak_files`, `path_owner`, `mergedriver::is_yak_path`, `land::is_yak_path`, `weight::kind_of`, `preflight`, `sync::yak_id`, `address`, `links`/`locate` (stored yak links become `/<herd>/yaks/<s1>/<id>.md`, and the reader still accepts the schema-9 `/<herd>/yaks/<id>.md` form and the bare id), `relocate`, the index (`src/index/`), the TUI's yak-path checks. Grep for `YAKS_SUBDIR`, `\"yaks\"`, `.md\"` patterns.
2. **Growing ids.** `generate_id` picks the smallest tail length L ≥ 4 that keeps the herd at most 1/16 full (4 digits to 4,096 yaks, 5 to 65,536, …). Existing ids never change.
3. **`sources:` as links.** Every entry of a dok's `sources:` (and `part_of:`/`superseded_by:` on sources) is stored as a farm link `/sources/<id>.md` (today a bare `sources/<id>.md`); readers accept both. The schema `link` type is validated (the value must be a link that resolves; advisory warning like every schema check).
4. **Prose yak mentions become links.** A bare `yaks-1a2b` in prose that names a real yak becomes `[yaks-1a2b](/<herd>/yaks/<s1>/yaks-1a2b.md)`; in yak bodies and notes, doks, session notes, markdown attachments; **not** in sources (snapshots), code spans or fences, link text/destinations, headings' anchors, or frontmatter. Writers from now on: completion and `create`/`update` already store links; no writer auto-links prose (Joel, 2026-11-27). The TUI stops autolinking bare mentions (`mdrender::autolinks`) on a schema-11 farm.
5. **`updated:` retires.** The migration removes `updated:` from every yak; writers stop stamping it; everything that read it (Recent order is gone already; `recur::shorn_at`, sheds, the merge driver's `max`, JSON `updated`, the TUI sort field) reads the git modified time (the index, or `scan_times`) instead. Keep `updated` in JSON for one release, filled from the modified time, and bump the JSON contract.
6. **Converged writer.** One pass that writes every yak and dok through the substrate's canonical writer, so quoting and key order are uniform once ([yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md) made writes byte-preserving; this is the one deliberate normalization). Show the size of this diff in the rehearsal and keep it to what the converged writer actually changes.
7. **Mechanical trailer** on every migration commit (`autocommit::mechanical`), so modified times survive the migration.

## How it runs

- `yaks migrate` from schema 10 to 11, with `--dry-run` reporting counts per step. Commits: (a) the pure move into shards (100% renames), (b) the link and mention rewrite, (c) the field changes (sources links, `updated:` removal, writer normalization). Each with `Mechanical:`. `store::SCHEMA` = 11; schema-10 farms are refused by every command but `migrate`, as today; write the `.yaks/schema`-style stub or whatever schema 9 did so older binaries refuse cleanly.
- Per-machine TUI state keyed by paths (stars, saved views with `Key`s that are yak link destinations) is migrated or keyed so it survives.
- The farm's `min_version` handling stays as is; don't change config.

## Rehearsal (required evidence, not optional)

On a **fresh clone of this farm** (`git clone \"$(yaks path)\" /tmp/<you>-farm`, `YAKS_DIR` it, own `XDG_CACHE_HOME`), never the real farm:

- `yaks migrate --dry-run`, then `yaks migrate`; attach both outputs.
- `git log --stat -3`, `git show -M --stat HEAD~2 | tail` showing 100% renames for the move commit.
- `yaks doctor` and `yaks check`: no findings beyond the 3 doctor issues this farm has today (`yaks-5250`'s broken session link, `yaks-d262`'s dangling deps; list them) — any new one is a bug.
- `ls <farm>/yaks/yaks | wc -l` (shard count) and the largest shard's entry count.
- Before/after counts: path links, prose mentions (should be ~0 after outside sources/code), `updated:` lines (0 after).
- `yaks list --sort modified` top 10 before and after: same order (the mechanical trailer working).
- `refs --incoming` on two well-linked yaks ([yaks-7e32](/yaks/yaks/7e/yaks-7e32.md), [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md)) before and after: same set.
- The TUI on the migrated clone: a yak with links, a dok, All; attach frames.
- A second `yaks migrate` is a no-op.

Attach the rehearsal as one markdown report with the outputs. **Do not migrate the real farm**: the yakherd and Joel do that.

## Docs

`docs/cli.md` (`migrate`, the layout in "Which farm a command uses", link forms, modified time, `updated`), the `yaks` skill (task format example, links section, the stored link form), `/doks/howto/migrate-a-farm.md` is a farm dok: put the text you'd want there in your report instead (the yakherd edits the farm), AGENTS.md's invariants paragraph (paths), README.

Gate: `cargo test -p yaks`, `cargo fmt --check`. Judge: the yakherd, re-running the rehearsal on its own clone.

#### 2026-11-30T20:39:13Z

*schema11-1*

Started (schema11-1): `Mon Nov 30 20:39:08 UTC 2026`.

- `yaks path yaks-48b6`: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-48b6.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/w862zyhvzvf3/yaks`, base `b2b9c256`

#### 2026-11-30T21:31:02Z

*schema11-1*

Read the claim, design sections 4/5/9/12, `migrate.rs`, `migrate10.rs` and the path code. Plan, in order:

- one path rule in `store` (`yak_rel`, `yak_rel_dir`, `task_path`, `artifact_dir`) and one classifier (`store::yak_path_parts`) that `links::yak_file_parts`, `path_owner`, the merge driver, `sync`, `weight`, the index and `land`/`preflight` all use;
- `generate_id` grows with the herd;
- `updated` removed from `Task`; readers move to the git modified time;
- `sources:`/`part_of:`/`superseded_by:` written as `/sources/<id>.md`; `link` schema fields validated;
- the TUI stops autolinking bare ids;
- `src/migrate11.rs`: three commits (move, links+mentions, fields+normalization+marker), each `Mechanical:`;
- then the tests, the docs, and the rehearsal on a clone.

#### 2026-11-30T22:22:00Z

*schema11-1*

Progress (21:50Z): builds.

- Path rule: `store::shards`, `yak_rel_dir`, `yak_rel`, `task_path`, `artifact_dir`; one classifier `store::yak_path_parts` (reads the sharded and the unsharded schema-6..10 path) behind `path_owner`, `links::yak_file_parts`, merge driver, `sync`, `weight`, index; `yak_files` walks shard dirs.
- `generate_id` grows with the herd (`store::id_digits`).
- `Task::updated` removed; writers stop stamping; `recur::plan` takes the modified time; TUI detail shows `Modified:` from the index; Shorn/flat sorts by modified time; drafts' staleness is the yak's content hash; JSON `updated` filled from the modified time (contract 3).

Next: `sources:` links, TUI autolinks, `migrate11`.

#### 2026-11-30T22:46:27Z

*schema11-1*

Progress (23:00Z): `src/migrate11.rs` in; `store::SCHEMA` = 11. First full rehearsal on a fresh clone (`/tmp/s11-ev/rehearse.sh`): 3 commits (move 1285 R100; links 958 + 3751 mentions; fields), doctor = the 3 baseline findings, `list --sort modified --all` byte-identical before/after, a second `migrate` is a no-op. Found and fixed one bug on the way (a relative `yaks/yaks/<id>/x` link from the farm root was not read as the yak's attachment, so the move broke it). Now: 53 unit tests that assume the unsharded path or `updated`.

#### 2026-11-30T23:44:19Z

*schema11-1*

Decision: one path rule and one classifier. `store::yak_rel_dir` writes a yak's place (`<herd>/yaks/<s1>[/<s2>]/<id>`) and `store::yak_path_parts` reads it back, accepting the schema-6..10 unsharded path too; `path_owner`, `links::yak_file_parts`, the merge driver, `sync`, `weight`, `sessions::touched`, `preflight`/`land` and the index all go through it. A shard must be the id's own (`y/yaks/11/y-0001.md` is not a yak). Rejected: a separate "legacy" classifier for old paths (two rules to drift apart).

#### 2026-11-30T23:44:19Z

*schema11-1*

Decision: an id's tail for sharding is its alphanumeric run (a legacy dotted id `yaks-1a2b.1` shards as `1a`), and an id with a tail under 4 characters (test fixtures `t0`, `odd`) has no shard. A segment shaped like a shard is tried as a shard first, then as an id's own directory, so `t0/yaks/t0/proj/` still reads as `t0`'s attachment. Rejected: refusing short ids (they exist in tests and in `rename` targets).

#### 2026-11-30T23:44:20Z

*schema11-1*

Decision: migration commits. The schema-11 stage makes up to three commits (move, links, fields+marker), each skipped when it has nothing; every one carries `Mechanical: migrate` via the existing `migrate::commit_all`. A farm migrated from 8 gets the schema-9 move, one commit for everything 9 and 10 wrote, then the schema-11 move and fields commits; it has no links commit because the schema-9 rewrite already writes links through the writers' rule, which is the schema-11 path now. Rejected: a fixed three-commit sequence with empty commits (noise in history).

#### 2026-11-30T23:44:20Z

*schema11-1*

Decision: which bare mentions become links. A whole-token real id in markdown text: paragraphs, lists, tables, quotes, and `[[id]]` wiki aliases (the brackets go). Not: code spans/fences, headings (their slug is an anchor), link and image text, HTML, a new-shape note's italic metadata line, an old-shape note's `key: value` metadata block (`child: yaks-x`; it is text in the parser's eyes but metadata to `parse_meta`), a token beside `/ # @ \` (paths), a word holding `://` or starting `www.`, frontmatter (titles stay plain text), and sources. Rejected: converting titles (frontmatter is plain text, and `title:` is shown in lists, where a link would show as markdown).

#### 2026-11-30T23:44:46Z

*schema11-1*

Correction to the mentions Decision: an old-shape metadata block (`kind: move` ... `---`) is skipped because markdown reads its lines plus the closing `---` as a setext heading, which the heading rule already skips; there is no separate rule for it.

#### 2026-11-30T23:44:46Z

*schema11-1*

Decision: `updated` retirement. `Task::updated` is gone; an `updated:` line left in a file is an ordinary key (the migration removes them all). Readers: `recur::plan` takes the yak file's modified time (only when there is no `due:`, `regrown:` or move note); the TUI detail row is `Modified:` from the index (`-` until it answers); the Shorn tree and flat views sort by the modified time (saved views naming `updated` read as `modified`); the merge driver still takes the later of two pre-schema-11 `updated:` lines, never a clash; `store::edited` ignores a moved `updated:`; a TUI edit draft's staleness is the yak's content hash (`doks::text_hash`) instead of its stamp. JSON keeps `updated` one release, filled with the `modified` time and only where `modified` is stamped (so `create --json`, before the commit, has neither); `json::CONTRACT` 2 -> 3. Rejected: keeping `Task::updated` read-only (a second time that goes stale).

#### 2026-11-30T23:44:47Z

*schema11-1*

Decision: the converged writer is `Fields::normalized`: every entry re-rendered from its parsed value by the one quoting rule, a one-line list kept flow when it fits, a yak's built-ins in `model::CANONICAL` order; an entry is kept as written when it does not parse, carries a `#` comment, or would not read back as the same text; order is kept when the block has a comment or blank line between entries. Doks get the quoting but keep their key order; session notes and sources are not reformatted (sources are snapshots; session notes are generated and already canonical). On this farm the pass changed nothing beyond the field edits (rehearsal: the fields commit is 868 `updated:` deletions, 5 `part_of:` lines, the marker). Rejected: re-rendering every value unconditionally (would drop comments and reformat values the parser cannot read).

#### 2026-11-30T23:44:47Z

*schema11-1*

Decision: TUI autolinking of bare ids is removed outright, not gated on the farm's schema: this binary opens only schema-11 farms, where the migration has made every mention a link, so the gate would never be off. `mdrender::autolinks` keeps bare URLs. `refs::resolve` (used only there) went with it. Rejected: a schema check in the renderer (dead branch).

#### 2026-11-30T23:44:48Z

*schema11-1*

Decision: `sources:` as links. Writers (`source add --part-of`, `source mark --superseded-by`) store `/sources/<id>.md`; readers accept both forms (`sources::ref_path`; `check`'s citation scan already matched either). The migration rewrites only scalar `sources/...` entries of `sources:`, `part_of:` and `superseded_by:` (a source's provenance map in `sources:` is not a reference). Schema `link` fields are now validated (`schemas::check_links`, advisory, from `doctor`/`check` and dok writes): a yak id, a farm path that exists, an attachment, a URL, or a `code:`/`commit:` link. Rejected: validating every `sources:` entry as a link (OKF doks also hold provenance maps there).

#### 2026-11-30T23:44:48Z

*schema11-1*

Decision: `generate_id` counts the yaks of the herd it mints for (not the whole farm) and picks `store::id_digits(count)`: the smallest L >= 4 with count < 16^(L-1). Rejected: counting the farm (a small herd beside a big one would get long ids for nothing).

#### 2026-11-30T23:44:49Z

*schema11-1*

Decision: older binaries. The farm's `schema` marker says 11, so a schema-10 yaks refuses with "newer schema, upgrade" (`newer_schema_refusal`). A farm that still carries the schema-9 stub `.yaks/schema` gets it bumped to 11 too. Per-machine TUI state needs no migration: stars and saved views key a yak by its bare id and an attachment by `<id>/<name>`, neither of which carries a path; a saved view's `sort_by: updated` reads as `modified`. Rejected: a stub file per shard or herd (nothing reads one).

#### 2026-11-30T23:51:15Z

*schema11-1*

Rehearsal (final binary, fresh clone of the farm): [the report](yaks-48b6/schema11-rehearsal.md), with frames and the script attached beside it.

- 3 commits, all `Mechanical: migrate`; the move is 1286 renames, every one R100.
- doctor: the same 3 findings as before; `check` identical modulo shard paths.
- 252 shards, the largest holds 14 entries; `yaks/yaks/` has 252 entries (1059 before).
- `updated:` lines 869 -> 0; 3751 bare mentions made links in 681 files.
- `list --sort modified --all` byte-identical before and after; `refs --incoming` for [yaks-7e32](/yaks/yaks/7e/yaks-7e32.md) and [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md) lose nothing and gain the doks whose mention became a link.
- A second `migrate`: "nothing to migrate", no commit.

#### 2026-11-30T23:51:29Z

*schema11-1*

Text for the yakherd to put in `/doks/howto/migrate-a-farm.md` (a farm dok, not mine to edit), after the schema-9 paragraph:

> **Schema 11** ([yaks-48b6](/yaks/yaks/48/yaks-48b6.md)) shards the yak files and converts every mention to a link. Like schema 9 it refuses with uncommitted changes, a merge in progress or a branch behind its upstream, and makes its own commits: up to three, the move (every yak file and attachment directory to `<herd>/yaks/<s1>/`, all 100% renames), the links (yak links at their new paths, bare `yaks-1a2b` in prose made `[yaks-1a2b](/yaks/yaks/1a/yaks-1a2b.md)`), then the fields (`sources:`/`part_of:`/`superseded_by:` as `/sources/<id>.md`, every `updated:` removed, frontmatter through the one writer) with the marker. Each carries `Mechanical: migrate`, so `--sort modified` and the TUI's All keep their order. Rehearse it on a clone (the report on [yaks-48b6](/yaks/yaks/48/yaks-48b6.md) lists the checks: `list --sort modified --all` identical before and after, doctor's findings unchanged, a second run a no-op), then the same order as schema 9: everyone syncs and has the new binary, `yaks migrate --dry-run` against the rehearsal's numbers, `yaks migrate`, `yaks doctor`, `yaks sync`, every machine fast-forwards and restarts `yaks tui`. A schema-10 yaks refuses the farm afterwards with "newer schema, upgrade". For this farm the rehearsal numbers were 869 files and 190 attachment dirs moved, 958 links moved and 3751 mentions linked in 681 files, 50 source entries, 869 `updated:` lines.

#### 2026-11-30T23:56:42Z

*schema11-1*

Done, ready for the yakherd: commit `3fc6433c` on this worker's `main` (base `b2b9c256`), 113 files. Gate: `cargo fmt --check` clean, `cargo test -p yaks` 1795 passed, 0 failed. Docshots regenerated. The real farm is untouched apart from this yak's notes and attachments. Text for the migrate howto is in an earlier note. Landing it needs leak-1's `tests/` work merged beside mine; the files I touched under `tests/` are listed in the commit.

#### 2026-11-30T23:57:07Z

*herd-unify · kind: landed · commit: 4ae995435f762f9f475bb12030b2bb22472672db · source: 3fc6433cac6e68a4c4ef19f2761d328a6910fcf9 · branch: main*

landed: [4ae99543](https://github.com/joelgwebber/yaks/commit/4ae995435f762f9f475bb12030b2bb22472672db) Schema 11: shard yak files, link mentions and sources, retire updated ([yaks-48b6](/yaks/yaks/48/yaks-48b6.md))

![s11-yak](yaks-48b6/s11-yak.svg "Yakherd check: TUI on a schema-11 clone of the real farm (Modified from git, sharded links resolve)")

#### 2026-12-01T00:10:17Z

*herd-unify*

Landed as `4ae99543` (herd-unify), merged cleanly over leak-1 (ac9523cc). Gate: 1795 passed, 0 failed, fmt clean, no cache leak. Coordinator rehearsal on a fresh clone (before state read by the installed 0.0.42): migrate took 4.2s, 3 commits all `Mechanical: migrate`; the move commit is 1297 R100 renames; 869 yaks sharded, 191 attachment dirs, 959 links moved, 3758 mentions linked, 50 source entries as links. doctor identical (3 pre-existing). list --sort modified --all order identical (869 rows). refs --incoming on 7e32/3b08/48b6/9bcd: nothing lost; gains are the newly linked mentions. Second migrate: nothing to migrate, no commit. TUI frame attached. The real farm is NOT migrated: Joel runs it.

#### 2026-12-01T00:50:26Z

*herd-unify · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T00:50:26Z

*herd-unify · kind: change*

Schema 11 (run `yaks migrate` once per farm, after every machine has this yaks): yak files are sharded by id (`<herd>/yaks/<s1>/<id>.md`, so a big herd stays under GitHub's 1,000-entry directory listing), new ids grow longer as a herd fills, bare yak ids in prose become links, `sources:` entries are `/sources/<id>.md` links, and `updated:` is retired: the modified time is git's, shown as `Modified:` in the TUI. The migration is three commits, each marked `Mechanical:`, so no file looks newly edited.
