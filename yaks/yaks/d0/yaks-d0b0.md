---
id: yaks-d0b0
title: Yaks links from docs aren't followed
status: shorn
type: bug
priority: 3
created: '2026-11-03T20:46:20Z'
updated: '2026-11-03T21:20:56Z'
parent: yaks-f677
tags:
- tui
---

Trying to follow a link like [yaks-37da](/yaks/yaks/37/yaks-37da.md) from within a doc gives `wiki/howto/yaks-37da: not in this farm`.
Looks like it's trying to follow them as though they're relative resources, when yaks are absolute by definition.

#### 2026-11-03T21:13:56Z

*delta:starred-batch*

kind: move
from: hairy
to: shaving
thread: ksQQGwTub5pWSfWv5Hlp3m1Av5LOAD8vcpIBxBCA0aLJyrhJPreUvVwLftHG
---

moved: hairy -> shaving

#### 2026-11-03T21:20:55Z

*delta:starred-batch*

Same bug as [yaks-0e15](/yaks/yaks/0e/yaks-0e15.md), fixed there (yak ids in links are absolute; `Link::Yak`).

#### 2026-11-03T21:20:56Z

*delta:starred-batch*

kind: move
from: shaving
to: shorn
thread: ksQQGwTub5pWSfWv5Hlp3m1Av5LOAD8vcpIBxBCA0aLJyrhJPreUvVwLftHG
---

moved: shaving -> shorn