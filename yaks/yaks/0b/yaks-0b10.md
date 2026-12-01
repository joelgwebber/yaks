---
id: yaks-0b10
title: Two machines can mint the same yak id; the merge driver then merges two yaks into one file
status: shorn
type: bug
priority: 2
created: '2026-11-27T02:09:09Z'
updated: '2026-11-29T21:44:05Z'
parent: yaks-7e32
depends_on:
- yaks-3b08
tags:
- git
---

`store::generate_id` checks a random 16-bit id against local files only. Two machines that each create k yaks between syncs collide with probability about k²/65536 (0.6% at 20 each, 3.8% at 50). On a collision the merge driver sees both sides add `<id>.md`, uses an empty base ([mergedriver.rs](https://github.com/joelgwebber/yaks/blob/7c1452bd5712911a15ba5e244c9079af914a5c76/src/mergedriver.rs#L263-L285)), and merges two unrelated yaks into one file, with a title clash note.

Design (section 4 of the dok): `yaks sync` fetches, then before rebasing compares the yak files each side added since the merge base; the same path with a different `created:` is two yaks, and the local one is renamed through the rewrite engine in its own commit before the rebase. Safety net: the merge driver refuses to merge two added files whose `created:` differ and leaves a conflict. Longer ids (the growth rule) make it rarer, not impossible.

#### 2026-11-29T20:41:48Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-29T20:41:49Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `collide-1` (claude-sonnet-5-5), base `4c91ebbf`. Scope: the description. Sync side in `src/sync.rs` (after fetch, before the rebase): find yak files added on both sides since the merge base whose `created:` differ, rename the local one with `relocate::run` (the engine from [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md)) in its own commit, report it, then rebase. Safety net in `src/mergedriver.rs`: at the top of `try_merge`, an empty base with two different `created:` refuses (conflict, exit non-zero) instead of merging; keep it a small separate function, since `subst-1` is reworking `try_merge`. Out of scope: id length growth (schema 11). Evidence: an integration test with two clones minting the same id (force it, e.g. an env var or test hook for the generator, or by writing the file directly) that fails before (one merged yak) and passes after (two yaks, the local one renamed, its references updated); docs for `sync` (docs/cli.md, clap help, the yaks skill's sync paragraph). Judge: the yakherd.

#### 2026-11-29T21:18:45Z

*collide-1*

Started 2026-11-29T20:42Z (collide-1, claude-sonnet-5-5).

- date -u at start: Sun Nov 29 20:42:28 UTC 2026
- `yaks path yaks-0b10`: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-0b10.md
- checkout top-level: /Users/joel/src/yaks/.delta/worktrees/sk6zp7ajej5y/yaks

Plan: new `src/idclash.rs` (detect files added on both sides with different `created:` between `git merge-base HEAD upstream` and each tip; rename the local yak with `relocate::run`; commit it alone), called from `sync::pull` after fetch. Safety net: `different_yaks` at the top of `mergedriver::try_merge`.

#### 2026-11-29T21:28:02Z

*collide-1*

Decision: after renaming the local yak, `sync` brings the remote in with `git merge`, not `git rebase` (the brief and design say rebase).

Evidence: I turned the merge off in the integration test and the rebase stopped with a conflict on the clashing path. A rebase replays the local commit that *created* the yak under the old id, which collides with the remote's file again, and the new safety net refuses that. A merge compares trees, where the renamed yak never has the old id.

Rejected alternatives: rewriting the local commits (a history rewrite, and the renamed references would have to be threaded through each replayed commit); making the net skip rebases (it cannot tell a rebase from a plain pull, and the net is the point).

Once the merge commit exists and is unpublished, later syncs keep merging until it is pushed (`rev-list --merges <upstream>..HEAD`), because a rebase would replay the creating commit again. Every sync that finds no clash still rebases, as before.

#### 2026-11-29T21:38:16Z

*collide-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-29T21:38:29Z

*collide-1*

Summary.

- `src/sync.rs`: `pull` fetches, then `repair_id_clashes` diffs the yak files each side added since `git merge-base HEAD <upstream>`; the same path with a different `created:` is a clash. The local yak is renamed to a fresh id (not on either side) with `relocate::run`, committed alone (`yaks: renamed <old> to <new> ...`, actor-stamped via `commit::run_as`), reported as `renamed <old> to <new>: origin/yaks holds a different yak under that id`. Then the remote comes in.
- `src/mergedriver.rs`: `two_yaks_one_id` at the top of `try_merge`: an empty base with different `created:` returns `None` (exit 1, conflict, message names the cause).
- Tests: `tests/sync.rs::a_minted_id_clash_is_repaired_by_renaming_the_local_yak` (two real clones of a scratch bare origin; B's yak is renamed to A's id to force the clash; asserts the report, both yaks kept, B's child's `parent:` follows, rename in its own commit, doctor clean, A pulls the same four yaks, a second sync is quiet). It FAILS at base `4c91ebbf` (sync merged both into one file and pushed) and passes now. `tests/merge_driver.rs::two_different_yaks_added_under_one_id_conflict_in_git` (real `git merge`: conflict, ours untouched; the same yak added on both sides still merges). Unit test in `mergedriver.rs`.
- Docs: `docs/cli.md` (sync "Id clashes", merge-driver), clap help on `Sync`, `README.md` sync row, `.agents/skills/yaks/SKILL.md` "Id clashes" paragraph.
- Gate: `cargo test --workspace` PASS (recorded by `yaks verify`), `cargo fmt --check` clean.

Not covered: the TUI's background sync uses `sync::run` so gets the same repair; I did not drive it. References outside the farm to the old id are not rewritten (stated in docs/cli.md).

#### 2026-11-29T21:38:30Z

*collide-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIPNKJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-29T21:38:30Z

*collide-1 · kind: change*

yaks sync renames your yak when another machine minted the same id for a different one, and the merge driver no longer merges two such yaks into one file

#### 2026-11-29T21:39:05Z

*herd-unify · kind: landed · commit: 86b25e6db454dfbb6134b57df499d01ec952a2fd · source: b2a149d26ead43052ba8d16699f4b634a7d31dd2 · branch: main*

landed: [86b25e6d](https://github.com/joelgwebber/yaks/commit/86b25e6db454dfbb6134b57df499d01ec952a2fd) [yaks-0b10](/yaks/yaks/0b/yaks-0b10.md): sync renames a local yak whose id another machine minted too; the merge driver refuses two different yaks added under one id

#### 2026-11-29T21:44:05Z

*herd-unify*

Landed as `86b25e6d`, plus `cb4578a6` (herd-unify: the `docs/cli.md` sync table row now says a clash rename merges). Coordinator check: full gate 1671 passed / 0 failed, fmt clean; `a_minted_id_clash_is_repaired_by_renaming_the_local_yak` passes with my build. A hand reproduction with two plain clones on one machine is not possible (both clones share one farm checkout by design), so the two-machine test is the evidence.

Reviewed the merge-instead-of-rebase decision: sound. A rebase would replay the commit that created the yak under the old id and trip the new safety net; the merge compares trees. Cost: the farm branch gets a merge commit after a clash until it is pushed; the change is rare.
