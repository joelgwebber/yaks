---
id: yaks-2e3d
title: 'toque headless scripts: a mouse action (click, wheel) so mouse changes get real frames'
status: hairy
type: feature
priority: 3
created: '2026-12-01T19:15:23Z'
parent: yaks-cdcb
tags:
- tui
- toque
---

From click-1 on [yaks-4d40](/yaks/yaks/4d/yaks-4d40.md): `yaks tui --headless` scripts cannot click or scroll the wheel, so the frame for a mouse fix had to come from a throwaway test that drives `App::handle_mouse`. Add `click <x> <y>` and `wheel <x> <y> <delta>` (or similar) to toque's script protocol, then `cargo update -p toque`.
