---
id: yaks-20d4
title: 'Pi extension: warn when a file is edited with no shaving yak (rule 1 as a hook)'
status: hairy
type: idea
priority: 3
created: '2026-12-26T19:47:28Z'
parent: yaks-f43a
depends_on:
- yaks-3217
tags:
- agent
---

The `yaks` skill's first hard rule, "never write code without a shaving yak", is prose. A `tool_call` hook can check it. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md); needs a session identity from [yaks-3217](/yaks/yaks/32/yaks-3217.md).

On `write` and `edit` (not `bash`, which cannot be policed this way), look up this session's claims (`yaks list --status shaving --json`, filtered to the actor) and, when there are none, warn: a notification, and a one-line reminder to the model naming `yaks next` or the yak to shave.

- **Warn first; block only once it has earned it.** A false positive (a read-only session, a scratch file, someone else's farm) costs more than a missed claim.
- **Evidence before code.** Count how often the rule is actually broken: code commits made while the author had no shaving yak, from `yaks commits` and the notes' times. If it is rare, a skill line is enough and this closes unbuilt.
- **Which yak is mine?** The same question as [yaks-9f71](/yaks/yaks/9f/yaks-9f71.md) (a `Yak:` trailer filled from the actor's shaving yak). Answer it once, in yaks, if both go ahead.
- A project can say it does not want the gate: a setting in `config.yaml`.

#### 2026-12-26T20:25:03Z

*pi-yaks*

A data point, from [the survey](/doks/research/pi-extension-landscape.md#2-enforcement-may-not-be-worth-shipping): the Beads plugin for Pi, a mature tracker integration called an "enforcer", ships the per-session actor stamp and nothing that refuses or warns; its README lists the advisories, claim tracking and stop nudge of its earlier OpenCode version as not provided. It does not say why. Not proof the gate fails, but one more reason to measure how often rule 1 is broken before building one.
