---
id: yaks-7fbd
title: 'check: code-moved by symbol, flagging a dok only when the cited definition (or line range) changed'
status: hairy
type: feature
priority: 3
created: '2026-12-01T16:16:55Z'
depends_on:
- yaks-2b9f
tags:
- links
- doks
- cli
---

From [the Graphicle research](/doks/research/graphicle.md#the-idea-worth-taking-drift-by-symbol), after Graphicle's [doc_stale.rs](/sources/2026/12/2026-12-01-cdbad296-graphicle-doc-stalers-stale-doc-mentions-by.md): today `code-moved` ([`code_changes`](https://github.com/joelgwebber/yaks/blob/0b333b9b0f6c454664faa974f0366b67aa80989d/src/check.rs#L758)) flags a dok for any commit to the cited file. Make it finer where the link says more:

- a symbol link (yaks-2b9f) is flagged only when that definition's own lines differ between the pin (or `verified:`) and HEAD, and as gone when it no longer resolves;
- a line-range link (`#L12-L40`) follows the range with `git log -L <a>,<b>:<path>` and is flagged only for commits that touched it;
- a whole-file link keeps today's rule.

Evidence, not a verdict, as now; the message names the definition and the commits.
