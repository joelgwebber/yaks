---
id: yaks-1a96
title: 'TUI-snapshot evidence: emit toque LLM-text vs SVG?'
status: shorn
type: idea
priority: 4
created: '2026-09-08T22:56:46Z'
updated: '2026-09-24T02:28:06Z'
tags:
- ui
- docs
---

Joel's Q (from [yaks-52eb](/yaks/yaks/52/yaks-52eb.md)): for TUI evidence attached to yaks, should we emit toque's LLM-friendly style-encoded TEXT snapshot (cheaper for agents, greppable, diffable, slightly less human-friendly) instead of / alongside SVG (human-friendly image, but an image in practice — bigger, needs an opener)? Either way: attach as an EXTERNAL file ([yaks-52eb](/yaks/yaks/52/yaks-52eb.md) decision), never inline. Consider: text snapshot for the coordinator/agent judge + SVG for the human, or one format. Cheap to produce both from the same headless buffer.

#### 2026-09-09T04:12:43Z

*agent*

Resolved into a herd. Decision: keep DUAL output (plain toque text + SVG), and RETIRE toque's text style-encodings (semantic style already lives in the state header as facts; SVG is the visual channel; PNG on demand for resolution control). Spawned umbrella [yaks-89b9](/yaks/yaks/89/yaks-89b9.md) with children: renderer->toque ([yaks-dce6](/yaks/yaks/dc/yaks-dce6.md)), drop-encodings ([yaks-8d58](/yaks/yaks/8d/yaks-8d58.md)), docs sweep ([yaks-2ed9](/yaks/yaks/2e/yaks-2ed9.md)). Shearing this idea as decided.