---
id: yaks-efd2
title: 'release changelog: a rerun shifts old release dates by a day and repins old images'
status: hairy
type: bug
priority: 3
created: '2026-11-30T12:28:01Z'
updated: '2026-11-30T12:28:01Z'
tags:
- cli
---

Regenerating CHANGELOG.md for v0.0.42 on Joel's Mac (2026-11-30) moved 18 older releases' dates by one day (`v0.0.38 2026-11-17` became `2026-11-18`, and so on) and rewrote v0.0.41's pinned image to the current farm commit (12f775e8 instead of f4211aaa). Neither reflects a content change: the dates look like a local-time vs UTC difference between the machine that generated the file and this one, and the pin looks like it follows the farm's current HEAD instead of the commit recorded when the release was cut.

Expected: a rerun on another machine changes only the sections that changed. The v0.0.42 commit kept only the new section by hand to avoid the churn.
