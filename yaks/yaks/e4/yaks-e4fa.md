---
id: yaks-e4fa
title: 'External subcommands: yaks <name> runs yaks-<name> from PATH when it is not a built-in'
status: hairy
type: idea
priority: 4
created: '2026-12-22T20:56:41Z'
tags:
- cli
---

From the Entire research ([yaks-1b20](/yaks/yaks/1b/yaks-1b20.md)): Entire's CLI dispatches any entire-<name> on PATH as entire <name> (as git does), and ships its own Brain, Graph and Investigate that way. For yaks this would let outside layers (Haks, tracker projections, a farm's own scripts) run as yaks subcommands without being bundled. Questions: how `--help` lists them, and whether YAKS_DIR and the actor are passed in the environment.
