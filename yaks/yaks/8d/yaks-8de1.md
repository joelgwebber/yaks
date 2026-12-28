---
id: yaks-8de1
title: 'Pi extension: make the yaks link grammar clickable in the transcript (a Markdown transformer to file: URLs)'
status: shorn
type: feature
priority: 3
created: '2026-12-26T22:58:51Z'
parent: yaks-f43a
tags:
- agent
---

Make the yaks link grammar clickable in Pi's transcript. The `yaks` skill tells agents to write yak, dok, `code:` and `commit:` links in a short form that a markdown host can follow; Pi cannot: its renderer only makes `http(s)`, `mailto` and `file:` URLs (and relative paths that exist) clickable, so `[yaks-3217](yaks-3217)` and `[x](/doks/design/pi-integration.md)` show as plain text. Findings and the click chain proven end to end: [Links and clicks in the transcript](/doks/design/pi-integration.md#links-and-clicks-in-the-transcript-2026-12-26). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

`pi.registerMarkdownTransformer` rewrites the Markdown for display only. A transformer that turns the grammar into `file://` URLs on the farm's files makes every such link clickable in fullscreen mode (Pi then runs `open <url>`: the file opens in the default app for `.md`).

## Must

- Skip code spans and fenced code (the first experiment rewrote an id inside backticks).
- Link only ids and paths that exist: keep a cached set of ids from `yaks list --json` (the transformer is synchronous and runs on every streaming update, so it never spawns a process), refreshed with the footer.
- Rewrite both forms: `[id](id)` and a bare `yaks-xxxx`; farm paths (`/doks/...`, `/sources/...`) to the farm root; `code:path#L12` to the checkout; leave everything else alone.
- Skip streaming updates that end mid-link; fall back to the original Markdown on any error.
- Hyperlinks are off in a terminal Pi cannot confirm supports OSC 8 (tmux without `hyperlinks` in its client features): then the link text shows as before, no worse than today.

## Open

- A click opens the file in the default `.md` app, not in Pi. Whether that is useful enough alone, or the keyboard [link picker](/yaks/yaks/53/yaks-5329.md) is the real feature and this is its mouse cousin.
- `commit:` links want the host URL (`yaks url`), which is a process per link: resolve lazily, or leave them.

#### 2026-12-27T02:42:27Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-27T02:42:30Z

*pi-yaks*

Built with the picker ([yaks-5329](/yaks/yaks/53/yaks-5329.md)): `linkify` in `npm/yaks/extensions/links.ts`, registered with `pi.registerMarkdownTransformer` for user, assistant and custom text (a sub-agent's report is a custom message; Pi's default is user and assistant only). Run in a real Pi: with hyperlinks on, the link targets are no longer printed beside the text, and the earlier experiment showed a click in fullscreen makes Pi run `open file:///...`.

Rewritten: a bare yak id; `[x](yaks-xxxx)`; `[x](/<herd>/yaks/<s1>/<id>.md)`; `[x](/doks/...md#anchor)` and the `sources/` and `sessions/` forms. Left alone: code spans and fenced blocks; anything not in the farm; links that are not ours (a URL with an id in it); and, so far, bare farm paths in prose, `code:` and `commit:` links. `YAKS_PI_LINKS=0` turns it off.

Open, for Joel's call: a click opens the farm file in the default `.md` app, not in Pi. Whether that is worth having on by default, given the picker is the in-Pi route. And the upstream hook ([yaks-da75](/yaks/yaks/da/yaks-da75.md)) would let a click open the overlay.

#### 2026-12-28T16:42:39Z

*pi-yaks · commit: c1f7e33b33261d90b7813372df56e1a861aba712*

Landed on main in [c1f7e33b](commit:c1f7e33b) with the rest of the Pi extension; shipping in the next release (0.0.51). Joel has used it; no open item was left on this yak.

#### 2026-12-28T16:42:39Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-28T16:42:39Z

*pi-yaks · kind: change*

The Pi extension makes the yaks link forms in the transcript clickable: a yak id, and links to a yak or a farm document, become `file:` links to the farm's files.
