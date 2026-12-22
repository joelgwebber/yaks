---
id: yaks-1b20
title: 'Research: Entire (git forge for agents): Trails, sessions/checkpoints, search, brain, plugins, and what yaks can take'
status: shorn
type: task
priority: 3
created: '2026-12-22T20:54:25Z'
tags:
- research
- agent
- git
---

Joel asked (2026-12-22) for a read of https://entire.com/ and its features built on git (Trails, CLI, Sessions, Agentic Search, Plugins), less the Git server itself except where it adds storage/API surface for those features, and what lessons the design holds for yaks features we have imagined or not. Findings go in a research dok under [doks/research/](/doks/research/), with the docs saved as sources.

#### 2026-12-22T20:54:35Z

*delta:ksQQUyp6GeISQcGa4xj_EELWopLOAMgs4pIBxBCA · kind: move · from: hairy · to: shaving · thread: ksQQUyp6GeISQcGa4xj_EELWopLOAMgs4pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-22T20:58:11Z

*delta:ksQQUyp6GeISQcGa4xj_EELWopLOAMgs4pIBxBCA*

Findings in [doks/research/entire.md](/doks/research/entire.md); two sources saved (36 docs pages as one directory source, and the CLI README at c211f86). Main lesson: Entire keeps append-only provenance in git (one ref per checkpoint, linked to code commits by an Entire-Checkpoint trailer) and mutable workflow state (trails, findings, approvals, memories) in its service. Filed [yaks-9f71](/yaks/yaks/9f/yaks-9f71.md) (Yak: trailer on code commits), [yaks-aeda](/yaks/yaks/ae/yaks-aeda.md) (landing approval pinned to a sha), [yaks-e4fa](/yaks/yaks/e4/yaks-e4fa.md) (external subcommands); notes on [yaks-ec18](/yaks/yaks/ec/yaks-ec18.md) (finding shape) and [yaks-ff3c](/yaks/yaks/ff/yaks-ff3c.md) (why output shape).

#### 2026-12-22T20:58:11Z

*delta:ksQQUyp6GeISQcGa4xj_EELWopLOAMgs4pIBxBCA · kind: move · from: shaving · to: shorn · thread: ksQQUyp6GeISQcGa4xj_EELWopLOAMgs4pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn
