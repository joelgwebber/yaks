---
type: topic
title: 'Links agents write: lint on write, one grammar, completion, other farms'
created: '2026-12-17T03:12:39Z'
tags:
- links
- design
- skills
description: 'Plan for making the references agents and people write into notes followable: a lint with exact fixes on every write, code: directories, links into other farms, Tab completion after any link prefix, and a shorter skill; read before changing link forms, completion or the markdown guidance'
---

# Links agents write: lint on write, one grammar, completion, other farms

Agents keep writing references a reader can't follow: bare commit hashes, bare yak ids (this farm's and other farms'), farm and repo paths in plain text, inline `(1) ... (2) ...` enumerations, commands and `~/` paths outside code. The skill and `yaks brief` have forbidden most of this since [yaks-075c](/yaks/yaks/07/yaks-075c.md), and agents with current skills still do it (`sightkick-38e9`'s landing note, 2026-12-14). Prose rules have stopped paying; feedback at write time is the lever.

A plain-text reference is worse than unclickable: `yaks mv` cannot rewrite it and `yaks doctor` cannot report it. `fullstory-b154` names `/doks/topics/persona-simulation-and-sightkick.md`, deleted in the joel farm's `dce1d04d`, and nothing noticed.

## Census

Notes since 2026-12-01, five farms, a rough regex outside code, links and headings:

| farm | notes | bare shas | bare yak ids | bare farm paths | `~/` paths | `(1)…(2)` |
|---|---|---|---|---|---|---|
| sightkick | 18 | 26 | 9 | 0 | 1 | 2 |
| potemkin | 39 | 65 | 31 | 1 | 5 | 4 |
| sightmap | 86 | 39 | 42 | 0 | 8 | 0 |
| joel | 143 | 18 | 16 | 18 | 1 | 1 |
| yaks | 535 | 70 | 264 | 8 | 27 | 3 |

## Principles

- **One rule for writers.** Anything yaks can find (a yak, note, dok, source, session, code file or directory, commit, another farm's yak or file) is a link; anything a reader would type (a command, flag, symbol, a path on one machine) is code.
- **Write short, store what a host follows.** Unchanged from [the layout plan](/doks/design/farm-layout-and-links.md): short forms are canonicalised on save, pinned and foreign targets become host URLs.
- **Warn, never rewrite silently, never refuse.** [yaks-48b6](/yaks/yaks/48/yaks-48b6.md) rejected converting prose on save; that stands. A warning names the place and the exact replacement; an explicit flag applies the replacements that have one answer. Notes are not code that must compile, so there is no strict mode (Joel, 2026-12-15).
- **Relations stay farm-local.** Parents and dependencies never cross farms ([yaks-1588](/yaks/yaks/15/yaks-1588.md)).

## 1. Lint on write

`src/markdown_lint.rs` grows from one check to a list of findings, each with a kind, a location (line and column in the text written), a message and, where one exists, the replacement.

| finding | confirmed by | replacement |
|---|---|---|
| inline enumeration `(1) … (2) …` | pattern, outside code | none: make it a list |
| run-on lines | the existing soft-break check | none: blank line |
| bare id of a yak in this farm, any herd | the id exists | `[id](id)` |
| bare commit hash | one batched `git cat-file --batch-check` in the code checkout | `[sha](commit:sha)` |
| bare repo path | `git ls-files` (directories too) | `[path](code:path)` |
| bare farm path, including one cut off with `...` | the file exists (prefix lookup for a cut one) | `[title](/path)` |
| bare id of a neighbour farm's herd | `neighbors:` (section 3) | `[id](id)`, stored as its host URL |
| `--flag`, `~/…` or `/Users/…` outside code | pattern | the same text in backticks |

Surfaces, all fed by the one list:

- every writer of prose (`create`, `update --note/--description`, `ask`, `answer`, `request`, `shorn --change`, `dok new`/`set`, `session note`) prints the findings on stderr after it writes, the way unknown tags warn;
- `--fix-links` on those writers applies the replacements with one answer before writing;
- `list --lint [<kind>]` finds existing offenders (`--run-on` stays as its alias);
- the canned tidy request names the same findings;
- `check` reports a count.

## 2. `code:` directories

`code:docs/` fails with "a link may not climb out with ../". A trailing `/` on a `code:` path names a repo directory: peek and the TUI list it, `yaks url` gives the host's `tree/` URL, `doctor` checks it.

## 3. Other farms

- **Setting:** `config.yaml` gains `neighbors:`, each a name, its repo URL and its herds (default: the name). Committed, so every machine rewrites the same way.
- **Written forms:** `[potemkin-30c8](potemkin-30c8)` (the herd names the neighbour), `potemkin:/doks/x.md`, `potemkin:code:village/todo/checks/captures/`, `potemkin:commit:5b68be59`.
- **Stored form:** the neighbour's host URL. The link text stays as written, so GitHub and the TUI both show the short form.
- **Reading needs no setting:** a host URL whose path has the farm layout (`blob/<farm branch>/<herd>/yaks/<s1>/<id>.md`, `doks/…`) or is a commit or blob URL is recognisable from its shape alone.
- **Following locally:** a URL whose repo is checked out on this machine (matched by origin URL through the farms catalog, [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md)) opens in the pane and peeks; otherwise it opens in the browser ([yaks-59f2](/yaks/yaks/59/yaks-59f2.md)).
- **The setting is for** completing, rewriting and linting, not for interpreting.
- `yaks url` takes the short forms too, for chat replies and PRs.

## 4. Completion: Tab after any link prefix

Today Tab completes after the farm's *default* herd prefix only (`App::ref_prefix = cfg.prefix`, so `fullstory-` in the joel farm does nothing) and after `/doks/`, `/<herd>/doks/`, `/sources/`, `/sessions/`. The rule becomes: Tab after a link form's own prefix completes that kind.

| prefix | candidates |
|---|---|
| any known herd's `<herd>-` | yaks |
| `/` (farm path) | doks, sources, sessions |
| `code:` | repo files and directories (`git ls-files`, 0.03 s on 98k files per [yaks-a131](/yaks/yaks/a1/yaks-a131.md)) |
| `commit:` | recent commits of the code repo, subject and date, the yak's recorded commits first |
| `<id>/` | the yak's attachments |
| `#` after a destination | that document's headings, or that yak's notes |
| `<neighbour>:` | the neighbour's yaks, doks, files and commits, when it is checked out here |

One table in `src/tui/editor.rs` drives `completion_context`, the F1 editor rows (one per prefix) and the `docs/tui.md` list. Narrowing with chips stays in [yaks-4d69](/yaks/yaks/4d/yaks-4d69.md).

## 5. Skills

The `yaks` skill's Links bullets become one table, "what you mention → what you write", and one sentence: yaks warns on stderr when you leave a reference bare; apply the fix it prints (or `--fix-links`). Exact grammar stays in `yaks-reference`. The brief's notes line shrinks to match. A cheap-model cold read checks the result.

## Order

1. Lint on write (section 1) and `code:` directories (section 2), independent.
2. Skills (section 5), once the lint exists.
3. Other farms (section 3); local following waits on [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md).
4. Completion (section 4); its `<neighbour>:` row after section 3.
5. Field rows show titles ([yaks-66af](/yaks/yaks/66/yaks-66af.md)), whenever.

## Yaks

All under [yaks-50df](/yaks/yaks/50/yaks-50df.md):

- Lint on write: [yaks-87b1](/yaks/yaks/87/yaks-87b1.md)
- `code:` directories: [yaks-93dd](/yaks/yaks/93/yaks-93dd.md)
- Other farms: [yaks-1588](/yaks/yaks/15/yaks-1588.md), with local following in [yaks-38ed](/yaks/yaks/38/yaks-38ed.md)
- Completion: [yaks-c636](/yaks/yaks/c6/yaks-c636.md)
- Skills: [yaks-2e9e](/yaks/yaks/2e/yaks-2e9e.md)
- Field rows: [yaks-66af](/yaks/yaks/66/yaks-66af.md)
