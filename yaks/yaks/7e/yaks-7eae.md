---
id: yaks-7eae
title: Skip the doks reload when no doks, source or session changed
status: shorn
type: task
priority: 1
created: '2026-12-07T03:58:14Z'
parent: yaks-169f
tags:
- tui
- perf
---

#### 2026-12-07T03:58:19Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-07T04:02:42Z

*sched-1*

Done in the Delta worktree, branch yaks-6959-reload-fixes, commit bb573b07. reload_doks keeps the Doks list when a stat fingerprint (path, size, mtime) of doks/, <herd>/doks/, sources/ and sessions/ is unchanged. Test: no-change reload keeps the list; a new dok and an edited dok both show at the next reload. Full serial suite passes (1577). Not yet timed on hearth-webber; the profiling build is installed as yaks-profiling.

#### 2026-12-07T22:03:16Z

*sched-1*

Landed on main as 5548e687: reload_doks re-reads documents only when the doks/sources/sessions stat fingerprint changes. Gate as yaks-6959.

#### 2026-12-07T22:03:18Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-07T22:03:18Z

*sched-1 · kind: change*

A yak write in the TUI no longer re-reads every dok, source and session note.
