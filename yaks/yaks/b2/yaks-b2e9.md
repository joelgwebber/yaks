---
id: yaks-b2e9
title: Accept --as on every write (dok new, source add, ...) or narrow the skill's 'global flag' claim
status: shorn
type: bug
priority: 2
created: '2026-11-25T04:22:33Z'
updated: '2026-11-30T16:54:27Z'
parent: yaks-671c
tags:
- cli
- skills
- agent
source: 'feedback-to-yaks:fullstorydev/surveyor#2026-11-24: `--as` is documented as a global flag but refused'
---

From fullstorydev/surveyor's feedback dok (2026-11-24 entry). `yaks --as <actor> dok new ...` and `yaks dok new ... --as <actor>` both fail with "unexpected argument '--as'"; only `YAKS_ACTOR` worked.

Reproduced on 0.0.41: `yaks --as bob dok new`, `yaks dok new ... --as bob` and `yaks create x --as bob` all refuse. In `src/main.rs` only `-C` is `global = true`; `--as` is a per-command `as_actor` on some writes (update, ask, answer, moves, commit, ...). The `yaks` skill, "Commands", says "Global flags: `-C <path>` ..., `--as <actor>` on any write".

## Lean

Make `--as` a global flag like `-C` (one resolution through `actor::resolve`), and drop the per-command copies: every write then takes it, which is what the skill already promises and what [yaks-5250](/yaks/yaks/52/yaks-5250.md)'s agents need when `whoami --set` hasn't reached their checkout. Otherwise, narrow the skill text to the commands that take it.

#### 2026-11-30T16:37:27Z

*flags-1 · kind: move · from: hairy · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIg805IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-11-30T16:37:27Z

*flags-1 · kind: change · section: none*

No user-facing change.

#### 2026-11-30T16:54:27Z

*herd-unify · kind: landed · commit: 68e5b3fd1c5bf8abaa16c4d541067edeb85df05e · source: 4b758c5bc6832f9711ca59974e4c65cf0487b1f3 · branch: main*

landed: [68e5b3fd](https://github.com/joelgwebber/yaks/commit/68e5b3fd1c5bf8abaa16c4d541067edeb85df05e) [yaks-671c](/yaks/yaks/67/yaks-671c.md): grouped yaks --help; global --as/--json; shared flag sets with headings; --description everywhere; bulk --yes; one --path filter (closes [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md))
