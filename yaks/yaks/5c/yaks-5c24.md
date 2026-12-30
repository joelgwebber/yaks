---
id: yaks-5c24
title: Typecheck the Pi extension in the gate (two errors in picker.ts today)
status: hairy
type: task
priority: 3
created: '2026-12-28T19:31:50Z'
tags:
- pi
---

No typecheck runs on npm/yaks/extensions/*.ts: node strips types for test-extension.mjs and Pi loads the .ts without checking. Found while shipping [yaks-d7be](/yaks/yaks/d7/yaks-d7be.md): `npx -p typescript@5 tsc` against Pi's own .d.ts (tsconfig: moduleResolution bundler, allowImportingTsExtensions, noEmit, strict, skipLibCheck, paths for @earendil-works/* into the Pi install) reports two errors in picker.ts (line 130: a readonly string[] passed as string[]; line 132: possibly undefined); yaks.ts and digest.ts are clean. Do: put that tsconfig in npm/yaks, fix the two errors, and decide where it runs (CI needs the Pi types: install @earendil-works/pi-coding-agent as a devDependency, or skip the check when it is absent). Related: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

#### 2026-12-29T19:20:27Z

*pi-yaks*

Partly overtaken: the two type errors were in picker.ts, which is deleted (fa65c4c3), and `tsc` against Pi's own types is clean on yaks.ts, open.ts, digest.ts, embed.ts, links.ts. What remains is the gate: nothing runs it. The recipe (a tsconfig with moduleResolution bundler, allowImportingTsExtensions, noEmit, strict, skipLibCheck and `paths` for @earendil-works/* into a Pi install) is in this yak's description; it needs Pi's types at CI time (a devDependency or a skip when absent). Still open for that.
