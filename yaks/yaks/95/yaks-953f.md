---
id: yaks-953f
title: Global search context
status: shorn
type: bug
priority: 3
created: '2026-08-23T14:38:59Z'
updated: '2026-11-03T05:52:28Z'
tags:
- search
- tui
---

When searching within a list, we get a "filter: ..." header, and it sticks within the current list. But when you change lists, the header persists, but the search context doesn't.

Let's try and unify search handling in such a way that the filter: header and actual search behavior are always in sync. And then ensure that it also propagates to detail views. Once that structure's sound, we can also have the "next" affordance remember the last search and pull it back in, like in vim.

[search-design](yaks-953f/search-design.md)

#### 2026-09-23T21:40:08Z

*design-scout*

Design proposal (covers [yaks-1bbd](/yaks/yaks/1b/yaks-1bbd.md) too)

#### 2026-09-23T21:40:08Z

*design-scout*

Root cause found + reproduced headlessly: the persisting 'filter: q' is a toast (App.notification is never cleared anywhere), not the real header; set_view does wipe the search. Decisions:
1. Phase 1 fix: clear toasts on every keypress globally [lean] vs only on view switch? Also drop the redundant 'filter: q' toast on search commit [lean yes].
2. Should the / query persist across view switches as its own header chip, cleared by Esc [lean yes], or keep today's clear-on-switch?
3. Detail /: update only a shared vim-style search register, not the list filter [lean], and should n past the last match roll into the next matching yak [lean yes]?
4. List n/N with an active query: next/prev row [lean] or reserve n only for 're-apply last search' when the query is empty? Phase 1 can proceed immediately once Q1 is answered; Q2-4 gate phases 2-3.

#### 2026-11-03T02:19:20Z

*tui-design*

Folded into the unified TUI design, [wiki/design/tui-model.md](/doks/design/tui-model.md), tracked by [yaks-9c3c](/yaks/yaks/9c/yaks-9c3c.md). This yak's part is §4, "Search": phase 1 (notifications clear on the next key) and phase 6 (the query and the register).

Changes from the design attached here:

- The query matches what `yaks find` searches, in every view, the Wiki included.
- The query is part of a history location (Joel's decision 1).
- The register replaces the viewer's find as well as the detail pane's.

The questions asked on this yak are answered or carried into the design's Decisions and Open questions.

#### 2026-11-03T03:07:29Z

*tui-design*

kind: answer
needs: agent
---

Answered by Joel in chat, 2026-11-02, relayed by tui-design: every question here is settled by the unified design's Decisions, [wiki/design/tui-model.md](/doks/design/tui-model.md#decisions). Implementation follows that page's phases.

#### 2026-11-03T03:07:30Z

*tui-design*

kind: pickup
---

picked up

Nothing to do now: the answers live in the design page; this yak's work is a phase there.

#### 2026-11-03T05:52:28Z

*herd-tui*

Done by herd-tui through phases 1 ([yaks-cc16](/yaks/yaks/cc/yaks-cc16.md), notifications clear on the next key) and 6a ([yaks-a25c](/yaks/yaks/a2/yaks-a25c.md), the `/` query is global with its own chip, persists across views and is part of each history location).

#### 2026-11-03T05:52:28Z

*herd-tui*

kind: move
from: hairy
to: shorn
thread: ksQQAxHGlH5JRk2_BHzLBG1rrJLOAC-kJZIBxBCA0aLJyrhJPreUvVwLftHG
---

moved: hairy -> shorn