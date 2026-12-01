---
id: yaks-e3b1
title: The --json shapes as a stated contract for harnesses
status: shorn
type: idea
priority: 3
created: '2026-11-07T16:57:33Z'
updated: '2026-11-30T18:08:21Z'
parent: yaks-da00
depends_on:
- yaks-671c
- yaks-f30c
tags:
- cli
---

Two harnesses now build on yaks's `--json` output: Haks ([the Haks dok](/doks/research/haks-orchestration-layer.md), which pins yaks `main` daily) and Hearth (hearth-1ed0 in the Hearth farm, which will call `tick --json`, `inbox --json`, `dok show --json`, `find --json`, `list --json`). A changed shape breaks them silently.

Proposal:

- Say in `docs/cli.md` which `--json` shapes are a contract (fields only added, never renamed or removed without a release note) and which are diagnostic.
- Add a top-level `yaks --version --json` (or `yaks api`) reporting the version and a contract number a harness can check at start.
- A test per contract shape that fails when a field disappears.

Open question carried from the Haks dok: is this worth doing before a second outside consumer exists? Hearth makes two.

#### 2026-11-30T17:09:05Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T17:09:05Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `json-1` (claude-sonnet-5-5), base `d64fb598` (both CLI slices and v0.0.42 merged).

Scope: answer 6 on [yaks-da00](/yaks/yaks/da/yaks-da00.md) (one JSON shape per document kind, written down as a contract) plus this yak's own proposal.

- **One document shape.** Every command that prints a document as JSON (`show`, `list`, `search`, `dok list`, `dok query`, `session list`, `source list`, `find` hits, `refs` rows, `attachment list`, `create`, `tick`, `inbox`) uses one shape for a document of a given kind: common keys for every kind (`kind` singular: `yak`, `dok`, `session`, `source`, `release`; `path` farm-relative; `title`; `tags`; `modified`; `fields` parsed), plus the kind's own keys (a yak's `id`, `status`, `priority`, `parent`, `depends_on`, `needs`, notes; a source's provenance; a dok's `hash` where the command reads the file). Keep the old keys a harness may read as additional keys for one release where they differ (`source list`'s `dir`, `find`'s plural `kind`: add the singular and note the old), and say so in `docs/cli.md`.
- **Contract in docs:** a `docs/cli.md` section listing the contract shapes (fields are only added, never renamed or removed without a release note) and which outputs are diagnostic.
- **`yaks --version --json`** (or `yaks api --json`, pick one, `Decision:` note): version and a contract number.
- **Tests:** one per contract shape, asserting the required keys, so a removed field fails.
- Writers that gained global `--json` acceptance but have no JSON form keep refusing; don't add JSON to every writer here, only where a document shape is the natural output (`update`, `mv` printing the changed documents is welcome if small, otherwise list it as a follow-up).

Out of scope: the TUI, the docs reorganization ([yaks-dd67](/yaks/yaks/dd/yaks-dd67.md)). Evidence: the contract tests; a before/after of `show --json` on a yak and a dok and `source list --json` on a scratch farm (attach). Docs, skills (`--json` mentions), clap help. Gate, fmt. Judge: the yakherd.

#### 2026-11-30T17:09:25Z

*json-1*

Start: 2026-11-30T17:09:21Z (`date -u`).

- `yaks path yaks-e3b1`: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-e3b1.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/vcw2q40rwhdy/yaks
- base: d64fb598

#### 2026-11-30T17:34:24Z

*json-1*

Decision: the version-and-contract output is a command, `yaks api [--json]` (`{"version", "contract"}`), not `yaks --version --json`.

- Rejected `--version --json`: clap's `--version` exits inside the parser, so it would need a custom flag and a special case before parsing; a command gets `--help`, the grouped help, docs parity and the no-farm path for free, and can grow.
- `contract` is one integer, bumped whenever a contract shape changes (an added key too), so a harness checks `contract >= N` at start; a removal or rename also needs a release note.

Decision: `kind` always means the document's kind (`yak`, `dok`, `session`, `source`, `release`), so two existing `kind` keys change value (release-noted, old value kept under a new key where the command can):

- `find` hits: `kind` was the plural `--kind` value; now singular, old value in `found_in` for one release.
- `refs --incoming` yak entries: `kind` was the relation (`child`/`depends`/`mention`); now `yak`, the relation is `via` (no old copy: the key cannot hold both).
- A dok row of `list --kind dok` that is a release dok now says `release` (was `dok`).

Decision: `path` is always farm-relative; where a command knew an absolute file, it moves to `file` (`create`, `attachment list`). Rejected keeping the absolute path in `path` for `create`: one meaning per key is the point.

Decision: attachments are files, not documents: rows are `{kind: "attachment", name, path, file, owner}`. Hit rows (`find`) and link rows carry only the identity keys `kind`, `path`, `title` (a yak hit also `id`), not `tags`/`fields`: a hit is a line, not the document.

Decision: yak `extra` stays one release beside the new `fields` (the whole frontmatter parsed, as for every other kind). `description` keeps two meanings (a yak's body, a dok's description line): documented, listed as a follow-up.

[before-after](yaks-e3b1/before-after.md "show --json (yak, dok), source list --json, find --json: before (base d64fb598) and after, on a scratch farm")

#### 2026-11-30T18:02:04Z

*json-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-11-30T18:02:19Z

*json-1*

Summary: every command that prints a document as JSON now prints one shape per kind, built in `src/json.rs` (`task_value`, `dok_value_hashed`, `source_value`), and `yaks api [--json]` reports `{version, contract}`.

- Common keys on every document: `kind` (singular, from `kinds.rs`), farm-relative `path`, `title`, `tags`, `fields` (parsed), plus `modified` wherever the command reads the farm's times (now also `show`, `next`, `tangled`, `inbox`, `tick`, `dok list`, `session list`, `source list`).
- Old keys kept one release: yak `extra`, source `dir`, `find`'s `found_in` (the old plural `kind`).
- Changed without a copy (documented in `docs/cli.md`, "JSON contract"): `refs --incoming` yak rows `kind` is now `yak` and the relation is `via`; `create` and `attachment list` put the absolute path in `file`, `path` is farm-relative.
- Not done, follow-ups: `update`/`mv` printing the changed documents; `refs <dok>` (outgoing) has no JSON form; `description` still means a yak's body and a dok's index line; `session touched`, `tags`, `log` rows are diagnostic, not yet on the shape.
- Tests: `tests/json_contract.rs` (10, one per shape: yak, inbox/tick, dok, release, session, source, find hit, refs incoming, attachment, api). Mutation check: dropping `tags` from the dok shape fails 4 of them. Existing goldens (`cli__{list,next,tangled,show,refs_incoming}_json`) and `tests/find.rs` updated to the new keys.
- Docs/help parity: `docs/cli.md` (new "JSON contract" section, the show/refs/find/source/attachment/inbox text, an `api` row), `README.md`, `.agents/skills/yaks/SKILL.md`, clap help for `--json`, `show`, `find`, `api`; `api` is in the `Farm` help group.
- Evidence: before/after of `show --json` (yak, dok), `source list --json`, `find --json` attached (`before-after.md`); `yaks verify` PASS; `cargo fmt --check` clean.

#### 2026-11-30T18:02:19Z

*json-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIkPppIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T18:02:19Z

*json-1 · kind: change*

Every --json document now has one shape per kind (kind, path, title, tags, fields, plus the kind's own keys), written down as a contract in docs/cli.md, with a contract number from the new `yaks api --json`; find's kind is now the document's (old value in found_in), refs --incoming's relation moved to via, and create and attachment list put the absolute path in file.

#### 2026-11-30T18:02:53Z

*herd-unify · kind: landed · commit: c5386d845f95b8aeb98f6f9b7dda68011c79ce3f · source: cb8156c8e6bd9b3afdc40318aa93ceaff8a11a07 · branch: main*

landed: [c5386d84](https://github.com/joelgwebber/yaks/commit/c5386d845f95b8aeb98f6f9b7dda68011c79ce3f) [yaks-e3b1](/yaks/yaks/e3/yaks-e3b1.md): one --json shape per document kind, the JSON contract in docs/cli.md, yaks api

#### 2026-11-30T18:08:21Z

*herd-unify*

Landed as `c5386d84` (herd-unify). Coordinator check with its own build: gate 1782 passed / 0 failed, fmt clean; on a real-farm clone `api --json` gives version and contract 1, and `show` (yak and dok), `dok list`, `session list`, `source list` all carry kind, path, title, tags, modified, fields; `find` hits kind, path, title, id plus the old `found_in`. Follow-ups listed by json-1 (update/mv JSON, outgoing `refs <dok> --json`, the two meanings of `description`) go to [yaks-dd67](/yaks/yaks/dd/yaks-dd67.md)'s review or later. Installed.
