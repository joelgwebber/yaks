---
id: yaks-5d41
title: Consider changing "sheds" to show reverse-chronological changes, rather than entire yak families
status: hairy
type: idea
priority: 3
created: '2026-12-26T22:48:19Z'
tags:
- tui
- cli
- sheds
---

The current UI shows all the yaks an actor has "touched", but this is often a small change to a much larger yak, and seeing only the yak itself often obscures more important context, like the actual change/comment made.

Instead, we could show a capped number of reverse-chronological changes/comments on each line. And selecting the shed itself could show the full set. This would make it a lot easier to see what's *actually* going on in the shed.

#### 2026-12-26T23:00:00Z

*pi-yaks*

A consumer to keep in mind, from the Pi extension ([yaks-f43a](/yaks/yaks/f4/yaks-f43a.md)): the footer and an overlay would show "what is actually going on" per shed, and a reverse-chronological feed of recent changes and comments per actor is exactly what they want to render, more than the touched yaks. Two requests if this goes ahead: a `--json` shape for it that is a contract (`sheds --json` is diagnostic today, so an integration cannot rely on it), and a cap and a `--since` so a refresh stays cheap (each refresh is a process, about 0.2 s). Each Pi session is now its own actor ([yaks-3217](/yaks/yaks/32/yaks-3217.md)), so a shed per session is meaningful there.

#### 2026-12-28T21:19:03Z

*pi-yaks*

Another consumer: a passive Pi widget for "what this thread is working on" (design dok, "Placement"). `ctx.ui.setWidget()` reflows the conversation (a few rows above the editor), unlike an overlay, so it suits this. It would read a `--json` feed of an actor's recent changes: the same data as the reverse-chronological shed row this yak proposes, capped to a few lines per yak.
