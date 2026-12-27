---
type: source
title: 'Mitchell Hashimoto: custom blocks in pure Lua, and the block protocol (X post, 2026-12-21)'
description: Saved copy of https://x.com/mitchellh/status/2135149987374027048
file: mitch-post.json
media_type: application/json
size: 5107
sha256: 7a22ab0d5b21f4e750ab2a9470130220d68425f07c6f64cc8c35e4ac98b0ce76
sources:
  - id: web
    resource: https://x.com/mitchellh/status/2135149987374027048
    last_modified: 2026-12-27T18:12:48Z
    retrieved: 2026-12-27T18:12:52Z
generated: {by: pi-yaks, at: 2026-12-27T18:12:52Z}
---

**Mitchell Hashimoto (@mitchellh)**, Mon Dec 21 23:06:40 +0000 2026. 58 replies, 1437 likes when fetched, 2026-12-27. Fetched through api.fxtwitter.com (a third party), not from x.com. Replies are not included. The post begins "You can create custom blocks in pure Lua, **too**": it is part of a thread whose earlier posts were not fetched. It carries three slide images, saved as parts of this source.

You can create custom blocks in pure Lua, too. This is the easiest way to up and running with non-terminal blocks. And they're super capable! Custom methods, react to events, keybinds, draw UIs, saved sate to persist across restarts, and more. 

The block protocol is "just" JSON over HTTP so you can create a block in any language (with some custom binary protocols for certain data streams). And we will document the protocol and ship SDKs in a variety of languages over time, but Lua is fun because its so easy to do quick things.

Under the covers, I love the way this works: we launch a separate process that speaks the block protocol and owns the Lua VM. So it acts like a "normal" external binary block plugin, despite being Lua. Super slick.

As a reminder, this will be in Rex Server 1.1, which is not released yet, but preview versions are publicly available (select the preview channel in your package manager or client).
