---
id: yaks-9ad8
title: Ship a yaks-worker agent for pi-subagents
status: hairy
type: idea
priority: 3
created: '2026-12-26T22:58:53Z'
parent: yaks-f43a
tags:
- agent
- skills
---

`pi-subagents` agents are markdown files with YAML frontmatter (`~/.pi/agent/agents/*.md`, builtin ones `scout`, `worker`, `reviewer`, ...). The package could ship a `yaks-worker` agent: the `worker` shape with the `yaks-working` skill preloaded and a short prompt that says claim the yak (`yaks shave`), keep notes, ask with `yaks ask` rather than guessing, shear against evidence, and name itself (`YAKS_ACTOR`) as the brief says. A coordinator session could then say "use yaks-worker on yaks-1234" and get the claim, brief, work, shear loop of the `yaks-coordinating` skill without writing the brief by hand.

Open: whether pi-subagents loads agents from a package's `agents/` directory (its README names `~/.pi/agent/agents` and a project `.pi/agents`); how the worker finds the brief (`yaks brief --as <name> <id>` as the task text); what landing means for a worker in the parent's checkout (nothing) or in an isolated one (see the sub-agent research, [yaks-af65](yaks-SUB)). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).
