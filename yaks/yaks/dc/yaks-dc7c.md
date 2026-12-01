---
id: yaks-dc7c
title: YAKS_DIR at a schema stub (<farm>/.yaks) gives schema advice; say it is not a farm root and name the real one
status: shaving
type: bug
priority: 3
created: '2026-11-25T04:22:33Z'
tags:
- cli
- skills
source: 'feedback-to-yaks:fullstorydev/surveyor#2026-11-24: `YAKS_DIR` at the wrong directory gives a misleading schema refusal'
---

From fullstorydev/surveyor's feedback dok (2026-11-24 entry). An agent set `YAKS_DIR=<farm checkout>/.yaks` (guessed from old `.yaks/` paths); that directory is the schema 9 stub (`README.md`, `schema`). yaks said the farm was on schema 9 while `origin/yaks` was on 10 and to `pull --ff-only`; the pull did nothing and the refusal stayed.

Reproduced on 0.0.41 with a stub dir: "... is on schema 9, this yaks writes schema 10: run `yaks migrate`" (`src/store.rs` schema check). The schema check runs before anything asks whether the dir is a farm root.

## Fix

- Before the schema check: a dir that holds only the stub (`schema` + `README.md`, no `config.yaml`, no herds/doks) whose parent has a `schema` is not a farm root: say so and name the parent (and what `yaks path` would find).
- Skills: say where the farm root is (`yaks path`); grep `.agents/skills/` for leftover `.yaks/<herd>/...` paths (the feedback names "Task format" and "Doks").

#### 2026-12-01T00:50:40Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T00:51:01Z

*herd-unify*

Claim (yakherd `herd-unify`), pre-release: the release asks every farm to migrate, and a wrong `YAKS_DIR` at the `.yaks` stub gives wrong migrate/pull advice exactly then. Owner: worker `stub-1` (claude-sonnet-5-5), base `4ae99543`.

Scope: in `src/store.rs`, before the schema check, recognise a schema stub dir (a `schema` file and at most a `README.md`, no `config.yaml`, no herd or `doks/` dirs) whose parent holds a `schema` file: refuse with "not a farm root" naming the parent (the real root). Plus the skills grep from the description: fix any leftover `.yaks/<herd>/...` paths in `.agents/skills/` (the docs-and-help rule applies).

Out of scope: discovery order, `migrate`.

Evidence: a CLI test with `YAKS_DIR=<farm>/.yaks` on a stub (both a schema-9 stub under a schema-11 root and the plain case), asserting the message names the parent and says nothing about migrating or pulling; the skills grep output in a note. Gate: `cargo test --workspace`, `cargo fmt --check`.

#### 2026-12-01T00:51:26Z

*stub-1*

Start: 2026-12-01T00:51:22Z (`date -u`).

- yak path: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/dc/yaks-dc7c.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/hzzb5e993dmk/yaks`
