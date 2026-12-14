---
type: topic
title: The farm as a knowledge store
description: What the farm holds (yaks, doks, sources, schemas, session notes), the rules that keep it coherent, and why
tags:
- doks
- design
stale_after: P6M
verified: 2026-12-14
---

# The farm as a knowledge store

A farm holds working knowledge next to the work: **yaks** (what to do), **doks** (what we know), **sources** (what we read), **schemas** (what shape typed facts take) and **session notes** (how the work went). It is all markdown with frontmatter on the farm branch, and every write is its own commit. Built under [yaks-44b3](/yaks/yaks/44/yaks-44b3.md) in November 2026 as a home for Hearth's knowledge procedures; this dok records the model and why it is shaped this way.

> [!NOTE]
> Refreshed 2026-11-10 ([yaks-464b](/yaks/yaks/46/yaks-464b.md)) and checked again 2026-12-14 ([yaks-83e6](/yaks/yaks/83/yaks-83e6.md)): the layout table, link grammar and upkeep paragraph had drifted and now point to their owners. The first version described *pages* under `wiki/`, written by `yaks page new` and shown in a Wiki tab, and sessions imported by `yaks import-hearth`. Pages became **doks** under `doks/` (`yaks dok`, the TUI's Doks tab); session notes are now written by `yaks session note` at the end of each session, and import-hearth was removed ([yaks-ff4c](/yaks/yaks/ff/yaks-ff4c.md)). Everything below describes the farm as it is now.

## The pieces

| Piece | What it is | Written by |
|---|---|---|
| Yaks | what to do: one file each, with its notes and attachments | `yaks create`, `update`, the state moves |
| Doks | what we know: markdown documents, with the attachments beside them | `yaks dok new`, `yaks update <path>`, `dok row`, the TUI's Doks tab, or any editor |
| Sources | what we read: a provenance-and-text file, with any original or tree beside it | `yaks source add`, `yaks promote` |
| Schemas | what shape typed facts take; `schemas/tags.md` holds the known tags | `yaks dok define`, or by hand |
| Session notes | how the work went | `yaks session note` (the `yaks-session` skill) |

Where each lives on disk is in [the CLI docs](code:docs/cli.md) and changes with the schema, so this dok does not copy it. Its own table did, and went stale after schemas 11 and 12.

Product documentation that ships with the code stays in `docs/` on `main` ([code:docs/README.md](code:docs/README.md)). The farm is the working knowledge behind it, so the farm's folder is `doks/`, never `docs/`.

## Rules that hold it together

- **Files are the truth.** Frontmatter round-trips byte for byte ([yaks-1f34](/yaks/yaks/1f/yaks-1f34.md)), so a hand edit, a harness and yaks can share a file.
- **One link grammar** for yaks (and one note of a yak), doks, attachments, sources, code and commits, written down once in the `yaks` skill ("Links") and [the CLI docs](code:docs/cli.md), and stored as paths a markdown host can follow. `@sha` pins any of them. `yaks peek` reads just what a link names, `yaks refs --incoming` lists what links a yak, and `yaks doctor` reports links that lead nowhere ([yaks-101d](/yaks/yaks/10/yaks-101d.md)).
- **Every write commits** with a `Yaks-Actor` trailer; hand edits are committed separately (`yaks commit --as`); `yaks undo --by <actor>` reverts a session ([yaks-a838](/yaks/yaks/a8/yaks-a838.md)).
- **Merges never break fields.** The merge driver merges frontmatter field by field and prose line by line. Where both sides changed the same lines, it keeps both between markers for a person or agent to settle; `yaks conflicts` lists them ([yaks-4c8c](/yaks/yaks/4c/yaks-4c8c.md)). Concurrent edits of one dok can also be hash-checked (`yaks update <path> --if-hash`).
- **Schemas advise, never refuse** ([yaks-8e75](/yaks/yaks/8e/yaks-8e75.md)).
- **No model inside yaks.** yaks fetches, converts and schedules nothing on its own: an agent harness owns channels, the model loop, the clock and trust policy, and drives yaks through `--json`. Judgement lives in skills (`yaks-research`, `yaks-upkeep`); what can be decided from the files is a command (`yaks check`, `session list --unreviewed`).

## Keeping it current

The upkeep loop is three skills. `yaks-session` writes a session note at the end of each session. `yaks-tick` runs a round when the person says "tick": it works the yaks that woke, reviews session notes and yak notes into doks, and tidies what `yaks check` finds. `yaks-upkeep` holds the review, reflection and tidy procedures. Reflection keeps [/doks/lessons.md](/doks/lessons.md), weekly for now (running it on signal is accepted, not built: [yaks-741f](/yaks/yaks/74/yaks-741f.md)). The three recurring yaks remain, as the floor for a farm no agent ticks. Not built yet: verifying flagged doks against the code (this dok's refresh is the first by-hand case, [yaks-83e6](/yaks/yaks/83/yaks-83e6.md)), consolidating doks to one home per concept, an always-loaded budget, and measuring the loop; the family is [yaks-5f7e](/yaks/yaks/5f/yaks-5f7e.md). Design: [/doks/design/session-reflection.md](/doks/design/session-reflection.md); evidence: [/doks/research/knowledge-management-patterns-and-measures.md](/doks/research/knowledge-management-patterns-and-measures.md).

## Weight

Every clone of a code repository fetches the farm branch too. `yaks weight` measures that, and `yaks lfs` stores binary originals in Git LFS (on for this farm since 2026-11-01). A farm heavy with sources belongs in its own repository (`yaks init --farm`). Measured on this farm before LFS: 5.5 MiB per clone, 6.6 MiB of it attachments. Per-change commits cost about 650 bytes each ([yaks-2b68](/yaks/yaks/2b/yaks-2b68.md)).

## Open questions

- [x] Range comparisons in `dok query --where` (dates, numbers): `~`, `<`, `>=`, `!` and missing, in [yaks-39f9](/yaks/yaks/39/yaks-39f9.md).
- [x] Fewer git calls per write ([yaks-7058](/yaks/yaks/70/yaks-7058.md)).
- [x] Which of Hearth's jobs (nightly check, session review, reflection) become yaks commands: `yaks check`, `yaks session`, and the `yaks-upkeep` skill ([yaks-1c89](/yaks/yaks/1c/yaks-1c89.md)).
- [x] A `yaks check` finding for doks whose cited code changed since the pin ([yaks-6cf2](/yaks/yaks/6c/yaks-6cf2.md)): shipped as `code-moved` and `code-gone`, and it has flagged this dok since `docs/README.md` changed. It follows cited paths only; drift in a claim with no citation (a layout table) is what the verify pass is for.

> [!NOTE]
> [The one document model](/doks/design/one-document-model.md) ([yaks-7e32](/yaks/yaks/7e/yaks-7e32.md), 2026-11-26, still open) shipped in part as schemas 11 and 12 ([v0.0.43](/doks/releases/v0.0.43.md)): every kind is built from one set of constructs, with schemas for every kind and a derived index. The rules here still hold.

#### 2026-12-14T01:15:29Z

*memory-1*

Verify pass, 2026-12-14 (memory-1, [yaks-83e6](/yaks/yaks/83/yaks-83e6.md)). Checked against the farm's layout, `yaks --help` and `yaks dok --help`, the `yaks` skill's Links section, `yaks conflicts --help`, git history of `.gitattributes`, and the v0.0.46 skills and yak states.

**Fixed:** the pieces table gave yak and source paths from before schemas 11 and 12 (yak files are sharded, sources sit under `sources/YYYY/MM/`) and named `dok set`, which is now `yaks update <path>`; it no longer copies paths and points at the CLI docs. The link-grammar bullet is now a pointer to the skill and docs. The "Keeping it current" paragraph described weekly recurring yaks only; it now names `yaks-session`, `yaks-tick` and `yaks-upkeep` and says what is not built. One open question ticked ([yaks-6cf2](/yaks/yaks/6c/yaks-6cf2.md) shipped). "LFS since the schema-7 migration" became "since 2026-11-01", the date git shows.

**Not re-checked:** the two measurements in "Weight" (5.5 MiB per clone, about 650 bytes per commit) are dated and were not re-measured.

One commit per edit; `yaks undo --by memory-1` reverses them.
