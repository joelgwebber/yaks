---
id: yaks-c701
title: 'yaks tui --yak <id>: open on one yak''s detail, expandable into the full TUI'
status: shaving
type: feature
priority: 2
created: '2026-12-06T03:35:43Z'
tags:
- tui
---

Many requests are about one yak: answering an ask, reviewing what an agent just did, looking at a yak someone linked. Today that means opening the full TUI (which starts in a list, slow on a big farm) and finding the yak. Add a focused start: `yaks tui --yak <id>` opens with that yak's detail filling the screen.

Agreed with Joel on 2026-12-05 while discussing Rex command-palette actions ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md)), but it needs no Rex: an agent can tell the user to run it, and other harnesses can link to it.

## Behaviour

- Opens straight on the yak's detail, full-screen: no list, no tab row, so the first frame is cheap even on a large farm.
- The normal detail keys work: follow links, answer (`a`), edit, add a note.
- One key expands into the full TUI at that yak (the list around it, the tabs), as if you had navigated there; `o` goes back from anything you follow. `Esc` or `q` from the single-yak view quits.
- A yak that doesn't exist is a clear error before the terminal is taken over.
- Respect `-C`, so a script can open a yak of any farm: `yaks -C <checkout> tui --yak <id>`.

## Questions for the design pass

- `--yak` for a dok too (`--open <id-or-path>`)? Lean: take any farm path, since the detail pane already shows doks.
- How it interacts with the saved session ([yaks-c961](/yaks/yaks/c9/yaks-c961.md)): a `--yak` start shouldn't restore the last session, and should it save one? Lean: don't restore; save only once expanded to the full TUI.
- The expand key: pick it by the key rules in `docs/tui.md` ("Key families and rules").

## Evidence

A toque frame of the single-yak view and one after expanding, attached; `--help`, `docs/tui.md` and the skills updated.

#### 2026-12-26T19:48:32Z

*pi-yaks*

Found while filing [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md): `yaks tui --yak <id>` is already advertised, though the flag does not exist (`yaks tui --yak x` is refused as an unexpected argument, 0.0.50). The text is in the `inbox` command's help (the `--farm` paragraph in `src/main.rs`) and in `docs/cli.md`, both from the cross-farm inbox change. Fix the wording until this lands, or land this first.

A second user: the Pi extension's `/yaks-tui <id>` ([yaks-b836](/yaks/yaks/b8/yaks-b836.md)) wants the same deep link.

#### 2026-12-26T22:21:41Z

*pi-yaks*

A use for the focused mode from the Pi extension ([yaks-f43a](/yaks/yaks/f4/yaks-f43a.md)): a light overlay in Pi lists yaks (shaving, awaiting you, overdue); `Enter` on one should land on exactly this view, full-screen, with `q` back to Pi. That makes the single-yak start the natural "expand" target of every lightweight UI (an overlay in a harness, a palette action in Rex), and it argues for keeping its first frame cheap. The extension already asks `yaks tui --help` for `--yak` before passing it, so it starts using this the day it lands.

#### 2026-12-28T21:19:02Z

*pi-yaks*

This is the keystone of the Pi placement work (design dok, "Placement: where the yaks UI shows in Pi"). `yaks tui --help` today has no launch argument at all (only --headless, --size, --diff, --embed), so each of these waits on it: a multiplexer pane beside Pi (yaks-28d3: `rex split --ratio 40 -- yaks tui --yak <id>`), a Pi overlay (`yaks tui --embed --yak <id>`), and the in-conversation yak links.

From the narrow-width run (target/pi-research/sidebar/, attached to yaks-eb76): the single-yak start should also work at 40 to 60 columns, since that is where it will often live. Enter on a yak already shows the detail over the whole area at 60 columns, and reads well.

#### 2026-12-28T22:53:41Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
