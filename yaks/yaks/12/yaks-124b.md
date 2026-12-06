---
id: yaks-124b
title: yaks verify and yaks wait report their runs with OSC 7501
status: hairy
type: feature
priority: 3
created: '2026-12-06T03:13:37Z'
parent: yaks-9551
depends_on:
- yaks-ffa3
tags:
- cli
---

Two long-running CLI commands should say what they are doing in the terminal's status (see [Rex terminal integration](/doks/research/rex-terminal-integration.md#program-status-protocol-osc-7501)), using the same helper as [yaks-ffa3](/yaks/yaks/ff/yaks-ffa3.md) (do that one first).

- `yaks verify <id>`: `working` with `msg=verify <id>` while the command runs, then `done` (PASS) or `error` (FAIL), sent just before exiting so the record stays for the user to find.
- `yaks wait`: `idle` while waiting; `done` with what arrived when it fires; on timeout, `clear`.

Only when stdout is a tty; never with `--json`.
