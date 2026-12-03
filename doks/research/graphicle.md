---
type: topic
title: 'Graphicle: a code graph and model-written wiki, and what yaks takes from it'
created: '2026-12-01T16:15:00Z'
tags:
- research
- links
- perf
stale_after: P3M
description: What Graphicle (a Rust code graph, memory and model-written wiki for agents) is, how it ran on yaks, and why yaks takes its symbol-level drift idea but not its code; read before symbol links, archaeology or source search.
sources:
- sources/2026/12/2026-12-01-5cb3a126-graphicle-readme-docs-commit-081e94e.md
- sources/2026/12/2026-12-01-9e24488d-graphicle-wiki-docs-commit-081e94e.md
- sources/2026/12/2026-12-01-3e0de422-graphicle-pack-docs-commit-081e94e.md
- sources/2026/12/2026-12-01-e1dfd509-graphicle-fix-docs-commit-081e94e.md
- sources/2026/12/2026-12-01-cdbad296-graphicle-doc-stalers-stale-doc-mentions-by.md
---

Graphicle 0.1.19 was run locally on yaks on 2026-11-22, including its model-written wiki (through LiteLLM, `claude-sonnet-5-5`), to decide what yaks takes from it. The short answer: **take its ideas, not its code.** Its symbol-level drift check is the best idea in it, and yaks can build that and the archaeology and file-search primitives on git, the parsers it already has, and the tantivy index it already ships. The research yak is [yaks-925b](/yaks/yaks/92/yaks-925b.md).

## What Graphicle is

A local-first "code graph and memory for coding agents" by KarLex AI, Apache-2.0, two Rust binaries ([README](/sources/2026/12/2026-12-01-5cb3a126-graphicle-readme-docs-commit-081e94e.md); vendor claims below are the vendor's):

- **`graphicle-graph`**, the code-graph engine: a Rust port of Python Graphify. tree-sitter extracts files, symbols, calls and imports into a node-link `graph.json` (each node has `source_file` and `source_location` `L<line>`), then clusters it into communities. Commands: `query`, `explain`, `affected` (reverse impact), `path`, `god-nodes`, `export` (html, obsidian, wiki, ...).
- **`graphicle`**, everything else over one SQLite store in a per-user data folder: `sync`, `context` (cited excerpts within a token budget, BM25 + identifier + graph arms, no model), `pack` (the code for one question as one prompt, [docs](/sources/2026/12/2026-12-01-3e0de422-graphicle-pack-docs-commit-081e94e.md)), an MCP server, reviewed "memories" and captured agent sessions, a browser app, and model-backed `ask`, `plan`, `fix` ([docs](/sources/2026/12/2026-12-01-e1dfd509-graphicle-fix-docs-commit-081e94e.md)), `review` and `wiki` ([docs](/sources/2026/12/2026-12-01-9e24488d-graphicle-wiki-docs-commit-081e94e.md)).

Its own benchmark says agents using it **tie** plain grep on accuracy; the gain claimed is speed and tokens.

## Running it on yaks

Installed from the release script into `~/.local/graphicle-eval/` with its own `GRAPHICLE_DATA_DIR`; `rm -rf` on that removes everything. `graphicle setup` was **not** run: it edits `AGENTS.md`, adds git hooks, writes `.mcp.json` and Claude/Codex hook files and turns on session capture. `sync` alone gives every feature, and both checkouts stayed clean.

```sh
export PATH=~/.local/graphicle-eval/bin:$PATH GRAPHICLE_DATA_DIR=~/.local/graphicle-eval/data GRAPHICLE_NO_UPDATE_NOTIFIER=1
graphicle sync .                                          # 2.5 s: 303 files, 6,541 nodes, 19,516 edges
graphicle graph extract . --code-only --out <dir>         # 0.5 s; graph commands want --graph <dir>/.graphicle/graph.json
graphicle graph explain src_store_lock --graph $GR        # every caller with file:line, ~50 ms
graphicle context "where does the farm lock get taken before a mutation?"
```

Gotchas: the `graph` commands look for `./.graphicle/graph.json` in the repo; a project holds one folder, so the farm checkout syncs as its own project (and `--project <id>` on a second folder replaces the first's index); the data folder reached 214 MB for two small projects; the binaries are 125 and 180 MB.

What was good and what was noise:

- `explain`/`affected` on `store::lock` listed its ~36 `Farm` callers plus one in `tui/handlers.rs`, accurately: a checkable view of the AGENTS.md lock rule.
- Names are ambiguous across a test-heavy crate (`Farm` matched 41 nodes), `god-nodes` is topped by test helpers (`press()`, `enter_key()`), and `context` ranked `clipboard.rs`'s unrelated `lock()` second.
- The model-free `graph export wiki` wrote 220 tiny `Community_N.md` pages: not useful.

## The model-written wiki

`graphicle wiki build --out ~/.local/graphicle-eval/wiki` through LiteLLM (`claude-sonnet-5-5`, priced at an assumed $3/$15 per million tokens): 30 articles, about 26,000 words, **about $3.80** over two runs. The first run's 8 largest areas hit its fixed 4,000-token answer cap; `reasoning_effort: low` on the profile raises the cap to 16,000 and a second run finished them. A sample article ([store.rs](/yaks/yaks/92/yaks-925b/graphicle-wiki-store-article.txt)) is attached to [yaks-925b](/yaks/yaks/92/yaks-925b.md), as `.txt` so its links to sibling articles are not checked.

- **Accurate where checked.** The `store.rs` article's account of `discover_with` matches [the code](https://github.com/joelgwebber/yaks/blob/0b333b9b0f6c454664faa974f0366b67aa80989d/src/store.rs#L124-L156) step by step; the `Farm` article gets the lock, `transition_noting`, `MoveOutcome` and `TaskEdit.base` right. Each article lists honest open questions about code it was not shown.
- **It inherits drift in comments.** It says `.lock` goes in `.yaks/.gitignore`, from [`store::lock`'s doc comment](https://github.com/joelgwebber/yaks/blob/0b333b9b0f6c454664faa974f0366b67aa80989d/src/store.rs#L1528), which predates schema 9.
- **Areas are poorly cut and named.** Areas are graph communities named after their most-connected symbol: four of 30 are mostly test helpers, several are `App_3`-style, and 183 smaller areas got nothing (cap 30).
- **Citations.** It drops citations that were not in front of the model (18 paragraphs, 71 citations dropped), but its own `wiki check` then flags 17 more because the model wrote bare `farm.rs:4694` and check cannot resolve them. Citations are `path:line`, not `code:` links.

**Decision (Joel, 2026-12-01):** model-generated content stays out of the farm, left to the user's own agent. yaks' knowledge skills and tools can layer in Graphicle results where they fit the farm's structure.

## The idea worth taking: drift by symbol

Graphicle flags a doc passage when a definition it names in backticks has changed since the passage last changed. Per passage and mention it keeps a baseline: the definition's stable id and a hash of *its own lines*, so an edit elsewhere in the file does not flag it, and a renamed or deleted definition is `missing` ([doc_stale.rs](/sources/2026/12/2026-12-01-cdbad296-graphicle-doc-stalers-stale-doc-mentions-by.md)).

On this farm it does not work as is:

- **Rust paths do not resolve.** The farm has 1,474 backticked `a::b` mentions (`store::lock`, `App::jump`, `Cmd::writes`); every one checked was unresolved. In `AGENTS.md`, 109 of 114 mentions were unresolved.
- **What resolves is wrong.** The farm project indexes everything, so `Farm` resolved to a Python script attached to a yak and `main`/`run`/`render` to Go code in a saved source.

yaks already has the file-level version: `yaks check`'s `code-moved`/`code-gone` ([`code_refs`](https://github.com/joelgwebber/yaks/blob/0b333b9b0f6c454664faa974f0366b67aa80989d/src/check.rs#L674), [`code_changes`](https://github.com/joelgwebber/yaks/blob/0b333b9b0f6c454664faa974f0366b67aa80989d/src/check.rs#L758)) flag a dok when its cited `code:` file has any commit since the pin or `verified:`. The farm holds 217 `code:` links (34 pinned) in 9 doks; yaks also cite code as `[fn md_rows](code:src/tui/detail.rs#L597)`, line numbers that drift. The yaks-native version:

1. **A symbol anchor on `code:` links**, e.g. `code:src/store.rs#lock` or `#Farm::transition`, resolved to its current line range. The viewer opens there, `peek` prints it, and the link survives edits above it. This is GitHub-incompatible as a fragment, so `yaks url` would translate to `#L<a>-L<b>`.
2. **`code-moved` by symbol.** A pinned symbol link is flagged only when that definition's lines changed in `<sha>..HEAD` (compare the extracted ranges at both commits), or when it is gone. Line-range links (`#L12-L40`) can get the same treatment by following the range with `git log -L`.

Where the ranges come from: yaks resolves them itself, never depending on an outside tool. Rust is what yaks needs; [`syntax.rs`](https://github.com/joelgwebber/yaks/blob/0b333b9b0f6c454664faa974f0366b67aa80989d/src/tui/syntax.rs#L149) already lexes code line by line, and a definition finder for `fn`/`struct`/`enum`/`impl`/`trait`/`mod` plus brace matching covers it. tree-sitter would buy every language at the cost of C grammars in a pure-Rust release build (see below). A Graphicle `graph.json`, when present, could be an optional extra source of ranges and of callers.

## Archaeology (yaks-64c4)

[yaks-64c4](/yaks/yaks/64/yaks-64c4.md)'s idea 2 is a "git blame-equivalent that maps a code line or decision back to the yaks that produced it". Graphicle has nothing for that: its memory is captured sessions and reviewed notes, not history. Git already has the primitive:

```sh
git -c core.attributesFile=<file with "*.rs diff=rust"> log -s -L ':fn transition_noting:src/farm.rs' main
```

returns the commits that changed that function's lines (about 30 ms here), and since about 87% of commit subjects name a yak (per yaks-3696), it yields the yaks behind a function: for `transition_noting`, yaks-48b6, yaks-ca59, yaks-bcb8, yaks-44b3, yaks-cfa6, yaks-35a4, yaks-27c1, yaks-62f2, yaks-800d. Without the `diff=rust` attribute git's default function matcher misses indented methods; yaks can avoid that by resolving the range itself and passing `-L <a>,<b>`. This is the same symbol resolver as above, so one piece of work serves both: **`yaks blame <code link>`** (or a TUI take-out entry on a code link) listing the commits and yaks that shaped a definition or a range, with their status and closing notes.

Graphicle's graph could add one thing here, "what else does this touch" (`affected`), but the `git log -L` + yak-id route is the archaeology, and needs no index.

## Finding and searching source files (yaks-a131, yaks-d1b7)

Measured on a large repository on this machine (98,204 tracked files, 4.1 GB of text, 14 cores):

| Operation | Time |
|---|---|
| `git ls-files` (every path) | 0.02–0.03 s |
| filter those paths for a substring (`grep -i`) | 0.24 s, process overhead included |
| `git grep -n -I -F` over the whole tree (warm cache) | 2.7–2.9 s |

- **Open a file by name, and `code:` link completion ([yaks-a131](/yaks/yaks/a1/yaks-a131.md)) need no index.** `git ls-files` (or the `ignore` crate's walker outside git) hands over every path in tens of milliseconds even at 100k files, and the TUI's existing fuzzy picker can rank 100k strings per keystroke in memory. Cache the list per session; refresh on `HEAD` change.
- **Content search ([yaks-d1b7](/yaks/yaks/d1/yaks-d1b7.md)): scan first, index only if measured need.** A full scan of a 4 GB tree is about 3 s, fine on submit and too slow per keystroke. ripgrep's crates (`grep-searcher`, `grep-regex`, `ignore`) are pure Rust and embeddable, streaming results as they come; ripgrep itself was not installed here, so its numbers were not taken (it is usually at least as fast as `git grep`). If a per-keystroke search over big repos becomes a requirement, the index already exists: the tantivy per-user cache of [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md), with its identifier-aware tokenizer, could take code files as another document kind; regex over an index wants trigrams (the zoekt / Google codesearch design), which tantivy does not give for free.

## Why not embed Graphicle's code

- **Not published.** The crates are `publish = false`; using them means a git dependency on a fast-moving 0.1.x project with no format promise.
- **Size.** `graphicle-graph` alone is about 171,000 lines and the app about 125,000; the binaries are 125 and 180 MB. yaks' whole dependency list is about 20 crates.
- **C in the build.** It pulls in about 20 tree-sitter grammars (C), `rusqlite` bundled, `reqwest`, `rustpython-parser`. yaks' release build is pure Rust on all five targets ([release.yml](https://github.com/joelgwebber/yaks/blob/0b333b9b0f6c454664faa974f0366b67aa80989d/.github/workflows/release.yml#L67)), the reason tantivy won over SQLite FTS5 in yaks-9bcd.
- **It does not fit what we need.** Its symbol resolution misses Rust paths, which is the farm's main way of naming code.

As an **optional outside tool** it is fine: a user's agent can run `graphicle setup` in its own repository, and a yaks surface could read a `graph.json` it finds for callers, never requiring it.

## Smaller ideas from it

- **Knowledge gaps:** areas of code no doc or note mentions. A `yaks check` variant could list source files no dok or yak links.
- **Incremental, digest-keyed regeneration** (`wiki update` rewrites only articles whose sources' digest changed) is the right shape for any generated dok, if we ever have one.
- **`graphicle fix` options as a yak strategy** (`--test`, `--rounds`, `--budget`, `--focus path:lines`): left to the user's agent, per the decision above; a yak can carry them in its description like any other instruction.

## Filed

- [yaks-2b9f](/yaks/yaks/2b/yaks-2b9f.md): symbol anchors on `code:` links.
- [yaks-7fbd](/yaks/yaks/7f/yaks-7fbd.md): `code-moved` by symbol and by line range.
- [yaks-ff3c](/yaks/yaks/ff/yaks-ff3c.md): `yaks blame`, the commits and yaks behind a definition.
- Notes with the measurements on [yaks-64c4](/yaks/yaks/64/yaks-64c4.md), [yaks-a131](/yaks/yaks/a1/yaks-a131.md) and [yaks-d1b7](/yaks/yaks/d1/yaks-d1b7.md).

## Open questions

- [ ] Symbol anchor syntax on `code:` links: `#lock`, `#fn:lock`, `#store::lock`? It must not collide with `#L12` or a markdown heading anchor on a `.md` file.
- [ ] Rust-only resolver, or tree-sitter for every language at the cost of C in the build?
- [ ] Should `code-moved` by symbol replace the file-level check for symbol links only, or also follow line-range links with `git log -L`?
