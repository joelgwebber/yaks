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
