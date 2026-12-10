---
id: yaks-6d26
title: 'Trim knowledge-store.md: layout and commands link to docs, agent rules live in skills'
status: hairy
type: task
priority: 3
created: '2026-12-10T21:06:30Z'
parent: yaks-5f7e
tags:
- doks
---

[/doks/design/knowledge-store.md](/doks/design/knowledge-store.md) drifted twice within a month of its rewrite because it holds a second copy of facts that live in the code and `docs/`: its pieces table gives yak files as `<herd>/yaks/<id>.md` (schema 11 shards them) and sources as `sources/<date>-<sha8>-<slug>.md` (schema 12, [yaks-adb5](/yaks/yaks/ad/yaks-adb5.md), moves them).

Joel asked (2026-12-10) whether some of its guidance belongs in skills. Split by who needs each part:

- what an agent must do (where findings go, how to cite, which commands): skills; `yaks-research` already has most of it;
- invariants ("files are the truth", "no model inside yaks", "any index is derived"): `AGENTS.md` Invariants; move the ones not yet there;
- layout and command facts: drop the pieces table and link to `docs/`;
- the why and the history: stays, which is what a design dok is for.

This is also the first real use of the consolidation rule ("one home per concept"): do it by hand, note what moved where, and let the result inform [yaks-a5f7](/yaks/yaks/a5/yaks-a5f7.md). Edits to `AGENTS.md` and skills go through an ask.
