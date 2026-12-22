---
id: yaks-50df
title: 'Links agents write: lint on write, one grammar, completion, other farms'
status: shorn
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

#### 2026-12-17T06:01:37Z

*herd-links*

Batch 1 landed and pushed (local and origin `main` at `53ecd381`): [yaks-c636](/yaks/yaks/c6/yaks-c636.md) `f99a240c`, [yaks-93dd](/yaks/yaks/93/yaks-93dd.md) `b1c99a05`, [yaks-87b1](/yaks/yaks/87/yaks-87b1.md) `53ecd381`. Combined gate green. `cargo install` into `~/.cargo/bin` is blocked by this thread's sandbox (read-only executable caches), so Joel installs it himself.

Batch 2 (base `53ecd381`, all on `claude-sonnet-5-5`):

| Worker | Yak | Scope |
|---|---|---|
| `fixstored-1` | [yaks-33ef](/yaks/yaks/33/yaks-33ef.md) | `update <id> --fix-links` in place, the warning's last line, `YAKS_DIR` code lookup |
| `neighbors-1` | [yaks-1588](/yaks/yaks/15/yaks-1588.md) | `neighbors:`, short forms stored as host URLs, foreign URLs read by shape, `yaks url`, neighbour-id lint |
| `scroll-1` | [yaks-6f42](/yaks/yaks/6f/yaks-6f42.md) | editor stays in view after a pick |

The yakherd takes [yaks-2e9e](/yaks/yaks/2e/yaks-2e9e.md) (skills) itself, landing it after `fixstored-1` and `neighbors-1`.

#### 2026-12-19T17:54:46Z

*herd-links*

Batch 2 landed in the yakherd's clone, gate green on the combined tree (`931b2cec`), not yet pushed:

- [yaks-6f42](/yaks/yaks/6f/yaks-6f42.md) `1c8417e5`
- [yaks-33ef](/yaks/yaks/33/yaks-33ef.md) `2aaf6bf0`
- [yaks-1588](/yaks/yaks/15/yaks-1588.md) `d083af35` (left shaving for [yaks-38ed](/yaks/yaks/38/yaks-38ed.md))
- [yaks-2e9e](/yaks/yaks/2e/yaks-2e9e.md) `931b2cec` (yakherd)

Left in the family: [yaks-38ed](/yaks/yaks/38/yaks-38ed.md) (waits on [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md)), [yaks-66af](/yaks/yaks/66/yaks-66af.md).

#### 2026-12-22T00:53:27Z

*herd-links*

Batch 2 rebased onto `origin/main` (v0.0.49) without conflicts and re-gated green: `b98fb53f`, `521784f4`, `cbb5cfcf`, `22c4d627`. Joel checked link rewriting, `list --lint` and a sightkick → sightmap `neighbors:` link on his machine. Not pushed yet.

Batch 3 (base `22c4d627`, `claude-sonnet-5-5`):

| Worker | Yak | Scope |
|---|---|---|
| `farms-1` | [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md) | `yaks farms`, and finding a farm by repo URL or herd (unblocks [yaks-38ed](/yaks/yaks/38/yaks-38ed.md) and [yaks-ad4c](/yaks/yaks/ad/yaks-ad4c.md)) |
| `fieldrows-1` | [yaks-66af](/yaks/yaks/66/yaks-66af.md) | titled links in field rows |

The cross-farm inbox split out of [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md) as [yaks-01ba](/yaks/yaks/01/yaks-01ba.md). The F1 prefix-order nit is dropped: the rows follow the detection order, which is deliberate.

#### 2026-12-22T03:00:35Z

*herd-links*

Batches 2 and 3 pushed to local and origin `main` at `1e6e7c9a` (on v0.0.49), after a green full gate on the combined tree, `cargo fmt --check` and the clippy git lint:

- [yaks-6f42](/yaks/yaks/6f/yaks-6f42.md), [yaks-33ef](/yaks/yaks/33/yaks-33ef.md), [yaks-1588](/yaks/yaks/15/yaks-1588.md), [yaks-2e9e](/yaks/yaks/2e/yaks-2e9e.md)
- [yaks-66af](/yaks/yaks/66/yaks-66af.md), [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md), [yaks-38ed](/yaks/yaks/38/yaks-38ed.md), [yaks-ad4c](/yaks/yaks/ad/yaks-ad4c.md)

Joel tested link rewriting, `list --lint`, a sightkick → sightmap neighbour link and local following on his machine. Left in the family: [yaks-db5b](/yaks/yaks/db/yaks-db5b.md) (cleanup from the parallel neighbour work).

#### 2026-12-22T20:49:24Z

*herd-links*

Every child is shorn; the last, [yaks-1616](/yaks/yaks/16/yaks-1616.md), is committed as `8afe9c9f` on main in the yakherd's clone, not yet pushed. Shearing the family.

#### 2026-12-22T20:49:24Z

*herd-links · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-22T20:49:24Z

*herd-links · kind: change · section: none*

No user-facing change.
