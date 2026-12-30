---
id: yaks-d219
title: One protocol for yaks' long-lived helpers (goto --serve, tui --embed), only if goto is too slow
status: hairy
type: idea
priority: 4
created: '2026-12-30T16:28:30Z'
parent: yaks-89b3
depends_on:
- yaks-95e2
tags:
- pi
---

Only if `yaks goto` as a one-shot turns out too slow in use: a persistent mode (`yaks goto --serve`, newline-delimited JSON on stdio, the farm loaded once and refreshed on change). Joel's condition: if a long-lived helper is needed, make **one protocol** for every feature that needs one, not one per command. Today `yaks tui --embed` already speaks one (`toque.embed.v1`, a hello and then one JSON object per line); the question to settle first is whether goto can share its framing, or whether a smaller common envelope (hello, request id, result, error) should be extracted for both.

Not started on purpose. Measure the one-shot first.
