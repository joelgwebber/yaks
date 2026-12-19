---
id: yaks-89c6
title: A farm worktree whose host repo moved (stale .git gitdir) reads as no farm branch; repair it or name git worktree repair
status: hairy
type: bug
priority: 2
created: '2026-12-19T17:59:28Z'
tags:
- git
- cli
- delta
---

When the repository that hosts a farm worktree moves, the farm worktree's `.git` file keeps the old absolute path. Discovery still finds the farm, because the host lists it in `git worktree list`. But every git call inside the farm fails, and yaks reports that as a missing farm branch or "not inside a git repository". `yaks sync` then suggests `yaks init`, which is the wrong fix.

## How it happened (memcraft, yaks 0.0.47)

Delta moved its managed repositories from `~/.local/share/delta/user_<id>/managed-repositories/` to `~/.local/share/delta/managed-repositories/`. The bare repo moved with its `worktrees/memcraft-97af25f7/` record, whose `gitdir` still points correctly at the farm. The farm's own `.git` file still points at the old location:

```text
~/.local/share/yaks/farms/memcraft-97af25f7/.git:
gitdir: ~/.local/share/delta/user_01jrxs42eest3dk5825m868ym9/managed-repositories/524fe220-.../memcraft.git/worktrees/memcraft-97af25f7
```

Moving any ordinary checkout (`mv ~/src/foo ~/src/bar`) breaks it the same way: `git worktree add` writes absolute paths on both sides.

## What the user sees

```text
$ yaks sync        # from a Delta clone of memcraft
Error: .../farms/memcraft-97af25f7 is not on its own farm branch, so there is nothing for `yaks sync` to do: start a farm branch with `yaks init`
$ yaks commit
Error: the farm at .../farms/memcraft-97af25f7 is not inside a git repository
$ git -C .../farms/memcraft-97af25f7 status
fatal: gitfile does not point to a valid repository: .../farms/memcraft-97af25f7/.git
```

Reads and `create`/`update`/`shave` still work, since they only touch files, so the farm quietly piles up uncommitted writes.

## The farm itself is fine

With git pointed at the moved record, the farm is clean on `yaks...origin/yaks`, holding only the new writes:

```sh
GIT_DIR=$M/worktrees/memcraft-97af25f7 GIT_WORK_TREE=$F git -C $F status --short --branch
```

The manual fix is git's own, run from the host:

```sh
git -C ~/.local/share/delta/managed-repositories/524fe220-.../memcraft.git worktree repair ~/.local/share/yaks/farms/memcraft-97af25f7
```

## Proposed fix

- In `discovery::farm_branch_worktree`: when `farm_worktree` finds the registered farm worktree, check that git works there (`rev-parse --git-dir` in the farm). If it doesn't, but the host's `worktrees/<name>/gitdir` points back at that farm's `.git`, run `git -C <host git dir> worktree repair <farm>`, with a one-line notice. Repair only rewrites the two pointer files and is idempotent. This sits next to the existing "registered worktree whose directory is gone" bootstrap case.
- If repair can't run (read-only, or a sandbox), fail with that exact `git worktree repair` command instead of "not inside a git repository" or "start a farm branch with `yaks init`". `changes::read_inner` and the `sync` "not on its own farm branch" path are the two messages seen here.
- Test: a host repo with a farm worktree; move the host directory; check that the next command repairs it, or names the repair, and that `sync` never suggests `init` for a farm that `git worktree list` knows.
- Docs: a line in `docs/cli.md` on moved checkouts.

Related: yaks-072c (sync mid-rebase, then "no worktree has the farm"), another case where the farm worktree's git state breaks and the message points the wrong way.
