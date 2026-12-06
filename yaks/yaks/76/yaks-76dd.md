---
id: yaks-76dd
title: 'Idea: Rex command-palette actions for yaks'
status: hairy
type: idea
priority: 3
created: '2026-12-06T03:13:39Z'
parent: yaks-9551
tags:
- tui
---

Rex actions (Lua in `init.lua`) can prompt in the command palette with `rex.ui.input` and `rex.ui.pick`, and the prompt shows on every connected Rex client, including the phone. Could yaks ship actions such as "open a yak" or "pick from the inbox"? Not ready to build; this records what was learned on 2026-12-05. Findings: [Rex terminal integration](/doks/research/rex-terminal-integration.md#scripting-actions-and-palette-prompts).

## Problems found

- **Which farm.** An action's `ctx` names the session and focused pane, never a farm. From a random tab there is no good answer. The best source: the panes already running `yaks tui`, found by `rex block call -b <block> process` (foreground `name: yaks` plus its `cwd`; tested), or by their OSC 7501 records (`app=yaks`).
- **Where it runs.** On Mac and Windows, an action runs on the client machine even for a remote session, so `rex.exec{"yaks", ...}` can't see a remote farm. On iOS it runs on the server, from that server's config.
- **Weak UI.** `rex.ui.pick` filters a flat list of at most 2,000 items, with nothing like the TUI's fuzzy finder; fine for an inbox or a pasted id, not for a large farm. Answering usually needs the yak's full context, which means a terminal pane anyway.

## The likely shape, if ever

Not a fresh `yaks` in the action, but driving the TUI the user already has open: find its pane, focus it, and tell it to show a yak or the inbox. That is the same problem as [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md) (an affordance to drive a running TUI) and [yaks-5ac3](/yaks/yaks/5a/yaks-5ac3.md) (show a view in a running TUI); typing keys into the pane (`rex send`) is the crude version, an addressable per-instance channel the real one. Revisit with yaks-2c16.
