---
id: yaks-257f
title: Throwaway farms pile up in the real ~/.local/share/yaks/farms (172 of 189 are dead)
status: hairy
type: bug
priority: 3
created: '2026-12-06T03:31:12Z'
tags:
- tests
---

Found on 2026-12-05 while checking whether yaks could list "every farm on this machine" for a cross-farm picker ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md)).

On Joel's Mac, `~/.local/share/yaks/farms/` holds 189 directories. Only 17 are real farms (`yaks -C <dir> path` succeeds). The other 172 fail with "not inside a git repository": farm worktrees whose host repo was a temporary directory that has since been deleted.

Their names point at the source (the prefix is the host repo's directory name):

- `repo-*` (38), `r-*` (21), `a-*` (12), `code-*` (9), `f-*` (4): temp repos, probably from `cargo test` and from agents' headless evidence runs (see the note on [yaks-0906](/yaks/yaks/09/yaks-0906.md) leaving `r-1b46d037`)
- `yaks-sync-intree-*`, `yaks-status-check-*`, `yaks-status-json-*`, `yaks-dashc-*` (3 or 4 each): named scenarios, likely a smoke or doc script
- the newest, `repo-38fba310`, is from 2026-12-05, so it still happens

Related: [yaks-6d18](/yaks/yaks/6d/yaks-6d18.md) (tests write index caches into the real cache dir).

## Fix

- Tests and scripts put farms under a temp `XDG_DATA_HOME` (or whatever `store.rs` reads for the farms base), never the user's.
- Maybe a `yaks doctor`/cleanup that lists farm worktrees whose repo is gone, so a user can prune them; anything that lists "all farms" must skip them anyway.
