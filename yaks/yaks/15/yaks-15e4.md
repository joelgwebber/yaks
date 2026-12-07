---
id: yaks-15e4
title: 'Make TUI reloads cost O(change), not O(farm): a yak write stalls the UI'
status: shaving
type: bug
priority: 1
created: '2026-12-06T19:14:30Z'
parent: yaks-169f
depends_on:
- yaks-4df8
tags:
- tui
- perf
---

Every external reload (the watcher, an auto-sync, a farm write seen by the TUI)
re-reads the whole farm and then some. On a large farm this makes the TUI hang
for ~0.2 s per reload, and a burst of writes is a burst of hangs. Joel reports
significant UI hangs after writing a yak, worse on larger farms.

## Measured (yaks-profiling, hearth-webber, ~50 s of reloads)

Each reload is `App::reload_preserving_selection` (src/tui/viewmodel.rs:105):

- `reload_doks` -> `doks_tab::read_entries` -> `sources::stems`: rescans the
  whole `sources/` tree on every reload. Largest cost (~5.4k of the window's
  samples). The Doks list is not what changed in most reloads.
- `FarmSync::read` (src/tui/farmsync.rs:39): spawns `git status` via
  `changes::read_inner`, every reload. (~700 samples.)
- `farm.list_narrowed` -> `store::load_skipping`: re-reads yak files, ~200.

## Already done in the same change (yaks-6959)

- `.git/` writes no longer reload (the feedback loop that made a sync freeze the TUI).
- Reloads are spaced at least 1 s apart (`RELOAD_GAP`), so a burst costs one reload.

Those bound the storm. They do not make a single reload cheaper.

## Work

1. Reload only what changed: the watcher's paths already say which file moved.
   Re-read that yak or dok, not the farm. Keep a full reload for the sync case.
2. Cache the `sources/` stems across reloads, keyed by the directory's state,
   or read them only when the Doks tab is shown.
3. Skip `git status` in reloads that do not touch the farm's git state.
4. Measure again with the same samply recipe (yaks-profiling) and record the
   per-reload cost before and after on hearth-webber, and on a second farm.

Done when a yak write on hearth-webber does not stall keystrokes (under 50 ms
for the reload) and the sample shows no `sources::stems` on a yak-only change.

#### 2026-12-06T19:14:33Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQGVm3S6dXSyumUqQMqbMaoZLOAJY0UpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-06T22:15:38Z

*sched-1*

Status: not yet changed. Measured: each reload re-reads every dok, source body and session (doks_tab::read_entries, src/tui/doks_tab.rs:88) and runs git status (FarmSync::read). doks.entries is read by the row builder (memo.rs), the / finder (fuzzy.rs) and the actions, so making it lazy reaches the core row model.

Options considered:
1. Lazy Doks entries (build only when the Doks tab, finder or rows need them): cuts the largest cost, but touches the row model. Needs its own review.
2. Incremental reload: re-read only the paths the watcher names (already passed to is_farm_change). Biggest win, needs a per-path update path for yaks, doks, sources.
3. Skip git status unless the farm's git state moved (.git/HEAD, refs, index changed by a real commit). Small, but needs care: the status chip must still track real changes.

Recommend 3 first (small, self-contained), then 2. 1 is the fallback if 2 is too much.

#### 2026-12-07T00:18:33Z

*sched-1*

Trace ~/tmp/hearth-webber-fix.trace.gz (fix build, branch yaks-6959-reload-fixes, 46 s). Writes are the remaining slow path:

- Two yak writes (Farm::update via handlers::commit_edit) take 1.47 s and 0.99 s on the main thread, all synchronous.
- Each write is followed by a full reload (reload_preserving_selection, 0.46-0.56 s, dominated by reload_doks / read_entries re-reading every dok, source and session).
- Inside a write: actor::git_config (git config read, 71 samples); autocommit::snapshot and autocommit::finish with changes::read_inner (git status, ~150 samples); store::lock.
- The sync (fetch) at 5.4 s was 1.2 s but happens off the UI thread in the old design; it shows on the main thread only via git in sync::fetch, so check it.

#### 2026-12-07T22:03:19Z

*sched-1*

Partial: 10a9cf0e (actor resolved once per process) landed on main. The rest waits for the architecture family yaks-4df8 (Joel: blocking wait-state).
