---
id: yaks-ff3c
title: 'yaks blame: the commits and yaks that shaped a definition or line range'
status: hairy
type: feature
priority: 3
created: '2026-12-01T16:16:56Z'
depends_on:
- yaks-2b9f
tags:
- cli
- tui
- git
- links
---

Archaeology primitive from [the Graphicle research](/doks/research/graphicle.md#archaeology-yaks-64c4), for [yaks-64c4](/yaks/yaks/64/yaks-64c4.md) idea 2 ("map a code line back to the yaks that produced it").

`git log -s -L <a>,<b>:<path>` gives the commits that changed a range (about 30 ms here); about 87% of commit subjects name a yak, so it yields the yaks behind a function. Tried on `transition_noting`: yaks-48b6, yaks-ca59, yaks-bcb8, yaks-44b3, yaks-cfa6, yaks-35a4, yaks-27c1, yaks-62f2, yaks-800d. Resolve the range with the symbol resolver (yaks-2b9f) rather than git's `:funcname` (its default matcher misses indented methods unless `*.rs diff=rust` is set).

- `yaks blame <code link>` lists each commit (sha, date, subject) and the yaks it names, with their status and title; `--json`.
- A TUI take-out entry on a code link or a viewer selection shows the same.

#### 2026-12-22T20:57:50Z

*delta:ksQQUyp6GeISQcGa4xj_EELWopLOAMgs4pIBxBCA*

Output shape from the Entire research ([doks/research/entire.md](/doks/research/entire.md#the-clis-archaeology-commands-blame-why-investigate)): `entire why file:line` answers in four lines (the line; tag, agent, checkpoint, session, commit; the original prompt; then `Full context: entire checkpoint explain <id>`). The same progressive disclosure fits here: name the yak, its status and decisive note, and end with the command that prints the rest.
