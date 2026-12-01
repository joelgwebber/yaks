---
id: yaks-947a
title: Implement the unified TUI model (/wiki/design/tui-model.md)
status: shorn
type: feature
priority: 2
created: '2026-11-03T03:46:30Z'
updated: '2026-11-03T13:02:24Z'
tags:
- tui
---

Build the agreed design, [the unified TUI model](/doks/design/tui-model.md), in its phases. Each phase is a child yak that ships on its own and deletes what it replaces.

It implements these yaks, which are sheared as their phases land:

- [yaks-953f](/yaks/yaks/95/yaks-953f.md): phases 1 and 6a.
- [yaks-1bbd](/yaks/yaks/1b/yaks-1bbd.md): phase 6b.
- [yaks-c7ba](/yaks/yaks/c7/yaks-c7ba.md): phase 6a.
- [yaks-f1e6](/yaks/yaks/f1/yaks-f1e6.md): phase 3.
- [yaks-158d](/yaks/yaks/15/yaks-158d.md): phase 5.
- [yaks-0ac1](/yaks/yaks/0a/yaks-0ac1.md): phases 2 and 7.

Coordinated by herd-tui on a Delta cloud runner; workers are Sonnet 5.5 subthreads.

#### 2026-11-03T03:47:40Z

*herd-tui*

kind: move
from: hairy
to: shaving
child: yaks-cc16
thread: ksQQAxHGlH5JRk2_BHzLBG1rrJLOAC-kJZIBxBCA0aLJyrhJPreUvVwLftHG
---

moved: hairy -> shaving

#### 2026-11-03T03:52:22Z

*herd-tui*

Wave 1 started (herd-tui, base `9a8c7b4`, Sonnet 5.5 workers):

- `notify-1` on [yaks-cc16](/yaks/yaks/cc/yaks-cc16.md) (phase 1), thread `ksQQAxHGlH5JRk2_BHzLBG1rrJLOAD9uc5IBxBCtY3f3KUhDW5IL-PWT3Nbm`.
- `keys-1` on [yaks-fbb0](/yaks/yaks/fb/yaks-fbb0.md) (phase 2), thread `ksQQAxHGlH5JRk2_BHzLBG1rrJLOAD9wu5IBxBCtY3f3KUhDW5IL-PWT3Nbm`.

Runner setup: rustup stable, and git 2.47.1 built into `~/.local` (the system git 2.39 lacks `worktree add --orphan` and `merge-tree --merge-base`, failing 22 tests and `yaks land`).

#### 2026-11-03T04:11:59Z

*herd-tui*

Wave 1 landed: phase 1 as `f18b13db` plus herd follow-up `a22c9843`, phase 2 as `642be42e`. Gate green on each.

Phase 3 is split into [yaks-be65](/yaks/yaks/be/yaks-be65.md) (row kinds, Wiki as a view) and [yaks-c354](/yaks/yaks/c3/yaks-c354.md) (Sheds as a tree view), run back to back. Started `rows-1` (Sonnet 5.5) on [yaks-be65](/yaks/yaks/be/yaks-be65.md) from `642be42e`, thread `ksQQAxHGlH5JRk2_BHzLBG1rrJLOAD_EipIBxBCtY3f3KUhDW5IL-PWT3Nbm`.

#### 2026-11-03T04:27:44Z

*herd-tui*

Phase 3a landed as `50af0a9a`. Started `sheds-2` on [yaks-c354](/yaks/yaks/c3/yaks-c354.md) (phase 3b) from it, thread `ksQQAxHGlH5JRk2_BHzLBG1rrJLOAD_xRZIBxBCtY3f3KUhDW5IL-PWT3Nbm`.

#### 2026-11-03T05:08:57Z

*herd-tui*

Progress (herd-tui):

- Phase 3 done: 3a `50af0a9a`, 3b `200d48fa` ([yaks-5d08](/yaks/yaks/5d/yaks-5d08.md), [yaks-f1e6](/yaks/yaks/f1/yaks-f1e6.md) shorn).
- Phase 6a landed as `cd753ad8`, phase 4a as `a6634e38` (run in parallel, clean merge). Gate green on the combined tree.
- Started `nav-2` on [yaks-9dec](/yaks/yaks/9d/yaks-9dec.md) (phase 4b, the `LineNav` fold), thread `ksQQAxHGlH5JRk2_BHzLBG1rrJLOAECAE5IBxBCtY3f3KUhDW5IL-PWT3Nbm`. Next: 6b ([yaks-c215](/yaks/yaks/c2/yaks-c215.md)), then 5 ([yaks-a2c5](/yaks/yaks/a2/yaks-a2c5.md)), then 7 ([yaks-6919](/yaks/yaks/69/yaks-6919.md)).
- Disk: worker `target/` dirs are about 3.3 GB each on a 32 GB disk; landed workers' targets are deleted after landing.

#### 2026-11-03T06:11:22Z

*herd-tui*

All seven phases landed (herd-tui, Sonnet 5.5 workers). Each passed the full gate on the landed commit and was checked headlessly on the coordinator's build.

- Phase 1, notifications ([yaks-cc16](/yaks/yaks/cc/yaks-cc16.md)): `f18b13db`, `a22c9843`.
- Phase 2, command table ([yaks-fbb0](/yaks/yaks/fb/yaks-fbb0.md)): `642be42e`.
- Phase 3, rows and views ([yaks-5d08](/yaks/yaks/5d/yaks-5d08.md)): `50af0a9a`, `200d48fa`.
- Phase 4, pane subjects ([yaks-aac1](/yaks/yaks/aa/yaks-aac1.md)): `a6634e38`, `e9e3c6c2`.
- Phase 5, one history ([yaks-a2c5](/yaks/yaks/a2/yaks-a2c5.md)): `270ec677`.
- Phase 6, query, All and register ([yaks-a25c](/yaks/yaks/a2/yaks-a25c.md), [yaks-c215](/yaks/yaks/c2/yaks-c215.md)): `cd753ad8`, `acabcb7f`.
- Phase 7, key pass ([yaks-6919](/yaks/yaks/69/yaks-6919.md)): `c98d7e3c`.

The original yaks are shorn: [yaks-158d](/yaks/yaks/15/yaks-158d.md), [yaks-953f](/yaks/yaks/95/yaks-953f.md), [yaks-1bbd](/yaks/yaks/1b/yaks-1bbd.md), [yaks-c7ba](/yaks/yaks/c7/yaks-c7ba.md), [yaks-f1e6](/yaks/yaks/f1/yaks-f1e6.md), [yaks-0ac1](/yaks/yaks/0a/yaks-0ac1.md).

Follow-ups:

- [yaks-7c6e](/yaks/yaks/7c/yaks-7c6e.md): the holistic key rethink; the which-key ask on [yaks-6919](/yaks/yaks/69/yaks-6919.md) is still open.
- The viewer and image-viewer bottom lines are fixed text, not generated from the keymap, so they ignore overrides.

#### 2026-11-03T06:11:23Z

*herd-tui*

kind: move
from: shaving
to: shorn
thread: ksQQAxHGlH5JRk2_BHzLBG1rrJLOAC-kJZIBxBCA0aLJyrhJPreUvVwLftHG
---

moved: shaving -> shorn

#### 2026-11-03T13:02:24Z

*herd-tui*

Landed on origin/main by herd-tui at Joel's request: fast-forward 9a8c7b4..c98d7e3c (11 commits, gate green on the tip). Joel tests locally before tweaks and a release.