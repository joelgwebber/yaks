---
id: yaks-755a
title: Rendered frames show boxes for the All tab icon and the dead-yak glyph (embedded font lacks them)
status: hairy
type: bug
priority: 3
created: '2026-11-30T05:40:27Z'
updated: '2026-11-30T05:40:27Z'
tags:
- tui
- toque
---

In frames rendered by `yaks tui --headless` + `svg`/`png` and `yaks render`, the All tab's icon (`🧺`, U+1F9FA) and the dead-yak status glyph draw as missing-glyph boxes: toque's embedded font has no glyph for them. A real terminal draws them, so it only affects docshots, evidence frames and `docs/assets/`, but since [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md) made All a pinned tab it is in most frames now.

Fix in toque (add the glyphs or a fallback font, then `cargo update -p toque`), or pick icons the embedded font has. Seen in the yakherd's check of [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md) (frames attached there).
