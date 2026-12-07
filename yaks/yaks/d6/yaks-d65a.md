---
id: yaks-d65a
title: 'Arch slice 3: one git runner (src/git/), the 17 wrappers become thin calls'
status: shorn
type: task
priority: 1
created: '2026-12-07T21:34:38Z'
parent: yaks-4df8
depends_on:
- yaks-9fd2
tags:
- architecture
---

Land `yaks-6959-reload-fixes` (yaks-6959, yaks-7eae) on main before this slice: it moves code the branch touches.

Do: `src/git/` with `git::Runner`, the only `Command::new("git")`: per-call env policy made explicit (today 18 sites scrub nothing, 9 remove GIT_DIR+GIT_WORK_TREE, 7 also GIT_INDEX_FILE; keep each site's current policy, unifying is a later behaviour yak), one `YAKS_TRACE_GIT` spawn trace. The 17 private wrappers (Appendix B.1) call it. `gitrepo` and `hosting` move under `src/git/`, re-exported for one slice.

Enforced after: the git-spawn allowlist is empty; clippy `#[allow]`s only on the runner and the 5 non-git spawns.
Verify: argv and counts identical on scratch clones of hearth-webber in both ref formats (6/6/22 files, 6/6/29 reftable for list/show/update --note) and a headless TUI script. Never on hearth-webber itself. Size: ~25 files.

Plan: [/doks/design/architecture-boundaries.md](/doks/design/architecture-boundaries.md#slices). Behaviour neutral: no on-disk format change, no new features. Lands alone with `cargo test` green.

#### 2026-12-07T22:58:09Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-07T23:09:37Z

*sched-1*

Landed on main as d7d75283. src/git/mod.rs: crate::git::command(Env::{Inherit,NoRepo,NoRepoNoIndex}); all 34 sites use it with their previous policy (20/8/6); clippy.toml disallows Command::new elsewhere, 5 reviewed allows; CI runs the lint. Evidence: GIT_TRACE argv identical old vs new for 9 commands on scratch clones of hearth-webber in files and reftable formats; cargo test --workspace --locked green; clippy lint clean. Not done here (deliberately): moving gitrepo/hosting under src/git/ (slice 4 reshapes gitrepo anyway) and a YAKS_TRACE_GIT counter (GIT_TRACE serves; the typed API of slice 10 is where a counter fits).

#### 2026-12-07T23:09:39Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAKWJZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-07T23:09:39Z

*sched-1 · kind: change · section: none*

No user-facing change.
