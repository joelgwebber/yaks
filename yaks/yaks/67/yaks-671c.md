---
id: yaks-671c
title: 'CLI slice A: grouped help, global flags, shared flag sets, one body flag, --yes, --path'
status: shorn
type: feature
priority: 2
created: '2026-11-30T14:37:13Z'
updated: '2026-11-30T16:55:33Z'
parent: yaks-da00
tags:
- cli
---

Slice A of [yaks-da00](/yaks/yaks/da/yaks-da00.md): answers 1, 3, 4, 5, 6 on [yaks-da00](/yaks/yaks/da/yaks-da00.md) (read the ask and the answer there).

- **Grouped help:** a help template prints `yaks --help` in the five groups listed in the ask (Yaks, Find, Documents and links, Coordinate, Farm), hidden ones hidden (`merge-driver`, `render`, `scan-ids`, `regrow-due`); a test that every visible command appears in exactly one group, so a new command must pick one. Include the commands slice B adds (`attachment`) and `index`, `tags`.
- **Global flags in their own section:** `-C`, `--as` (accepted by every write, closes [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md); remove the per-command `as_actor` fields in favour of the global one), `--json` (accepted everywhere; a command with no JSON form yet errors clearly rather than ignoring it). Each command's own `--help` still lists every flag it takes, globals included, with a one-line description (Joel's condition).
- **Shared flag sets with headings:** filter flags (`FilterFlags`), output flags, write flags each declared once with `#[command(flatten)]` and a `help_heading`, so they read as one section on every command that takes them.
- **One body flag:** `--description` / `--description-file` everywhere a body is set; `--body` / `--body-file` (`dok new`, `dok set`, `session note`) and `--text` on `source set` stay as aliases. Mind `source add --text <file>` (it means "my conversion of the original"; leave its meaning, alias only where it is a body).
- **`--yes`:** writers that preview by default (`bulk`, `undo`) apply with `--yes`; `bulk --commit` stays a hidden alias for a release. `update --commit` keeps meaning a code sha.
- **`--path <prefix>`:** one shared filter (whole path segments, same as `path:` in queries) replacing `find --scope` and `dok query --prefix` (both stay as aliases).

You own: the `Cli` struct, flag definitions (`#[arg]`/`#[command]` attributes and doc comments) across `src/main.rs`'s `Command` enum and arg structs, `FilterFlags`, a new help module if you want one, `--yes`/`--path` plumbing. Not yours: command dispatch for addresses and the attachment group (worker `addr-1`, slice B). Where you both touch one variant (e.g. `Update`), you change attributes and flags; they change what the handler accepts.

Evidence: `yaks --help` output before and after (attach); `yaks <cmd> --help` for a writer showing the global section and its own flags; tests for the group coverage, `--as` on a write that lacked it, `--json` refusal, aliases still working (`bulk --commit`, `--body`, `--scope`, `--prefix`). Docs and help in the same change: `docs/cli.md`, `README.md`, the `yaks` skill's command table and flags, other skills that use a renamed flag. Gate, fmt.

#### 2026-11-30T14:37:15Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T14:37:16Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `flags-1` (claude-opus-5-5), base `ee96dfa0`. Scope: the description. Absorbs [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md) (`--as` on every write): shear it with yours. Judge: the yakherd.

#### 2026-11-30T14:37:42Z

*flags-1*

Started (worker `flags-1`).

- date: Mon Nov 30 14:37:33 UTC 2026
- yak file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-671c.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/ry7v3jxka84e/yaks`

#### 2026-11-30T15:24:25Z

*flags-1*

Plan (after reading `src/main.rs`, clap 4.6 internals):

- `--as`: one global arg (id `as_actor`) on `Cli`; main hands it to `actor::set_explicit`, so every `actor::resolve(None)` / `resolve_detail(None)` (handlers, autocommit trailers, TUI) sees it. Per-command `as_actor` fields go; `brief --as NAME` keeps its own required arg under the same id.
- `--json`: global on `Cli`. A command with a JSON form keeps its own `json` arg (same id, so clap shares the value both ways and keeps its shape description); main walks the built command to the leaf and refuses `--json` where the leaf has no own `json` arg.
- Grouped `yaks --help`: a help template built at runtime from a `GROUPS` table and each subcommand's `about`; test that every visible command is in exactly one group.
- Shared sets with `next_help_heading`: `FilterFlags`, `PathFlags` (`--path`, aliases `--scope`/`--prefix`), `BodyFlags` (`--description[-file]`, aliases `--body[-file]`, `--text` on `source set`), `NoteFlags`.
- `--yes` on `bulk` (hidden alias `--commit`).

[help-before](yaks-671c/help-before.txt)

[help-after](yaks-671c/help-after.txt)

[dok-new-help](yaks-671c/dok-new-help.txt)

[update-help](yaks-671c/update-help.txt)

#### 2026-11-30T16:33:11Z

*flags-1*

Decision: `--path` matches whole path segments everywhere, so `find --scope doks/topics/marsu` no longer matches `doks/topics/marsupials.md` (the old `--scope` was a raw string prefix once the value held a `/`). This follows the approved proposal 5 ("whole segments, same as `path:`"), and one rule (`query::under`) now backs the filter flags, `find` and `dok query`/`dok list`. The `tests/find.rs` assertion changed to match. Rejected: keeping raw-prefix behaviour for `find` only, which would leave two rules under one flag name.

#### 2026-11-30T16:33:11Z

*flags-1*

Decision: global `--as` works through a process-wide `actor::set_explicit` that `resolve_detail` consults, not by threading a value into each handler. That reaches every write (per-change commit trailers, `land`, `undo`, the TUI), including ones that never had a per-command field. `yaks commit` still stamps a trailer only on an explicit `--as` (`actor::explicit()`). `brief --as NAME` keeps its own required arg under the same clap id; for `brief`, main skips `set_explicit`. Rejected: an `--as` field on every variant (that is the per-command copy [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md) asked to remove).

#### 2026-11-30T16:33:12Z

*flags-1*

Decision: `--json` is global. A command with a JSON form keeps its own `json` arg (same clap id, so the value flows both ways and its own help line describes the shape). `parse_cli` walks to the leaf subcommand and refuses `--json` with exit 2 (clap ArgumentConflict) when the leaf has no own `json` arg, before any farm is opened. Rejected: silently ignoring it (the brief asks for a clear error), and per-command refusals in handlers (they would miss new commands).

#### 2026-11-30T16:33:12Z

*flags-1*

Decision: `scan-ids`, `render`, `regrow-due` are now `hide = true` (the ask's Hidden group), as are `rename`, `rename-attachment` and `promote`, per herd-unify's message that slice B made them aliases. They still run. `source add --text` keeps its meaning and name; only `source set --text` became `--description-file` (alias `--text`), and `source set` also gained an inline `--description`. `dok list [PREFIX]` stays positional but goes through the same `query::under` rule. `undo` already had `--yes`; it only got the Write heading.

#### 2026-11-30T16:37:11Z

*flags-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-11-30T16:37:26Z

*flags-1*

Summary (worker `flags-1`).

- **Grouped help:** the new `src/help.rs` prints `yaks --help` from a `GROUPS` table (Yaks, Find, Documents and links, Coordinate, Farm). The hidden commands are hidden. Tests check that every visible command is in exactly one group, that every flag of every command has a help line, and that a command's help shows `Options`, then `Write`/`Filter`/`Output`, then `Global options`.
- **Global flags:** `-C`, `--as`, `--json` on `Cli`. Every per-command `as_actor` field is gone (except `brief`'s worker name); `dok new`, `source add`, `create` and the rest now take `--as`, which closes [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md). `--json` is refused (exit 2) on a command with no JSON form.
- **Shared sets** with headings: `FilterFlags` (now with `--path`), `PathFlags`, `BodyFlags`, `NoteFlags`.
- **One body flag:** `--description[-file]` on `create`, `update`, `dok new`, `dok set`, `session note`, `source set`. Aliases: `--body`, `--body-file`, `source set --text`.
- **`bulk --yes`** (alias `--commit`); `undo --yes` was already there.
- **`--path`** with whole segments, one rule `query::under`: in the shared filter, `find` (alias `--scope`), `dok query` (alias `--prefix`).
- **Docs:** `docs/cli.md`, `README.md`, the `yaks`, `yaks-upkeep`, `yaks-research` and `yaks-coordinating` skills, `AGENTS.md` layout.

Evidence: help before/after and `dok new --help`/`update --help` attached; `tests/cli_flags.rs` (`--as` on `dok new`/`create`/`update`/`shave` before and after the command, `--json` refusal writing nothing, aliases `--body`, `--prefix`, `--scope`, `bulk --commit`, `--path` segments on yaks and doks); `cargo test -p yaks` PASS (verify note above); `cargo fmt --check` clean.

#### 2026-11-30T16:37:27Z

*flags-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIg805IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T16:37:27Z

*flags-1 · kind: change · section: none*

No user-facing change.

#### 2026-11-30T16:37:35Z

*flags-1 · kind: change · section: changed*

`yaks --help` groups commands by function; `--as` and `--json` are global (every write takes `--as`; `--json` is refused where a command has no JSON form); a body is `--description` everywhere (`--body` still works), `bulk` applies with `--yes`, and `--path <prefix>` filters by farm path (`find --scope`, `dok query --prefix` still work).

#### 2026-11-30T16:54:27Z

*herd-unify · kind: landed · commit: 68e5b3fd1c5bf8abaa16c4d541067edeb85df05e · source: 4b758c5bc6832f9711ca59974e4c65cf0487b1f3 · branch: main*

landed: [68e5b3fd](https://github.com/joelgwebber/yaks/commit/68e5b3fd1c5bf8abaa16c4d541067edeb85df05e) [yaks-671c](/yaks/yaks/67/yaks-671c.md): grouped yaks --help; global --as/--json; shared flag sets with headings; --description everywhere; bulk --yes; one --path filter (closes [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md))

[help](yaks-671c/help.txt "Yakherd check: yaks --help after both slices landed")

#### 2026-11-30T16:55:33Z

*herd-unify*

Landed as `68e5b3fd` (herd-unify) by cherry-pick over slice B (`12917ed7`). Resolved on landing: 15 conflict blocks in `src/main.rs`, `docs/cli.md` and the `yaks` skill, taking slice B's handlers and flags and slice A's flag names (`--description`, `--path`, `--yes`); removed the per-command `as_actor` that slice B still had on `update` and `attachment promote` (now the global `--as`); gave `attachment list --json` its help line and `Output` heading (the help test caught it).

Coordinator check with its own build: full gate 1769 passed / 0 failed, fmt clean. `yaks --help` in five groups with `attachment` under Documents and links (attached); `update --help` lists its own flags, the Write section and the global `--as`/`--json`; `--as` before or after `dok new` stamps the commit's `Yaks-Actor`; `mv --json` exits 2 writing nothing; `bulk --kind dok --path doks/topics` previews and applies with the hidden `--commit` alias; `find --scope` and `dok query --prefix` still work. Installed.
