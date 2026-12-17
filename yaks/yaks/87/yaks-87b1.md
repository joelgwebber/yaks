---
id: yaks-87b1
title: 'Lint on write: findings with exact fixes from every prose writer, --fix-links, list --lint'
status: shaving
type: feature
priority: 3
created: '2026-12-03T18:43:33Z'
parent: yaks-50df
tags:
- markdown
- skills
- cli
verify: cargo test -p yaks
---

A recent example from another farm, that I see far too often:

```
Gathered from design-next/MIGRATION-*.md; each limit kept rules written that could be generated. Recommended (awaiting Joel's call): (1) richer example steps: type, pick the nth item, set ?scenario=, drag (named in all 12 records); (2) a view may declare more than one root (issues, projects, views); (3) model storage keys only, in the platform bindings; request bodies stay eval, clipboard deferred; (4) shared files may use patterns (collection keys -> list-navigation). Small: stability: unstable, a control owned by another view's component, generated loading/error state rules. Pass test as in 1cac: identical pilot results; other areas byte-identical except rules deliberately turned generated. Before fb73, since it changes what the shipped spec says.c
```

We need agents to stop using `(1) ... (2) ...` and focus on markdown-friendly list structures.

#### 2026-12-17T03:13:56Z

*links-plan*

Re-scoped as section 1 of [the plan](/doks/design/writing-links.md#1-lint-on-write) under [yaks-50df](/yaks/yaks/50/yaks-50df.md): the list guidance already exists (since [yaks-075c](/yaks/yaks/07/yaks-075c.md)) and is ignored, so the inline-enumeration rule becomes one finding of a lint that runs on every write.

Scope:

- `src/markdown_lint.rs` returns findings (kind, line and column, message, replacement) for the table in the plan: inline enumeration, run-on lines, bare ids of this farm's yaks (any herd), bare commit hashes that resolve, bare repo and farm paths that exist (a cut-off `...` path by prefix), `--flags` and `~/` paths outside code. Neighbour ids join when [yaks-1588](/yaks/yaks/15/yaks-1588.md) lands.
- Every prose writer prints them on stderr after writing; `--fix-links` applies the one-answer replacements first. Never refuses (Joel: no strict setting).
- `list --lint [<kind>]` (`--run-on` stays as an alias), the tidy request's text and a `check` count use the same list.
- Docs and help in the same change: `docs/cli.md`, clap help, the brief's notes line.

Evidence: the `sightkick-38e9` landing note and `fullstory-b154` replayed through `update --note` on a scratch copy print each finding with its fix; `--fix-links` output shown.

#### 2026-12-17T03:37:57Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-17T03:38:18Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `lint-1` (claude-sonnet-5-5), base `ebb8db10`.

Scope: [section 1 of the plan](/doks/design/writing-links.md#1-lint-on-write).

- `src/markdown_lint.rs`: a `Finding { kind, line, col, message, fix: Option<String> }` list over a markdown text, outside code spans, fences, link text and destinations, headings and note metadata lines. Kinds: inline enumeration, run-on, bare yak id of this farm (any herd, the id exists), bare commit hash (7-40 hex with a digit and a letter, resolved in one batched `git cat-file --batch-check` in the code checkout; no checkout, no finding), bare repo path (in `git ls-files`, directories too, as `code:dir/`), bare farm path that exists (a cut-off `...` one resolved by unique prefix), `--flag` and `~/`/`/Users/`/`/home/` paths outside code.
- Writers print findings on stderr after writing, never refuse: `create`, `update --note`/`--description`, `ask`, `answer`, `request`, `shorn --change`, `dok new`/`update <dok>`, `session note`. Format, one per line: `warning: <where> <line>:<col>: <message>` then `  → <fix>` when there is one.
- `--fix-links` on those writers applies the one-answer fixes before writing.
- `list --lint [<kind>]` in the shared filters (`--run-on` stays, as an alias of `--lint run-on`); the tidy instruction in `src/notes.rs` names the findings; `yaks check` reports a count.
- Docs and help in the same change: clap help, `docs/cli.md`, the brief's notes line in `src/brief.rs`.

Out of scope: TUI, link grammar (`src/links.rs` read-only, reuse its parser), neighbour farms ([yaks-1588](/yaks/yaks/15/yaks-1588.md)), `code:` directory resolution ([yaks-93dd](/yaks/yaks/93/yaks-93dd.md), another worker: lint only needs `git ls-files` to say a directory exists), skills.

Evidence: unit tests per kind (one that would false-positive: a hex word that is no commit, a path in backticks); the `sightkick-38e9` 2026-12-14T04:34 note and `fullstory-b154`'s note text replayed through `update --note` on a scratch farm with a code repo, output pasted; `--fix-links` result pasted. Gate `cargo test -p yaks`, `cargo fmt --check`. Judge: the yakherd at landing.

#### 2026-12-17T03:39:04Z

*lint-1*

Started 2026-12-17T03:39:04Z. Farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/87/yaks-87b1.md. Checkout: /Users/joel/src/yaks/.delta/worktrees/7hf19pe5cct2/yaks.

#### 2026-12-17T03:54:39Z

*lint-1*

Milestone 1 (about 1h in): the lint core and both surfaces work in a debug build, on a scratch farm.

- `src/markdown_lint.rs`: `Finding { kind, line, col, message, fix, span }`, `Kind` (enumeration, run-on, yak-id, commit, repo-path, farm-path, code-text), a `Facts` trait, `lint`, `lint_body`, `apply_fixes`, `LintFilter`. Unit tests per kind with the near-misses (no-such-commit hex word, path in backticks, id in a link, fence, heading).
- `src/lintfacts.rs` (new, L2 in `LAYERS`): the real `Facts`: ids from the farm, one `git ls-files -z`, one batched `git cat-file --batch-check`, farm paths through `entries`.
- Hook: `Farm::stored`, the one function every prose writer's text already passes through (the canonical-link rewrite lives there too); the CLI turns it on with `Farm::linting_writes(fix)`, the TUI never does.
- `--fix-links` is a flattened `LintFlags` on create, update, ask, answer, pickup, request, shorn, `dok new`/`dok set`, `session note`.
- `list --lint [<kind>]` is a `Rel::Lint` in the query tree, so every command with the shared filter flags honours it.

Still to do: tidy text in `notes.rs`, `check` count, docs and brief, the replay evidence, the full gate.
