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

#### 2026-12-28T17:33:46Z

*pi-yaks*

A second instance, and the neighbour this time: `farmlock::tests::a_released_lock_commits_what_the_write_changed` failed in the release workflow's `test` job (2026-12-28, run 52339428804, the dry run on `c1f7e33b`): `assertion left != right failed: the commit is made as the lock goes`, HEAD unchanged after `l.release(false)`. The same commit passed the regular CI run, passed twice on a laptop (62 test binaries, 2,061 tests), and passed when the failed job was rerun. Nothing in that change touches `farmlock`. This test passes `release(false)` explicitly, so it is not the process-wide deferral switch the sibling test toggles: a commit that had not landed under load, as with the first report. Two different tests of one module, on loaded runners: look at what the commit waits on (the lock's drop, then `git commit`) rather than at either test.
