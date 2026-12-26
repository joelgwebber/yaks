---
id: yaks-b836
title: 'Pi extension, first slice: farm status in the footer, and `/yaks-tui` hands the terminal to `yaks tui`'
status: shaving
type: task
priority: 2
created: '2026-12-26T19:47:10Z'
parent: yaks-f43a
tags:
- agent
---

The walking skeleton: the smallest extension that shows how Pi's extension API behaves against a real farm, so the other children are argued from something learned. Design: [Pi integration](/doks/design/pi-integration.md). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

Where it lives: `npm/yaks/extensions/yaks.ts` in the `@j15r/yaks` launcher package, so `pi install npm:@j15r/yaks` installs it and the release's version lockstep covers it (Joel's decision on [yaks-5af4](/yaks/yaks/5a/yaks-5af4.md)). Try it from a checkout with `pi -e npm/yaks/extensions/yaks.ts`.

## Scope

- **Guard first.** At `session_start`, run `yaks api --json` and stay silent (no footer, no commands) when `yaks` is missing, `yaks path` finds no farm, or `contract` is below 6. In `print` and `rpc` modes (`ctx.mode`, `ctx.hasUI`) do nothing UI-shaped.
- **Footer status** with `ctx.ui.setStatus("yaks", ...)`: the shaving count, the inbox counts (human, agent) and overdue, from `yaks list --status shaving --json` and `yaks inbox --json`. Refresh at `session_start`, on `agent_settled`, and after a bash tool result whose command mentions `yaks`.
- **`/yaks-tui`**: suspend Pi's TUI, run `yaks tui` with the terminal inherited, resume (`ctx.ui.custom`, then `tui.stop()`, `spawnSync` with `stdio: "inherit"`, `tui.start()`), as `examples/extensions/interactive-shell.ts` in the Pi install does. Plain `yaks tui` for now: `/yaks-tui <id>` waits for [yaks-c701](/yaks/yaks/c7/yaks-c701.md), since `tui --yak` does not exist yet.
- Nothing in this slice writes to the farm.

## What it should teach us

- Does the handoff survive `tuiMode: fullscreen` (the alternate screen), and does Pi redraw cleanly afterwards?
- How often the footer needs refreshing to feel live. Each CLI call is about 0.2 s (measured 2026-12-26 on a 190-yak farm; `tick` is 0.9 s), so refreshes run off the input path and are never awaited by a keystroke.
- What `/reload` and `/resume` do to the extension's state (Pi's rule: start nothing from the factory, clean up in `session_shutdown`).

## Evidence

The extension loaded with `pi -e`; a screenshot or transcript of the footer with a shaving yak and an inbox row; a `/yaks-tui` round trip (open, `q`, Pi redraws); `pi -p` run in a farm and outside one, with no error.

#### 2026-12-26T19:59:05Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

![footer-frame](yaks-b836/footer-frame.png "Footer in the scratch farm: 1 shaving, 1 awaiting you, 1 for agents, 1 overdue")
