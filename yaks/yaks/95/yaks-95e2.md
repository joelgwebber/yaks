---
id: yaks-95e2
title: 'yaks goto: the TUI''s # lookup as a command, ranked the same, and Pi completion on it'
status: shorn
type: feature
priority: 2
created: '2026-12-30T16:28:29Z'
parent: yaks-89b3
tags:
- pi
---

`yaks goto [QUERY] [--kind yak,dok,source,session,view] [--limit N] [--ids A,B,...] [--json]`: the TUI's `#` lookup as a command, so completion in Pi (and anything else) ranks exactly as `#` does.

- **One implementation.** `src/tui/fuzzy.rs` `rank` is wired to `App`'s rows but is built on shared pieces (`query::text`, `query::Rank`, `matcher::Field`); extract a function over plain rows (kind, key, title, tags, modified) into a lower layer that the TUI and the command both call, and keep the TUI's tests green.
- **Rows carry what a caller needs**: `kind`, `key` (the id or path), `title`, `status`, and a `link` ready for `yaks open` / `yaks tui --open`. Views are rows too (kind `view`), so `inbox` completes.
- `--ids` returns exactly those rows, in the order given, for a caller that already has the ids (Pi's conversation mentions, for their titles).
- **Fast**: native yaks is 10 ms to start and 60 to 280 ms once it has loaded the farm, plus about 100 ms through the npm launcher. Measure it against the derived index (`src/index/`, `Index::candidates`) before deciding anything is too slow; a persistent mode is the next yak, only if needed.
- Then the Pi side: `/yaks` completion asks `yaks goto` (debounced, results dropped when stale) and puts the conversation's own mentions first.

Tests: ranking parity with the TUI picker on the same fixture; the JSON shape in `tests/json_contract.rs`. Docs: `--help`, `docs/cli.md`. Design: [yaks-89b3](/yaks/yaks/89/yaks-89b3.md).

#### 2026-12-30T17:24:21Z

*pi-yaks*

Done and pushed (98d685ad). `yaks goto` (src/goto.rs): Matcher and order moved out of tui/fuzzy.rs, so the TUI's `#` and the command rank by one definition (TUI tests untouched and green); --kind, --limit, --ids, --json (contract 8, with docs and a contract test); Pi completion now two goto calls and no startup copy of titles and views. Measured: 107-122 ms release for a lookup over everything, of which ~60-90 ms is farm discovery (six git processes), not goto: filed as yaks-2328. 18 + 12 mutations caught (one equivalent). Real Pi in tmux shows the ranked menu. Not done: the yaks skill does not mention goto (an agent's procedure did not change); the npm-launcher latency is unmeasured for completion.

#### 2026-12-30T17:24:22Z

*pi-yaks · kind: move · from: hairy · to: shorn*

moved: hairy -> shorn

#### 2026-12-30T17:24:22Z

*pi-yaks · kind: change*

yaks goto: the TUI's # lookup as a command (src/goto.rs, JSON contract 8), shared ranking with the TUI, and /yaks completion on it
