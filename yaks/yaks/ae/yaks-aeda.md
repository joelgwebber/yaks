---
id: yaks-aeda
title: 'Landing approval pinned to a commit: a human''s approval note names the sha, and land/preflight check it'
status: hairy
type: idea
priority: 3
created: '2026-12-22T20:56:40Z'
tags:
- agent
- cli
- git
---

From the Entire research ([yaks-1b20](/yaks/yaks/1b/yaks-1b20.md)): Entire lets only a person turn on auto-merge, pins it to the reviewed head (expected_head_sha) and turns it off when someone else pushes. Here 'code lands only on the human's say' is a skill rule. A yaks version: an approval note (kind approval) carrying the sha, written by a human actor; yaks land and yaks preflight report a landing whose head has no such approval, or whose approval names an older sha. Depends on recorded authorship being reliable ([yaks-2c1c](/yaks/yaks/2c/yaks-2c1c.md)).
