---
id: yaks-2b9f
title: 'code: links name a symbol: #lock / #Farm::transition resolves to its current line range'
status: hairy
type: feature
priority: 3
created: '2026-12-01T16:16:41Z'
tags:
- links
- tui
- cli
---

From [the Graphicle research](/doks/research/graphicle.md#the-idea-worth-taking-drift-by-symbol): a `code:` link can name a definition instead of a line number, so it survives edits above it.

- A symbol anchor on `code:` links (syntax open: `#lock`, `#fn:lock`, `#store::lock`; must not collide with `#L12` or a heading anchor on a `.md` file), resolved to the definition's current line range by yaks itself (Rust first: `fn`/`struct`/`enum`/`impl`/`trait`/`mod` and brace matching, alongside [the lexer](https://github.com/joelgwebber/yaks/blob/0b333b9b0f6c454664faa974f0366b67aa80989d/src/tui/syntax.rs#L149)); a pinned link resolves at its commit.
- The viewer opens at the range, `peek` prints it, `yaks url` translates it to `#L<a>-L<b>` for the host, `doctor` reports a symbol that no longer resolves.
- One resolver, shared with the symbol-level `code-moved` check and with blame by symbol (sibling yaks).

Open: Rust-only resolver vs tree-sitter for every language (C grammars break the pure-Rust release build); what to do with an ambiguous name.
