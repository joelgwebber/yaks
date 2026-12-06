---
id: yaks-15e4
title: 'Make TUI reloads cost O(change), not O(farm): a yak write stalls the UI'
status: shaving
type: bug
priority: 1
created: '2026-12-06T19:14:30Z'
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
