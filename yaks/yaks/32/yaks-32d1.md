---
id: yaks-32d1
title: / in a list highlights matches instead of hiding rows; n/N step through matching rows
status: hairy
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
