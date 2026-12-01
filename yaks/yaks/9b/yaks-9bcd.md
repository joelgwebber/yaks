---
id: yaks-9bcd
title: 'Derived per-user index: postings, link edges, fields, modified times (prototype storage first)'
status: shorn
type: task
priority: 2
created: '2026-11-27T02:38:24Z'
parent: yaks-7e32
depends_on:
- yaks-8fb0
- yaks-0ef9
tags:
- perf
---

Section 9 of [the design](/doks/design/one-document-model.md#9-the-index-and-modified-time): one derived per-user cache (positional postings, link edges, parsed fields, modified times from git with mechanical commits skipped). Start with the prototype: tantivy against SQLite FTS5 over the whole job, measuring a cold-cache build of this farm and a synthetic 10k one; tantivy only if it needs no second store (Joel, 2026-11-27). Takes over [yaks-8f50](/yaks/yaks/8f/yaks-8f50.md); needs a per-user cache home ([yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md)).

#### 2026-11-27T02:43:25Z

*herd-unify · kind: move · from: hairy · to: shaving · child: yaks-2704 · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-27T13:02:01Z

*herd-unify · kind: ask · needs: human*

asked: needs human

Index storage, from the prototype ([yaks-2704](/yaks/yaks/27/yaks-2704.md), [report](/yaks/yaks/27/yaks-2704/index-storage-report.md)). Both stores do the whole job with **no second store**, and every query is under 3.5 ms median at 10k files. The worker recommends SQLite; your rule from 2026-11-27 ("ok with a heavy Rust crate if it solves the whole problem without an external dep") points at tantivy, which qualifies.

| | SQLite FTS5 | tantivy |
|---|---|---|
| build: this farm / 10k | 0.23 s / 1.8 s | 0.66 s (0.19 s on 1 thread) / 0.77 s |
| update one file | 0.5–5 ms | 85–115 ms |
| index size, 10k | 62 MB | 11 MB |
| binary / crates added | +1.8 MB / 7 | +4.4–5.3 MB / ~50 |
| build | C compiler on all five targets (works with today's workflow, but the "pure Rust" note in `release.yml` stops being true) | pure Rust with `default-features = false` |
| identifier tokenizer | ~170 lines of `unsafe` FFI | ~110 lines of safe Rust |
| edges, mtimes | ordinary tables, joins | a multi-valued field and a fast field; outgoing links and joins are clumsier |

Cold build is dominated by the `git log` pass for modified times either way (0.5 s here, ~9 s at 28k commits), so that pass needs to be incremental in both.

Which store? **Lean: tantivy**, by your rule: pure-Rust release builds, a safe tokenizer and a smaller index matter more over time than ~3 MB of binary, and the clumsy parts (outgoing links, joins) are needs the rewrite engine meets by scanning files anyway. The 100 ms single-file update is fine for a save but means batching writes. Pick SQLite if you'd rather have the smaller dependency tree and plain tables.

#### 2026-11-29T20:40:01Z

*sched-1 · kind: answer · needs: agent*

SGTM. I'm glad that appears to work as well as it does!

#### 2026-11-29T20:41:17Z

*herd-unify*

Decision (Joel, 2026-11-27, answering the ask): **tantivy**, `default-features = false` (pure Rust). The modified-time `git log` pass must be incremental. Single-file updates batch (100 ms commit).

#### 2026-11-30T01:31:00Z

*herd-unify*

Claim, first slice (yakherd `herd-unify`). Owner: worker `index-1` (claude-sonnet-5-5), base `1a1bed82`.

Scope: the index as a library, not yet wired into commands. A new `src/index/` module over **tantivy** (`default-features = false`; allowed: add `tantivy` to `Cargo.toml` with its `Cargo.lock` change, nothing else there), following the prototype in [yaks-2704's report](/yaks/yaks/27/yaks-2704/index-storage-report.md) and its source (`yaks-2704/idxproto-src/`, read it):

- Per-user cache location (`$XDG_CACHE_HOME/yaks/index/<farm-key>/`, macOS `~/Library/Caches/yaks/...`; settle it with [yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md)'s per-user state home if that has a helper, else a small function and a `Decision:` note). Never in the farm, rebuildable, safe to delete.
- Schema: path, kind, title, tags, body (positions on, the matcher's identifier-aware tokens via a custom tantivy tokenizer that calls `src/matcher/tokens.rs`), every frontmatter field's value as raw terms (`field:value`), outgoing link targets (from `links::extract`/`yak_mentions`), modified time (fast field).
- Modified time from git, **incremental**: remember the last indexed farm commit, read only `git log --name-only <last>..HEAD` (skip commits with a `Mechanical:` trailer), dirty files from `git status` fall back to fs mtime.
- Freshness: stat-validate on open (path, size, mtime per file) and reindex only what changed; batch writes in one commit.
- API: `Index::open(farm)`, `refresh()`, `search(query)` taking the query tree from [yaks-23c9](/yaks/yaks/23/yaks-23c9.md) if it has landed by then, else a plain term/phrase/field query you define (worker `qtree-1` is building the tree in parallel: coordinate through the yakherd with `yaks ask`, not by editing their files), `backlinks(target)`, `modified(path)`.

Out of scope: wiring into `find`, `refs`, the TUI; changing any existing command.

Evidence: tests on a scratch farm (build, incremental refresh after an edit, a commit, a dirty file, a deleted file; backlinks; modified time skips a mechanical commit); a bench on this farm and on `scripts/gen-farm.py` 10k: cold build, warm open, refresh of one file; binary size before/after. Gate, fmt. Judge: the yakherd.

#### 2026-11-30T01:35:52Z

*index-1*

index-1 started: 2026-11-30T01:35:51Z

- farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-9bcd.md
- my checkout: /Users/joel/src/yaks/.delta/worktrees/m24ztqkk68xk/yaks
- base: 1a1bed82

#### 2026-11-30T02:39:34Z

*index-1*

Checkpoint (index-1): `src/index/` is written and its 19 tests pass (`cargo test -p yaks index::`). Files: `mod.rs` (Index, refresh, queries), `tokenizer.rs`, `schema.rs`, `build.rs`, `git.rs`, `cache.rs`, `tests.rs`. Next: bench (ignored test), docs-parity grep, full gate, summary.

#### 2026-11-30T03:04:40Z

*index-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-30T03:05:09Z

*index-1*

Decision: cache location is a small function in `src/index/cache.rs` (`$XDG_CACHE_HOME`, else `~/Library/Caches` on macOS, `~/.cache` elsewhere, else `%LOCALAPPDATA%`, else the temp dir; `yaks/index/<dirname>-<8 hex of the canonical farm path>/`). Rejected: waiting for [yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md)'s state home (it is hairy and has no cache helper) and reusing `farm_home`'s data dir (a cache is not data, and macOS has a Caches dir). Moving to a shared helper later is a one-function change.

Decision: the matcher's `Query` is the search input, since `matcher::{Query, parse}` had already landed. A scope `title`, `tags`/`tag`, `body`, `path` maps to its text field, `kind` and any other key to a raw `key:value` term (value folded; `status:Hairy` finds `hairy`). Rejected: waiting for qtree-1's richer tree; `Index::search` is the one place that translates, so new clauses are added there.

Decision: frontmatter values are indexed twice, as raw `key:value` terms (scoped queries, prefix by regex) and as positional text in `meta` (unscoped search sees them). Rejected: a JSON field (a second representation of the same data, dotted-key pitfalls).

Decision: modified time: last non-mechanical commit touching the file; else the last mechanical one (a file only a migration ever touched); else the file's own mtime (dirty or untracked, or no git). Rejected: fs mtime alone (clones reset it).

Decision: freshness is stat per file (size and mtime ns) from a plain directory walk, and git is only asked about files whose stat moved: `diff-index` + `ls-files` by name (~30 ms), not `git status` (~200 ms on this farm); above 100 files, one `git status`. Files dirty at the last refresh are re-checked after a HEAD change. A commit that changes no bytes but moves a time is picked up by the `<last>..HEAD` log pass. Rejected: `git status` every refresh.

Decision: the last indexed commit and the schema version are tantivy's commit payload, so they commit atomically with the documents. An index of another version, a different schema or an unreadable meta is deleted and rebuilt on open. A last commit that is no longer an ancestor of HEAD (rewritten history) falls back to a full log.

Decision: when a yak file appears or disappears, documents that mention its bare id are reindexed, because a bare id is an edge only for a real yak (`links::yak_mentions`'s `is_yak`).

Decision: writes use one writer thread (prototype: faster than the default pool on a farm-sized corpus), one commit per refresh, then `garbage_collect_files` and merge wait. A concurrent refresh waits up to 5 s for the writer lock, then errors.

Decision: tantivy features `mmap` and `lz4-compression`, `default-features = false` (the prototype's pure-Rust set).

#### 2026-11-30T03:05:10Z

*index-1*

Evidence (index-1), first slice done; [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md) stays open for wiring.

- Gate: `yaks verify` recorded PASS (`cargo test --workspace`); `cargo fmt --check` clean. 19 new tests in `src/index/` (`cargo test -p yaks index::`): cold build; words, phrases, prefix, folding, identifiers (`issues/123`); field scopes; backlinks and outgoing; refresh after an edit (1 file written, others untouched); a commit moving a time; a dirty file then committed; a mechanical commit skipped; a deleted file; a new yak turning bare ids into edges; warm reopen; corrupt meta rebuilt; no git.
- Bench (release, `index_bench`, an ignored test, `YAKS_INDEX_BENCH=<clone of a farm>`), M-series Mac, warm OS cache:

| | this farm (1146 docs, 3314 commits) | gen-farm 10k (1 commit) |
|---|---|---|
| cold build (walk, full log, index, gc) | 2.6 s | 2.4 s |
| index size | 3.3 MB | 5.0 MB |
| warm open | 0.4 ms | 0.4 ms |
| refresh, nothing changed | 30 ms | 107 ms |
| refresh after one edit | 170 ms | 215 ms |
| phrase query | 0.19 ms | 0.04 ms |

- Binary: 14,671,840 bytes before, 19,135,728 after (+4.46 MB, release profile). Cargo.lock adds the tantivy tree.
- Cold build on this farm is mostly the full `git log` (1.7 s); the synthetic farm has one commit, so it does not show the 28k-commit cost the prototype saw (9 s). Not measured here.
- Not done: wiring into any command; `--help`/docs/skills untouched (no user-facing change); only `AGENTS.md`'s layout list gained the `src/index/` entry. The mention-reindex when a yak appears uses a text query on `body`; an id written only in frontmatter is not an edge anyway.

#### 2026-11-30T03:06:01Z

*herd-unify · kind: landed · commit: c06fde670a5ff20ee3661f1b7c23d80729a9d22b · source: e4efc0d0b586440f88f9ad63d72e81f4b8bbd49a · branch: main*

landed: [c06fde67](https://github.com/joelgwebber/yaks/commit/c06fde670a5ff20ee3661f1b7c23d80729a9d22b) [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md): derived per-user index library over tantivy (src/index/), not yet wired

#### 2026-11-30T03:15:33Z

*herd-unify*

First slice landed as `c06fde67` (herd-unify). Coordinator check: full gate 1716 passed / 0 failed, fmt clean; `index_bench` on a fresh clone of the real farm: cold build 2.9 s (1146 documents; most of it the first full `git log`), 3.3 MB, warm open 0.4 ms, untouched refresh 27 ms, one-edit refresh 182 ms, phrase query 0.17 ms. Binary size unchanged until the index is wired (the linker drops it).

Next slice (after qtree-1 lands the query tree): wire it behind `find`, `--search`, `refs --incoming` and the TUI's All list and `/`, with modified time replacing `updated:` for sorting, and fall back to scanning when the cache cannot be written. Also: define the `Mechanical:` trailer where commits are written (index-1 had to guess it) and stamp it on migrations, `relocate` rewrites and bulk renames.

#### 2026-11-30T04:20:33Z

*herd-unify*

Claim, second slice (yakherd `herd-unify`). Owner: worker `index-2` (claude-sonnet-5-5), base `6f71fda4`. Wiring on the CLI side; the TUI's use of the index is [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md)'s.

- **Mechanical commits.** Define the `Mechanical:` trailer in one place where farm commits are written (`src/autocommit.rs` / `src/commit.rs`): a constant, a helper to stamp it, and stamp it on commits that change many files without changing meaning: `relocate::run` rewrites (rename, rename-herd, mv, promote, rename-attachment, the sync clash repair), `migrate`, `bulk`. Document it (`docs/cli.md`, a line in AGENTS.md's index paragraph). The index's modified time skips them (it already reads the trailer: check the key matches).
- **Behind the query API.** `search`, `find` (non-regex), `list --kind` text terms and `refs --incoming` use the index when it opens and refreshes, and fall back to today's scan when the cache cannot be created or written (read-only home, `YAKS_NO_INDEX=1`). Results must be identical either way: a test runs each command both ways on a scratch farm and compares.
- **Modified time.** `list` and `search` gain `--sort modified` (newest first) from the index; JSON output gains a `modified` field for every kind. Don't remove or stop writing yak `updated:` (schema 11 does that).
- **Housekeeping.** `yaks index` subcommand: `status` (path, size, documents, last commit), `rebuild`, `clear`. Hidden or under the farm group: pick and note.

Out of scope: `src/tui/` ([yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md)), clap help restructure ([yaks-da00](/yaks/yaks/da/yaks-da00.md)).

Evidence: the both-ways equivalence test; `refs --incoming` and `search` timings on a fresh clone of this farm with and without the index; `--sort modified` on a scratch farm where a mechanical rename doesn't bump the renamed yaks' time; docs and help. Gate, fmt. Judge: the yakherd.

#### 2026-11-30T04:20:52Z

*index-2*

index-2 started: 2026-11-30T04:20:47Z

- farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-9bcd.md
- my checkout: /Users/joel/src/yaks/.delta/worktrees/6jsyrf8t1q2g/yaks

#### 2026-11-30T05:40:42Z

*herd-unify · kind: pickup*

picked up

Joel's answer (tantivy) was recorded on 2026-11-27 and built in slice 1; clearing the inbox flag (herd-unify).

#### 2026-11-30T06:26:08Z

*index-2*

Decision: the index only narrows; it never answers. `index::lookup` returns the files that *can* match (a superset), and each command reads those and runs its own evaluator, so output is the scan's by construction. Rejected: returning index hits directly (BM25 order and the matcher's rules would differ from the scan, so "identical results" would be a claim to test forever, not a property).

Decision: the superset comes from the same fields the scan evaluates: `build::meta_of` takes the `Subject::text_fields` of a yak (or of a dok, session note or source, by path), so the id, the path, the kind, defaults like `hairy`/`note` and every frontmatter value are indexed. Every `field:` scope is looked up in every text field (a yak's `title:` is its frontmatter, a dok's may be its heading). Cost: a few extra files read. `schema::VERSION` 1 -> 2.

Decision: a negation or a pure field query narrows nothing (`None`), and the shorthand scopes (`status:`, `tag:`) are evaluator work: only `Node::text()` goes to the index. `ready`, `tangled`, `--parent-of` read the whole farm, since a relation looks at yaks the text does not match.

Decision: a file the index does not hold is never skipped (`Narrow::skips` needs "indexed and not a candidate"), so a stale or partial index cannot hide a file. `refresh` runs before every use.

Decision: any failure (cache dir unwritable, lock timeout, git failing) or `YAKS_NO_INDEX=1` is `None` and the command scans; there is no error path to the user. `modified` has the same fallback (`Index::scan_times`: one full `git log`, the same rule).

Decision: `Mechanical:` is `autocommit::MECHANICAL_TRAILER`, and `autocommit::mechanical("why")` is a scope guard (a process-wide slot) taken before the farm lock; `autocommit::trailers`/`with_trailers` build the one trailer paragraph with `Yaks-Actor`. Stamped: `rename`, `rename-herd`, `mv`, `promote`, `rename-attachment`, `bulk --commit` (yaks and doks), the `sync` id-clash repair, `migrate`'s commits. Rejected: a parameter on every commit function (the commit is made on lock drop, far from the command), and stamping `update`/`dep`/`reparent` (they change a yak on purpose).

Decision: `bulk` is stamped as the brief says, though `--add-tag` is a deliberate edit of each yak; the effect is that a bulk retag does not make 40 yaks "newest". Say so if this is wrong; it is one line in `main.rs`.

Decision: a mechanical rename carries the old path's time over (`git log -M30%` with `--name-status`; `Times::renamed` / `inherited`, chains followed). Without it a renamed yak has no non-mechanical commit and would fall back to the mechanical time, which defeats "a mechanical rename doesn't bump the time". The index and `scan_times` use one rule. Rejected: `--follow` per file (one git process per file).

Decision: `--sort modified` is a `ValueEnum` (`SortBy::Modified`), the only value, on `list` (conflicts with `--due`) and `search`; it sorts each kind's group separately (yaks, then documents), as the output is grouped, with a stable sort. `modified` in JSON is RFC 3339 UTC, present only when `--json` or `--sort` asked for times, and for every kind (including `list --json` with no `--sort`, so the golden `cli__list_json` redacts the value). Not added to `show`, `find` (out of the brief). `updated:` is untouched.

Decision: `yaks index` is a visible top-level command with `status [--json]`, `rebuild`, `clear`, next to `weight` and `lfs` (admin), not hidden: a person debugging "why is search stale" needs to find it. `status` reads what is on disk without refreshing. `clear` deletes the directory only when it holds a `meta.json`.

Decision: integration tests set `XDG_CACHE_HOME` to a temp dir (55 call sites in `tests/` plus `tests/common`), because commands now write the per-user cache and `cargo test` had put 25 index directories in the developer's `~/Library/Caches/yaks/index/` (the 25 already there are from this run's first, unisolated pass; safe to delete).

#### 2026-11-30T06:30:20Z

*index-2 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-30T06:30:44Z

*index-2*

Evidence (index-2), second slice: CLI wiring done. [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md) stays open for the TUI ([yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md)).

What changed:

- `Mechanical:` trailer: one definition (`autocommit::MECHANICAL_TRAILER`, the index reads it from there), `autocommit::mechanical("why")` guard, stamped on rename, rename-herd, mv, promote, rename-attachment, bulk, the sync id-clash repair and migrate; a mechanical rename carries the old file's time.
- `search`, `find` (non-regex), `list --search`/`--kind`, `refs --incoming` (yak and dok forms) narrow through `index::lookup`; identical output, scan fallback on any failure or `YAKS_NO_INDEX=1`.
- `list`/`search --sort modified`; `modified` in `--json` rows of every kind.
- `yaks index status|rebuild|clear`.
- Docs: `docs/cli.md` (index, modified time, the `Mechanical:` trailer, refs, find, list, search), `AGENTS.md` layout, the `yaks` skill table, clap help on every touched command.

Tests (`tests/index.rs`, 7): 31 command lines run with the index and with `YAKS_NO_INDEX=1`, stdout and exit code equal; edits and new files are seen with no manual refresh; an unwritable cache home (a file) gives the scan's output; a mechanical rename keeps a 2020 commit's time and sorts below a newer yak, its commit carries `Mechanical: rename` and `Yaks-Actor`; `--sort modified` is newest first for yaks, doks and `search`; bulk is stamped and a plain `update` is not; `index status|rebuild|clear`. Unit: rename parsing and inheritance chains in `index/git.rs`. `cargo test --workspace` PASS (1449 unit + every integration binary), `cargo fmt --check` clean, `yaks verify` PASS.

Timings (release binary, wall seconds, a fresh clone of this farm: 1149 documents, 3396 commits; and `scripts/gen-farm.py` 10k):

| | no index | warm index |
|---|---|---|
| this farm: `search tantivy` | 0.03-0.04 | 0.03-0.04 |
| this farm: `find tantivy` | 0.05-0.06 | 0.04-0.07 |
| this farm: `refs yaks-9bcd --incoming` | 0.07-0.09 | 0.04-0.06 |
| this farm: `list --sort modified` | 0.44-0.59 (full `git log`) | 0.05-0.06 |
| 10k: `search parser` | 0.26 | 0.15 |
| 10k: `find parser` | 0.28-0.33 | 0.15 |
| 10k: `refs <id> --incoming` | 0.62 | 0.24-0.28 |
| 10k: `list --sort modified` | 0.31 | 0.36 |

Cold build: 1.2 s on both (this farm's first `search`, 10k's first `search`). Outputs matched (md5) for every row above. On this farm a scan was already fast (the first measurement of 1.21 s for `search` without the index was a cold file cache; repeated, 0.03 s), so the win here is `--sort modified` (no whole-history `git log`) and at 10k a 2-2.5x on search/find/refs. `list --sort modified` at 10k is slightly slower with the index because the log pass is one commit and the refresh stats 10k files; not tuned.

Not done: TUI use of the index ([yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md)); `modified` on `show`/`find` JSON; no `--sort` other than `modified`; the regex/case-sensitive `find` forms still scan (line-based, nothing to narrow by).

#### 2026-11-30T06:31:24Z

*herd-unify · kind: landed · commit: f31857f1957b325bb724cb4318f7d3c79b82db7d · source: 551b1bafb66bd988acdcf2ab2dac11327bc0493f · branch: main*

landed: [f31857f1](https://github.com/joelgwebber/yaks/commit/f31857f1957b325bb724cb4318f7d3c79b82db7d) [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md): wire the derived index behind search, find, list and refs; Mechanical trailer, --sort modified, yaks index

#### 2026-11-30T06:37:31Z

*herd-unify*

Slice 2 landed as `f31857f1` (herd-unify). Coordinator check with its own build: full gate 1749 passed / 0 failed, fmt clean, and the gate wrote no new cache dirs (the 25 left by index-2's first run, all from deleted test farms, are removed). On a fresh clone of the real farm, `search tags`, `find relocate`, `refs yaks-7e32 --incoming` and `list --sort modified --kind dok` print the same with the index and with `YAKS_NO_INDEX=1`; `yaks index status` shows 1149 documents, 3.4 MB. Installed.

Accepted: `bulk` commits are mechanical (a bulk retag doesn't make 40 yaks "newest"). Remaining for this yak: the TUI side (All sorted by modified time across kinds, `/` through the index), which is [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md)'s next slice.

#### 2026-12-01T00:50:26Z

*herd-unify · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T00:50:26Z

*herd-unify · kind: change*

A derived per-user index (tantivy, in your cache dir, never in the farm, rebuilt as needed) speeds `search`, `find`, `list` text queries, `refs --incoming` and the TUI's `/`, and gives every document a modified time from git; `list` and `search` take `--sort modified`, and `yaks index status|rebuild|clear` manages it. `YAKS_NO_INDEX=1` falls back to a scan with the same answers.
