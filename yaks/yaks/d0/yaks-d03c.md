---
id: yaks-d03c
title: 'Pi integration: Deal with multiple farms'
status: shaving
type: feature
priority: 3
created: '2026-12-31T17:09:00Z'
tags:
- pi
---

I'm noticing a few cases where the pi integration doesn't seem to be multi-farm aware:
- Auto-completion
- /yaks opens only a single farm
- Yak updates only pull from a single farm

Open questions:
- How does the Pi extension know about farms? Is that just the cwd, or is there metadata in its environment it uses?
- Does Pi itself have an affordance for multiple "projects" or source repos mapped into a thread?
- What does the Delta plugin do when you `/delta-attach` a new project? Is this reflected in Pi's native environment?

#### 2026-12-31T17:11:05Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
