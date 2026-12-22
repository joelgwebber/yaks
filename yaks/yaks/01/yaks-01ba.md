---
id: yaks-01ba
title: 'Cross-farm inbox: inbox rows from several farms, each naming its farm'
status: hairy
type: feature
priority: 3
created: '2026-12-22T00:52:30Z'
depends_on:
- yaks-9cbd
tags:
- cli
---

Split out of [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md), which builds `yaks farms` and the library that finds this machine's farms.

Either `yaks inbox --farm <dir>...` / `--all-farms`, or `yaks farms --inbox` printing the rows themselves: settle in a design pass. Rows carry their farm so a caller can open one with `yaks -C <checkout> tui --yak <id>` ([yaks-c701](/yaks/yaks/c7/yaks-c701.md)). A user: Rex command-palette actions ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md)).
