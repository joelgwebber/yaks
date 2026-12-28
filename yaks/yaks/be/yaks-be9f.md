---
id: yaks-be9f
title: 'Rex 1.1 blocks: a sheds and inbox board with typed methods, and a flavor that opens farm documents (spike, after 1.1)'
status: shorn
type: idea
priority: 3
created: '2026-12-27T18:15:35Z'
parent: yaks-9551
tags:
- tui
- research
---

Rex 1.1 blocks are plugin processes that draw a cell grid, declare typed methods, react to events (including other blocks' program-status changes) and keep saved state, over a protocol Mitchell Hashimoto calls "just JSON over HTTP" ([the post and slides](/sources/2026/12/2026-12-27-7a22ab0d), [the dok](/doks/research/embedding-tuis-across-processes.md#rex-blocks)). Slide 1 is nearly `yaks sheds` (a board of agents and what each says), and slide 2 is nearly `yaks answer` (reply to an agent from a key). Not started: 1.1 is not released, the protocol is undocumented, and the preview server has not been run.

When 1.1 is out (or on the preview channel):

- Spike a **sheds and inbox board** block in Lua over `yaks ... --json`: each agent's yak and `needs` state, a key to answer an ask.
- Try **typed methods** (`inbox`, `answer`, `next`), callable as `rex block call`, from another block or from an agent, and listed in the palette.
- Find out whether a block in another language can draw (the `frame` vocabulary, styling), which decides whether a yaks block could be fed by the embed stream of [@C@](@C@).
- Try `session.open_items` with a flavor that claims farm documents, and a floating layer for a detail popup.

Do first: read the preview docs, install the preview server, and `rex api list` / `rex block inspect`. Family: [yaks-9551](/yaks/yaks/95/yaks-9551.md) (Rex integration).

#### 2026-12-28T02:01:43Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-28T02:05:10Z

*pi-yaks*

Done on the **Rex 1.1.0-preview.4** preview, run 2026-12-27 headless and **in isolation** beside the live Rex (its own `HOME`, state and socket; the live server was not touched). Findings, with the dok's new section [What running the preview showed](/doks/research/embedding-tuis-across-processes.md#what-running-the-preview-showed-2026-12-27); the plugins, the server's API listing and a transcript are attached to this yak under `rex-preview/`.

- **Mitchell's slides run as shown.** The Notes and Board examples (typed from the OCR) load unchanged. Typed methods appear in `rex block inspect`, are called with `rex block call`, and are validated before the code runs.
- **A yaks board block took about 80 lines of Lua** over `yaks ... --json`: Shaving and Inbox from the real farm, with `refresh`, `use` and `answer`. `answer` ran the real `yaks answer` in a scratch farm.
- **It reacts to other blocks.** It stayed stale until another block reported OSC 7501 program status, then re-read the farm on its own.
- **Non-terminal blocks are server-hosted cell grids with the terminal method set** (`format`, `input`, `resize`), so an agent can read a block's screen through the API with no client.
- **Boundaries in preview.4:** a Lua block cannot yet declare `open` claims (ignored with a warning), so a yaks flavor cannot yet take farm documents; a write from a block inherits the server's identity, so it needs `--as`; `rex block stream` is not implemented.
- **Not tested:** how the Mac or iOS app draws a block, key bindings, saved state across a restart, other plugin languages.

The follow-up to make this a shipped block is [yaks-cbc4](yaks-cbc4).

#### 2026-12-28T02:05:25Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-28T02:05:25Z

*pi-yaks · kind: change · section: none*

No user-facing change.
