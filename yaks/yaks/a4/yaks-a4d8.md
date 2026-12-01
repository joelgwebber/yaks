---
id: yaks-a4d8
title: Yaks changelog
status: shorn
type: feature
priority: 3
created: '2026-10-10T13:49:16Z'
updated: '2026-11-22T00:15:37Z'
---

Add tools for rolling up information about recent changes, for an agent to boil down into a changelog.

Specify the workflow in the yaks skills; make sure it's shed-aware.

#### 2026-11-21T15:51:23Z

*sched-1*

For some other projects, we've been using an existing "changelog" tool (I forget which, but I think there are a few). Before deciding on a specific path for yaks, let's do a little research on the ones already out there, and decide whether to adopt an existing one (and just add tools to feed it from yak history), or just roll one directly into the yaks tooling.

#### 2026-11-21T21:14:23Z

*herd-files · kind: move · from: hairy · to: shaving · thread: ksQQ7I2z8nJeT6a6hDJ07WHX45LOAG9SR5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-21T21:21:10Z

*herd-files*

Decision (Joel, 2026-11-21): build it into yaks rather than adopt Changesets/towncrier, taking their conventions: a `kind: change` note written at shear, release membership computed from commit ranges (reno's model, never stored), a release dok per tag with a generated block, and CHANGELOG.md as a per-branch projection. Research: [/doks/research/changelogs.md](/doks/research/changelogs.md) (six sources saved, LFS-at-commit probe attached as [lfs-probe.md](yaks-a4d8/lfs-probe.md)). Design: [/doks/design/changelog.md](/doks/design/changelog.md). Pieces filed as children: [yaks-bcb8](/yaks/yaks/bc/yaks-bcb8.md) (change lines), [yaks-045c](/yaks/yaks/04/yaks-045c.md) (release changes + check), [yaks-c708](/yaks/yaks/c7/yaks-c708.md) (release doks), [yaks-7278](/yaks/yaks/72/yaks-7278.md) (CHANGELOG.md), [yaks-c955](/yaks/yaks/c9/yaks-c955.md) (LFS @rev), [yaks-3696](/yaks/yaks/36/yaks-3696.md) (backfill). Archaeology follow-ups under [yaks-64c4](/yaks/yaks/64/yaks-64c4.md): [yaks-bda5](/yaks/yaks/bd/yaks-bda5.md), [yaks-c059](/yaks/yaks/c0/yaks-c059.md).

#### 2026-11-21T21:35:17Z

*herd-files*

Decision (Joel, 2026-11-21): the commands are `yaks release changes|dok|changelog` (not `yaks changes`); the TUI shear pre-fills the change line with the yak's title for the human to edit.

#### 2026-11-21T21:36:36Z

*herd-files*

Batch 1 (herd-files, base 412882e4): change-1 on [yaks-bcb8](/yaks/yaks/bc/yaks-bcb8.md) (claude-sonnet-5-5, thread ksQQ7I2z8nJeT6a6hDJ07WHX45LOAHb1KJIBxBCA0aLJyrhJPreUvVwLftHG); lfs-1 on [yaks-c955](/yaks/yaks/c9/yaks-c955.md) (claude-sonnet-5-5, thread ksQQ7I2z8nJeT6a6hDJ07WHX45LOAHb29ZIBxBCA0aLJyrhJPreUvVwLftHG). Next: [yaks-045c](/yaks/yaks/04/yaks-045c.md) after bcb8 lands. LFS render test page for Joel's browser check: yaks-a4d8/lfs-render-test.md (farm 1d0a4386, not yet synced).

#### 2026-11-21T22:03:22Z

*herd-files*

Batch 1 landed: [yaks-c955](/yaks/yaks/c9/yaks-c955.md) d2a9936c (lfs-1), [yaks-bcb8](/yaks/yaks/bc/yaks-bcb8.md) d63203fc + coordinator follow-up c20ad225 (change-1); pushed to local main c20ad225 and installed. Batch 2 (base c20ad225): rel-1 on [yaks-045c](/yaks/yaks/04/yaks-045c.md) (claude-sonnet-5-5, thread ksQQ7I2z8nJeT6a6hDJ07WHX45LOAHdNjJIBxBCA0aLJyrhJPreUvVwLftHG).

#### 2026-11-21T22:32:44Z

*herd-files*

[yaks-045c](/yaks/yaks/04/yaks-045c.md) landed 5d8a524c (rel-1); local main 5d8a524c, installed. Coordinator back-filled change lines for this session's ten yaks; `release changes --check` passes on v0.0.40..HEAD. Batch 3 (base 5d8a524c): rdok-1 on [yaks-c708](/yaks/yaks/c7/yaks-c708.md) (claude-sonnet-5-5, thread ksQQ7I2z8nJeT6a6hDJ07WHX45LOAHeEmZIBxBCA0aLJyrhJPreUvVwLftHG).

#### 2026-11-21T23:18:01Z

*herd-files*

Release dok for the next release: [v0.0.41](/doks/releases/v0.0.41.md).

#### 2026-11-21T23:20:41Z

*herd-files*

[yaks-c708](/yaks/yaks/c7/yaks-c708.md) landed e1cf16c1 + f6494008 (rdok-1); local main f6494008, installed. Real release dok written: /doks/releases/v0.0.41.md. Follow-up [yaks-6554](/yaks/yaks/65/yaks-6554.md) (TUI shows HTML comment markers). Batch 4 (base f6494008): clog-1 on [yaks-7278](/yaks/yaks/72/yaks-7278.md) (claude-sonnet-5-5, thread ksQQ7I2z8nJeT6a6hDJ07WHX45LOAHe7GpIBxBCA0aLJyrhJPreUvVwLftHG).

#### 2026-11-22T00:15:36Z

*herd-files*

Done (herd-files, 2026-11-22). The changelog is built as designed in [/doks/design/changelog.md](/doks/design/changelog.md):

- [yaks-bcb8](/yaks/yaks/bc/yaks-bcb8.md) change lines (`shorn --change/--no-change/--section`, TUI prompt pre-filled with the title), d63203fc + c20ad225
- [yaks-c955](/yaks/yaks/c9/yaks-c955.md) `@rev` reads LFS content, d2a9936c
- [yaks-045c](/yaks/yaks/04/yaks-045c.md) `yaks release changes [--check]`, land warns, 5d8a524c
- [yaks-c708](/yaks/yaks/c7/yaks-c708.md) `yaks release dok`, e1cf16c1 + f6494008
- [yaks-7278](/yaks/yaks/72/yaks-7278.md) `yaks release changelog` (CHANGELOG.md, `--release` for the GitHub body), 53d8eb8a + 6ae40a60
- [yaks-3696](/yaks/yaks/36/yaks-3696.md) backfill: release doks for v0.0.1–v0.0.40; the next release's is [/doks/releases/v0.0.41.md](/doks/releases/v0.0.41.md)

Follow-ups outside the family: [yaks-bfb2](/yaks/yaks/bf/yaks-bfb2.md) (changelog speed, per-link git calls), [yaks-6554](/yaks/yaks/65/yaks-6554.md) (TUI shows HTML comments), [yaks-879e](/yaks/yaks/87/yaks-879e.md) (`yaks commit` false error), and under [yaks-64c4](/yaks/yaks/64/yaks-64c4.md): [yaks-bda5](/yaks/yaks/bd/yaks-bda5.md), [yaks-c059](/yaks/yaks/c0/yaks-c059.md). Still open: Joel's browser check of yaks-a4d8/lfs-render-test.md (whether relative LFS image links render on GitHub).

Workers: change-1, lfs-1, rel-1, rdok-1, clog-1, all claude-sonnet-5-5; every landing reproduced with the coordinator's build; follow-up fixes by the coordinator in c20ad225 (`--change` on a shorn yak was dropped silently) and 6ae40a60 (`--release` planned every tag).

#### 2026-11-22T00:15:37Z

*herd-files · kind: move · from: shaving · to: shorn · thread: ksQQ7I2z8nJeT6a6hDJ07WHX45LOAG9SR5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-22T00:15:37Z

*herd-files · kind: change · section: added*

yaks keeps its own changelog: a change line per yak at shear, release membership computed from commits, a release dok per version, and a generated CHANGELOG.md.
