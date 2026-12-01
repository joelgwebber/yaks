---
id: yaks-5ac3
title: 'Show a saved view in a running TUI: an agent hands the user a lens to open'
status: hairy
type: idea
priority: 3
created: '2026-12-01T17:55:04Z'
parent: yaks-2c16
depends_on:
- yaks-fe9e
tags:
- tui
- cli
- agent
---

Filed at Joel's request (2026-12-01, answer to Q7 on [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md)): come back to this after the lens ([yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md)) lands.

Agents often put yak and dok links in chat that the user's UI can't open. The [navigation design](/doks/design/navigation.md#7-the-clis-twins) gives the CLI `yaks view save` and `list --view`, so an agent can already *build* a view ("the yaks we just finished"). This yak is the next step: get that view, or a single subject, *in front of* the user in a running `yaks tui`, for example pushed as a history location so `o` returns them to where they were.

The questions in the parent [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md) apply: several TUIs, naming, concurrent agents.
