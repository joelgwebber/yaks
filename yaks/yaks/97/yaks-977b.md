---
id: yaks-977b
title: 'CLI: --ready/--tangled ignore status; next, tangled and inbox silently overwrite --status'
status: hairy
type: bug
priority: 3
created: '2026-12-01T16:51:22Z'
parent: yaks-cdcb
tags:
- cli
---

From the [navigation design](/doks/design/navigation.md), section 1.

- `list --ready` returns 96 hairy, 7 shaving and 725 shorn yaks; the help says "Keep only hairy yaks". `Rel::Ready` / `Rel::Tangled` in `src/query.rs` do not check status; only `next` sets it. The TUI drawer chips share the predicate.
- `next` and `tangled` overwrite `--status` with hairy, `inbox` with every status: `inbox --status dead` returns hairy yaks.

Fix: `ready`/`tangled` imply `status: hairy` in the query tree (one place); a command that fixes status refuses a conflicting `--status` rather than ignoring it.
