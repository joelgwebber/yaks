---
id: yaks-df12
title: yaks' own git calls run with core.fsmonitor=false
status: shorn
type: task
priority: 1
created: '2026-12-08T04:56:54Z'
parent: yaks-169f
tags:
- perf
- git
---

#### 2026-12-08T04:58:15Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-08T05:18:20Z

*sched-1*

Done on branch yaks-df12-farm-fsmonitor-off, commit 4940c6ce (on main 4d9b7a71). Not landed. git::farm_command = git::command plus -c core.fsmonitor=false; used by changes::git, autocommit::git_in, git::write::git_in and index::git::run (the farm's worktree and its commit plumbing). Code-repo callers (land, preflight, release, links) keep the user's config.

Measured (scratch clone of the real farm, files ref format, 1505 files, global core.fsmonitor=true, ~100 daemons running, CLI 'yaks update --note', 10 steady-state runs each, blocks not alternating because the two modes strip/re-add the index's fsmonitor extension): wall median 2959 -> 2396 ms; git time 2469 -> 1794 ms. Per command (median ms): status 402->232 and 320->231, update-index 297->137, write-tree 405->261, reset 308->190. An environment-forced fsmonitor=off earlier showed a larger gap (git time 2621 -> 1538), so expect 0.6-1.1 s per write depending on machine load.

Gates: cargo fmt --check clean; clippy -D disallowed_methods clean; cargo test: 1591 unit tests plus the integration targets and tests/architecture.rs pass. New test: a farm command reads core.fsmonitor=false from a repo whose own config says true; a plain command reads true.

Not verified: the TUI end to end (CLI path only); farms far larger than ~1500 files; a machine without ~100 daemons. Side effect: git's first status in the farm worktree by hand, with fsmonitor on, rebuilds its token once.

#### 2026-12-08T13:32:26Z

*sched-1*

Landed: main 4940c6ce, pushed to origin, CI run 48070523954 passed (fmt, clippy disallowed_methods, cargo test --workspace --locked). Installed with cargo install --path . --locked (locked so the binary uses the Cargo.lock CI tested); ~/.cargo/bin/yaks is the new build. A running yaks tui keeps the old binary until restarted.

#### 2026-12-08T13:32:27Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-08T18:24:53Z

*sched-1 · kind: change*

yaks's own git calls on a farm run with core.fsmonitor=false, which saves roughly 0.6 s per write when git's fsmonitor is on globally, and stops a status that could miss a file written a moment earlier.
