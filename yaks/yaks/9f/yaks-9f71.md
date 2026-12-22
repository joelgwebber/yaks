---
id: yaks-9f71
title: 'Yak: trailer on code commits, written by a prepare-commit-msg hook from the yak being shaved'
status: hairy
type: idea
priority: 3
created: '2026-12-22T20:56:40Z'
tags:
- git
- cli
---

From the Entire research ([yaks-1b20](/yaks/yaks/1b/yaks-1b20.md)): Entire links every code commit to its context with an Entire-Checkpoint trailer added by a git hook. yaks recovers the code-to-yak link by grepping subjects for ids (yaks commits, about 87% coverage per [yaks-ff3c](/yaks/yaks/ff/yaks-ff3c.md)). A Yak: <id> trailer, filled from the actor's shaving yak by an opt-in prepare-commit-msg hook (never overwriting one the author wrote), would make yaks commits and yaks blame exact without storing hashes in yak files. Questions: does it survive squash landing (yaks land, [yaks-2355](/yaks/yaks/23/yaks-2355.md)); which yak when an actor shaves several (ask, or leave it out); install through yaks init or a separate command.
