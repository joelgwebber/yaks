---
id: yaks-d1b7
title: Support global, tokenized source search
status: hairy
type: feature
priority: 3
created: '2026-12-01T15:52:12Z'
parent: yaks-a131
tags:
- tui
- src
---

Future work: It might be useful to support global tokenized search against source files as well. But that's definitely not manageable with a naive grep.

Before we commit to implementing such an expensive feature, we should ensure that we're comfortable with the memory/cpu perf characteristics we can achieve on a large repo. So step 0 would be to investigate `ripgrep` and other high-perf indexing tools, to see if we can either use them directly, or embed their algorithms (or even code, if Rust) directly into the yaks tool.

#### 2026-12-01T16:17:18Z

*graphicle-eval*

Measured for [the Graphicle research](/doks/research/graphicle.md#finding-and-searching-source-files-yaks-a131-yaks-d1b7) (yaks-925b), on a 98,204-file, 4.1 GB repository (14 cores, warm cache): `git grep -n -I -F` over the whole tree takes 2.7–2.9 s. Fine on submit, too slow per keystroke. Lean: embed ripgrep's pure-Rust crates (`grep-searcher`, `grep-regex`, `ignore`) and stream results; ripgrep was not installed, so it was not measured. Index only on measured need: the tantivy cache from yaks-9bcd could take code files, but regex over an index wants trigrams (zoekt/codesearch), which tantivy does not provide. Embedding Graphicle is not a fit (unpublished crates, C grammars and SQLite in the build, ~300k lines).
