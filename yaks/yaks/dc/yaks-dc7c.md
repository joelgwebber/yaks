---
id: yaks-dc7c
title: YAKS_DIR at a schema stub (<farm>/.yaks) gives schema advice; say it is not a farm root and name the real one
status: shorn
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

#### 2026-12-01T01:08:24Z

*stub-1*

Decision: the stub test is "dir holds a `schema` file and only `schema`, `README.md` (and an ignored `.lock`) as files, no `config.yaml`, and the parent holds a `schema`". Rejected: requiring the README text to match (brittle across versions) and requiring the parent's schema to be 11 (the plain case, a stub under any root with a `schema`, must work too).

Decision: the check is only in `from_yaks_dir` (YAKS_DIR), before `resolve_farm_root`. Rejected: putting it in `resolve_farm_root` (also used by `merge`'s source, `farm.rs`, which has its own copy) and touching discovery order or `migrate`, both out of scope.

Decision: the message says nothing about migrate, pull or schema numbers, only "not a farm root", the real root (canonicalised parent) and `yaks path`.

Decision: skills grep found no leftover `.yaks/<herd>/...` paths; only added one line to the `yaks` skill (`yaks path` prints the farm; don't point YAKS_DIR at `.yaks/`) and one paragraph in `docs/cli.md` discovery rule 1.

Skills grep, `grep -rn "\.yaks" .agents/skills/`: two hits, both "Never stage `.yaks/`" (yaks-working line 18, yaks-coordinating line 71), which is a different rule and still correct. No `.yaks/<herd>` paths.

Real binary, scratch dir with `schema` 11, `config.yaml`, and `.yaks/{schema=9,README.md}`, `YAKS_DIR=<d>/.yaks yaks list`:

```
error: YAKS_DIR=/var/.../tmp.IjneAMbZDf/.yaks is not a farm root: it holds only a schema stub kept for older yaks, and its number says nothing about the farm. The farm is /private/var/.../tmp.IjneAMbZDf: set YAKS_DIR to that, or unset it (`yaks path` prints what discovery finds)
```

`YAKS_DIR=<d>` still lists (exit 0). New tests: `tests/schema_stub.rs` (schema-11 stub under 11 root, schema-9 stub under 11 root, the root itself opens, a `.yaks/` with `config.yaml` still gets the migration refusal). Gate `cargo test --workspace`: all green; `cargo fmt --check` clean.

#### 2026-12-01T01:14:42Z

*stub-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-01T01:14:48Z

*stub-1 · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIpNlpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T01:14:48Z

*stub-1 · kind: change*

YAKS_DIR pointed at the leftover `.yaks` schema stub is now refused as "not a farm root", naming the real root, instead of giving migrate/pull advice.

#### 2026-12-01T01:20:13Z

*herd-unify · kind: landed · commit: 1487b0d0e4484d0dae6900e4e40caccf80e7ff4e · source: 27cf0acef91b20d7fbfb5bc9dea0d2e81367736e · branch: main*

landed: [1487b0d0](https://github.com/joelgwebber/yaks/commit/1487b0d0e4484d0dae6900e4e40caccf80e7ff4e) yaks-dc7c: refuse YAKS_DIR at the schema stub as not a farm root, naming the real one
