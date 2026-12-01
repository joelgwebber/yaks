---
id: yaks-23c9
title: One query tree and one matcher for search, filters, find, bulk and the TUI
status: shorn
type: feature
priority: 2
created: '2026-11-27T02:38:23Z'
updated: '2026-11-30T04:19:59Z'
parent: yaks-7e32
depends_on:
- yaks-8fb0
tags:
- cli
- search
---

Section 8 of [the design](/doks/design/one-document-model.md#8-queries-and-search): one query tree (text terms, phrases, `-word`, field scopes, `--where` operators, relations ready/tangled/parent-of) and one matcher (NFC, case folding, accent folding with offset maps via `unicode-normalization` / `unicode-segmentation`; identifier-aware tokens). Behind `--search`, `find`, `list --kind/--where`, `bulk` on any kind, `dok query`, the TUI `/`, pickers and completion. A dotted `--where` path is an error (from [yaks-dca5](/yaks/yaks/dc/yaks-dca5.md)). Absorbs [yaks-71c2](/yaks/yaks/71/yaks-71c2.md). Runs by scanning until the index lands.

#### 2026-11-27T02:43:26Z

*herd-unify · kind: move · from: hairy · to: shaving · child: yaks-7d41 · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T01:30:58Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `qtree-1` (claude-opus-5-5: the shared query engine), base `1a1bed82`.

Scope: [design section 8](/doks/design/one-document-model.md#8-queries-and-search) over the landed pieces: the matcher core (`src/matcher/`, [yaks-7d41](/yaks/yaks/7d/yaks-7d41.md)) and the substrate (`Document`, `Task` over `Fields`, [yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md)).

- One query tree over documents of every kind: text terms through the matcher; field predicates with the `--where` operators (`=`, `~`, `<` `<=` `>` `>=`, `!`, empty = missing) for any frontmatter key; the yak relations (ready, tangled, parent-of, needs) and status/type/priority/tag/herd/source as shorthand for field predicates. A dotted `--where` path is an error (from [yaks-dca5](/yaks/yaks/dc/yaks-dca5.md)).
- Wire it into: `--search` and the shared filter flags (`FilterSpec` becomes a builder of the tree), `yaks search`, `yaks find` (word/phrase matching through the matcher, `--regex` stays line-based), `dok query`, `list --kind <k>` and `list --where` (any kind), `bulk` on any kind's fields, the TUI `/` (`tree::query_matches`) and the pickers' ranking (`tui/fuzzy.rs`). Runs by scanning; the index ([yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md), worker `index-1`) plugs in later behind the same API.
- Search covers frontmatter too, and `search` stops hiding dead yaks only where the design says (keep `--all` semantics for list-like commands; say what you chose in a `Decision:` note).

You own: `src/filter.rs`, `src/find.rs`, a new query module, the `--where` matcher in `src/doks.rs` (`matches`/`value_matches`), the `FilterFlags`, `List`, `Search`, `Find`, `Bulk` and `dok query` regions of `src/main.rs`, `tui/tree.rs::query_matches`, `tui/fuzzy.rs` ranking. Not: tags normalization, schemas, rendering (worker `kindreg-1`), the index (`index-1`). Absorbs [yaks-71c2](/yaks/yaks/71/yaks-71c2.md) and [yaks-323b](/yaks/yaks/32/yaks-323b.md) (`session list --since` as a query): shear those with yours if done.

Evidence: tests per operator, relation and kind; the search inconsistencies from the design pass fixed and shown (`find cafe` finds `café`; `--tag TUI` vs `tui` per the tag rules kinds-1 sets, or a note; a phrase across a line break; `search` sees frontmatter); docs (`docs/cli.md`, clap help, the `yaks` and `yaks-research` skills' query text, `docs/tui.md` for `/`). Gate `cargo test -p yaks`, fmt. Judge: the yakherd.

#### 2026-11-30T01:31:35Z

*qtree-1*

Start (qtree-1): `Mon Nov 30 01:31:29 UTC 2026`.

- farm file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-23c9.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/3cvg45j5j1y5/yaks`, base `1a1bed82`

#### 2026-11-30T02:07:03Z

*qtree-1*

Plan (qtree-1):

- New `src/query.rs`: the query tree (`Node`: text through the matcher, `Where` field predicates with the `--where` operators, relations, `Not`/`And`/`Or`) over a `Subject` trait (yaks, doks, sessions, sources, TUI rows), one key resolver (aliases `tag`→`tags`, `kind`, `herd`, `path`, typed yak built-ins), `--where` parsing (dotted key is an error).
- `FilterSpec` compiles to it (`content()`, `query()`), gains `wheres`; `mask`/`matches` evaluate the tree.
- Wire: `--where` in the shared filter flags, `list --kind`, `search` (matcher, any kind), `find` (matcher, `--regex` line-based), `dok query`, `bulk --kind`, `session list --since/--where`, TUI `/` (`tree::query_matches`), picker ranking.

#### 2026-11-30T02:41:59Z

*qtree-1*

Checkpoint: `src/query.rs` (tree, operators, relations, subjects for yak/dok/session/source, text compile, rank) + `FilterSpec` now compiles to it (`content()`/`scope()`/`node()`, new `wheres`), `--where` on the shared filter flags. Full `cargo test -p yaks` green at this point. Next: list/search --kind, find, dok query, bulk, session list, TUI.

#### 2026-11-30T03:05:45Z

*qtree-1*

Decision: `yaks search` includes dead yaks (it is a lookup), and ranks best first: an id prefix, then hits weighted title 4, tags 3, id/path 2, elsewhere 1. Narrow with `--status` or `-status:dead`. `list`, `next`, `path`, `bulk` and the other list-like commands keep their `--all` semantics (dead only when asked).

Rejected: keep hiding dead in `search` (the inconsistency the design names: `find` and the TUI show them); add `search --all` (a second flag for what `--status dead` already says).

#### 2026-11-30T03:05:46Z

*qtree-1*

Decision: the shorthand scopes `tag:` `type:` `status:` `kind:` `herd:` `priority:` compile to the same `--where` equality (folded: case, accents), not a word match. So `tag:ui` does not find a `ui-design` tag, and `tag:TUI` finds `tui`. Every other scope (`title:`, `path:`, `source:`, any frontmatter key) is a word match inside that field. While typing (TUI `/`, pickers) the last shorthand is a prefix (`status:sha`).

Rejected: all scopes as word matches (then `tag:ui` would match `ui-design` but `--tag ui` would not: two rules for one name); shorthand as substring (`--where` already has `~`).

#### 2026-11-30T03:05:47Z

*qtree-1*

Decision: `--where key=x` equality and `!x` fold case and accents (NFC, case and accent folding, the matcher's normalize); before, `dok query --where` was byte-exact while `~` ignored case. `--tag TUI` now finds `tui` through the same rule; tag normalization on write stays kindreg-1's ([yaks-362d](/yaks/yaks/36/yaks-362d.md)). Comparisons (`<` `<=` `>` `>=`) are unchanged: numeric when both sides parse, else plain text order.

Rejected: keep equality exact (then `--tag TUI` finds nothing, the bug in the design pass); fold comparisons too (dates and numbers do not need it, and folding would change ordering of mixed-case text in surprising ways).

#### 2026-11-30T03:05:48Z

*qtree-1*

Decision: `--where` keys are canonical: lowercased, and aliases folded (`tag`/`label`/`labels` are `tags`, `depends`/`deps` are `depends_on`, `pr` is `prs`), and `kind`, `type`, `herd`, `path` resolve per kind (a yak's `type` is its type; a dok's `type` defaults to `note`; `kind` is yak/dok/session/source, singular or plural). A dotted key (`a.b=x`) is an error ("fields are flat"), as is a key that is not a field name; a map-valued field has no values (`key=` matches it, `key=~x` does not).

Rejected: silently matching nothing for a dotted key ([yaks-dca5](/yaks/yaks/dc/yaks-dca5.md)'s complaint).

#### 2026-11-30T03:05:48Z

*qtree-1*

Decision: `yaks find` without `--regex`/`--case-sensitive` runs the text query through the matcher over the whole file: whole words (so `quokka` no longer finds `Quokkas`, and `earch` no longer finds `search`), `cafe` finds `café`, a phrase across a line break (reported on the line it starts), `-word` drops files that have it, field scopes test the file's document. A file matches when the whole query does; the lines reported are the lines each positive word or phrase starts on (a file matched only by field tests or negations reports line 1). `--regex` stays line-based; `--case-sensitive` becomes the line-based exact-case literal (there is no case-sensitive word query). A pattern with no words (punctuation only) is refused with a pointer to `--regex`.

Rejected: keep `find` substring-based (the design says one matcher); report every line that has any word (noise for common words in an AND query).

#### 2026-11-30T03:05:49Z

*qtree-1*

Decision: `list --kind dok|session|source` and `search --kind` list documents through the same `FilterSpec` → query tree: `--where`, `--search`, `--tag`, `--type`, `--status`, `--herd`, `--source` read any document's fields; the yak relations (`--ready`, `--tangled`, `--parent-of`) are false for a non-yak, so they empty a document list rather than erroring. Text rows are `path  kind  type  title`; JSON is the yak objects then `dok show --json` objects with a `kind`. `bulk --kind dok` edits doks (`--add-tag`, `--remove-tag`, `--set-type`, `--set`, `--unset`, through `dok set`'s write path); sessions and sources are refused (yaks writes their frontmatter); `bulk` on yaks gains `--set/--unset` too.

Rejected: a separate `dok bulk` (one more verb per kind is what the design removes).

#### 2026-11-30T03:05:50Z

*qtree-1*

Decision: `session list --since <date>` (absorbs [yaks-323b](/yaks/yaks/32/yaks-323b.md)) is `--where day=>=<date>` on the one tree, reviewed or not (combine with `--unreviewed`); it also takes `--where`. A duration (`7d`) counts back from now.

#### 2026-11-30T03:59:08Z

*qtree-1*

Checkpoint (performance): the TUI asks the query of every document about 3,000 times per keystroke (tab counts and rows) on this farm, so a naive switch from substring to matcher made seven keystrokes take 5.1 s against 0.56 s before. Fixed with three cheap, sound steps, no behaviour change:

- `query::may_match`: rejects a document when an ASCII query word starts a word in none of its raw text (a per-character rough fold, `matcher::rough_fold`, that keeps every ASCII run of the real fold).
- `Query::is_match` (matcher): a lazy yes/no that indexes a field only when a clause reaches it and stops at the first hit.
- a one-word ASCII clause is tested line by line, normalizing only lines whose rough fold has the word at a word start (a token never spans whitespace).

Measured on the real farm (862 yaks, 125 docs), headless TUI, `/` then `matcher` typed a letter at a time: old binary 0.32-0.56 s, this branch 0.47 s. Per-pass bench (`YAKS_BENCH_FARM=<farm> cargo test --release --bin yaks query::bench -- --ignored --nocapture`): `m` over all yaks 6 ms (was 270 ms before `is_match`).

![tui-phrase-frame](yaks-23c9/tui-phrase-frame.png "TUI / typing an open phrase \"when the new: the yak whose body breaks the line between 'the' and 'new' stays")

#### 2026-11-30T04:06:15Z

*qtree-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-11-30T04:10:23Z

*qtree-1*

Summary (qtree-1): one query tree behind every search and filter.

- `src/query.rs` (new): `Node` (text through the matcher, `Where` field predicates with the `--where` operators, relations ready/tangled/needs/due/run-on/parent-of/live, `Not`/`And`/`Or`), `Subject` for yaks, doks, sessions, sources and TUI rows, `text()` compiling a query string (shorthand scopes become `Where` equalities), `Rank`, `load_docs`.
- `FilterSpec` (`src/filter.rs`) is a builder of the tree (`content`, `scope`, `node`; new `wheres`); `mask`/`matches` evaluate it.
- CLI: `--where` on the shared filter flags; `list --kind`, `search --kind` (matcher, ranked, dead included); `find` through the matcher (`--regex`/`--case-sensitive` stay line-based); `dok query` on the tree (the old `doks::matches`/`value_matches` removed); `bulk --kind dok`, `bulk --set/--unset`; `session list --since/--where` (closes [yaks-323b](/yaks/yaks/32/yaks-323b.md)).
- TUI: `tree::query_matches` and the picker ranking (`tui/fuzzy.rs`) use the same query, as-you-type. Matcher gains a lazy `Query::is_match` and a rough-fold prefilter so the TUI stays as fast as before (numbers in the performance note).
- Tests: `query.rs` unit tests per operator, key, relation and kind; `tree.rs` and `matcher/search.rs` tests; `tests/query.rs` end to end; `tests/find.rs` updated for whole words.
- Docs: `docs/cli.md` (new Queries section, filter flags, list, search, find, dok query, bulk, session list), `docs/tui.md` (`/`, `#` picker), `README.md`, the `yaks`, `yaks-research`, `yaks-upkeep` skills, clap help.

Evidence: [query-evidence.md](yaks-23c9/query-evidence.md) (the design pass's cases, run on a scratch farm: `find cafe` finds `café`, a phrase across a line break, `search` sees `source:`, `--tag tui` finds `TUI`, `tag:ui` is equality, dotted `--where` errors), the TUI frame above, `yaks verify` PASS, `cargo fmt --check` clean.

Not done here: [yaks-71c2](/yaks/yaks/71/yaks-71c2.md)'s "a field may specialise its tokenizer" (the identifier tokens already cover `issues/123` → `123`; `source:123` works). Tag normalization on write is kindreg-1's ([yaks-362d](/yaks/yaks/36/yaks-362d.md)); this change only folds case and accents when comparing.

#### 2026-11-30T04:10:32Z

*qtree-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIXf0pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T04:10:32Z

*qtree-1 · kind: change*

One query language everywhere: --search, yaks search, yaks find, the TUI / and pickers match whole words ignoring case and accents, with "phrases" across line breaks, -word and field:value; --where key=[op]value works on any kind; list/search --kind dok|session|source and bulk --kind dok

#### 2026-11-30T04:11:25Z

*herd-unify · kind: landed · commit: 6f71fda4f49b06892b8c0f3bdc7a12847e225b06 · source: 449983efdb071162cf60eb1e9950161f149edf98 · branch: main*

landed: [6f71fda4](https://github.com/joelgwebber/yaks/commit/6f71fda4f49b06892b8c0f3bdc7a12847e225b06) [yaks-23c9](/yaks/yaks/23/yaks-23c9.md): one query tree and one matcher behind --search, --where, search, find, dok query, list/search --kind, bulk --kind dok, session list --since, the TUI / and the pickers

#### 2026-11-30T04:19:59Z

*herd-unify*

Landed as `6f71fda4` (herd-unify), merged cleanly with [yaks-362d](/yaks/yaks/36/yaks-362d.md) and the index slice. The one-line additions to `tui/drawer.rs` and `tui/views_store.rs` (the new `wheres` field) are accepted.

Coordinator check with its own build: full gate 1737 passed / 0 failed, fmt clean. On a copy of the real farm: `find cafe` finds `café`; a quoted phrase matches across a line break; `search edtui/pull/71` finds [yaks-37be](/yaks/yaks/37/yaks-37be.md) through `source:`; `--tag TUI` finds 191; `list --kind dok --where tags=design` lists the design doks; a dotted `--where` errors with a clear message; `bulk --kind dok` dry-runs over 13 doks. `search` x3 in 0.2 s, TUI `/` typing within normal startup time. Installed.

Behaviour changes to call out in the release: `find`/`search` match whole words (and identifier parts), not substrings; `--where` equality ignores case and accents.
