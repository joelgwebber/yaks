---
id: yaks-50df
title: 'Links agents write: lint on write, one grammar, completion, other farms'
status: shaving
type: epic
priority: 2
created: '2026-12-17T03:13:11Z'
tags:
- links
- skills
---

Agents keep leaving references bare (commit hashes, yak ids, farm and repo paths, other farms' yaks) and enumerating inline, though the skill has forbidden it since [yaks-075c](/yaks/yaks/07/yaks-075c.md). Plan: [Links agents write](/doks/design/writing-links.md).

Agreed with Joel, 2026-12-15:

- Feedback is a warning on stderr after the write, with the exact replacement where there is one; no silent rewrite, no refusal, no strict setting.
- An explicit `--fix-links` applies the replacements that have one answer.
- `neighbors:` in `config.yaml` is for completing, rewriting and linting other farms' links; reading a stored host URL needs no setting.
- Pull related link and completion work into this family where it fits.

#### 2026-12-17T03:37:57Z

*herd-links · kind: move · from: hairy · to: shaving · child: yaks-87b1 · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-17T03:39:29Z

*herd-links*

Batch 1 (yakherd `herd-links`, base `ebb8db10`, all on `claude-sonnet-5-5`):

| Worker | Yak | Scope |
|---|---|---|
| `lint-1` | [yaks-87b1](/yaks/yaks/87/yaks-87b1.md) | `src/markdown_lint.rs`, writer warnings and `--fix-links` in `src/main.rs`, `list --lint`, tidy text, `check` count, brief line |
| `codedir-1` | [yaks-93dd](/yaks/yaks/93/yaks-93dd.md) | `code:` directories in `src/links.rs`, `src/locate.rs`, `src/hosting.rs`, peek, url, doctor, TUI tree |
| `complete-1` | [yaks-c636](/yaks/yaks/c6/yaks-c636.md) | Tab completion trigger table in `src/tui/editor.rs`, `src/tui/fuzzy.rs`, F1 rows |

Next, after landings: [yaks-1588](/yaks/yaks/15/yaks-1588.md) (needs `codedir-1`'s link changes in first), then [yaks-2e9e](/yaks/yaks/2e/yaks-2e9e.md) (needs the lint).
