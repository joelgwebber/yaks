---
id: yaks-9bcd
title: 'Derived per-user index: postings, link edges, fields, modified times (prototype storage first)'
status: shaving
type: task
priority: 2
created: '2026-11-27T02:38:24Z'
updated: '2026-11-30T03:04:40Z'
parent: yaks-7e32
depends_on:
- yaks-8fb0
- yaks-0ef9
tags:
- perf
needs: agent
---

Section 9 of [the design](/doks/design/one-document-model.md#9-the-index-and-modified-time): one derived per-user cache (positional postings, link edges, parsed fields, modified times from git with mechanical commits skipped). Start with the prototype: tantivy against SQLite FTS5 over the whole job, measuring a cold-cache build of this farm and a synthetic 10k one; tantivy only if it needs no second store (Joel, 2026-11-27). Takes over yaks-8f50; needs a per-user cache home (yaks-0ef9).

#### 2026-11-27T02:43:25Z

*herd-unify · kind: move · from: hairy · to: shaving · child: yaks-2704 · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-27T13:02:01Z

*herd-unify · kind: ask · needs: human*

asked: needs human

Index storage, from the prototype (yaks-2704, [report](/yaks/yaks/yaks-2704/index-storage-report.md)). Both stores do the whole job with **no second store**, and every query is under 3.5 ms median at 10k files. The worker recommends SQLite; your rule from 2026-11-27 ("ok with a heavy Rust crate if it solves the whole problem without an external dep") points at tantivy, which qualifies.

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

Scope: the index as a library, not yet wired into commands. A new `src/index/` module over **tantivy** (`default-features = false`; allowed: add `tantivy` to `Cargo.toml` with its `Cargo.lock` change, nothing else there), following the prototype in [yaks-2704's report](/yaks/yaks/yaks-2704/index-storage-report.md) and its source (`yaks-2704/idxproto-src/`, read it):

- Per-user cache location (`$XDG_CACHE_HOME/yaks/index/<farm-key>/`, macOS `~/Library/Caches/yaks/...`; settle it with yaks-0ef9's per-user state home if that has a helper, else a small function and a `Decision:` note). Never in the farm, rebuildable, safe to delete.
- Schema: path, kind, title, tags, body (positions on, the matcher's identifier-aware tokens via a custom tantivy tokenizer that calls `src/matcher/tokens.rs`), every frontmatter field's value as raw terms (`field:value`), outgoing link targets (from `links::extract`/`yak_mentions`), modified time (fast field).
- Modified time from git, **incremental**: remember the last indexed farm commit, read only `git log --name-only <last>..HEAD` (skip commits with a `Mechanical:` trailer), dirty files from `git status` fall back to fs mtime.
- Freshness: stat-validate on open (path, size, mtime per file) and reindex only what changed; batch writes in one commit.
- API: `Index::open(farm)`, `refresh()`, `search(query)` taking the query tree from yaks-23c9 if it has landed by then, else a plain term/phrase/field query you define (worker `qtree-1` is building the tree in parallel: coordinate through the yakherd with `yaks ask`, not by editing their files), `backlinks(target)`, `modified(path)`.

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
