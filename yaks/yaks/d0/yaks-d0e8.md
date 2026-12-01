---
id: yaks-d0e8
title: 'yaks archive / unarchive: move doks and sources into .archive/, unlinking them from live documents'
status: shorn
type: feature
priority: 2
created: '2026-11-30T00:04:42Z'
updated: '2026-11-30T12:41:20Z'
tags:
- doks
- links
- cli
---

Take doks and sources out of the knowledge base without deleting them: `yaks archive <path>...` moves them under one `.archive/` directory at the farm root, mirroring their paths (`.archive/joel/doks/x.md`, `.archive/sources/<id>.md` plus its sibling directory). Asked for by Joel for the household farm (hearth-webber), where a lot of imported material should stay reachable by path but out of search and agent context.

Why a directory and not a dok type: yaks already skips dot paths everywhere it builds the knowledge base (`find`, `dok list`, `source list`, `check`'s citations), and `peek` and `doctor` still reach them. One rule covers doks and sources; a type would need every reader to honour it.

Behaviour:
- `yaks archive <dok|source>... [--dry-run]`: one commit for the whole batch. Each dok's attachment directory and each source's sibling directory move with it.
- Links among the archived set are rewritten to their new paths, so links inside a batch (and to things already in `.archive/`) keep working.
- Links from live documents (yaks, doks, sources, session notes, markdown attachments) to an archived item are removed, keeping the link text: `[text](/sources/x.md)` becomes `text`. Entries in link-typed frontmatter (`sources:`, `part_of:`, schema `link` fields) are dropped. Bare prose mentions of a path are listed in the output, not edited.
- Links from an archived file to live files are rewritten to the farm-root form so they still resolve from the deeper path.
- The archived file gets `archived: {at, by}` in its frontmatter.
- `yaks unarchive <path>...` moves items back. It doesn't restore removed links (it says so); `--dry-run` lists what moves.
- `yaks check` gets a finding for a live document linking into `.archive/`, so the rule holds after hand edits.
- Docs: the farm README and the yaks skill say `.archive/` is deliberate: outside the knowledge base, reachable by path.

Notes: overlaps the document-substrate work ([yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md)) and schema 11's sources-as-links ([yaks-48b6](/yaks/yaks/48/yaks-48b6.md)); keep it in its own module on top of `links::rewrite`, `doks::load/save` and `Farm::dok_move`'s pattern, touching `main.rs` only for the commands. Hearth then raises its yaks pin and lets the agent run `archive` only when a person asks.

#### 2026-11-30T00:10:10Z

*delta:Design archive approach for unindexed so · kind: move · from: hairy · to: shaving · thread: ksQQPxsvPiQYTLWoKRpVF-RxYpLOAIVBI5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

[archive-evidence](yaks-d0e8/archive-evidence.txt)

#### 2026-11-30T01:02:04Z

*delta:Design archive approach for unindexed so · kind: checkpoint · branch: yaks-d0e8-archive*

Decision (Joel): no `archived:` frontmatter stamp; other threads are reworking frontmatter, so keep this simple.

Built on branch yaks-d0e8-archive (910e8425, pushed), not landed:

- `src/archive.rs`, its own module on `links::parse`, pulldown-cmark and the store's writers; `main.rs` only gains the two commands, `farm.rs` two lock wrappers, `check.rs` the `archived-link` kind, `sources::resolve_dir` became pub(crate).
- One lock, so one per-change commit for a batch (git sees renames).
- Links: within the batch and to the archive follow; from live documents removed, text kept (pinned too); frontmatter entries dropped (`sources: []` when emptied); prose mentions listed; an archived dok's own relative links keep working.
- `unarchive` restores; a restored document's links into the archive are removed; removed links are not restored.

Evidence: `cargo test --release --no-fail-fast` (44 binaries, 0 failed, 3 new in tests/archive.rs), `cargo fmt --check`, clippy adds no warnings (147 before and after), the attached CLI run, and the TUI Doks view listing only live items. Docs: docs/cli.md (`archive` section, table row, `archived-link`), the yaks and yaks-research skills, the farm README text in migrate.rs.

Not done: a `.archive/` link written in a dok's frontmatter by hand isn't checked by `archived-link` (it reads markdown links only). Hearth side (pin, agent policy) waits for the landing.

#### 2026-11-30T12:26:49Z

*delta:Design archive approach for unindexed so · kind: move · from: shaving · to: shorn · thread: ksQQPxsvPiQYTLWoKRpVF-RxYpLOAIVBI5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T12:26:49Z

*delta:Design archive approach for unindexed so · kind: change*

`yaks archive <path>...` takes doks and sources out of search, listings and agent context by moving them under `.archive/` in one commit, keeping them readable by path; links among the archived items follow them and links to them from live documents are removed. `yaks unarchive` brings them back, and `yaks check` reports a live link into the archive (`archived-link`).

#### 2026-11-30T12:41:20Z

*delta:Design archive approach for unindexed so*

Landed on main (910e8425) and released as v0.0.42 (tag 95275d56; release workflow 46418937668 published @j15r/yaks 0.0.42). Installed with cargo install on the Mac and on the hearth box (~/.cargo/bin). Hearth pins 0.0.42 (hearth aaa055f), deployed; the household instance logs yaks 0.0.42 and doctor is clear on hearth-webber. Hearth's agent may run archive/unarchive only when a person asks, never from a turn that read outside content.
