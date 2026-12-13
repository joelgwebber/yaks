---
id: yaks-1cb8
title: 'fetching howto: curl from the terminal needs --http1.1 -4 here; the fetch tool drops link targets; TMPDIR is deleted per command'
status: hairy
type: task
priority: 4
created: '2026-12-13T23:45:04Z'
tags:
- docs
---

From the research worker's friction report (km-research, 2026-12-10) and my own use the same day: in the Delta sandbox on j15r, plain `curl` to most hosts failed with "Connection reset by peer", and `curl -sL -m 30 --http1.1 -4` fixed it (arxiv worked without). Cargo's own downloads from crates.io were also reset the same way, while `curl --http1.1 -4` to `static.crates.io` returned 200. The `fetch` tool returns markdown without link targets, so a source list needs the page's HTML. `$TMPDIR` is deleted after each terminal command, so scratch work spanning commands belongs in `$DELTA_SCRATCH_DIR`.

Add these three lines to [/doks/howto/fetching-web-and-x-sources.md](/doks/howto/fetching-web-and-x-sources.md) ("Before anything: look at what you got"). It is a dok, so a tidy or verify pass can do it.
