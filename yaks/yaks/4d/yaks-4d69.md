---
id: yaks-4d69
title: Auto-complete UI enhancements
status: hairy
type: feature
priority: 3
created: '2026-12-01T16:20:04Z'
depends_on:
- yaks-fe9e
tags:
- tui
---

We currently get a very basic yak completion UI, that allows one to search by yak-ids and keyword matches. But it's missing any way to narrow the search by type, status, tags, etc. This will require some design thought -- we don't want to lose the simple immediacy of the auto-completion affordance, but the current implementation (correctly, in my view) drops you straight into the completion text field's insert-mode, leaving few keys available. We could make a filter option available from normal-mode, but that doesn't solve the problem in emacs-mode. Whatever we do, we should make it as consistent as we can with existing norms, and advertise its availability clearly.

Relatedly, it would be helpful to generalize this facility across all link target types -- doks, sources, etc, as well as source-repo files if and when we get to [yaks-d1b7](/yaks/yaks/d1/yaks-d1b7.md) (or its simpler, filename-only parent). When we do so, we'll also want to generalize triggers like `prefix-[tab]`, so you can do things like `doks/[tab]` to begin completion of a specific type.

#### 2026-12-01T17:48:18Z

*sched-1*

Deferred out of the [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md) arc (Joel, 2026-12-01). It depends on [yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md) because the [navigation design](/doks/design/navigation.md#8-order-of-work) builds the picker on a lens scope and the shared row, so narrowing becomes chips that edit that scope. When this comes back, start from there.

#### 2026-12-17T03:14:10Z

*links-plan*

The trigger half of this yak ("generalize triggers like `prefix-[tab]`") moved to [yaks-c636](/yaks/yaks/c6/yaks-c636.md) under [yaks-50df](/yaks/yaks/50/yaks-50df.md); narrowing by type, status and tags stays here.
