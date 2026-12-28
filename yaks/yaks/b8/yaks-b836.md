---
id: yaks-b836
title: 'Pi extension, first slice: farm status in the footer, and `/yaks-tui` hands the terminal to `yaks tui`'
status: shorn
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

#### 2026-12-26T20:08:07Z

*pi-yaks*

First light reached: the extension runs in a real Pi (1.12.0, `tuiMode: fullscreen`) and the footer and `/yaks-tui` work. Left shaving, not shorn, until Joel has tried it in his own Pi.

## What exists (uncommitted in the code checkout)

- `npm/yaks/extensions/yaks.ts`: the extension. `npm/yaks/extensions/status.ts`: the pure part (counts, the footer line, the guard), importable without Pi.
- `npm/yaks/package.json`: a `pi.extensions` manifest, and `extensions/` in `files`. `scripts/build-npm.mjs` now copies `extensions/` into the published launcher; without that the manifest would point at nothing. `npm pack --dry-run` on its output lists both files.
- `npm/yaks/test-extension.mjs`: runs under plain `node` against a stub of Pi's API (guard states, refresh triggers, shutdown, a late answer dropped). Two mutations of the extension (no stale-answer check; refresh on any bash command) each make it fail.
- `docs/pi.md`, linked from `docs/README.md`.

## Evidence

- A frame of the footer with every segment lit, the transcript of the run, and the text frame: attached to this yak ([the frame](yaks-b836/footer-frame.png)).
- The handoff, under `fullscreen`: `/yaks-tui` gives the yaks TUI the terminal; `q` returns to a clean Pi with a refreshed footer and no child process left.
- The footer against the CLI: 5 shaving, 7 for agents, 4 overdue, as `yaks list`, `inbox` and `list --due` say. In a scratch farm it followed shave, ask, answer, an overdue yak and shorn made from another shell.

## Found on the way

- The yaks TUI sometimes ignores a `q` pressed in its first seconds, with no Pi involved: [yaks-4f0b](/yaks/yaks/4f/yaks-4f0b.md).
- `tui --yak <id>` is still advertised before it exists: the extension asks `yaks tui --help` before passing it, so `/yaks-tui <id>` starts working when [yaks-c701](/yaks/yaks/c7/yaks-c701.md) lands.

## Not verified

The `agent_settled` and `tool_result` triggers were not run in a live Pi (that needs a model call); the unit test covers them against a stub. The extension also has not been run with the delta-pi package loaded.

#### 2026-12-26T22:58:26Z

*pi-yaks*

Shorn on Joel's say: he installed the package from the checkout, `/reload`ed it into a running Pi session, and confirmed the footer and `/yaks-tui` (fullscreen) work. The evidence is attached above; everything the first slice promised is done.

Still true: the code (`npm/yaks/extensions/`, the `package.json` manifest, the `scripts/build-npm.mjs` copy, `docs/pi.md`, `npm/yaks/test-extension.mjs`) is uncommitted in the code checkout, so it reaches users with the release after 0.0.50. Follow-ups are their own yaks under [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md): the picker and overlay ([yaks-588c](/yaks/yaks/58/yaks-588c.md)), the inbox wake ([yaks-703c](/yaks/yaks/70/yaks-703c.md)), and the link work filed today.

#### 2026-12-26T22:58:27Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-26T22:58:27Z

*pi-yaks · kind: change*

A Pi extension ships in the `@j15r/yaks` package: the farm's shaving, awaiting-you, waiting-for-agent and overdue counts in Pi's footer, and `/yaks-tui` to open the yaks TUI full-screen from inside Pi and return to it.

#### 2026-12-28T16:42:40Z

*pi-yaks · commit: c1f7e33b33261d90b7813372df56e1a861aba712*

Landed on main in [c1f7e33b](commit:c1f7e33b) with the rest of the Pi extension.

#### 2026-12-28T16:43:20Z

*pi-yaks · kind: change · section: added*

A Pi extension ships in the `@j15r/yaks` package (`pi install npm:@j15r/yaks`): the farm's shaving, awaiting-you, waiting-for-agent and overdue counts in Pi's footer, and `/yaks-tui` to open the yaks TUI full-screen from inside Pi and return to it.
