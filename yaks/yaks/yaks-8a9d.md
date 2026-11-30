---
id: yaks-8a9d
title: Scroll minimum amount necessary to keep [n]ext search result in-view
status: hairy
type: feature
priority: 3
created: '2026-11-30T23:35:26Z'
updated: '2026-11-30T23:35:26Z'
tags:
- tui
---

It currently moves the next search result to the top line regardless, making it difficult to see the surrounding context. I think it would be better to scroll the view the minimum amount necessary to ensure the result is in-viewport, with perhaps a few lines extra above/below.
