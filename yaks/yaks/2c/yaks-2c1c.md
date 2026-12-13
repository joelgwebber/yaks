---
id: yaks-2c1c
title: 'Authorship recorded, not inferred: an agent''s name never sticks to the human''s checkout, and no agent write falls through to the human''s name'
status: hairy
type: bug
priority: 2
created: '2026-12-13T20:37:55Z'
tags:
- cli
- agent
---

Proposal 2 of [the No AI Slop findings](/doks/research/no-ai-slop-manifesto.md#what-yaks-could-do), split from [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) (Joel accepted, 2026-12-13).

Joel's report on that answer: "I keep ending up with some random shed associated with my own comments." Diagnosed 2026-12-13 by tick-1: `/Users/joel/src/yaks/.git/config` has `yaks.actor = sched-1`, and the farm worktree reads the same config, so every write Joel makes there (his TUI answers today included) is stamped `sched-1`. An agent ran `whoami --set sched-1` in the main checkout, and the name stuck for the human. Fix for now: `git config --unset yaks.actor` in that checkout.

The mechanism, both directions:

- An agent's name must not stick to a checkout the human uses: `whoami --set` from a harness should write a per-thread or per-user store, never the shared repo config.
- An agent's write must not fall through to the human's git name (the proposal as filed).
- `whoami --set` records `kind: human|agent`, and `sheds` can show it.

Related: [yaks-5250](/yaks/yaks/52/yaks-5250.md) (`whoami --set` names only one checkout; under Delta's sandbox it cannot write at all), [yaks-4ed6](/yaks/yaks/4e/yaks-4ed6.md) (`--as` and the commit trailer).
