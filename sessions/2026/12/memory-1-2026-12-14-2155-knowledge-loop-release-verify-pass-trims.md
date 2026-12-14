---
type: session-review
title: 'Knowledge loop: release, verify pass, trims, log filters, v0.0.47'
source: session-note
actor: memory-1
person: Joel Webber
host: j15r
harness: delta
thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O
day: 2026-12-14
written: '2026-12-14T21:55:13Z'
good: 5
partial: 1
---

## Summary

Closed out the knowledge-loop work and cut v0.0.47. Landed the verify pass, the per-tick bounds and the "docs/ is the home of a product fact" rule ([yaks-83e6](/yaks/yaks/83/yaks-83e6.md), [yaks-741f](/yaks/yaks/74/yaks-741f.md), [yaks-5cda](/yaks/yaks/5c/yaks-5cda.md)); split the `yaks` skill into a smaller always-loaded skill plus on-demand `yaks-reference`, and trimmed AGENTS.md by moving the module map to a dok ([yaks-113d](/yaks/yaks/11/yaks-113d.md)); added `yaks log --kind/--grep` and made review and reflection read yak notes and search outward ([yaks-f8f7](/yaks/yaks/f8/yaks-f8f7.md), [yaks-5f7d](/yaks/yaks/5f/yaks-5f7d.md)); made `yaks check` skip pinned code citations ([yaks-78a2](/yaks/yaks/78/yaks-78a2.md)). Joel ran a real tick on his laptop and it behaved: the verify pass checked three doks, found all three were pinned snapshots, rewrote nothing, and surfaced the pin noise that 78a2 then removed. v0.0.47 is tagged, on npm (six packages) and on GitHub. All PRs were merged on Joel's say; I could not build locally, so CI compiled everything, and every PR passed on its first run apart from one known flaky test.

## Turns

- good: split the always-loaded text (113d) and trim AGENTS.md
- good: log filters and the skill steps that use them (f8f7, 5f7d)
- good: review the first real tick; answer how to test the verify pass without a new binary
- good: flag only unpinned citations (78a2)
- good: cut v0.0.47 (change lines checked, release dok, changelog churn reverted by hand, tag, release workflow, npm verified)
- partial: the `.yaks/.activity` leftovers in Joel's `yaks check` are not fixed; they are machine-local files from a retired activity log, so he has to delete them on the laptop

## Saved

- yaks-072c: yaks sync leaves the farm worktree mid-rebase, and every command then says no worktree has the farm checked out (created)
- yaks-113d: Proposal: bring the always-loaded text under a budget (AGENTS.md and the yaks skill) (hairy -> shorn)
  - [Half one: the skill split is PR #5 (branch `always-loaded`; CI green on rerun...](/yaks/yaks/11/yaks-113d.md#2026-12-14t021548z)
  - [PRs #5 (split yaks skill, new yaks-reference) and #6 (AGENTS.md trim) are CI-...](/yaks/yaks/11/yaks-113d.md#2026-12-14t024759z)
  - [Landed (PRs 5, 6): the yaks skill is 34.9 KB (was 44.5), exact syntax is in t...](/yaks/yaks/11/yaks-113d.md#2026-12-14t212351z)
  - [change: The `yaks` skill is smaller: filters, task format, note metadata and the full...](/yaks/yaks/11/yaks-113d.md#2026-12-14t212351z-2)
- yaks-1cb8: fetching howto: curl from the terminal needs --http1.1 -4 here; the fetch tool drops link targets; TMPDIR is deleted per command (created)
- yaks-5250: whoami --set names only the checkout it ran in: the farm worktree, the code checkout and Delta clones each need their own
  - [Third and fourth agent to hit it (memory-1, 2026-12-13): the research worker...](/yaks/yaks/52/yaks-5250.md#2026-12-13t234504z)
- yaks-5cda: Proposal: name the home of a product fact, and narrow the 'update every surface' rule (hairy -> shorn)
  - [Applied to `AGENTS.md` on branch `docs-home` (PR #4, CI green), option A as J...](/yaks/yaks/5c/yaks-5cda.md#2026-12-14t013919z)
  - [Landed on `main` as 530c4d17 (PR #4, CI green).](/yaks/yaks/5c/yaks-5cda.md#2026-12-14t020818z)
  - [change: No user-facing change.](/yaks/yaks/5c/yaks-5cda.md#2026-12-14t020818z-2)
- yaks-5f7d: Reflection and review read beyond session notes: search yaks, doks and sources for what a lesson touches (hairy -> shorn)
  - [Taking this with yaks-f8f7 in one change: `yaks log --kind <kind>` and `--gre...](/yaks/yaks/5f/yaks-5f7d.md#2026-12-14t024352z)
  - [PR #7 (branch log-filter): `yaks log --kind/--grep` (yaks-f8f7) plus the yaks...](/yaks/yaks/5f/yaks-5f7d.md#2026-12-14t024759z)
  - [change: Review and reflection now start from the yak notes (`yaks log --kind plain`)...](/yaks/yaks/5f/yaks-5f7d.md#2026-12-14t212351z-1)
- yaks-5f7e: Knowledge loop: tick-driven review, consolidation and cross-linking, with a measurable payoff
  - [**v0.0.46 released (2026-12-13)** with the entry points: yaks-e46c and yaks-8...](/yaks/yaks/5f/yaks-5f7e.md#2026-12-14t003523z)
- yaks-693e: Flaky: farmlock a_deferred_commit_lands_off_the_writers_thread_under_the_lock failed once in CI (created)
- yaks-741f: Proposal: signal-triggered reflection and per-tick bounds in yaks-upkeep and yaks-tick (hairy -> shorn)
  - [Built as skill text on branch `tick-bounds` (PR #3, CI green): review at most...](/yaks/yaks/74/yaks-741f.md#2026-12-14t013919z)
  - [Landed on `main` as 7b9395df (PR #3, CI green).](/yaks/yaks/74/yaks-741f.md#2026-12-14t020818z)
  - [change: A tick now has per-pass bounds (review eight notes, verify three doks) and re...](/yaks/yaks/74/yaks-741f.md#2026-12-14t020818z-2)
- yaks-78a2: check: code-moved ignores pinned citations in research doks (hairy -> shorn)
  - [Evidence from the first verify pass (memory-1, 2026-12-14, yaks-83e6), which...](/yaks/yaks/78/yaks-78a2.md#2026-12-14t011647z)
  - [Joel, 2026-12-14: SGTM to flagging only unpinned citations. Not yet implemented.](/yaks/yaks/78/yaks-78a2.md#2026-12-14t170520z)
  - [Landed (PR 8). check skips pinned code citations: a pin names a commit, so it...](/yaks/yaks/78/yaks-78a2.md#2026-12-14t212845z)
  - [change: `yaks check` no longer reports `code-moved` for a `code:` link pinned to a co...](/yaks/yaks/78/yaks-78a2.md#2026-12-14t212845z-2)
- yaks-83e6: A verify pass for flagged doks: read against the code, fix or set verified, write missing descriptions (hairy -> shorn)
  - [Picked up (memory-1, 2026-12-14), the first of "the rest" after v0.0.46. Plan:](/yaks/yaks/83/yaks-83e6.md#2026-12-14t003543z-1)
  - [First verify pass run by hand (memory-1, 2026-12-14), then written into the s...](/yaks/yaks/83/yaks-83e6.md#2026-12-14t012042z)
  - [Landed on `main` as d8da466c (rebase-merge of PR #2); CI run 49190720034 pass...](/yaks/yaks/83/yaks-83e6.md#2026-12-14t013435z)
  - [change: `yaks-upkeep` gains a verify pass: `yaks-tick` checks up to three flagged dok...](/yaks/yaks/83/yaks-83e6.md#2026-12-14t013435z-2)
- yaks-8aa7: yaks skills install --help names four skills; the repo bundles seven (hairy -> shorn)
  - [Landed on `main` in 856e2bd7 (rebase-merge of PR #1; the help text names all...](/yaks/yaks/8a/yaks-8aa7.md#2026-12-14t001812z)
  - [change: `yaks skills install --help` lists all nine bundled skills, not four](/yaks/yaks/8a/yaks-8aa7.md#2026-12-14t001813z-1)
- yaks-b0c7: yaks check cannot replay on revisions before a schema bump, which limits measuring the loop from history (created)
- yaks-bdc3: Ticks on two machines: one regrow per occurrence after a merge
  - [Another case (memory-1, 2026-12-13): yaks-feaf was sheared on Joel's laptop a...](/yaks/yaks/bd/yaks-bdc3.md#2026-12-13t234446z)
- yaks-d061: source add -C <checkout> makes relative --text paths fail: say so, or resolve them against the caller's directory (created)
- yaks-d426: Skills: sync and rounds, so recurring agent yaks run without being asked (shaving -> hairy)
  - [Status (memory-1): the 'who runs a round' half and the sync wording are in th...](/yaks/yaks/d4/yaks-d426.md#2026-12-13t234446z)
  - [v0.0.46 shipped the 'who runs a round' skill and the sync wording in `yaks-ti...](/yaks/yaks/d4/yaks-d426.md#2026-12-14t003523z)
- yaks-e46c: Entry points: skills yaks-tick and yaks-session, so a person names the round (shaving -> shorn)
  - [First real round, read from the Tick thread (2026-12-13, Joel's laptop; it ra...](/yaks/yaks/e4/yaks-e46c.md#2026-12-13t234446z)
  - [Landed on `main` (856e2bd7 and 3e0c0e80, a rebase-merge of PR #1), with the r...](/yaks/yaks/e4/yaks-e46c.md#2026-12-14t001813z)
  - [change: New skills `yaks-tick` and `yaks-session`: say "tick" to run a round (sync, t...](/yaks/yaks/e4/yaks-e46c.md#2026-12-14t001813z-2)
- yaks-efd2: release changelog: a rerun shifts old release dates by a day and repins old images
  - [Hit again cutting v0.0.46 (memory-1, 2026-12-13, on j15r): the regenerated CH...](/yaks/yaks/ef/yaks-efd2.md#2026-12-14t001951z)
  - [Hit again cutting v0.0.47: changelog regen moved the v0.0.43 date (2026-11-30...](/yaks/yaks/ef/yaks-efd2.md#2026-12-14t212953z)
- yaks-f8f7: yaks log: filter by note kind or text, so a review reads Decision and shear notes only (hairy -> shorn)
  - [change: `yaks log` takes `--kind <kind>` (a note's kind, `plain` for a note with none...](/yaks/yaks/f8/yaks-f8f7.md#2026-12-14t212351z-1)
- created [/doks/releases/v0.0.46.md](/doks/releases/v0.0.46.md): yaks v0.0.46
- changed [/doks/design/knowledge-store.md](/doks/design/knowledge-store.md): The farm as a knowledge store
- changed [/doks/design/one-document-model.md](/doks/design/one-document-model.md): One document model: yaks, doks, sessions and sources on one set of constructs
- created [/doks/design/code-layout.md](/doks/design/code-layout.md): Code layout: the module map, and the build internals behind it
- created [/doks/releases/v0.0.47.md](/doks/releases/v0.0.47.md): yaks v0.0.47

## Lessons

- A skill change that names a command flag has to ship in the same PR as the flag; one PR kept the bundled skill and the binary in step.
- `rustfmt --edition 2024 --check <file>` works offline and caught nothing wrong, but it is the only local check on a machine where cargo cannot fetch git deps; CI is the compiler, so keep Rust changes small and tested in the same PR.
- Changelog regeneration still shifts an old release's date and image pin ([yaks-efd2](/yaks/yaks/ef/yaks-efd2.md)); reverted by hand a second time.
- A sync can leave the farm checkout behind the remote when another machine ticked: run `yaks sync` at the start of a session, not only the end.
