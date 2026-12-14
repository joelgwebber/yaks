---
id: yaks-67f8
title: 'Farm stray files: a config entry for extra owned directories, and a doctor check for unintentional ones'
status: hairy
type: task
priority: 4
created: '2026-12-14T23:06:57Z'
tags:
- cli
---

Follow-up to yaks-6dbd, as Joel suggested (2026-12-14). yaks commit now stages only the well-known paths. Left to do: (1) a config.yaml entry naming extra directories a farm owns, so a farm that keeps something under its own top-level dir can opt in; (2) yaks check listing untracked files outside the owned paths, so a stray .env is reported rather than only named at commit time.
