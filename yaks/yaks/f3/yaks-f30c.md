---
id: yaks-f30c
title: 'CLI slice B: verbs take any address; attachment list/rename/promote for every kind'
status: shorn
type: feature
priority: 2
created: '2026-11-30T14:37:13Z'
updated: '2026-11-30T16:55:33Z'
parent: yaks-da00
tags:
- cli
---

Slice B of [yaks-da00](/yaks/yaks/da/yaks-da00.md): answers 2 and 7 on [yaks-da00](/yaks/yaks/da/yaks-da00.md) (read the ask and the answer there).

- **Verbs take any address:** `show`, `update`, `mv`, `refs`, `path`, `attach` accept a yak id or a farm path (`doks/x.md`, `/doks/x.md`, `sessions/…`, `sources/<id>`); one resolver for the argument (reuse `locate`/`links`). `update <path>` does what `dok set` does (`--set`/`--unset`, body replace, `--old`/`--new`, `--if-hash`) and refuses yak-only flags on a document with a clear message (and the reverse). `show <path>` prints what `dok show` prints (with `--json`). `mv <yak-id> <new-id>` does what `rename` does; `rename` stays as an alias. `dok show` / `dok set` stay as aliases for a release. `create`, `dok new`, `source add`, `session note` unchanged.
- **Attachments as one group:** `yaks attachment list|rename|promote <owner> ...` for any owner kind (yak, dok, session, source where the kind allows: use `src/kinds.rs` capabilities), sharing the existing `store_attachments`/`relocate` code. `rename-attachment` and `promote` stay as aliases; `session promote` is unaffected (now unambiguous). `attachment list` on a dok lists `doks/x/` (today it says "no attachments").

You own: command dispatch and handlers in `src/main.rs` for `Show`, `Update`, `Mv`, `Rename`, `Refs`, `Path`, `Attach`, `Attachment`, `RenameAttachment`, `Promote`, the `dok show`/`dok set` routing, the new `Attachment` subcommand enum, and the farm methods they call. Not yours: flag names, help groups, global flags (worker `flags-1`, slice A). Where you both touch one variant, you change the handler and what it accepts; they change attributes.

Evidence: integration tests per verb × kind (yak id and each document kind), the refusals, aliases still working; a scratch-farm transcript of `show`/`update`/`mv`/`attachment list` on a dok. Docs and help in the same change (`docs/cli.md`, `README.md`, the `yaks` and `yaks-research` skills where they say `dok set`/`dok show`/`rename-attachment`/`promote`; prefer the new forms in skills). Gate, fmt.

#### 2026-11-30T14:37:16Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T14:37:16Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `addr-1` (claude-opus-5-5), base `ee96dfa0`. Scope: the description. Judge: the yakherd.

#### 2026-11-30T14:37:44Z

*addr-1*

Start (worker `addr-1`).

- `date -u`: Mon Nov 30 14:37:37 UTC 2026
- `yaks path yaks-f30c`: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-f30c.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/hpxsga3mpg6n/yaks`, base `ee96dfa0`

#### 2026-11-30T15:07:11Z

*addr-1*

Plan (after reading `main.rs` dispatch, `farm.rs` attach/rename/promote, `relocate.rs`, `kinds.rs`):

- One resolver, new `src/address.rs`: `Address::{Yak(id), Doc{rel, kind}}` from an argument. A slash-free argument is a yak id; a farm path goes through `locate::farm_file_in` (so `sources/<id>` without slug/`.md` works) and `kinds::of_path`; `<herd>/yaks/<id>.md` is the yak; an absolute filesystem path inside the farm is made farm-relative. Anything else is refused with the forms it takes.
- `show`/`update`/`mv`/`refs`/`path`/`attach` dispatch on it. `dok show`/`dok set` keep their clap structs (so `--body` keeps working) and call the same handlers.
- `rename` becomes a clap alias of `mv`; `rename-attachment` and `promote` stay as hidden top-level commands calling the `attachment` handlers.
- `attachment list|rename|promote <owner>`; the old `attachment <id> [<file>]` keeps working (`args_conflicts_with_subcommands`).
- New `Cap::Attachments` in `src/kinds.rs` (yak, dok, session, release); a source's sibling directory is its original/tree, so it is listable but not attach/rename/promote.
- Doc attachment rename: a new `relocate::Move::DocAttachment` (path move + the link-text-follows-stem rule, which becomes one rule keyed on farm paths for both yak and doc attachments).

#### 2026-11-30T15:17:53Z

*addr-1*

Decision: which kinds each verb writes. `show`, `refs`, `path` read every kind (yak, dok, session, source, release). `update <path>` and `mv <path>` write doks and release doks only, as `dok set` and `mv` did; a session note or source is refused with the command that does write it (`source set`, `session promote`, or a hand edit), since yaks writes their frontmatter (the rule `bulk --kind` already states). Rejected: letting `update` write a session or source's frontmatter (it would let a hand-off stamp like `promoted:` or a source's `sha256:` be edited through a generic verb).

#### 2026-11-30T15:17:53Z

*addr-1*

Decision: on a document, `update` takes `--set`/`--unset`, `--description`/`--description-file` (the body, as `dok set --body`), `--old`/`--new` (and `-file`), `--if-hash`, and also `--title`, `--type`, `--add-tag`, `--remove-tag` as sugar for those fields (as `bulk --kind dok` already does). It refuses the yak-only flags (`--priority`, `--source`, `--pr`, `--remove-pr`, `--verify`, `--due`, `--every`, `--wake`, `--note`, `--note-file`, `--meta`, `--commit`) naming them; on a yak it refuses `--old`/`--new`/`--if-hash`. Rejected: refusing title/type/tags on a document too (they are a dok's own fields, and refusing them would make agents fall back to `--set title=`).

#### 2026-11-30T15:24:15Z

*addr-1*

Checkpoint: the resolver (`src/address.rs`), `Cap::Attachments`, `relocate::Move::DocAttachment`, `Farm::{rename_attachment_of, promote_of, document_hashed, attachments_of}` and the dispatch for show/update/mv/refs/path/attach/attachment are in and build. In a scratch farm I ran show/update/attach/attachment list/rename/promote/mv/refs/path on a dok, and the refusals on a source and with cross-kind flags; output was as designed. Next: integration tests, the existing test suite, then docs and skills.

#### 2026-11-30T15:47:44Z

*addr-1*

Checkpoint: `tests/addresses.rs` added (5 tests: read verbs × every kind, update on a dok = dok set, cross-kind refusals, mv dok/yak + `rename` alias, attachments on dok and session note + source refusals + old spellings). Full `cargo test -p yaks` green.

Found and fixed on the way: `refs <source> --incoming` missed a link written by the source's bare id (`/sources/<id>`); `Farm::links_to` now reads each link through `locate::farm_file_in`, and `index::lookup::links_to` looks up every form of a source's name.

Decision: a dok's attachment promotes to a source only (`--dok` is refused): attach refuses `.md` beside a document, so it never has a markdown attachment to turn into a dok. Rejected: allowing `--dok` for some future markdown case (no way to create one).

[scratch-farm-transcript](yaks-f30c/scratch-farm-transcript.md)

#### 2026-11-30T16:04:39Z

*addr-1*

Decision: the old spellings keep working but are hidden from `--help`: `dok show`, `dok set`, `rename-attachment`, `promote` (hidden commands) and `rename` (a clap alias of `mv`); `attachment <owner> [<file>]` still lists (`args_conflicts_with_subcommands`). Rejected: leaving them listed in help for the release (two spellings of each verb is the synonym sprawl [yaks-da00](/yaks/yaks/da/yaks-da00.md) is removing, and help would teach the old form); and removing them now (the ask approved aliases for a release). `dok show` on a non-dok path keeps its old refusal, so the old spelling does not widen.

#### 2026-11-30T16:11:28Z

*addr-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-11-30T16:11:46Z

*addr-1*

Summary (worker `addr-1`).

Shape of the change:

- One resolver, `src/address.rs`: an argument is a yak id (or a yak's own file), or a document's farm path read through `locate::farm_file_in` and `kinds::of_path` (a source by its bare id; an absolute path inside the farm). Every verb below goes through it.
- `show`, `refs`, `path` take every kind; `update <dok>` is `dok set` (plus `--title`, `--type`, tags as sugar; `--description` is the body) and refuses the yak-only flags, and the reverse; session notes and sources are refused. `mv <id> <new>` is `rename`; `mv` on a session or source is refused.
- `yaks attachment list|rename|promote <owner>` for yak, dok, session note, release dok, through a new `kinds::Cap::Attachments` (a source has none). A document's attachment rename is a new `relocate::Move::DocAttachment`; the rule that a link's text follows the renamed stem is now one rule keyed on farm paths, for both owner kinds. Promote of a document's attachment saves a source and rewrites links via `Move::Path`.
- Old spellings kept and hidden: `dok show`, `dok set`, `rename`, `rename-attachment`, `promote`, `attachment <owner> [<file>]`.
- Fixed on the way: `refs <source> --incoming` missed `/sources/<id>` links.
- Docs: `docs/cli.md` (an "any address" table under `show`, `update` on a dok, the `attachment` group replacing `rename-attachment`), `README.md`, skills `yaks`, `yaks-research`, `yaks-upkeep`, `.agents/skills/README.md`, clap help, and the in-app messages that named `dok set`/`dok show`.

Evidence:

- `tests/addresses.rs` (5 integration tests, every verb × kind, refusals, aliases), unit tests in `src/address.rs`.
- [scratch-farm transcript](yaks-f30c/scratch-farm-transcript.md): show/update/attach/attachment list/rename/promote/mv/refs/path on a dok, from my own build.
- `yaks verify yaks-f30c`: PASS (`cargo test -p yaks`, 1761 passed); `cargo fmt --check` clean.

#### 2026-11-30T16:11:47Z

*addr-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIg9gJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T16:11:47Z

*addr-1 · kind: change*

show, update, mv, refs, path and attach take any farm document's path as well as a yak id (update <dok> replaces dok set, mv <id> replaces rename), and yaks attachment list|rename|promote works on yaks, doks and session notes

#### 2026-11-30T16:12:31Z

*herd-unify · kind: landed · commit: 12917ed7784eacd552ae2824d46f81529255d9d7 · source: 54353d0210fa3511ee4640f5beaf51d01516d54d · branch: main*

landed: [12917ed7](https://github.com/joelgwebber/yaks/commit/12917ed7784eacd552ae2824d46f81529255d9d7) [yaks-f30c](/yaks/yaks/f3/yaks-f30c.md): verbs take any address; attachment list|rename|promote for every kind

#### 2026-11-30T16:20:07Z

*herd-unify*

Landed as `12917ed7` (herd-unify). Coordinator check with its own build: full gate 1761 passed / 0 failed, fmt clean. On a clone of the real farm: `show`/`update`/`path` on a dok path work (with and without a leading `/`), `update <dok> --priority` refuses with a clear list of what a document takes, `attachment list` on a yak and a dok, `mv yaks-7183 yaks-beef` and the hidden `rename` back keep doctor at its 3 pre-existing issues. Not installed until flags-1 lands on top.

#### 2026-11-30T16:55:33Z

*herd-unify*

Installed with slice A (`68e5b3fd`, herd-unify).
