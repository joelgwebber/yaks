---
id: yaks-19c3
title: 'TUI: an activity log view of the farm (yaks log, newest first, with the shed each entry came from)'
status: hairy
type: idea
priority: 3
created: '2026-10-12T16:04:57Z'
updated: '2026-10-31T19:28:04Z'
parent: yaks-039b
depends_on:
- yaks-9eaa
tags:
- tui
---

Follow-up to the [yaks-38dc](/yaks/yaks/38/yaks-38dc.md) TUI plan (approach C in the 2026-10-12 brainstorm, deferred by Joel): an activity log view across every shed, newest first, i.e. `yaks log` over all sheds' farms: timestamp, actor, yak, first line, with the shed named. Arrival signals (a new ask in any shed flashes in the status bar) are part of approach B, not this. Build only after B and the Sheds tab (A) have been used for a while; decide then whether it is a view or a watch mode.

#### 2026-10-19T04:27:07Z

*delta:herd-pass*

Herd pass 2026-10-19: with one farm per machine this is just `yaks log` on screen; 'which shed' needs the stamps of [yaks-9eaa](/yaks/yaks/9e/yaks-9eaa.md).

#### 2026-10-31T15:56:26Z

*delta:Cloud Runners*

Adopted into `yaks-039b` under `yaks-da23` (2026-10-31): the note-based sheds rebuild is the natural place for this view work.

#### 2026-10-31T19:28:04Z

*yakherd*

Graduated from `yaks-da23` (shorn) to `yaks-039b`: a shorn parent must not hold unfinished children (Joel, 2026-10-31).