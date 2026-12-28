---
id: yaks-6ee5
title: 'Upstream Pi: an overlay that docks (reserves columns) instead of covering the conversation'
status: hairy
type: idea
priority: 4
created: '2026-12-28T21:19:28Z'
parent: yaks-f43a
tags:
- agent
---

Pi's overlay covers the conversation; it cannot make room. A right-hand panel at 38% (tried, in real Pi) cuts every long assistant line off mid-sentence. A docked overlay would reserve columns (or rows) and have the conversation reflow into the rest: `overlayOptions: { dock: "right", width: "40%" }`, or a `ctx.ui.dock(...)`. Then a side view would not need a multiplexer.

Sibling of [yaks-da75](/yaks/yaks/da/yaks-da75.md) (an upstream hook so a click can open the native viewer). Write the proposal in the same shape as that one: the use case (a task tracker's detail view beside the conversation), what Pi does today (`OverlayOptions` anchor/width/margin/`nonCapturing`, no layout reservation), what is asked. Evidence: the frame in `target/pi-research/sidebar/` on [yaks-eb76](/yaks/yaks/eb/yaks-eb76.md). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).
