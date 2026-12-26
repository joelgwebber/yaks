---
id: yaks-703c
title: 'Pi extension: wake on the inbox with `yaks wait`, and answer an ask in place'
status: hairy
type: feature
priority: 3
created: '2026-12-26T19:47:28Z'
parent: yaks-f43a
depends_on:
- yaks-b836
tags:
- agent
---

The inbox is the human-agent handoff, and Pi is where the human often is. Two directions. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md); builds on [yaks-b836](/yaks/yaks/b8/yaks-b836.md).

- **Wake on an answer.** After an agent runs `yaks ask`, the extension runs `yaks wait --for agent --new` in the background and, when it returns, notifies the person and, if Pi is idle, sends the agent a message naming the yak (`pi.sendMessage` with `triggerTurn`). `yaks wait` exits 0 with the rows, 2 on timeout. Start it on demand or at `session_start`, never from the factory, and stop it at `session_shutdown`.
- **Answer in place.** When a `needs: human` yak appears (`yaks wait --for human --new`), show it with `ctx.ui.input` and run `yaks answer`. This is the human's dialog: an agent never answers its own ask, so it must be reachable only from the person's input, never from a tool call.

Related: [yaks-1ea3](/yaks/yaks/1e/yaks-1ea3.md) does the same inside the yaks TUI (an inbox overlay, answer in place). Share the vocabulary, not the code.

Open:

- polling cost: `wait` re-reads the farm every 2 s by default
- whether several Pi sessions on one farm each raise the same row
- limiting a wake to the yak this session asked about: `wait` takes the filter flags, so `--where id=<yak>` should do it (to check)

#### 2026-12-26T20:25:03Z

*pi-yaks*

Delivery patterns worth copying, from [the survey](/doks/research/pi-extension-landscape.md#5-how-to-wake-an-agent-without-losing-or-repeating-a-message): `pi-dogsled` hands a wake to the session as one custom message and acknowledges it when Pi ends that message, so a crash repeats a message and never loses it; it watches its inbox directory with `fs.watch` instead of polling. `marshal-pi` injects through Pi's steering API, starting a turn when idle, and pulls the durable inbox before each turn to catch what arrived while the session was closed. Our rows stay until `yaks pickup`, which is already at-least-once; the lessons are one message per wake and the pull before a turn.

#### 2026-12-26T22:21:41Z

*pi-yaks*

What sub-agents look like in Pi, read from the docs (not tried): with `pi-subagents`, a parent session starts a child session for a named agent (`scout`, `worker`, `reviewer`, ...) with its own job and context. Foreground children run inside the parent Pi process and stream into the conversation; background children run in a detached runner and wake the parent when done. A child has no UI of its own to prompt the person. The package already has `contact_supervisor` (child to parent agent) and `subagent_reply` (parent answers a child's question).

So `yaks ask` is the other channel: durable, to the **human**, surviving the run and the machine. The case for this yak: a child asks, its run ends, and today nobody is told. The parent session's extension sees the `needs: human` row (it can name the asker, now that each session is its own actor, [yaks-3217](/yaks/yaks/32/yaks-3217.md)), offers the dialog, runs `yaks answer`, and the child is resumed (`subagent_resume`) or a new one picks it up with `yaks pickup`. Caveats: foreground children do not load the parent's extensions unless `subagents.defaultSubagentOnlyExtensions` names them (Delta's README), which matters only if a child needs the extension itself; the parent's does the watching.

Worth trying `pi-subagents` once by hand with a `yaks ask` in a worker's brief before designing more.
