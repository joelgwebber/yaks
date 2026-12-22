---
id: yaks-9cbd
title: 'yaks farms: list this machine''s farms, or resolve given directories, with inbox counts'
status: shaving
type: feature
priority: 3
created: '2026-12-06T03:35:45Z'
tags:
- cli
verify: cargo test -p yaks
---

A building block for anything that works across farms: a cross-farm inbox, a "which project" picker, the weekly feedback collection. Agreed with Joel on 2026-12-05 while discussing Rex command-palette actions ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md)); it needs no Rex.

## Two sources of farms

- **This machine's farms:** every farm checked out under the farms base (`store::farm_home_with`: `$XDG_DATA_HOME/yaks/farms`, else `~/.local/share/yaks/farms`). That is every farm ever used here, so it's a long list.
- **Directories you name:** `yaks farms <dir>...` resolves each through normal discovery (as `yaks -C <dir> path` does) and dedupes. This is how a Rex action passes in the cwds of open tabs, which answer "what am I working on now". Tested by hand on 2026-12-05: Joel's seven open `yaks tui` panes resolved to seven farms, and a non-farm directory resolved to none.

## Output

One row per farm: the farm path, the code checkout it serves (for `-C`), its name, the inbox counts (awaiting a human, awaiting an agent), and `--json`. Skip and don't error on dead farm worktrees: 172 of the 189 entries on Joel's machine are dead ([yaks-257f](/yaks/yaks/25/yaks-257f.md)).

## Cross-farm inbox

Either `yaks inbox --farm <dir>...` / `--all-farms`, or `yaks farms --inbox` printing the rows themselves; settle in the design pass. Rows carry their farm so a caller can open one with `yaks -C <checkout> tui --yak <id>` ([yaks-c701](/yaks/yaks/c7/yaks-c701.md)).

## Other users

[yaks-feaf](/yaks/yaks/fe/yaks-feaf.md) (collect feedback from other farms) finds farms with `ls ~/.local/share/yaks/farms/*/...` today; it could use this instead.

#### 2026-12-22T00:52:30Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
