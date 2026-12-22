---
id: yaks-01ba
title: 'Cross-farm inbox: inbox rows from several farms, each naming its farm'
status: shorn
type: feature
priority: 3
created: '2026-12-22T00:52:30Z'
depends_on:
- yaks-9cbd
tags:
- cli
verify: cargo test -p yaks
---

Split out of [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md), which builds `yaks farms` and the library that finds this machine's farms.

Either `yaks inbox --farm <dir>...` / `--all-farms`, or `yaks farms --inbox` printing the rows themselves: settle in a design pass. Rows carry their farm so a caller can open one with `yaks -C <checkout> tui --yak <id>` ([yaks-c701](/yaks/yaks/c7/yaks-c701.md)). A user: Rex command-palette actions ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md)).

#### 2026-12-22T03:09:28Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-22T03:09:29Z

*herd-links*

Decision (Joel, in chat, 2026-12-22): extend the existing `inbox` syntax, "more consistent", rather than `yaks farms --inbox`.

Claim (yakherd `herd-links`). Owner: worker `xinbox-1` (claude-sonnet-5-5), base `1e6e7c9a`.

- `yaks inbox --farm <dir>...` (repeatable; each resolved through discovery as `yaks farms <dir>` does) and `yaks inbox --all-farms` (every live farm on this machine, `farms::Farms::on_machine`). Without either, unchanged.
- Rows from several farms say which farm each comes from (a farm column, or a heading per farm, whichever reads best in the existing layout), and carry the checkout so a caller can run `yaks -C <checkout> tui --yak <id>`. `--for human|agent` and the shared filters apply in every farm.
- `--json`: each row gains `farm` (name) and `checkout`; a farm that cannot be read (newer schema, needs migrate) is reported, not fatal. If the shape change needs a contract bump, bump `CONTRACT` and the table in `docs/cli.md`.
- `yaks wait --for ...` is not changed.
- Docs and help: clap help, `docs/cli.md`.

Out of scope: TUI, Rex ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md)), `src/tui/` (worker `nbclean-1`).

Evidence: tests (two scratch farms, `--farm` both, `--all-farms` on a scratch base, an unreadable farm, `--json` shape); `yaks inbox --all-farms` on this machine pasted (read-only). Gate `cargo test -p yaks`, fmt, clippy git lint. Judge: the yakherd.

#### 2026-12-22T03:10:04Z

*xinbox-1*

Started 2026-12-22T03:10Z (worker xinbox-1).

- checkout: /Users/joel/src/yaks/.delta/worktrees/zzyyhqexwx93/yaks
- farm path: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/01/yaks-01ba.md

#### 2026-12-22T03:12:26Z

*xinbox-1*

Milestone: implemented `inbox --farm <dir>...` / `--all-farms` (`run_inbox_farms` in `src/main.rs`, `FarmInfo::open` and `Farms::resolve` in `src/farms.rs`); builds. Next: tests, docs, gate.

Decision: text output is a heading per farm (name and checkout) over the unchanged two sections, not a farm column. Rejected: a farm column (widens every row, and a farm's checkout path would not fit); one merged list per audience (loses which farm a row's yak belongs to at a glance).

Decision: `--json` stays one flat array of yaks; each row gains `farm` (name), `farm_path` (the farm root, since `checkout` can be null for a Delta-managed repository) and `checkout`, only under `--farm`/`--all-farms`. Rejected: a `{farms, errors}` wrapper object (breaks the array contract, and the shape would depend on a flag); keys on single-farm output too (the claim says unchanged).

Decision: an unreadable farm and a `--farm` directory with no farm are `warning:` lines on stderr, exit 0, also under `--json`. Rejected: error rows inside the array.

#### 2026-12-22T03:15:22Z

*xinbox-1*

Milestone: tests, docs and help written; `cargo fmt --check` and the clippy git lint are clean; `tests/farms.rs` (4 new tests: `--farm` headings and filters, `--all-farms` from outside any farm, JSON keys, an unreadable farm and a directory with no farm) and `tests/json_contract.rs` pass. `CONTRACT` is now 6.

Docs touched: the `inbox` section, the JSON table and the `api` example in `docs/cli.md`; the `inbox` row of `README.md`; the clap help of `inbox`. The skills are unchanged (no procedure changed).

Running the full `cargo test -p yaks` gate now, then `yaks verify yaks-01ba` (its verify command is that same `cargo test -p yaks`).

#### 2026-12-22T03:26:04Z

*xinbox-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-22T03:26:12Z

*xinbox-1*

Evidence summary:

- `yaks verify yaks-01ba` recorded PASS (`cargo test -p yaks`, all suites ok); the separate gate run `cargo test -p yaks > target/gate.log` also ended `EXIT 0` (62 suites ok).
- `cargo fmt --check` clean; `cargo clippy --bin yaks --locked -- -A clippy::all -D clippy::disallowed_methods` clean.
- Real machine: `./target/release/yaks inbox --all-farms` listed 9 farms (canon, gnusto, hearth, joel, potemkin, schism, somation, surveyor, toque, yaks) in about 1.2s, each under a `<name> (<checkout>)` heading.
- Scratch tests: `--farm` (two farms, from outside any farm, `--for`/`--herd` applied in each), `--all-farms`, JSON keys (`farm`, `farm_path`, `checkout`; absent on a plain `inbox`), a farm on schema 999 (warning, exit 0) and a directory with no farm.
- Docs-parity grep across `docs/`, `README.md`, `.agents/skills/`, `src/` for `all-farms|inbox --farm`: `docs/cli.md` (inbox section, JSON table), `README.md` (inbox row), clap help. Skills unchanged (procedure is the same).

#### 2026-12-22T03:26:13Z

*xinbox-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAMVivpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-22T03:26:13Z

*xinbox-1 · kind: change*

yaks inbox --farm <dir>... and --all-farms list the inboxes of several farms, each row naming its farm and checkout (JSON contract 6)

#### 2026-12-22T17:06:00Z

*herd-links · kind: landed · commit: 69d2d49f4f0b395ed422a99fe76b21b6c60c9d87 · source: 35055bebb3bc7a3c1f422310766298fd06fe3ec3 · branch: main*

landed: [69d2d49f](https://github.com/joelgwebber/yaks/commit/69d2d49f4f0b395ed422a99fe76b21b6c60c9d87) yaks-01ba: yaks inbox --farm/--all-farms: inbox rows from several farms, each naming its farm
