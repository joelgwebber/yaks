---
id: yaks-1b7b
title: Many common keys (eg, j/k) not working over ssh
status: shaving
type: bug
priority: 2
created: '2026-12-29T18:50:43Z'
tags:
- tui
---

Seems to affect any ssh session, whether via Rex or Terminal. Many other keys as well.

#### 2026-12-29T18:53:22Z

*pi-ssh-keys · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-29T18:53:23Z

*pi-ssh-keys*

Picking this up (pi-ssh-keys). No repro yet; starting with what differs on a remote pty (startup terminal queries, latency, env). Asked for: remote host, OS, yaks version there, what j/k do (nothing vs odd chars).
