---
id: yaks-ad4c
title: 'Completion into neighbour farms: Tab after a neighbour herd''s prefix or <name>: offers its yaks, doks, files and commits'
status: shaving
type: feature
priority: 3
created: '2026-12-22T00:47:29Z'
parent: yaks-50df
depends_on:
- yaks-9cbd
tags:
- tui
- links
verify: cargo test -p yaks
---

The `<neighbour>:` row of [the completion table](/doks/design/writing-links.md#4-completion-tab-after-any-link-prefix), left out of [yaks-c636](/yaks/yaks/c6/yaks-c636.md) until [yaks-1588](/yaks/yaks/15/yaks-1588.md) landed.

- Tab after a neighbour herd's `<herd>-` offers that farm's yaks; after `<name>:` offers `/` (its doks), `code:` (its repo's files) and `commit:` (its commits), then the same pickers as this farm's, read from the neighbour's checkout.
- Candidates need the neighbour checked out on this machine, found the same way [yaks-38ed](/yaks/yaks/38/yaks-38ed.md) finds it (origin URL through the farms catalog, [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md)). With none, the status line says so and Tab does nothing.
- The pick inserts the short form; the writer stores the host URL as it does today.
- F1 and `docs/tui.md` gain the row from the one trigger table.

#### 2026-12-22T01:28:35Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
