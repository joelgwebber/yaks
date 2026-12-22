---
id: yaks-9cbd
title: 'yaks farms: list this machine''s farms, or resolve given directories, with inbox counts'
status: shorn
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

#### 2026-12-22T00:52:31Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `farms-1` (claude-sonnet-5-5), base `22c4d627`.

Scope: `yaks farms` and the library under it, as the description says, except the cross-farm inbox, now [yaks-01ba](/yaks/yaks/01/yaks-01ba.md).

- A library module (new, e.g. `src/farms.rs`, in `tests/architecture.rs`'s `LAYERS`): list the farm worktrees under the farms base (`store::farm_home_with`), skipping dead ones without error; resolve named directories through normal discovery and dedupe. Each farm: its path, the code checkout it serves (the farm worktree's main worktree / `git-common-dir`), its name, its origin URL, its herds (`config.yaml`), the inbox counts (awaiting a human, an agent).
- Lookups the cross-farm link work needs ([yaks-38ed](/yaks/yaks/38/yaks-38ed.md), [yaks-ad4c](/yaks/yaks/ad/yaks-ad4c.md)): by repo URL (normalised, so `https://github.com/o/r`, `https://github.com/o/r.git` and `git@github.com:o/r.git` match) and by herd. Pure reads; fast enough to call when the TUI opens a link (measure on Joel's ~190 entries).
- `yaks farms [<dir>...] [--json]`: one row per farm (name, herds, inbox counts, farm path, checkout); in the `Farm` group of `yaks --help` (`src/help.rs`).
- Docs and help in the same change: clap help, `docs/cli.md`.

Out of scope: the cross-farm inbox ([yaks-01ba](/yaks/yaks/01/yaks-01ba.md)), local following and completion (later workers), deleting dead farms ([yaks-257f](/yaks/yaks/25/yaks-257f.md)), Rex.

Evidence: tests (live and dead worktrees, a named directory that is not a farm, URL normalisation, herd lookup); `yaks farms` on this machine pasted (it is read-only), with the time it took. Gate `cargo test -p yaks`, fmt, clippy git lint. Judge: the yakherd.

#### 2026-12-22T00:52:52Z

*farms-1*

Started (worker `farms-1`).

- start: Tue Dec 22 00:52:49 UTC 2026
- yak path: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/9c/yaks-9cbd.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/bk8cmgms4etk/yaks

#### 2026-12-22T00:55:30Z

*farms-1*

Design (before code), from reading the tree:

- New module `src/farms.rs` in `LAYERS` L5. It lists the farms base with `entries::list` (the one directory lister, so no new `read_dir` and no `READ_DIRS` bump), and takes the base path from a new `discovery::farms_base_with`, which `farm_home_with` now also uses.
- A farm is live when its dir holds a farm root (`discovery::farm_root_in`) and git still finds its repository (`gitrepo::host`). A dead worktree (host repo deleted) is skipped, never an error.
- `FarmInfo`: farm root, checkout (`gitrepo::host_checkout`, none for a bare host), name, raw origin URL, herds (`Config::known_herds`). The inbox counts are a separate method, so the lookups stay cheap: they never load a farm's yaks.
- Lookups are methods on the `Farms` listing a caller holds (no cache, no static): `by_repo_url` (compares `hosting::normalize_remote_url` of both sides) and `by_herd`. Both return every match, in listing order.
- `yaks farms [<dir>...] [--json]` is handled before a farm opens, next to `render`, so it never touches the skills auto-sync.

#### 2026-12-22T01:05:07Z

*farms-1*

Milestone: library, command, tests and docs are written; running the gate next.

- `src/farms.rs`: `Farms::{on_machine, under, of_dirs, by_repo_url, by_herd}`, `FarmInfo`, `Inbox`; `yaks farms [<dir>...] [--json]`.
- Measured on this machine (193 farm directories, 15 live): `yaks farms` with inboxes takes about 0.55 s. The first version took about 4 s, because it ran git once per dead directory (about 11 ms each). Dead worktrees are now told apart with no process (`git::git_dir_exists`: the `.git` file's `gitdir:` target is gone), and the live farms are read in parallel threads.

Decision: dead worktrees are dropped by a file test in `src/git/` (`git_dir_exists`), not by asking git. Rejected: `git rev-parse` per directory (about 2 s over 190 directories, too slow for a TUI link click); adding a `.git` literal to `gitrepo.rs` or `discovery.rs` (the ratchet says the owner of `.git` is `src/git/`). `skills.rs` keeps its own near-identical `git_dir`: it is a vocabulary module and may not name `git`.

Decision: the directory listing goes through `entries::list` (the one directory lister), so `READ_DIRS` is unchanged. Rejected: a new `read_dir` in `discovery.rs`.

Decision: the lookups return `Vec<&FarmInfo>` and the inbox counts are a separate method on `FarmInfo`. Rejected: one `Option` result (a herd such as the default `yak` is in many farms, and the caller must see that), and counts in the listing (they load every yak of every farm).

Decision: `$YAKS_DIR` does not apply to named directories. Rejected: honouring it, which would collapse every directory into one farm.

Decision: `farms --json` is a contract shape and `CONTRACT` goes 4 to 5, since Rex and the TUI will script it. Rejected: leaving it "diagnostic", which tells a harness not to build on it.

[farms](yaks-9cbd/farms.out)

#### 2026-12-22T01:16:24Z

*farms-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-22T01:16:32Z

*farms-1*

Evidence, all green:

- Gate: `cargo test -p yaks` EXIT 0 (2032 passed, 0 failed); `cargo fmt --check` clean; `cargo clippy --bin yaks --locked -- -A clippy::all -D clippy::disallowed_methods` clean.
- `yaks verify yaks-9cbd`: PASS (exit 0).
- New tests: 7 unit tests in `src/farms.rs` (live and dead worktrees, a directory that is not a farm, an empty and a missing base, URL spellings, herd lookup, inbox counts and an unreadable farm, named directories deduped, a pure-read check that compares the file trees before and after); 3 CLI tests in `tests/farms.rs`; `farms_shape` in `tests/json_contract.rs`; `tests/architecture.rs` has `farms` in `LAYERS`.
- `yaks farms` on this machine (read-only) is attached as `farms.out`: 15 live farms of 193 directories, about 0.55 to 0.8 s with the inbox counts (4 s before dead worktrees were skipped without git, and the live ones read in parallel).
- Docs in the same change: clap help, `docs/cli.md` (command table, a `farms` section, the JSON contract table, contract 5), `src/help.rs` (Farm group).

#### 2026-12-22T01:16:33Z

*farms-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAMS5dJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-22T01:16:33Z

*farms-1 · kind: change*

Add `yaks farms [<dir>...] [--json]`: list this machine's farms, or the farms of directories you name, with their herds and inbox counts; JSON contract 5.

#### 2026-12-22T01:27:29Z

*herd-links · kind: landed · commit: 3602750aa8fcf9dd3067ed0dd523ee6f3f093aac · source: 978181f05dc4db1c3e64e4ea934af69ac687ec10 · branch: main*

landed: [3602750a](https://github.com/joelgwebber/yaks/commit/3602750aa8fcf9dd3067ed0dd523ee6f3f093aac) yaks-9cbd: yaks farms: list this machine's farms or resolve named directories, with inbox counts

#### 2026-12-22T17:15:12Z

*herd-links · kind: change · section: added*

Add `yaks farms [<dir>...] [--json]`: list this machine's farms, or the farms of directories you name, with their herds and inbox counts
