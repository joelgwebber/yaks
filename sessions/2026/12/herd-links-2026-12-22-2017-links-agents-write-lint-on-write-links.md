---
type: session-review
title: 'Links agents write: lint on write, links into other farms, v0.0.50'
source: session-note
actor: herd-links
person: Joel Webber
host: joel
harness: delta
thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG
day: 2026-12-22
written: '2026-12-22T20:17:36Z'
good: 16
partial: 2
---

## Summary

Joel asked for a look at [yaks-87b1](/yaks/yaks/87/yaks-87b1.md) (agents writing inline `(1) ... (2)` lists) in the light of a sightkick landing note full of bare commits, paths, other farms' ids and unformatted commands. The finding: the skill had forbidden most of it since [yaks-075c](/yaks/yaks/07/yaks-075c.md), and agents with current skills did it anyway, so the plan ([Links agents write](/doks/design/writing-links.md)) put the weight on feedback at write time, plus the link forms that were missing.

Built under [yaks-50df](/yaks/yaks/50/yaks-50df.md) with Sonnet workers in three batches, each landed with `yaks land`, re-gated and checked by the yakherd, and released as v0.0.50:

- lint on write with exact fixes, `--fix-links`, `list --lint` ([yaks-87b1](/yaks/yaks/87/yaks-87b1.md)), and fixing the stored note in place ([yaks-33ef](/yaks/yaks/33/yaks-33ef.md))
- `code:` directory links ([yaks-93dd](/yaks/yaks/93/yaks-93dd.md))
- Tab completion after any link prefix ([yaks-c636](/yaks/yaks/c6/yaks-c636.md)), the editor scroll bug it exposed ([yaks-6f42](/yaks/yaks/6f/yaks-6f42.md))
- links into other farms: `neighbors:`, short forms stored as host URLs ([yaks-1588](/yaks/yaks/15/yaks-1588.md)); `yaks farms` ([yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md)); following them locally ([yaks-38ed](/yaks/yaks/38/yaks-38ed.md)) and completing into them ([yaks-ad4c](/yaks/yaks/ad/yaks-ad4c.md)); cleanup of the two parallel pieces ([yaks-db5b](/yaks/yaks/db/yaks-db5b.md))
- titled links in field rows ([yaks-66af](/yaks/yaks/66/yaks-66af.md)); the cross-farm inbox, `inbox --farm/--all-farms` ([yaks-01ba](/yaks/yaks/01/yaks-01ba.md))
- the skill's link guidance as one table plus "act on the warnings", checked by a cold read ([yaks-2e9e](/yaks/yaks/2e/yaks-2e9e.md))

Joel tested rewriting, `list --lint`, a sightkick → sightmap neighbour and local following on his machine. The v0.0.50 publish needed eight attempts because GitHub could not place the macOS arm64 build. Still open: [yaks-1616](/yaks/yaks/16/yaks-1616.md) (writers store a broken path for a link to an unknown herd) and [yaks-3bd0](/yaks/yaks/3b/yaks-3bd0.md) (release without a macOS arm64 runner).

## Turns

- good: PTAL yaks-87b1 with the sightkick example; search the herd and plan holistically
- good: answer the comments on the plan and file it (dok, umbrella, re-scoped yaks)
- good: LFG (batch 1: lint, `code:` dirs, completion)
- good: what to look at before landing the first pass (found the stored-note gap, filed yaks-33ef)
- partial: push to local/origin and install, then continue; pushed and continued, but `cargo install` was blocked by the sandbox and Joel had to install
- good: where do we stand, what to test
- good: why is `cargo fmt` slow (it was the test suite under a chained command's label)
- good: update the worktree with origin
- partial: do local following and completion wait on yaks-38ed; completion into neighbours had never been filed, filed then as yaks-ad4c
- good: continue down that path (yaks-9cbd, yaks-66af, then yaks-38ed and yaks-ad4c)
- good: wait to push; are the workers done
- good: rebuild the binary to test
- good: what remains
- good: cleanup and release, with yaks-01ba layered in on the `inbox` syntax
- good: checking in, anything to test
- good: the hint bar and "viewing" header look right
- good: try the release again
- good: a longer queue or a local macOS build; a retry loop published on attempt 8, and the local-build route was explained and not taken

## Discussion

Cross-farm design, as agreed: the stored form is always the neighbour's host URL, so reading a link needs no setting (it is recognised by shape) and works on GitHub; `neighbors:` is only for completing, rewriting and linting. Local following uses this machine's farm listing by origin URL. Relations never cross farms.

Lint stance, as agreed: warnings name the exact fix and never refuse, with no strict setting ("this isn't code that needs to compile"); an explicit `--fix-links` applies one-answer fixes; no silent rewrite (the yaks-48b6 decision stands).

## Saved

Code, on `main` and in v0.0.50: `f99a240c` (yaks-c636), `b1c99a05` (yaks-93dd), `53ecd381` (yaks-87b1), `b98fb53f` (yaks-6f42), `521784f4` (yaks-33ef), `cbb5cfcf` (yaks-1588), `22c4d627` (yaks-2e9e), `c91ccffc` (yaks-66af), `3602750a` (yaks-9cbd), `51eba5c0` (yaks-38ed), `1e6e7c9a` (yaks-ad4c), `69d2d49f` and `a876b9d8` (yaks-01ba), `e5f1b5cd` (yaks-db5b), `31311635` (release v0.0.50, tag `v0.0.50`).

Yaks: [yaks-50df](/yaks/yaks/50/yaks-50df.md) (umbrella, with the batch notes), [yaks-87b1](/yaks/yaks/87/yaks-87b1.md), [yaks-93dd](/yaks/yaks/93/yaks-93dd.md), [yaks-c636](/yaks/yaks/c6/yaks-c636.md), [yaks-6f42](/yaks/yaks/6f/yaks-6f42.md), [yaks-33ef](/yaks/yaks/33/yaks-33ef.md), [yaks-1588](/yaks/yaks/15/yaks-1588.md), [yaks-38ed](/yaks/yaks/38/yaks-38ed.md), [yaks-ad4c](/yaks/yaks/ad/yaks-ad4c.md), [yaks-db5b](/yaks/yaks/db/yaks-db5b.md), [yaks-2e9e](/yaks/yaks/2e/yaks-2e9e.md), [yaks-66af](/yaks/yaks/66/yaks-66af.md), [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md), [yaks-01ba](/yaks/yaks/01/yaks-01ba.md), [yaks-1616](/yaks/yaks/16/yaks-1616.md), [yaks-3bd0](/yaks/yaks/3b/yaks-3bd0.md); notes on [yaks-4d69](/yaks/yaks/4d/yaks-4d69.md) and [yaks-a131](/yaks/yaks/a1/yaks-a131.md) saying what moved.

Doks: [/doks/design/writing-links.md](/doks/design/writing-links.md) (the plan), [/doks/releases/v0.0.50.md](/doks/releases/v0.0.50.md), [/doks/design/code-layout.md](/doks/design/code-layout.md) (the lint, neighbours and farms modules).

## Lessons

- A rule in the skill was not enough: the inline-enumeration rule had been in the skill and brief for seven weeks and was still broken; the write-time warning is the lever, and the skill shrank once the tool enforced it.
- Scratch clones: a yaks write in a scratch git clone without `YAKS_DIR` creates a farm worktree under `~/.local/share/yaks/farms/` (workers did it, and so did I once); briefs now say so, and those leftovers still wait for Joel's OK to delete.
- `$TMPDIR` is per terminal call and `$DELTA_SCRATCH_DIR` per turn: scratch and gate logs belong under `target/`.
- The full gate (~15 min) outlives a terminal call: run it in the background, one step per command, so the terminal's label says what is running (Joel read a chained command's label as "`cargo fmt` is slow").
- Mid-session this clone's git dir turned read-only; every git write then needed `fs_write_paths` on `.delta/clones/<id>/yaks.git`. `cargo install` into `~/.cargo/bin` is blocked outright by the read-only executable-caches pack, even with a grant, and `yaks whoami --set` fails on read-only git config (use `--as`).
- `yaks brief` set a skills-tagged yak's verify to `cargo test -p yaks skills`; set `--verify` explicitly before briefing.
- Workers often report "gate running" before they commit; the SHA then has to be dug out of the thread transcript. The brief's "final message only after the commit" was not always honoured.
- Two workers in parallel on related TUI state each added their own seam on `App` (a cleanup yak followed); name the shared accessor in both claims up front.
- Regenerate `CHANGELOG.md` after `yaks sync`, or its links point at the branch instead of a pinned commit.
- toque cannot press F1 headlessly (edtui panics on the key it maps to); render the popup in a test.
- A short yak link to a herd that is neither this farm's nor a neighbour's is stored as a broken local path, and only `doctor` notices ([yaks-1616](/yaks/yaks/16/yaks-1616.md)).
- GitHub's macOS arm64 pool can refuse a job for hours; a 20-minute re-run monitor got v0.0.50 out ([yaks-3bd0](/yaks/yaks/3b/yaks-3bd0.md) for a lasting fix).
