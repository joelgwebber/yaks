---
id: yaks-082a
title: 'A document''s path without .md names it: doks, session notes and yak files, as source ids already do'
status: shorn
type: feature
priority: 2
created: '2026-12-21T18:09:39Z'
parent: yaks-c55a
tags:
- cli
- links
---

## Why

Joel typed `yaks attachment list family/doks/properties/400-summerhour` and was refused. He left the `.md` off on the same principle a yak uses: a yak is named `family-a9fd` (its file is `family/yaks/a9/family-a9fd.md`, its attachments in `family-a9fd/`). The extension-less path is also the dok's attachment directory, so it is the natural name of the thing that owns it. The address resolver is inconsistent today:

- a yak: its id, or its file with `.md` (`yaks/yaks/0a/yaks-0a0a.md`); the extension-less path `yaks/yaks/0a/yaks-0a0a` is refused;
- a source: its bare id, with or without `.md` ([`locate::farm_file_in`](code:src/address.rs#L10-L11));
- a dok or session note: only with `.md`.

## What to build

One rule in [`address::parse`](code:src/address.rs#L89-L121): a farm path without `.md` (and with or without a trailing `/`) names the document `<path>.md` when that file exists, for every kind: dok, release dok, session note, a yak's own file. Every verb that takes an address (`show`, `update`, `mv`, `refs`, `path`, `attach`, `attachment`, `peek`?) gets it at once because they share the resolver.

- Messages keep naming the canonical `.md` path (`label()`).
- When neither `<path>.md` nor a document exists, the error says so, and the help text lists the extension-less form.
- Decide and record: does `peek`/the link grammar take the same form, or only CLI arguments? (Lean: CLI arguments only; links keep `.md` so GitHub follows them.)

## Evidence

- `address::tests` cases for each kind, with and without `.md` and trailing `/`, plus a path that is a directory with no `.md` beside it (still refused).
- The hearth-webber command above, run against the real farm with the built binary.
- Docs and help: `<OWNER>` and the other address arguments' clap help, `docs/cli.md`'s "any address" table, the `yaks` skill if it states the forms.

#### 2026-12-21T18:10:03Z

*attach-lead · kind: move · from: hairy · to: shaving · thread: ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMMhRpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-21T18:10:04Z

*attach-lead*

Claim (yakherd attach-lead). Owner: worker `addr-1` (Sonnet).

- Scope: `address::parse` and its tests in `src/address.rs`; the help text of address arguments in `src/main.rs` (doc comments on `<OWNER>`/`<ID_OR_PATH>`-style args) except inside the `AttachmentAction::List` variant (worker `attlist-1` owns that variant); `docs/cli.md`'s "any address" table; the `yaks` skill line if it states the forms.
- Out of scope: `src/attachments.rs`, the attachment listing.
- Lean on the open point: CLI arguments only; links keep `.md`.
- Evidence: the tests in the description; the gate; judge: the yakherd at landing.

#### 2026-12-21T18:10:10Z

*attach-lead*

Owner renamed: worker `addrpath-1` (the name `addr-1` is taken in this farm).

#### 2026-12-21T18:10:58Z

*addrpath-1*

Start (worker addrpath-1).

- date -u: Mon Dec 21 18:10:58 UTC 2026
- yaks path yaks-082a: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/08/yaks-082a.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/56mgq15ns5vb/yaks`
- `yaks whoami --set` refused by the sandbox (git config write); using the YAKS_ACTOR prefix.

#### 2026-12-21T18:14:12Z

*addrpath-1*

Decision: CLI arguments only; links and `peek` keep the `.md` rule.

- Rejected: generalizing `locate::farm_file_in` (shared with the link grammar, `peek`, `doctor`, the TUI) so every link also reads without `.md`. A link without `.md` is not one a markdown host follows, and `doctor` would stop flagging it.
- `peek /doks/x` (no `.md`) already means the attachment directory `doks/x/`; it stays that, since a link without `.md` names the directory.
- The rule lives in `address::parse` (`with_extension`), on top of `locate::farm_file_in`, which still finds a source by its bare id.

#### 2026-12-21T18:14:13Z

*addrpath-1*

Decision: a path that is itself a file wins over `<path>.md`; a trailing `/` is dropped before resolving.

- `doks/x/` (the attachment directory) and `doks/x` both name `doks/x.md` when it exists.
- Rejected: refusing a trailing `/` (the shell completes directories with one, and the attachment directory is what a user sees beside the dok).
- Absolute paths follow the same rule, whether or not the attachment directory exists.
- A yak's attachment directory with no `.md` beside it (`yaks/yaks/1a/yaks-1a2b/` alone) is still refused.

#### 2026-12-21T18:20:56Z

*addrpath-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

[transcript-addrpath](yaks-082a/transcript-addrpath.txt)

#### 2026-12-21T18:21:10Z

*addrpath-1*

Summary: a farm path without `.md`, with or without a trailing `/`, now names `<path>.md` when that file exists, for every kind (dok, release dok, session note, a yak's own file, a source as before).

Shape of the fix:

- `address::parse` gains `with_extension`, one step before the existing yak-file / `locate::farm_file_in` / `kinds::of_path` chain; it also covers an absolute path of the farm whose attachment directory does or does not exist.
- A directory (or anything) with no `<path>.md` beside it is still refused; the refusal now says the `.md` may be left off.
- `address::tests`: `a_path_without_md_names_the_file_beside_it` (dok, herd dok, release dok, session note, source, yak file, each bare / trailing `/` / leading `/` / absolute) and `a_path_with_no_md_beside_it_is_refused`.
- Help text on the `Show`, `Path`, `Refs`, `Attach`, `Attachment` (old spelling), `Update`, `Mv` arguments and the `Rename`/`Promote` owners in `src/main.rs` (the `List` variant untouched); `docs/cli.md` "Any address"; the `yaks` skill's `show` row.

Evidence:

- Real case, attached transcript (hearth-webber, read-only): `path`, `show` and `attachment list` on `family/doks/properties/400-summerhour` resolve the dok (`attachment list` prints "no attachments", exit 1: that is the attachment-list yak's part).
- `cargo fmt --check` clean; clippy with `-D clippy::disallowed_methods` clean; the `verify` PASS note above.

#### 2026-12-21T18:21:15Z

*addrpath-1 · kind: move · from: shaving · to: shorn · thread: ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMM17JIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-21T18:21:15Z

*addrpath-1 · kind: change*

A document's path without `.md` names it (`yaks show doks/x`, `yaks attachment list family/doks/properties/400-summerhour`): doks, release doks, session notes and a yak's own file, as source ids already do; links keep `.md`

#### 2026-12-21T18:21:40Z

*attach-lead · kind: landed · commit: 40dcc9c46ee139f47794a9cd0b9a80449e169818 · source: 9c4f05f7bed8818a09263d17dceb896b6572bf0d · branch: main*

landed: [40dcc9c4](https://github.com/joelgwebber/yaks/commit/40dcc9c46ee139f47794a9cd0b9a80449e169818) yaks-082a: a farm path without .md names the document beside it (dok, session note, yak file)
