---
id: yaks-07ff
title: yaks sync catches a farm up to a schema another machine migrated (no git command to copy)
status: shaving
type: feature
priority: 3
created: '2026-12-03T17:33:22Z'
parent: yaks-cdcb
tags:
- cli
- git
---

Joel, 2026-12-03: after another machine migrates the farm, every yaks command on this machine refuses the farm until it is pulled, and the refusal hands you a long `git -C <farm> pull --ff-only` to copy. Offer a yaks command instead.

Decided: `yaks sync` does it, with no new command.

- On a farm behind this yaks' schema, `sync` fetches. If the upstream is already on the newer schema and this checkout has no commits of its own and no uncommitted changes, it fast-forwards to the upstream and says so. It never commits, rebases or pushes in that state.
- If the upstream is still on the old schema, the farm needs `yaks migrate`, and `sync` says so.
- The refusal every other command prints names `yaks sync` instead of the git command lines.

The farm-too-new case, where this yaks is older than the farm, is unchanged: you have to upgrade.

#### 2026-12-03T17:33:23Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
