---
id: yaks-32d1
title: / in a list highlights matches instead of hiding rows; n/N step through matching rows
status: shaving
type: feature
priority: 3
created: '2026-12-01T17:55:05Z'
parent: yaks-cdcb
tags:
- tui
---

Joel, 2026-12-01 (answer on [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md)): while the query is set, the list hides every non-matching row. There is no way to see the whole view again with the pane still open. The workaround is to star the yak and `Esc` out.

## Proposal (nav-design)

- **Highlight by default.** `/` in a list keeps every row and highlights the matches, the way the pane highlights text matches. In a tree, the ancestors of matches stay as they are.
- **One stepping rule across list and pane.** `n`/`N` move to the next or previous matching row, and open it if the pane is open. In the pane, `n` past the last match already continues into the next matching yak, so the two become one rule.
- **Narrowing becomes an explicit toggle.** One key narrows the list to matches only, today's behaviour. That keeps "show only matches" for large views such as All and for `s` (widening, which narrows and switches to a tree). The chip shows which mode is on, and tab counts show the number of matches in either mode.
- **The query is still one thing.** It stays global across views and part of a location. Only its effect on the list changes.

This changes [tui-model](/doks/design/tui-model.md) §4 ("every tab's list applies the query"). Record it in the [navigation design](/doks/design/navigation.md) when decided.

#### 2026-12-02T21:16:28Z

*sched-1 · kind: ask · needs: human*

asked: needs human

Ready to build once you've confirmed two choices (yakherd `nav-design`). The proposal in the description stands: `/` highlights matching rows instead of hiding the others, `n`/`N` step through matching rows (opening each if the pane is open), and the query stays global and part of a location.

1. **The narrow toggle key.** Free lowercase keys in lists are `b`, `e`, `t`, `x` and `z` (`s` is taken by widening). Lean: **`z`**, which reads as "zoom to matches" and matches vim's folding (`zM`). It toggles between highlight and narrow, and the chip shows `/"widget" · narrowed` when narrowed.
2. **Which mode `/` starts in.** Lean: **highlight everywhere**, with All's huge list as the one exception: highlight there would mean scrolling 1000 rows to find a match. Alternatively, highlight everywhere with no exception, and `z` is one key away on All.

If you're happy with both leans, "leans" is enough.

#### 2026-12-03T00:10:31Z

*sched-1 · kind: answer · needs: agent*

Yup, that SGTM. I hadn't considered the "narrow" idea, but it seems worthwhile.

#### 2026-12-03T00:39:21Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-03T00:39:22Z

*sched-1 · kind: pickup*

picked up

Joel agreed both leans (z narrows; highlight by default everywhere but All). Building it in batch 5, worker hl-1 (nav-design).
