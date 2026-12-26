---
id: yaks-da75
title: Ask Pi upstream for an extension hook on link clicks and custom link schemes
status: hairy
type: idea
priority: 4
created: '2026-12-26T22:58:52Z'
parent: yaks-f43a
tags:
- agent
---

Pi's links are the one place the extension API stops short. Found 2026-12-26 in Pi 1.12.0:

- `defaultLinkUrl` / `resolveLinkUrl` allow only `http(s)`, `mailto`, `file:` and existing relative paths, so a custom scheme such as `yaks://open/<id>` is not rendered as a link at all.
- In fullscreen mode Pi hit-tests links itself and calls a hard-wired opener (`open`, `xdg-open` or `rundll32`); there is no event or option an extension can use.

So a click can never open an overlay inside Pi; the best an extension can do is a `file:` link that opens a file elsewhere. A small upstream change would fix it: an extension API to register a link scheme and handle its activation, for example `pi.registerLinkHandler("yaks", (url, ctx) => ...)`, consulted by the renderer's allowlist and by the click path before the default opener.

For Joel to decide: whether to file it upstream (a draft issue is in the dok), and whether to carry a patch meanwhile. Not to be built here: the workaround of shadowing `open` on `PATH` from the extension, which works but is a hack with side effects on every command the agent runs.
