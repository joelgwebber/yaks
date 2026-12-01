---
id: yaks-59be
title: Drop fourth state from "remaining/lone/all" cycle
status: shorn
type: task
priority: 3
created: '2026-10-27T13:02:35Z'
updated: '2026-11-30T05:34:49Z'
parent: yaks-fe9b
tags:
- tui
---

The double "remaining" -> "~remaining" is just confusing. We can keep the ~ on the default, but no need to make "default" its own separate state.

#### 2026-11-30T04:23:56Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T05:33:53Z

*onerow-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIaXZJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T05:33:53Z

*onerow-1 · kind: change*

TUI: F cycles three family scopes (lone, remaining, all); the default shows as ~remaining instead of being a fourth state

#### 2026-11-30T05:34:49Z

*herd-unify · kind: landed · commit: d37633cab2fe0bcd1510567f37c9696866c8b0d7 · source: 0aa6d72759bf8133c5d6e7d2b05944d4e0e9b31e · branch: main*

landed: [d37633ca](https://github.com/joelgwebber/yaks/commit/d37633cab2fe0bcd1510567f37c9696866c8b0d7) [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md): one row identity keyed by link destination, one pane shell and field renderer; All replaces Recent ([yaks-7350](/yaks/yaks/73/yaks-7350.md)); F cycles three scopes ([yaks-59be](/yaks/yaks/59/yaks-59be.md))
