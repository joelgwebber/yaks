---
id: yaks-1c89
title: 'Upkeep: session notes, session review and housekeeping (Hearth''s knowledge procedures in yaks)'
status: shaving
type: feature
priority: 2
created: '2026-11-06T04:27:55Z'
tags:
- doks
- skills
---

Move the knowledge-*maintenance* half of Hearth into yaks. The storage half (doks, sources, schemas, `find`, `check`) landed under [yaks-44b3](/yaks/yaks/44/yaks-44b3.md); what Hearth's `hearth-housekeeping` and `hearth-session-notes` skills and its `session-review` job do has no yaks equivalent yet. Hearth will drop its own versions and keep only the outer agent loop, server and Hearth-specific tools.

Origin: assessment by `herd-upkeep` with Joel, 2026-11-05, comparing `.agents/skills/yaks-research` with Hearth's `internal/defaults/files/skills/` and its yaks (`hearth-e1c5`, `hearth-d740`, `hearth-6e7e`, `hearth-6e98`, `hearth-3285`).

## Rule for the split

As [yaks-44b3](/yaks/yaks/44/yaks-44b3.md) decided: what can be decided from the files alone is a command; judgement is a skill; the clock, model, network and trust policy stay in the harness.

## Gaps

- **Session notes:** `sessions/` is reserved, imported and searchable, but nothing writes a note and no skill asks for one.
- **Session review:** nothing finds unreviewed notes, promotes their facts into doks, or stamps `promoted:`.
- **Housekeeping:** `yaks check` finds loose ends; nothing says how to tidy them (Hearth's rules: merge look-alike kinds, fix only unambiguous formats, never choose a date or number, fix clearly renamed links, never delete or rewrite, give an account).
- **Jobs:** recurring yaks with `--wake agent` replace Hearth's job registry, but nothing registers the upkeep ones.
- **Tools an agent layer needs** on top of a farm (hash-checked edits, table row writes, ...).
- **Weekly reflection:** not built in Hearth either; decide the split.

Stays in Hearth: `core/` memory injection, protected paths and trust, fetching (web, Drive, mail), the clock, transcripts, the morning summary.

#### 2026-11-06T04:28:55Z

*herd-upkeep*

Filed the family (herd-upkeep, 2026-11-05):

- [yaks-bca6](/yaks/yaks/bc/yaks-bca6.md) design: session notes in a farm (Joel's direction recorded; four details in an open ask)
- [yaks-c5bd](/yaks/yaks/c5/yaks-c5bd.md) links to one note of a yak
- [yaks-17f5](/yaks/yaks/17/yaks-17f5.md) command to write a session note
- [yaks-e58f](/yaks/yaks/e5/yaks-e58f.md) session review mechanics
- [yaks-3fa5](/yaks/yaks/3f/yaks-3fa5.md) the `yaks-upkeep` skill (session notes, review, housekeeping, registering recurring yaks)
- [yaks-fcdc](/yaks/yaks/fc/yaks-fcdc.md) tools an agent layer needs: [yaks-252c](/yaks/yaks/25/yaks-252c.md) hash-checked edits (p1), [yaks-6cdd](/yaks/yaks/6c/yaks-6cdd.md) table row writes, [yaks-39f9](/yaks/yaks/39/yaks-39f9.md) query operators, [yaks-80bd](/yaks/yaks/80/yaks-80bd.md) small gaps
- [yaks-7168](/yaks/yaks/71/yaks-7168.md) design: weekly reflection

Order: design, then note links and the command, then review, then the skill. The tool gaps are independent.

#### 2026-11-06T04:57:01Z

*herd-upkeep · kind: move · from: hairy · to: shaving · child: yaks-c5bd · thread: ksQQKUp3Ux8dTNqgb6cSSWpUMpLOAEX_fZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-06T05:10:09Z

*herd-upkeep*

Built the session-notes path on branch `upkeep` of the yaks repo (505d2058, 40dea8f0, d78b25a7), not yet landed on `main`:

- [yaks-c5bd](/yaks/yaks/c5/yaks-c5bd.md) note links, [yaks-17f5](/yaks/yaks/17/yaks-17f5.md) `yaks session note|touched`, [yaks-e58f](/yaks/yaks/e5/yaks-e58f.md) `session list --unreviewed|promote`, [yaks-3fa5](/yaks/yaks/3f/yaks-3fa5.md) the `yaks-upkeep` skill: all shorn, each with a `verify` PASS.
- The first real session note: [/sessions/2026/11/herd-upkeep-2026-11-06-0008-upkeep-in-yaks-assessment-note-links-ses.md](/sessions/2026/11/herd-upkeep-2026-11-06-0008-upkeep-in-yaks-assessment-note-links-ses.md).
- Installed with `cargo install --path .` from the branch, and `yaks skills install --user --force` so `~/.agents/skills` has the new skill text.
- New follow-ups: [yaks-b6a7](/yaks/yaks/b6/yaks-b6a7.md) (TUI lands on the note), [yaks-2e00](/yaks/yaks/2e/yaks-2e00.md) (`refs --incoming` over doks and sessions), [yaks-525b](/yaks/yaks/52/yaks-525b.md) (actor on hand edits).

Still open here: the agent-layer tools ([yaks-fcdc](/yaks/yaks/fc/yaks-fcdc.md)) and the reflection design ([yaks-7168](/yaks/yaks/71/yaks-7168.md)). Next step is Joel trying the review and housekeeping procedures on real examples.

#### 2026-11-06T21:55:36Z

*herd-upkeep*

Landed on `main` as d78b25a7 (Joel, 2026-11-06): note links, `yaks session`, and the `yaks-upkeep` skill. Installed from the main checkout with `cargo install --path .`.

The flaky `tests/init_modes.rs` test (`farm_works_from_a_git_worktree_and_a_shared_clone_of_the_sharing_repo`) also fails on the previous `main` (08b86fca), 5 of 6 runs here: it predates this work.

Still open in this family: [yaks-fcdc](/yaks/yaks/fc/yaks-fcdc.md) (agent-layer tools), [yaks-7168](/yaks/yaks/71/yaks-7168.md) (reflection), [yaks-b6a7](/yaks/yaks/b6/yaks-b6a7.md), [yaks-2e00](/yaks/yaks/2e/yaks-2e00.md), [yaks-525b](/yaks/yaks/52/yaks-525b.md).

#### 2026-11-06T23:15:35Z

*herd-upkeep-2*

Fan-out, 2026-11-06 (yakherd `herd-upkeep-2`), all from `main` at 671320f9 (which removes import-hearth, [yaks-ff4c](/yaks/yaks/ff/yaks-ff4c.md)), profile default model:

- `doks-1`: [yaks-252c](/yaks/yaks/25/yaks-252c.md), hash-checked dok edits ([thread](delta://thread/ksQQKUp3Ux8dTNqgb6cSSWpUMpLOAEjUD5IBxBCA0aLJyrhJPreUvVwLftHG)).
- `tools-1`: [yaks-80bd](/yaks/yaks/80/yaks-80bd.md), `source mark` and `dok define` ([thread](delta://thread/ksQQKUp3Ux8dTNqgb6cSSWpUMpLOAEjWoJIBxBCA0aLJyrhJPreUvVwLftHG)).
- `tui-1`: [yaks-b6a7](/yaks/yaks/b6/yaks-b6a7.md), note links land on their note ([thread](delta://thread/ksQQKUp3Ux8dTNqgb6cSSWpUMpLOAEjb85IBxBCA0aLJyrhJPreUvVwLftHG)).
- `query-2`: [yaks-39f9](/yaks/yaks/39/yaks-39f9.md) then [yaks-6cdd](/yaks/yaks/6c/yaks-6cdd.md) ([thread](delta://thread/ksQQKUp3Ux8dTNqgb6cSSWpUMpLOAEjhJJIBxBCA0aLJyrhJPreUvVwLftHG)).
- `refs-1`: [yaks-2e00](/yaks/yaks/2e/yaks-2e00.md) then [yaks-525b](/yaks/yaks/52/yaks-525b.md) ([thread](delta://thread/ksQQKUp3Ux8dTNqgb6cSSWpUMpLOAEjn95IBxBCA0aLJyrhJPreUvVwLftHG)).

I take [yaks-7168](/yaks/yaks/71/yaks-7168.md) (reflection design). [yaks-3f35](/yaks/yaks/3f/yaks-3f35.md) is another thread's; its children own `src/sessions.rs`.

#### 2026-11-07T00:00:18Z

*herd-upkeep-2*

Landed on `main` at 30653149 and installed (`cargo install --path .` from the main checkout; `yaks skills install --user --force`):

- [yaks-ff4c](/yaks/yaks/ff/yaks-ff4c.md) (671320f9) import-hearth removed.
- [yaks-b6a7](/yaks/yaks/b6/yaks-b6a7.md) (6006e665, `tui-1`) note links land on their note in the TUI.
- [yaks-80bd](/yaks/yaks/80/yaks-80bd.md) (22076525, `tools-1`) `yaks source mark`, `yaks dok define`.
- [yaks-7168](/yaks/yaks/71/yaks-7168.md) (aad2377b, me) reflection in `yaks-upkeep`; agents read `/doks/lessons.md` at session start. Follow-up [yaks-323b](/yaks/yaks/32/yaks-323b.md) (`session list --since`).
- [yaks-2e00](/yaks/yaks/2e/yaks-2e00.md) (487a2508, `refs-1`) `refs --incoming` lists doks and session notes.
- [yaks-525b](/yaks/yaks/52/yaks-525b.md) (30653149, `refs-1`) `yaks commit --as`.

Gate on 30653149: full `cargo test`, 1179 passed, 0 failed. Under load from running workers, `tests/sync.rs` `a_private_farm_syncs_locally_but_never_pushes` failed once and passed 3 of 3 alone: load-sensitive, like the `init_modes` one.

Still running: `doks-1` ([yaks-252c](/yaks/yaks/25/yaks-252c.md)), `query-2` ([yaks-39f9](/yaks/yaks/39/yaks-39f9.md), [yaks-6cdd](/yaks/yaks/6c/yaks-6cdd.md)).

#### 2026-11-07T00:04:36Z

*herd-upkeep-2*

Second batch landed on `main` at 38fc4358 and installed:

- [yaks-39f9](/yaks/yaks/39/yaks-39f9.md) (7e8f0eb5, `query-2`) `dok query` operators; ticked the knowledge-store dok's open question.
- [yaks-6cdd](/yaks/yaks/6c/yaks-6cdd.md) (8988dcc9, `query-2`) `dok row set|delete`.
- [yaks-252c](/yaks/yaks/25/yaks-252c.md) (38fc4358, `doks-1`) `dok show` hash, `dok set --if-hash`, `--old/--new`.
- [yaks-fcdc](/yaks/yaks/fc/yaks-fcdc.md) and [yaks-ff4c](/yaks/yaks/ff/yaks-ff4c.md) shorn.

The three cherry-picks conflicted only in prose (`docs/cli.md`, the `yaks` and `yaks-research` skills, `src/main.rs` dispatch arms and `tests/doks.rs`, all adjacent additions); resolved by keeping both sides. Gate on 38fc4358: `cargo test --no-fail-fast`, 1199 passed, 0 failed. Exercised by hand on a scratch farm: a date query, a row set, a stale `--if-hash` refused, `commit --as` showing in `session touched`.

Left in this family: [yaks-3f35](/yaks/yaks/3f/yaks-3f35.md) (another thread) and [yaks-323b](/yaks/yaks/32/yaks-323b.md) (`session list --since`, waits on it). This yak shears when those do.

Worker friction, for the session note: `cargo test` stops at the first failing binary, so the load-sensitive `init_modes` and `sync` tests make `yaks verify` fail intermittently (`--no-fail-fast` helps); `cargo fmt -- <files>` still rewrites `src/actor.rs` and `tests/commits.rs`; claim notes named a worker (`query-1`) the brief then renamed.

#### 2026-11-07T15:43:44Z

*herd-upkeep-2*

Pushed to `origin/main` at 38fc4358 (Joel, 2026-11-07); farm synced. Release notes, since 0.0.33:

- Session notes: `yaks session note|touched|list|promote`, note links (`<id>#<timestamp>`, landing on the note in the TUI), the `yaks-upkeep` skill (session notes, review, reflection into `/doks/lessons.md`, housekeeping), and agents reading the lessons dok at session start.
- Doks for agent layers: `dok show` hash and `dok set --if-hash` / `--old --new`; `dok query` operators; `dok row set|delete`; `dok define`; `source mark`.
- `refs --incoming` over doks and session notes; `yaks commit --as`.
- Removed: `yaks import-hearth`.
- Also on main from other threads: `source add --text-only` ([yaks-0df0](/yaks/yaks/0d/yaks-0df0.md)), one farm worktree per repository ([yaks-35b5](/yaks/yaks/35/yaks-35b5.md), [yaks-9a13](/yaks/yaks/9a/yaks-9a13.md)), the stale-farm fast-forward message ([yaks-8a92](/yaks/yaks/8a/yaks-8a92.md)).

Known: [yaks-06cd](/yaks/yaks/06/yaks-06cd.md) (load-sensitive tests). No CI runs on push; the release workflow runs on the tag.

#### 2026-11-10T19:10:46Z

*herd-unlock*

Batch by herd-unlock, 2026-11-10 (Joel: "PTAL at the answered and starred yaks"). Workers, all `claude-sonnet-5-5`, base `1a3388a8` except dokdesc-1 (`53576880`):

| Worker | Yak | Landed |
|---|---|---|
| sesstime-1 | [yaks-3b52](/yaks/yaks/3b/yaks-3b52.md) | `d9c59b54` |
| doklink-1 | [yaks-ca57](/yaks/yaks/ca/yaks-ca57.md) | `7b06f816` |
| dokdesc-1 | [yaks-2755](/yaks/yaks/27/yaks-2755.md) | `0eb2ace4` |
| drafts-1 | [yaks-683f](/yaks/yaks/68/yaks-683f.md) | `686d328a` |
| dokcopy-1 | [yaks-affb](/yaks/yaks/af/yaks-affb.md) | none: already done by [yaks-a036](/yaks/yaks/a0/yaks-a036.md) |

Coordinator's own: [yaks-b89d](/yaks/yaks/b8/yaks-b89d.md) `53576880`, [yaks-2b40](/yaks/yaks/2b/yaks-2b40.md) `a411adb8` + `5b6e4c34`, yaks-ecdf/yaks-20fe `27c8b9eb`.

Re-checked at landing: full `cargo test --workspace` green on `686d328a` (32 binaries, main 1114 passed); `cargo fmt --check` clean; own-build checks of the session note under `TZ=Pacific/Kiritimati` (path, `day:`, `written:` all UTC), `yaks check` on the real farm (6 doks flagged without a description), and the drafts flow headless (`E`, type, `Esc Esc`, `k` writes `drafts/edit-<id>.json`; reopening shows the `draft (saved just now) · Ctrl-R original` badge). Installed with `cargo install --path .`.

#### 2026-11-10T22:03:47Z

*herd-unlock*

Batch 2 by herd-unlock-2, 2026-11-10 (Joel's second starred set plus three gate/landing fixes). All workers `claude-sonnet-5-5`, base `686d328a`:

| Worker | Yak | Landed |
|---|---|---|
| tagwarn-1 | [yaks-bcd7](/yaks/yaks/bc/yaks-bcd7.md) | `de313d74` |
| dokstar-1 | [yaks-f93a](/yaks/yaks/f9/yaks-f93a.md) | `dd0656cc` |
| shornfilter-1 | [yaks-c14e](/yaks/yaks/c1/yaks-c14e.md) | `d147c2bc` |
| landcont-1 | [yaks-760d](/yaks/yaks/76/yaks-760d.md) | `f67e29fd` |
| perf-1 | [yaks-6a05](/yaks/yaks/6a/yaks-6a05.md) | `e0005025` |
| tagcomplete-1 | [yaks-8d6a](/yaks/yaks/8d/yaks-8d6a.md) | `ef5c259e` |
| flaky-1 | [yaks-717b](/yaks/yaks/71/yaks-717b.md) (+ [yaks-06cd](/yaks/yaks/06/yaks-06cd.md)) | `709ec3c5` |

Coordinator's own: [yaks-464b](/yaks/yaks/46/yaks-464b.md) (knowledge-store dok rewritten), `schemas/yak.md` known tags for [yaks-f04d](/yaks/yaks/f0/yaks-f04d.md).

Re-checked at landing with my build: unknown-tag warning on the real farm; dok star end to end headless (writes the dok path into `working_set.json`, listed in Starred); All view with shorn off on a copy of the real farm (129 rows, no shorn); keystroke bench ~3 ms (All, `j`); tag picker on a copy of the real farm (known tags first, with descriptions). Full `cargo test --workspace` green on `709ec3c5` (34 binaries); `cargo fmt --check` clean.

#### 2026-11-27T02:39:45Z

*herd-unify*

Graduated from [yaks-44b3](/yaks/yaks/44/yaks-44b3.md) (knowledge layer, shipped in 0.0.30) to the top level by `herd-unify`, 2026-11-27: [yaks-44b3](/yaks/yaks/44/yaks-44b3.md) closes as the predecessor of the one document model ([yaks-7e32](/yaks/yaks/7e/yaks-7e32.md)). This work is independent of it.

#### 2026-12-07T20:37:04Z

*sched-1 · kind: move · from: shaving · to: hairy*

moved: shaving -> hairy

#### 2026-12-10T21:12:56Z

*memory-1 · kind: move · from: hairy · to: shaving · child: yaks-e46c · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving
