---
id: yaks-f301
title: 'Core: the farm data layer (layer 2)'
status: shorn
type: task
priority: 1
created: '2026-11-01T18:53:09Z'
updated: '2026-11-04T20:03:49Z'
parent: yaks-44b3
tags:
- doks
---

Layer 2 of the umbrella: the CLI and store for pages, sources, schemas, links and commits. All code on the `wiki` branch.

#### 2026-11-01T18:54:20Z

*delta:farm-wiki*

kind: move
from: hairy
to: shaving
thread: ksQQeB1CvWFdQrqkwpKQFhpMEJLOADtlxpIBxBCA0aLJyrhJPreUvVwLftHG
---

moved: hairy -> shaving

#### 2026-11-01T22:26:26Z

*delta:farm-wiki*

kind: move
from: shaving
to: shorn
thread: ksQQeB1CvWFdQrqkwpKQFhpMEJLOADtlxpIBxBCA0aLJyrhJPreUvVwLftHG
---

moved: shaving -> shorn

#### 2026-11-01T22:26:31Z

*delta:farm-wiki*

Core layer complete on `wiki`. Every child is shorn:

- fields ([yaks-1f34](/yaks/yaks/1f/yaks-1f34.md))
- schema 7 ([yaks-37da](/yaks/yaks/37/yaks-37da.md))
- pages ([yaks-9af0](/yaks/yaks/9a/yaks-9af0.md))
- links and peek ([yaks-101d](/yaks/yaks/10/yaks-101d.md))
- per-change commits ([yaks-a838](/yaks/yaks/a8/yaks-a838.md))
- sources ([yaks-2c42](/yaks/yaks/2c/yaks-2c42.md))
- schemas ([yaks-8e75](/yaks/yaks/8e/yaks-8e75.md))
- merge driver and `yaks conflicts` ([yaks-4c8c](/yaks/yaks/4c/yaks-4c8c.md))
- attach encoding ([yaks-fd7a](/yaks/yaks/fd/yaks-fd7a.md))
- `yaks weight`/`yaks lfs` ([yaks-2b68](/yaks/yaks/2b/yaks-2b68.md))

Each was verified with `cargo test --workspace`; the last run had 926 passing.