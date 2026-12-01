---
id: yaks-728e
title: Global search affordance
status: hairy
type: feature
priority: 3
created: '2026-12-01T14:55:40Z'
parent: yaks-cdcb
tags:
- tui
- cli
---

I often fake this by searching/filtering on `All`, but this is a little hacky. Even if a global search/filter just _abuses_ the `All` view for rendering, it would be nice to be able to kick off a search from anywhere, that works across doks/yaks.

Worth noting: "searching" in the `All` view won't show you hierarchy, but that's often what you want from a global search, so that you can better understand the parent-chains of results (eg, this is important in cases where children's titles assume their parents for naming context). In these cases, I often end up going to the status view I suspect holds what I'm looking for, and search/filter there. But this is also annoying and error-prone.

Perhaps we should consider making flat/hierarchical part of the sorting options (in both TUI/CLI), so that presentation is just an output option (see also: [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md)). I suggest making it part of the sorting choice, simply because some sortings like "modified date" don't clearly work with hierarchy (or are at least confusing). But open to ideas on how we want to approach this.

#### 2026-12-01T15:08:55Z

*sched-1*

I just noticed we claimed in yaks-c7ba to have implemented the standard `/` as a global search. But that doesn't seem to be true in the current `main`. Might we have failed to commit that part?
