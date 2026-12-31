---
id: yaks-f43a
title: 'Pi integration: a yaks extension for the Pi coding agent'
status: shorn
type: epic
priority: 2
created: '2026-12-26T19:45:36Z'
tags:
- agent
- design
- pi
---

Explore a deeper integration between yaks and the Pi coding agent (`@earendil-works/pi-coding-agent`). Pi already runs the yaks skills and CLI through its bash tool, but shows nothing of the farm in its own UI and enforces none of what the skills only ask. Started from a conversation with Joel on 2026-12-26.

Findings and design: [Pi integration](/doks/design/pi-integration.md). In short:

- **Integrate at the CLI, not the files.** `--json` has a stated contract (`yaks api`). The files are at most a change signal, and every write goes through the CLI.
- **Hand over the terminal; don't embed.** An extension can suspend Pi's TUI and give `yaks tui` the whole terminal (the pattern in Pi's `interactive-shell.ts` example), so the yaks UI is not reimplemented.
- **Neutral facts go into yaks.** An orientation command serves every harness; the extension stays glue: a footer, commands and hooks.

Start small. The first slice is a walking skeleton, to see how the extension API behaves against a real farm; the rest are ideas filed so they are not lost, each to be argued from what the skeleton teaches.

## The family

- [first slice: footer status and `/yaks-tui`](/yaks/yaks/b8/yaks-b836.md): the starting point
- [a `/yaks` picker and yak-id autocomplete](/yaks/yaks/58/yaks-588c.md)
- [a per-session actor name](/yaks/yaks/32/yaks-3217.md), so an agent's notes are not stamped as the human
- [`yaks context`](/yaks/yaks/c7/yaks-c720.md): one orientation command for any harness; the second half of [yaks-1407](/yaks/yaks/14/yaks-1407.md)
- [the digest injected once per session](/yaks/yaks/d7/yaks-d7be.md)
- [waking on the inbox, answering in place](/yaks/yaks/70/yaks-703c.md)
- [a warning on edits with no shaving yak](/yaks/yaks/20/yaks-20d4.md), measure first
- [a `yaks_note` tool](/yaks/yaks/00/yaks-007a.md), measure first
- [clickable yaks links](/yaks/yaks/8d/yaks-8de1.md), [a keyboard link picker](/yaks/yaks/53/yaks-5329.md), and [an upstream link hook](/yaks/yaks/da/yaks-da75.md): live links in the transcript
- [a \`yaks-worker\` agent for pi-subagents](/yaks/yaks/9a/yaks-9ad8.md), and [the sub-agent exploration](/yaks/yaks/af/yaks-af65.md)
- [the Pi session id in session notes](/yaks/yaks/f3/yaks-f318.md)
- [where the extension lives and ships](/yaks/yaks/5a/yaks-5af4.md): asked of Joel

The survey of other Pi extensions:  [Pi extensions in our area](/doks/research/pi-extension-landscape.md).

Related outside the family: [yaks-c701](/yaks/yaks/c7/yaks-c701.md) (`yaks tui --yak <id>`, for a deep-linking `/yaks-tui`).

## Not doing

- reimplementing the yaks TUI in TypeScript
- an MCP server, or one typed tool per command, until a typed tool is shown to beat the CLI plus the skills for the model (cost is not the objection: Pi can defer a tool's schema, see [the survey](/doks/research/pi-extension-landscape.md))
- writing farm files directly

#### 2026-12-26T19:59:05Z

*pi-yaks · kind: move · from: hairy · to: shaving · child: yaks-b836*

moved: hairy -> shaving

#### 2026-12-28T18:38:23Z

*pi-yaks*

**Released as v0.0.51** ([release dok](/doks/releases/v0.0.51.md)): the Pi extension (footer, `/yaks-tui`, `/yaks-view`, `/yaks-links`, clickable links), `yaks tui --embed`, and `pi:<id>` actors for agent sessions, with toque's embed stream landed first. The family stays open for what is still ahead: the `yaks context` digest ([yaks-c720](/yaks/yaks/c7/yaks-c720.md)), the inbox wake ([yaks-703c](/yaks/yaks/70/yaks-703c.md)), the picker and autocomplete ([yaks-588c](/yaks/yaks/58/yaks-588c.md)), a beside-Pi pane ([yaks-28d3](/yaks/yaks/28/yaks-28d3.md)), the embedded view's gaps ([yaks-eb76](/yaks/yaks/eb/yaks-eb76.md)), the gallery keyword ([yaks-3ef8](/yaks/yaks/3e/yaks-3ef8.md)), and the rest.

#### 2026-12-29T23:23:10Z

*pi-yaks*

Where the epic stands after v0.0.52 (2026-12-29). 26 children: 15 shorn, 1 shaving (yaks-3ef8, only the gallery listing to confirm), 9 hairy, 1 dead.

Shipped: footer, async full-screen handoff, session identity (`pi:<id>`), the embedded overlay, clickable links, `yaks context` and its once-per-session digest, `/yaks` (pane / overlay / full-screen in the person's order, completion from the conversation), the held-yaks widget, and the TUI side it needed (`--open`, `--view`, a narrow-pane layout, no lost first key). Joel has used the pane, single yaks, doks and completion and says they work.

Hairy, with where each is:
- yaks-703c wake on the inbox, answer an ask in place; yaks-20d4 an edit gate (measure first); yaks-007a a `yaks_note` tool (measure first): the three "agent behaviour" ideas, none started.
- yaks-eb76 what the embedded overlay still lacks: the mouse, RPC-mode fallback, slow writes, an external editor, the cursor.
- yaks-9ad8, yaks-af65 sub-agents: a yaks-worker for pi-subagents, and how Pi's map to Delta's. yaks-f318 the session id as the harness name in session notes.
- Upstream asks: yaks-da75 a link-click hook, yaks-6ee5 a docking overlay. Both want writing up as Pi issues.
Not verified anywhere: Rex (the `rex split` command is built and tested but never run on a live Rex), and a zellij or wezterm `YAKS_PI_PANE_CMD`.

#### 2026-12-30T16:09:29Z

*pi-yaks*

2026-12-30: Rex split confirmed working by Joel. Next pass is a simplification, held on yaks-89b3 (proposal and six questions for Joel); the design dok has the state and the measurements it rests on. The docs audit for the Pi family is on yaks-8697 (items 1 to 13).

#### 2026-12-30T16:28:38Z

*pi-yaks*

Reorganised 2026-12-30 with Joel. This family is now only the simplification arc: yaks-89b3 (design, decisions in its notes) with its tasks yaks-60d4 (yaks open), yaks-7088 (Pi on yaks open), yaks-95e2 (yaks goto), yaks-d219 (only if needed), plus yaks-3ef8 (the gallery listing). Every other open Pi yak is now solo and tagged pi (`yaks list --tag pi`): 007a, 20d4, 6ee5, 703c, 9ad8, af65, da75, eb76, f318, 5c24.

#### 2026-12-31T02:52:52Z

*Joel Webber · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-31T02:52:52Z

*Joel Webber · kind: change*

All done.
