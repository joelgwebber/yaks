---
id: yaks-3bd0
title: 'Release: don''t depend on a macOS arm64 runner for the aarch64-apple-darwin build'
status: hairy
type: task
priority: 3
created: '2026-12-22T18:52:56Z'
tags:
- release
---

The v0.0.50 release stalled on GitHub's macOS arm64 capacity: `aarch64-apple-darwin` on `macos-15` was "not acquired by Runner of type hosted even after multiple attempts" (an internal server error, with GitHub's "capacity constraints … macOS arm64" notice) on four attempts in a row, while every other target built, so the publish job never ran. There is no workflow setting for how long a job waits for a runner (`timeout-minutes` only counts once it starts).

Options for the next release:

- Build `aarch64-apple-darwin` by cross-compiling on an Intel macOS runner (`macos-15-intel` or `macos-13`), which draws from a different pool; Apple targets cross-compile with the SDK on the runner and our deps are pure Rust.
- Or build both Apple targets in one job, so the release needs one macOS runner instead of two.
- Either way, keep the output identical (`target/<triple>/release/yaks`) so `scripts/build-npm.mjs` and the publish job do not change.

Check with a manual `workflow_dispatch` dry run before the next tag.
