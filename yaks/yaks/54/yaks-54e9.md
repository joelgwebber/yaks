---
id: yaks-54e9
title: 'Cross-herd move: yaks export / import (JSON)'
status: hairy
type: feature
priority: 2
created: '2026-08-23T03:43:37Z'
updated: '2026-11-30T18:22:12Z'
tags:
- cli
---

yaks export [filters] --json emits full yaks (frontmatter + body + status); yaks import FILE recreates them, with a policy for id collisions (preserve vs remap). Motivation: porting the Python herd into yaks-rs was cat + re-create + restore-descriptions by hand; export/import makes moving yaks between herds a two-command operation.

#### 2026-11-30T18:22:12Z

*herd-unify*

Graduated from [yaks-da00](/yaks/yaks/da/yaks-da00.md) (CLI restructure, done) to the top level by `herd-unify`: it's a feature of its own. With the document substrate and the JSON contract ([yaks-e3b1](/yaks/yaks/e3/yaks-e3b1.md), `yaks api` contract 1), an export can be the contract shapes of any kind, and an import can rename colliding ids through `relocate::run` as the sync clash repair does.
