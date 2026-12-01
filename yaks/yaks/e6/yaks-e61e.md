---
id: yaks-e61e
title: 'TUI startup is quadratic in farm size (10k yaks: seconds; 50k: up to a minute)'
status: shorn
type: bug
priority: 1
created: '2026-10-18T20:27:09Z'
updated: '2026-11-29T21:34:53Z'
tags:
- tui
- perf
---

Found by scout scale-1 measuring [yaks-b32e](/yaks/yaks/b3/yaks-b32e.md) (flat layout at scale). TUI first frame (headless, `printf 'quit\n' | yaks tui --headless`), synthetic farms of realistic yak files: 1k 24 ms, 10k 2.1 s, 50k 17-57 s; fitted exponent climbs 1.21 -> 1.46 -> 1.80 -> 2.08. Almost all USER CPU (50k: 17.1 s user vs 0.33 s sys), so it is yaks' own algorithm, not the filesystem: `yaks list` is linear (51 ms / 202 ms / 770 ms) and so are ls, rg and git.

Reproduced by the yakherd with ~/go/bin/yaks on the scout's farms (this machine, warm): 10k 8.6 s; 20k 10.9 s; 20k with no id mentions in bodies 18.5 s (so mention scanning is not the cause, or not alone). The scout's farms are at /var/tmp/yakscale/{f1k,f10k,f50k,f20k_*} (variants: bare, noparent, nomention) until Joel releases them.

Likely suspects to profile first (perf/flamegraph on the 10k farm): per-row work that scans all tasks (tree building, family scope, `live_child_count`, blocked/`resolved_ids` per row, the memo/viewmodel cache keys), and the startup sheds scan. Evidence for the fix: a timing test or bench on a generated 10k farm that fails before (e.g. > 1 s) and passes after, plus the 50k first frame on this machine.

#### 2026-11-29T20:41:47Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-29T20:41:50Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `startup-1` (claude-sonnet-5-5), base `4c91ebbf`. Scope: the description: profile the TUI first frame on a generated 10k farm (write a small generator; the scout's /var/tmp/yakscale farms are gone; keep the generator as a test helper or script so [yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md) can reuse it as its bench), find the super-linear work and fix it in `src/tui/` (viewmodel, tree, memo, sheds startup scan, whatever the profile shows). Avoid `src/store.rs`, `src/model.rs`, `src/farm.rs`, `src/mergedriver.rs` (subst-1 is reworking them); if the hot spot is there, `yaks ask`. Evidence: before/after first-frame times at 1k, 10k, 50k on this machine, a timing test or ignored bench, the gate. Judge: the yakherd re-running the 10k timing.

#### 2026-11-29T20:42:41Z

*startup-1*

Session start (startup-1): date -u Sun Nov 29 20:42:37 UTC 2026

- farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-e61e.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/c9qzcpmwwnvv/yaks

#### 2026-11-29T21:26:43Z

*startup-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-29T21:26:57Z

*startup-1*

Decision: fix the redundant reads, not a quadratic algorithm. The yak's premise did not reproduce: on generated farms (`scripts/gen-farm.py`) the TUI's own CPU is linear (user time 0.03 s / 0.12 s / 0.22 s / 0.6 s at 1k / 10k / 20k / 50k). The wall time was dominated by `sys` time in `open()`, because startup read every yak file **three times**:

- `Farm::regrow_due` (`store::load` of the shorn yaks, to look for `every:`)
- `Farm::list` (the TUI's own load)
- the startup Sheds scan on a background thread (`sheds::collect` loading everything again), which `toque`'s `settle` waits for before the first frame

Rejected: touching `store.rs`/`farm.rs` (out of scope; the hot spot is the caller, not the loader).

Fix, all in the TUI plus one new pure entry point in `sheds.rs`:

- `App::with_farm` loads once, and calls `regrow_due` only if a shorn yak carries `every:`; reloads only if something regrew
- the startup scan is fed the loaded yaks (`sheds::collect_from`, `App::request_sheds_scan_of_loaded`) instead of re-reading; later rescans still read the farm

Timings, first headless frame (`printf 'quit\n' | YAKS_DIR=... yaks tui --headless`), best of 3 on a busy machine (load 15), farms from `scripts/gen-farm.py DIR N`:

| yaks | before (4c91ebbf) | after | `yaks list` |
|---|---|---|---|
| 1k | 0.14 s | 0.07 s | 0.04 s |
| 10k | 0.74 s | 0.30 s | 0.24 s |
| 20k | 1.52 s | 0.62 s | 0.52 s |
| 50k | 4.12 s | 1.52 s | 1.34 s |

The TUI now costs about what `yaks list` does. Absolute times swing 2-5x with machine load and the disk cache (the same 50k run took 4-21 s before, 1.5-7 s after when the machine was busy); `sys` time (file opens) is nearly all of it, so the remaining cost is reading 50k files, which is `store::load`'s (subst-1's) to reduce. I did not reproduce the scout's 17-57 s user-CPU numbers; they may have come from their farm shape or an older binary.

Bench: `YAKS_BENCH_N=50000 cargo test --release -p yaks first_frame_of_a_big_farm -- --ignored --nocapture` (generates the farm with python3, prints the time, loose bound of 200 ms + N/12 ms; 350 ms at 10k here). Generator: `scripts/gen-farm.py DIR COUNT [--seed N --live PCT --flat PCT --deps PCT --chain PCT --star PCT]`. Chain, star and all-live shapes at 10k and 40k were all linear too.

#### 2026-11-29T21:26:58Z

*startup-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIPOU5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-29T21:26:58Z

*startup-1 · kind: change*

TUI startup reads each yak file once instead of three times: first frame of a 50k-yak farm 4.1 s -> 1.5 s

#### 2026-11-29T21:27:28Z

*herd-unify · kind: landed · commit: 780792b9e0c6baa5bbb6dce29bfaa5ac95e699ce · source: 7600e32b249b54155cda897ca7547425aad0d94e · branch: main*

landed: [780792b9](https://github.com/joelgwebber/yaks/commit/780792b9e0c6baa5bbb6dce29bfaa5ac95e699ce) [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md): TUI startup reads each yak file once, not three times; scripts/gen-farm.py and a first-frame bench

#### 2026-11-29T21:34:53Z

*herd-unify*

Landed as `780792b9` (herd-unify). Coordinator check with its own release builds of base `4c91ebbf` and the landing, on one `scripts/gen-farm.py` 10k farm, same session (machine busy, so noisy): first headless frame 1.01–1.79 s before, 0.56–1.04 s after. Full gate 1668 passed / 0 failed, fmt clean.

The scout's quadratic (17–57 s of user CPU at 50k) did not reproduce on today's code: user CPU is linear, and the remaining cost is opening every file, which is the loader's ([yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md), and the index, [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md)).
