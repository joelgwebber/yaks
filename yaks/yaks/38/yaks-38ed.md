---
id: yaks-38ed
title: 'Follow a neighbour farm''s link locally: open and peek it when its repo is checked out here'
status: shaving
type: feature
priority: 3
created: '2026-12-17T03:14:04Z'
parent: yaks-1588
depends_on:
- yaks-9cbd
tags:
- links
- tui
verify: cargo test -p yaks
---

A host URL into another farm or its repo (recognised by shape, [yaks-1588](/yaks/yaks/15/yaks-1588.md)) opens in the pane and peeks when this machine has that repo: matched by origin URL through the farms catalog ([yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md)), whose farm worktrees know their code checkout. Otherwise it opens in the browser ([yaks-59f2](/yaks/yaks/59/yaks-59f2.md)). `doctor` checks such links when the repo is local.

#### 2026-12-22T01:28:36Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
