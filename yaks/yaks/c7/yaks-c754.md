---
id: yaks-c754
title: 'release.yml: the two macOS builds get cancelled waiting for a runner, so a release needs reruns'
status: hairy
type: task
priority: 3
created: '2026-12-28T18:38:22Z'
tags:
- release
---

Both macOS builds of the release workflow wait for a GitHub runner, and GitHub cancels a job that has not been given one after 15 minutes. On 2026-12-28 that cost most of the wall time of v0.0.51:

- the dry run (workflow_dispatch): `x86_64-apple-darwin` queued 15 min, cancelled; rerun, built;
- the tag run: both macOS jobs cancelled (17:39 to 17:55); rerun: `aarch64-apple-darwin` cancelled and `x86_64-apple-darwin` built; rerun: `aarch64-apple-darwin` built; publish at 18:32. About an hour from tag to publish, against 6 minutes for v0.0.50, with GitHub reporting all systems operational. The Linux and Windows jobs never waited.

Nothing was lost (a cancelled job publishes nothing and a rerun of the failed jobs continues the same run), but it needs someone watching, and a run left alone ends `failure` with the tag already pushed.

Ideas, cheapest first:

- Build both Apple targets in **one** job: both already run on `macos-15` (arm64), and x86_64 is a cross-compile (`rustup target add x86_64-apple-darwin`, two `cargo build`s), so the release holds one queue slot instead of two.
- Try another label (`macos-14`, `macos-latest`) if capacity differs.
- Have the workflow retry a cancelled build once.

Done when a tag release builds without a manual rerun on a day macOS capacity is short, or the cause is shown to be outside the workflow.
