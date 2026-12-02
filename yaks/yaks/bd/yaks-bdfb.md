---
id: yaks-bdfb
title: Extend "Due" view to show yaks that will regrow in the future
status: shaving
type: feature
priority: 3
created: '2026-11-25T04:45:04Z'
parent: yaks-cdcb
depends_on:
- yaks-41de
tags:
- tui
---

It would be useful to be able to see yaks that aren't currently "[over]due", but will eventually regrow. Maybe just an extension of the "due" view?

#### 2026-12-02T21:17:16Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-02T21:17:19Z

*sched-1*

Claim (yakherd `nav-design`), batch 4. Owner: worker `due-1` (claude-sonnet-5-5), base `21318005`. Design: [navigation design](/doks/design/navigation.md) §3 (Due row) and Q5, agreed by Joel ("the dimming affordance is perfect").

Scope:

- The Due view also lists **shorn yaks with `every:`**, at their next occurrence (the date `regrow-due` would reopen them at; reuse `recur`'s calculation, don't copy it). They are dimmed like a tree's context rows, mixed in by date with the open dated yaks, and soonest first.
- Their row shows the next date (`regrows 2026-12-08`, or similar).
- `yaks list --due` (and `--before`) includes them the same way, marked in text and as a field in `--json` (`next_due` or `regrows`; say which in a `Decision:`).
- One predicate for both, in the library (`lens`/`filter`/`recur`), not one per surface.

Out of scope: row layout (`rows-1`; use the existing row and add only the regrow marker); keymap; the Pinned rename; widening.

Evidence: tests (a shorn weekly yak appears at its next date, a shorn yak without `every:` does not, an open one stays as is); a frame of Due with a dimmed regrowing yak (attach); `list --due` output on a scratch farm; `docs/tui.md`, `docs/cli.md` and the scheduling skill's mention of Due; gate; fmt.

#### 2026-12-02T21:18:47Z

*due-1*

Start (due-1).

- date: Wed Dec  2 21:18:44 UTC 2026
- yak path: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/bd/yaks-bdfb.md`
- top-level: `/Users/joel/src/yaks/.delta/worktrees/xcknqempjg3z/yaks`
- base commit: `213180052fcdd176ef44bcb7785d0c6300d0451e` (main)
