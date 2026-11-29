---
id: yaks-0b10
title: Two machines can mint the same yak id; the merge driver then merges two yaks into one file
status: shaving
type: bug
priority: 2
created: '2026-11-27T02:09:09Z'
updated: '2026-11-29T21:38:16Z'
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

Claim (yakherd `herd-unify`). Owner: worker `collide-1` (claude-sonnet-5-5), base `4c91ebbf`. Scope: the description. Sync side in `src/sync.rs` (after fetch, before the rebase): find yak files added on both sides since the merge base whose `created:` differ, rename the local one with `relocate::run` (the engine from yaks-3b08) in its own commit, report it, then rebase. Safety net in `src/mergedriver.rs`: at the top of `try_merge`, an empty base with two different `created:` refuses (conflict, exit non-zero) instead of merging; keep it a small separate function, since `subst-1` is reworking `try_merge`. Out of scope: id length growth (schema 11). Evidence: an integration test with two clones minting the same id (force it, e.g. an env var or test hook for the generator, or by writing the file directly) that fails before (one merged yak) and passes after (two yaks, the local one renamed, its references updated); docs for `sync` (docs/cli.md, clap help, the yaks skill's sync paragraph). Judge: the yakherd.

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
