---
id: yaks-59be
title: Drop fourth state from "remaining/lone/all" cycle
status: shorn
type: task
priority: 3
created: '2026-10-27T13:02:35Z'
updated: '2026-11-30T05:33:53Z'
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
