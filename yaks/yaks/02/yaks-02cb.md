---
id: yaks-02cb
title: 'Pi extension: a passive widget for the yaks this thread is working on'
status: shorn
type: idea
priority: 3
created: '2026-12-28T21:19:28Z'
parent: yaks-f43a
tags:
- agent
---

A passive display of what this thread is working on, as a Pi **widget** (`ctx.ui.setWidget()`, a few rows above the editor), not an overlay: a widget reflows the conversation, an overlay covers it (design dok, "Placement"). Like the todo extensions: three to five lines, e.g. `yaks-d7be shaving · note 2m ago · 1 awaiting you`, one per yak this actor holds, plus the latest change on each.

Needs a feed: an actor's recent changes, capped per yak, as JSON. That is the reverse-chronological shed row proposed in [yaks-5d41](/yaks/yaks/5d/yaks-5d41.md); build the feed there, in yaks, and keep the widget to rendering a line per yak. Off by default or on? Decide with Joel after trying it; the footer already carries the counts. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

#### 2026-12-29T19:20:55Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-29T19:30:37Z

*pi-yaks*

Done in the commit above (pushed). The passive display Joel asked for, as a widget (reflows the conversation) not an overlay (covers it). Shows the yaks this session's actor holds: no `claims`, no rows. Needs no new yaks feature: `yaks context --json` already had `claims` with the time of the newest note.

Verified in real Pi in a scratch farm: claimed as the session's actor, the line appeared within the poll; sheared, it went. Limits, documented: a session that writes as another name (`--as`) holds yaks under that name and shows none, so for this repo's own agents (who use `--as pi-yaks`) the widget stays empty; the polling is the footer's (a yak the agent claims shows by the end of its run, or within a minute).

yaks-5d41 (a reverse-chronological feed of changes per shed) would let this show what changed, not only that a yak is held; it is the natural next step and is still open.

#### 2026-12-29T19:30:37Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T19:30:37Z

*pi-yaks · kind: change*

In Pi, a few lines above the editor name the yaks this session is working on (the ones its actor holds, with the time of the newest note), and go when it sheers them; `YAKS_PI_WIDGET=0` turns it off.
