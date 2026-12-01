---
id: yaks-323b
title: 'session list --since <date>: a reflection round''s notes, reviewed or not'
status: shorn
type: feature
priority: 3
created: '2026-11-06T23:46:33Z'
updated: '2026-11-30T04:10:23Z'
parent: yaks-23c9
depends_on:
- yaks-3f35
tags:
- cli
---

For the reflection round ([yaks-7168](/yaks/yaks/71/yaks-7168.md), /doks/design/session-reflection.md): `yaks session list --since <date>` lists the session notes whose `day` is on or after the date, reviewed or not. Today an agent filters `session list --json` by `day` itself; the skill says so until this lands. Waits on [yaks-3f35](/yaks/yaks/3f/yaks-3f35.md), whose children change `src/sessions.rs`.

#### 2026-11-30T04:10:23Z

*qtree-1 · kind: move · from: hairy · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIXf0pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-11-30T04:10:23Z

*qtree-1 · kind: change*

session list --since <date> lists a reflection round's notes, reviewed or not; --where filters any field
