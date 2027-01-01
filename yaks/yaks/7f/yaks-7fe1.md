---
id: yaks-7fe1
title: 'UI reflow: for height > width, expose list view at top'
status: hairy
type: feature
priority: 3
created: '2027-01-01T18:19:07Z'
tags:
- tui
---

When the terminal width drops below a threshold, we hide the list/tree view. But if there's sufficient height available, we could expose it at the top, rather than hiding it altogether.

This is particularly useful when the yaks view is constrained by a horizontal window split.
