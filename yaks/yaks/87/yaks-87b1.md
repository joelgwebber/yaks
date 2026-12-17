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
