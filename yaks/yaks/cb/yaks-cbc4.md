---
id: yaks-cbc4
title: 'Rex: ship the yaks board block (waits on the 1.1 release; needs file-type claims for Lua blocks)'
status: hairy
type: feature
priority: 3
created: '2026-12-28T02:05:10Z'
parent: yaks-9551
depends_on:
- yaks-be9f
tags:
- tui
---

Make the Rex board spike of [yaks-be9f](/yaks/yaks/be/yaks-be9f.md) something to ship once Rex 1.1 is out. The spike (about 80 lines of Lua, attached to that yak) drew Shaving and Inbox from a farm, answered an ask through a typed method and refreshed when another block reported OSC 7501 program status. Family: [yaks-9551](/yaks/yaks/95/yaks-9551.md); findings in [Embedding TUIs across processes](/doks/research/embedding-tuis-across-processes.md#what-running-the-preview-showed-2026-12-27).

Waits on the release (preview.4 is not stable), and on three things the preview does not do yet:

- **Claim farm documents.** A Lua block type ignores `open` in preview.4, so it cannot take `text/markdown` farm files over the viewer's `*/*` fallback (and decline the rest). Ask, or try a plugin in another language.
- **Which farm.** The spike reads a `cwd` set by a `use` method or an environment variable; a real block needs the farm of the session's tab (`rex block` and `pwd` give the working directory), and several farms ([yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md), `yaks farms`).
- **Who wrote it.** A write from a block carries the server's environment: pass `--as rex:<block label>` ([yaks-3217](/yaks/yaks/32/yaks-3217.md) is the actor work).

Also decide: a selectable row (`Block.keys`, not tried), an `ask` and `answer` flow with `self:input`, what the palette shows, whether `yaks sheds` is the board's source, and where the Lua lives (a documented snippet first, like [yaks-76dd](/yaks/yaks/76/yaks-76dd.md), or `yaks rex setup`).

Done when a Rex 1.1 release (or the preview) runs the board from the repo, opened beside a Pi pane, with a frame attached.
