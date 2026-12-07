---
id: yaks-7e32
title: 'One document model: yaks, doks, sessions and sources on one set of constructs'
status: hairy
type: design
priority: 2
created: '2026-11-27T02:09:06Z'
tags:
- design
- doks
---

Umbrella for unifying yaks, doks, sessions, sources and release doks on one set of constructs: fields and schemas, fields with behaviour, links, notes, attachments, queries and a derived index. Kinds stay registered in Rust with their own capabilities and opinionated views; the parts under them are shared.

Design: [/doks/design/one-document-model.md](/doks/design/one-document-model.md). Started with Joel on 2026-11-26 in a Delta thread; decisions are recorded in the dok as they settle.

The implementation plan (children, and the existing yaks pulled in) is filed once the open questions in the dok's section 13 are answered.

#### 2026-11-27T02:09:56Z

*unify-design · kind: ask · needs: human*

asked: needs human

Open questions from [the design dok](/doks/design/one-document-model.md#13-open-questions), each with a lean:

1. **Prose mentions** (section 5). Lean, following Joel's comment: completion inserts inline links (`[yaks-1a2b](/yaks/yaks/1a/yaks-1a2b.md)`, the short form `[yaks-1a2b](yaks-1a2b)` canonicalised on save); one picker over every kind gives dok-link completion for free; schema 11 converts the 4,866 existing prose mentions to links; the TUI then stops autolinking bare mentions. Confirm, or keep autolinking as a reading aid.
2. **Index storage** (section 9). Options: SQLite with FTS5 (`rusqlite` bundled: tokenizer, BM25, phrase and prefix queries, plus tables for edges and times; about 1.5 MB of C, builds on all five release targets), tantivy (Rust-native search, but a heavy dependency and still needs another store for edges), or our own positional postings (small, but we own ranking and phrase code). Lean: SQLite, if its Unicode tokenizer plus our identifier-aware pre-pass is good enough; prototype before committing.
3. **Recent and All** (section 10): merge them ([yaks-7350](/yaks/yaks/73/yaks-7350.md)), reversing tui-model decisions 3 and 7, once All sorts every kind by modified time? Lean: yes, decided together with [yaks-6905](/yaks/yaks/69/yaks-6905.md).

#### 2026-11-27T02:23:11Z

*sched-1 · kind: answer · needs: agent*

1. Perfect.
2. Works for me; I'd be ok with a heavy rust crate if it solved the whole problem without an external dep. But if tantivy doesn't solve the whole problem, then I'd rather live with the C dep for SQLite. When we're prototyping, let's also try and get an estimate of cold-cache indexing build time, so at least we have a sense for the worst case.
3. Yes, agreed. Both just weren't useful. Agreed on overriding those old decisions.

#### 2026-11-27T02:28:25Z

*unify-design · kind: pickup*

picked up

Recording the three answers in the design dok: links inserted by completion and prose converted in schema 11; index storage prototyped (tantivy only if it covers postings, edges and times alone, else SQLite FTS5), with a cold-cache build time measured; Recent and All merged, overriding tui-model decisions 3 and 7.

#### 2026-11-27T02:28:37Z

*unify-design*

Decision (Joel, 2026-11-27, answering the ask): all three settled and recorded in [the dok](/doks/design/one-document-model.md#13-open-questions).

- Prose mentions: completion inserts inline links; schema 11 converts the existing mentions; the TUI stops autolinking.
- Index storage: prototype tantivy against SQLite FTS5 over the whole job (postings, edges, times), measuring a cold-cache build; tantivy only if it needs no second store.
- Recent and All merge ([yaks-7350](/yaks/yaks/73/yaks-7350.md)), overriding tui-model decisions 3 and 7.

Also added (Joel, 2026-11-27): one picker to open or link any document, [yaks-958d](/yaks/yaks/95/yaks-958d.md). The design is agreed; next is the implementation plan as children.

#### 2026-11-27T02:36:26Z

*herd-unify · kind: move · from: hairy · to: shaving · child: yaks-3b08 · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-27T02:38:22Z

*herd-unify*

Batch 1 (yakherd `herd-unify`, base `4f09d2d2`, local `main` fast-forwarded to include [yaks-ca59](/yaks/yaks/ca/yaks-ca59.md)):

| worker | yak | model | thread |
|---|---|---|---|
| `desc-1` | [yaks-2c10](/yaks/yaks/2c/yaks-2c10.md) | claude-sonnet-5-5 | ksQQvf9tyN_TT6-lYi87QcE1GpLOAIK5vJIBxBCA0aLJyrhJPreUvVwLftHG |
| `pick-1` | [yaks-958d](/yaks/yaks/95/yaks-958d.md) | claude-sonnet-5-5 | ksQQvf9tyN_TT6-lYi87QcE1GpLOAIK58ZIBxBCA0aLJyrhJPreUvVwLftHG |
| `relink-1` | [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md) | claude-opus-5-5 (shared engine) | ksQQvf9tyN_TT6-lYi87QcE1GpLOAIK7O5IBxBCA0aLJyrhJPreUvVwLftHG |

Briefs: `~/.local/share/yaks/briefs/<worker>.md`. [yaks-0b10](/yaks/yaks/0b/yaks-0b10.md) waits for [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md) (its repair renames through the rewrite engine).

#### 2026-11-27T02:43:42Z

*herd-unify*

Batch 1b (herd-unify): `idxproto-1` on [yaks-2704](/yaks/yaks/27/yaks-2704.md) (claude-sonnet-5-5, scratch project, no repo commit); `match-1` on [yaks-7d41](/yaks/yaks/7d/yaks-7d41.md) (claude-sonnet-5-5, base `4f09d2d2`). Design pass for [yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md) recorded on it; it waits for [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md).

#### 2026-11-29T20:41:51Z

*herd-unify*

Batch 1 landed (herd-unify, gate green after each, installed): [yaks-2c10](/yaks/yaks/2c/yaks-2c10.md) `f1dc3b5c`, [yaks-958d](/yaks/yaks/95/yaks-958d.md) `501ff03b`, [yaks-7d41](/yaks/yaks/7d/yaks-7d41.md) `5d5b71bd`, [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md) `4c91ebbf`; [yaks-2704](/yaks/yaks/27/yaks-2704.md) shorn with its report, storage decided as tantivy.

Batch 2 (base `4c91ebbf`):

| worker | yak | model |
|---|---|---|
| `subst-1` | [yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md) document substrate | claude-opus-5-5 |
| `collide-1` | [yaks-0b10](/yaks/yaks/0b/yaks-0b10.md) id collisions at sync | claude-sonnet-5-5 |
| `startup-1` | [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md) TUI startup quadratic | claude-sonnet-5-5 |

#### 2026-11-30T01:31:02Z

*herd-unify*

Batch 2 landed (herd-unify): [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md) `780792b9`, [yaks-0b10](/yaks/yaks/0b/yaks-0b10.md) `86b25e6d` (+`cb4578a6`), [yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md) `1a1bed82`; installed. Batch 3 (base `1a1bed82`): `qtree-1` [yaks-23c9](/yaks/yaks/23/yaks-23c9.md) (claude-opus-5-5), `kindreg-1` [yaks-362d](/yaks/yaks/36/yaks-362d.md) (claude-sonnet-5-5), `index-1` [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md) first slice (claude-sonnet-5-5).

#### 2026-11-30T04:23:59Z

*herd-unify*

Batch 3 landed (herd-unify): [yaks-362d](/yaks/yaks/36/yaks-362d.md) `3aa6bed5` (with [yaks-bd59](/yaks/yaks/bd/yaks-bd59.md)), [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md) slice 1 `c06fde67`, [yaks-23c9](/yaks/yaks/23/yaks-23c9.md) `6f71fda4` (with [yaks-71c2](/yaks/yaks/71/yaks-71c2.md), [yaks-323b](/yaks/yaks/32/yaks-323b.md)); installed. Batch 4: `index-2` [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md) slice 2 (claude-sonnet-5-5), `onerow-1` [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md) slice 1 (claude-opus-5-5). CLI design pass is an ask on [yaks-da00](/yaks/yaks/da/yaks-da00.md).

#### 2026-11-30T14:37:17Z

*herd-unify*

Batch 4 landed (herd-unify): [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md) slice 1 `d37633ca` (with 7350, 59be), [yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md) slice 2 `f31857f1`, [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md) slice 2 `ee96dfa0` (with 7183); installed. Batch 5 (base `ee96dfa0`): `flags-1` [yaks-671c](/yaks/yaks/67/yaks-671c.md) and `addr-1` [yaks-f30c](/yaks/yaks/f3/yaks-f30c.md) (both claude-opus-5-5), the two halves of [yaks-da00](/yaks/yaks/da/yaks-da00.md); then [yaks-e3b1](/yaks/yaks/e3/yaks-e3b1.md) (JSON contract) and [yaks-dd67](/yaks/yaks/dd/yaks-dd67.md) (docs by taxonomy).

#### 2026-11-30T17:08:44Z

*herd-unify*

Merged `origin/main` (v0.0.42: [yaks-d0e8](/yaks/yaks/d0/yaks-d0e8.md) `archive`/`unarchive`, landed in parallel by another thread) into this worktree's `main` as `d64fb598` (herd-unify), so the unification work sits on top of the release. Resolved: `mv`'s handler (address-aware, from [yaks-f30c](/yaks/yaks/f3/yaks-f30c.md)) beside the new `archive`/`unarchive` arms; docs and skill rows kept from both; `archive`/`unarchive` added to the Documents and links help group and `unarchive`'s flags given help lines (the [yaks-671c](/yaks/yaks/67/yaks-671c.md) tests caught both). Gate 1772 passed / 0 failed, fmt clean; archive on a farm clone takes a dok out of `find` and doctor stays at its 3 pre-existing issues. Installed 0.0.42+.

#### 2026-11-30T18:22:51Z

*herd-unify*

Batch 5 landed (herd-unify): [yaks-f30c](/yaks/yaks/f3/yaks-f30c.md) `12917ed7`, [yaks-671c](/yaks/yaks/67/yaks-671c.md) `68e5b3fd` (with [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md)), v0.0.42 merged `d64fb598`, [yaks-e3b1](/yaks/yaks/e3/yaks-e3b1.md) `c5386d84`, [yaks-dd67](/yaks/yaks/dd/yaks-dd67.md) (yakherd, `f3e4635b` + `55e98010`); [yaks-da00](/yaks/yaks/da/yaks-da00.md) and [yaks-8d53](/yaks/yaks/8d/yaks-8d53.md) shorn, [yaks-54e9](/yaks/yaks/54/yaks-54e9.md) graduated. Installed. Batch 6: `doknotes-1` [yaks-e052](/yaks/yaks/e0/yaks-e052.md) (claude-sonnet-5-5).

#### 2026-11-30T20:38:51Z

*herd-unify*

Batch 6 landed (herd-unify): [yaks-e052](/yaks/yaks/e0/yaks-e052.md) `b2b9c256`; installed. Batch 7: `schema11-1` [yaks-48b6](/yaks/yaks/48/yaks-48b6.md) (claude-opus-5-5, rehearsal on a clone only), `leak-1` [yaks-6d18](/yaks/yaks/6d/yaks-6d18.md) (claude-haiku-5-5). Then a yakherd design pass on yaks-6905/yaks-abdc for Joel.

#### 2026-12-07T20:36:58Z

*sched-1 · kind: move · from: shaving · to: hairy*

moved: shaving -> hairy
