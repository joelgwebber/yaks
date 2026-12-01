---
type: howto
title: Migrate a farm to a new schema
description: Rehearse on a clone, migrate, check, then publish
tags:
- wiki
---

# Migrate a farm to a new schema

When a new yaks writes a newer farm schema, every farm it opens must be migrated once, and every machine that writes the farm needs the new binary first. Done for this farm for schema 7 ([yaks-37da](/yaks/yaks/37/yaks-37da.md)), 9 and 11 (below).

1. **Install the new build everywhere first.** An older binary refuses a newer farm, and the new one refuses an older farm. From the code checkout: `cargo install --path .`.
2. **Rehearse on a clone, never a copy.** A copied farm worktree carries a `.git` file pointing back at the real repository, so git commands in the copy act on the real farm. Clone the branch instead:

   ```sh
   git clone -q -b yaks "$(git rev-parse --git-common-dir)" /tmp/farm-rehearsal
   export YAKS_DIR=/tmp/farm-rehearsal XDG_CACHE_HOME=/tmp/farm-rehearsal-cache   # the clone's root, never its .yaks stub
   yaks list --sort modified --all > /tmp/before.txt
   yaks migrate --dry-run && yaks migrate
   git -C /tmp/farm-rehearsal log --oneline -4
   yaks doctor; yaks list --sort modified --all | diff /tmp/before.txt - && echo same order
   ```

   Rehearse with a bare clone as the clone's `origin` (`git clone --bare` of the branch, then `git remote set-url origin <it>`), so a stray `yaks sync` can never reach the real remote.

3. **Migrate for real:** `yaks migrate --dry-run`, then `yaks migrate`. With per-change commits it commits itself; `yaks commit` says nothing is left.
4. **Check:** `cat "$(yaks path)/schema"`, `yaks doctor`, `yaks check`.
5. **Publish** with `yaks sync` when everyone who writes the farm has the new binary.

**Schema 9** (done for this farm in the [layout yak](/yaks/yaks/11/yaks-1151.md); rehearsed on clones of five farms first) is different in kind: it moves the farm from `.yaks/` to the root of its branch, so it is **two commits of its own** (the move, with no content change, then the rewrite of links, notes and source names) and refuses with uncommitted changes, a merge in progress or a branch behind its upstream. Do, in order: every machine that writes the farm syncs; `yaks commit`; every machine has the new binary; `yaks migrate --dry-run` and read its numbers against the rehearsal; `yaks migrate`; `yaks check` (a `stray-layout` finding is a commit that arrived under `.yaks/` late: `git mv` it); `yaks sync`; every machine fast-forwards and restarts `yaks tui`. The stub `.yaks/schema` keeps an older yaks saying "upgrade" until you delete it.

**Schema 11** ([yaks-48b6](/yaks/yaks/48/yaks-48b6.md), done for this farm on 2026-12-01) shards the yak files and turns every mention into a link. Like schema 9 it refuses with uncommitted changes, a merge in progress or a branch behind its upstream, and makes its own commits, up to three, each marked `Mechanical: migrate` so `--sort modified` and the TUI's All keep their order:

- **the move:** every yak file and attachment directory to `<herd>/yaks/<s1>/<id>.md` (`<s1>` is the id's first two characters), all 100% renames;
- **the links:** yak links rewritten to the new paths, and every bare `yaks-1a2b` in prose made a link;
- **the fields:** `sources:`, `part_of:` and `superseded_by:` stored as `/sources/<id>.md` links, every `updated:` removed (the modified time is git's), frontmatter through the one writer.

The order is schema 9's: everyone syncs and has the new binary; rehearse on a clone (`list --sort modified --all` identical before and after, doctor's findings unchanged, a second `yaks migrate` says "nothing to migrate"); `yaks migrate --dry-run` against the rehearsal's numbers; `yaks migrate`; `yaks doctor`; `yaks sync`; every machine fast-forwards and restarts `yaks tui` (a running TUI with interval sync is an old binary still writing schema 10: stop it first). An older yaks then refuses the farm and says to upgrade. This farm moved 869 yak files and 191 attachment directories, rewrote 959 links and linked 3,758 mentions in 682 files, converted 50 source entries and dropped 869 `updated:` lines, in 4 seconds.

For schema 7 the migration renamed `labels:` to `tags:` in 562 yaks and added a blank line after 206 comment headers; doctor's one finding afterwards (a never-committed screenshot in [yaks-8222](/yaks/yaks/82/yaks-8222.md)) predates it.
