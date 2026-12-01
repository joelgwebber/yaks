---
id: yaks-d64e
title: Release v0.0.18
status: shorn
type: task
priority: 2
created: '2026-10-14T02:56:44Z'
updated: '2026-11-22T00:10:36Z'
tags:
- release
---

#### 2026-10-14T02:56:49Z

*delta:ksQQnuQD5YCiRZqkHA9KaCSpVpLOABD6mJIBxBCg*

moved: hairy -> shaving

#### 2026-10-14T02:57:52Z

*delta-lead*

Version 0.0.18 (Cargo.toml, Cargo.lock, npm/yaks/package.json). 37 commits since v0.0.17: the TUI Sheds tab ([yaks-98f1](/yaks/yaks/98/yaks-98f1.md)) with shed badges, the detail pane's Sheds section and shed-only yaks as dim rows ([yaks-ed6d](/yaks/yaks/ed/yaks-ed6d.md), [yaks-9631](/yaks/yaks/96/yaks-9631.md), [yaks-2883](/yaks/yaks/28/yaks-2883.md), [yaks-c1f8](/yaks/yaks/c1/yaks-c1f8.md)); the Inbox includes other sheds' open asks and answers them in place ([yaks-1ea3](/yaks/yaks/1e/yaks-1ea3.md)); yaks sheds about 4x faster ([yaks-07fe](/yaks/yaks/07/yaks-07fe.md)); yaks changes folds landed yaks, plus --outstanding/--status ([yaks-7422](/yaks/yaks/74/yaks-7422.md)); needs: fixes ([yaks-8814](/yaks/yaks/88/yaks-8814.md), [yaks-29e9](/yaks/yaks/29/yaks-29e9.md)); a worktree of a Delta clone is a plain shed ([yaks-93fe](/yaks/yaks/93/yaks-93fe.md)). Gate: cargo test --workspace --release: 773 passed, 0 failed (3 ignored); node npm/yaks/test-mapping.mjs ok.

#### 2026-10-14T03:08:12Z

*delta-lead*

Released 0.0.18. Dry run 38503789625 and tag run 38504041394 green on all five targets; real publish of all six packages with provenance, zero npm errors. All six visible on the registry by 03:08:05Z (about 4.5 minutes of propagation); npx -y @j15r/yaks@0.0.18 --version prints 'yaks 0.0.18'.

#### 2026-10-14T03:08:18Z

*delta-lead*

moved: shaving -> shorn

#### 2026-11-22T00:10:36Z

*herd-files · kind: change · section: none*

No user-facing change (a release: version bump and tag; the release dok carries its contents).
