---
id: yaks-d0e8
title: 'yaks archive / unarchive: move doks and sources into .archive/, unlinking them from live documents'
status: shaving
type: feature
priority: 2
created: '2026-11-30T00:04:42Z'
updated: '2026-11-30T01:02:03Z'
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

Notes: overlaps the document-substrate work (yaks-8fb0) and schema 11's sources-as-links (yaks-48b6); keep it in its own module on top of `links::rewrite`, `doks::load/save` and `Farm::dok_move`'s pattern, touching `main.rs` only for the commands. Hearth then raises its yaks pin and lets the agent run `archive` only when a person asks.

#### 2026-11-30T00:10:10Z

*delta:Design archive approach for unindexed so · kind: move · from: hairy · to: shaving · thread: ksQQPxsvPiQYTLWoKRpVF-RxYpLOAIVBI5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

[archive-evidence](yaks-d0e8/archive-evidence.txt)
