---
id: yaks-1c40
title: 'Pi extension: do not rewrite yak ids into file: links where Pi will not draw them'
status: shorn
type: bug
priority: 3
created: '2026-12-28T21:19:28Z'
parent: yaks-f43a
tags:
- agent
---

In a terminal where Pi will not draw hyperlinks (inside tmux without `PI_HYPERLINKS=1`, or without the `terminal.hyperlinks` setting), the link rewriter's output reads `yaks-0686 (file:///Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/06/yaks-0686.md)`: the target in parentheses, far longer than the id it replaced, in every message. Seen in real Pi 1.12.0 in tmux, 2026-12-28 (frame: [yaks-eb76](/yaks/yaks/eb/yaks-eb76.md), `side-overlay-frame.txt`).

Do: rewrite only when Pi will draw the link (find out how Pi decides, and whether an extension can ask), or leave the plain id otherwise. Related: [yaks-8de1](/yaks/yaks/8d/yaks-8de1.md), the clickable links; [yaks-da75](/yaks/yaks/da/yaks-da75.md), the upstream hook that would let a click open the native viewer instead of the file.

#### 2026-12-29T19:20:27Z

*pi-yaks*

Done in fa65c4c3. The extension asks Pi (`getCapabilities().hyperlinks`, pi-tui's own terminal detection, the flag it uses to decide whether to draw OSC 8 links) and leaves ids plain when the answer is no; unknown (not read yet, or not readable) still rewrites. Verified in real Pi in tmux: `what about yaks-b836?` shows as typed, no `(file:///...)`. The yes-branch (a terminal that does draw links) is unchanged and not re-run in a real terminal here.

#### 2026-12-29T19:20:28Z

*pi-yaks · kind: move · from: hairy · to: shorn*

moved: hairy -> shorn

#### 2026-12-29T19:20:28Z

*pi-yaks · kind: change*

The Pi extension no longer appends a long `(file:///...)` to every yak id in terminals where Pi cannot draw hyperlinks (tmux without OSC 8 forwarding): ids stay plain there.
