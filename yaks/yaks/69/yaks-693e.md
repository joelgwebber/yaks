---
id: yaks-693e
title: 'Flaky: farmlock a_deferred_commit_lands_off_the_writers_thread_under_the_lock failed once in CI'
status: hairy
type: bug
priority: 3
created: '2026-12-14T02:15:48Z'
tags:
- git
---

Seen once on PR #5 (CI run 49196620512, 2026-12-14), a change that touched only skill text and the skill registry: `src/farmlock.rs:306`, `assertion left != right failed: the commit landed` (HEAD unchanged after `wait_for_commits`). 1598 tests passed, this one failed, and the rerun of the failed job passed. It passed on `main` three times earlier the same day.

The test holds a `reference-transaction` hook open (up to 20 s, polling for a `go` file), then expects taking the lock to wait for the deferred commit. Under a loaded runner the worker's commit apparently had not landed when `wait_for_commits` returned. Same family as the load-sensitive tests in [/doks/lessons.md](/doks/lessons.md) ("rerun alone before calling a gate red"), which [yaks-06cd](/yaks/yaks/06/yaks-06cd.md) and [yaks-717b](/yaks/yaks/71/yaks-717b.md) fixed for other tests. Look at whether `wait_for_commits` can return before the worker has taken the lock (a race between the writer's drop and the worker starting), and make the test observe the commit rather than assume it.
