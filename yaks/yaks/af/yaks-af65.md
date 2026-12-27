---
id: yaks-af65
title: Explore Pi sub-agents and their mapping to Delta sub-agents, and where yaks fits
status: shaving
type: spike
priority: 2
created: '2026-12-26T22:58:51Z'
parent: yaks-f43a
tags:
- research
- agent
- delta
---

Joel (2026-12-26): he has used Delta sub-agents heavily and Pi's `pi-subagents` not at all, and assumed `/tree` was a sub-agent tree. Explore how the two execution models work, what Pi's UI shows for sub-agents, whether Pi and Delta sub-agents map onto each other, and where our own affordances (actor, `yaks ask`, the inbox wake, a brief) fit. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

Findings so far, from the docs and source (nothing run yet): [Pi sub-agents, Delta sub-agents and yaks](/doks/research/pi-and-delta-subagents.md).

Needs a `/reload` in the thread before the hands-on part (the `subagent` tool is not loaded until then): the experiments are listed at the end of the dok.

#### 2026-12-26T22:58:51Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-27T02:42:32Z

*pi-yaks*

Experiment 1 done (a foreground child gets its own session id and actor; see the dok). Next: a background child, what Delta shows for a child, a worker that asks, an isolated worktree.

#### 2026-12-27T18:17:33Z

*pi-yaks*

Related, from the embedding research: whether a Pi run keeps going while a handed-off child holds the terminal (yes if the handoff is async; measured) and how Pi steers or stops sub-agents are in [Embedding TUIs across processes](/doks/research/embedding-tuis-across-processes.md#pis-lifecycle). The sub-agent experiments left here are unchanged.
