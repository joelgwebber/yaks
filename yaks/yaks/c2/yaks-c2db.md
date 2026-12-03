---
id: yaks-c2db
title: 'Named views from the CLI: yaks view list, show, save, rm and list --view'
status: shorn
type: feature
priority: 3
created: '2026-12-01T19:58:03Z'
parent: yaks-fe9e
depends_on:
- yaks-9c3e
tags:
- cli
---

Phase C of [yaks-fe9e](/yaks/yaks/fe/yaks-fe9e.md), after phase B. See §7 of the [navigation design](/doks/design/navigation.md). Saved views store all four lens parts and every facet. Where the file lives: [yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md).

#### 2026-12-03T00:39:21Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-03T00:39:23Z

*sched-1*

Claim (yakherd `nav-design`), batch 5. Owner: worker `views-1` (claude-sonnet-5-5), base `5e48975c`. Joel agreed (Q7 on [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md)): the CLI can create and edit saved views; showing one in a running TUI is [yaks-5ac3](/yaks/yaks/5a/yaks-5ac3.md), later.

Scope:

- **Move the views store into the library.** `src/tui/views_store.rs`'s read/write of saved views (with lens: scope, arrange, sort, family, every facet) goes to a module the CLI can use (`src/views.rs`), and the TUI calls it. It is the same file in the same place (`$XDG_CONFIG_HOME/yaks/<hash>/`), so no migration. Moving it to per-user state is [yaks-0ef9](/yaks/yaks/0e/yaks-0ef9.md), not this.
- **`yaks view list|show|save|rm`.** `save <name>` takes the same filter, `--sort`, `--tree`/`--group` and `--family` flags as `list`, plus `--pin` (it gets a tab). `show` prints the view as flags.
- **`yaks list --view <name>`** applies a saved view's lens; explicit flags override its parts.
- Built-in views are listed (read-only; `rm` refuses them).
- `--json` on `view list`/`show`.
- A new command group entry in `src/help.rs`; `docs/cli.md`, `README.md`, the `yaks` skill.

Out of scope: the TUI's query, highlight and keymap (worker `hl-1`); the property editor; where the file lives.

Evidence: tests (save then `list --view` gives the same rows as the flags; the TUI loads a CLI-saved view, through the shared store; `rm` refuses a built-in); a CLI transcript on a scratch farm; a headless frame showing a CLI-saved pinned view as a tab (attach); gate; fmt.

#### 2026-12-03T00:52:57Z

*views-1*

Start (views-1, claude-sonnet-5-5).

- date -u: Thu Dec  3 00:40:02 UTC 2026
- yak file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/c2/yaks-c2db.md`
- checkout (top-level): `/Users/joel/src/yaks/.delta/worktrees/vhk2w4d3px3p/yaks`, branch `main`
- base commit: `5e48975c44cb57f235061af61bb123b08e6959d2`

Read the claim and §7 of the navigation design. Plan: `git mv src/tui/view.rs src/views.rs` (the `View` type and the built-in table are what the store reads and writes, so they go with it) and fold the store's read/write, paths and legacy-key adoption in; `src/tui/views_store.rs` keeps the working set, the picker's list mutations and a call to the shared adoption. The TUI keeps its `view::` paths through `use crate::views as view`. Parallel worker `hl-1`: I do not touch `keymap`, `history`, `row.rs` or the query code.

![c2db-tab](yaks-c2db/c2db-tab.png "Headless TUI, 130x32 (scratch farm, XDG_CONFIG_HOME in a temp dir): cli-bugs and cli-tree were saved with 'yaks view save ... --pin' and are tabs after the built-ins; cli-tree is active and shows the same 4 rows as 'yaks list --view cli-tree'.")

![c2db-tab](yaks-c2db/c2db-tab.svg "Same frame as SVG.")

[frame-text](yaks-c2db/frame-text.txt "Text frame of the same state (focus=list view=cli-tree rows=4).")

#### 2026-12-03T01:34:21Z

*views-1*

Progress (views-1): library move and CLI are in; docs, gate and the final commit remain.

- `git mv src/tui/view.rs src/views.rs`; the store (read/write, paths, legacy-key adoption, reconcile) is in it, and `src/tui/views_store.rs` keeps the working set and the picker's list mutations. The TUI keeps `view::` through `pub(crate) use crate::views as view`. Same file, same place, same format; the spec now also stores `source`, `wheres`, `paths`, `run_on` (absent keys read as unset, so an old file loads unchanged).
- `yaks view list|show|save|rm`, `yaks list --view NAME` (new `ShapeFlags` carries `--kind/--due/--sort` so `list` and `view save` share them).
- Tests: `src/views.rs` unit tests (facet round trip, upsert/find/remove, flags, file round trip) and `tests/views.rs` (save then `list --view` equals the flags as text and JSON; flag override; built-ins read-only; show/save/rm; the headless TUI loads a CLI-saved view).
- Attached: headless frame with a CLI-saved pinned view as a tab.

[transcript](yaks-c2db/transcript.txt "CLI transcript on a scratch farm (config/data/cache dirs in a temp dir): view list/save/show/rm, list --view equal to the flags, overrides, built-ins refused.")

#### 2026-12-03T01:39:01Z

*views-1*

Decision: the store moves with `View` into `src/views.rs` (a `git mv` of `src/tui/view.rs`), not into a store module that imports `tui::view`. Rejected: a new `src/views.rs` beside `tui/view.rs` (the CLI would depend on `tui`, and the built-in table and the store are one concept); a `Lens`-only store (the file holds names, pins and order too).

#### 2026-12-03T01:39:02Z

*views-1*

Decision: `list --view` takes the view's parts and each flag given replaces its own part: a facet's list or text replaces (`FilterSpec::over`), a switch only turns on, `--tree`/`--group` replace the arrangement, `--sort` the sort, `--family` the family of the view's tree. Rejected: flags that add to the view's facets (no way to widen a view); an error when a flag and a view disagree (an agent would not know which wins).

#### 2026-12-03T01:39:03Z

*views-1*

Decision: the saved spec gains `source`, `wheres`, `paths` and `run_on` (the design says "every facet"); a file without them reads them as unset, so there is no migration, and the TUI drawer already keeps `wheres`/`paths` and drops `source`/`run_on` as before. Rejected: dropping them on save (a CLI-saved view would silently lose its `--where`).

#### 2026-12-03T01:39:04Z

*views-1*

Decision: a view's scope is yaks, every kind or the documents, so `view save --kind dok` alone is refused with the one accepted set spelled out. Rejected: adding a kind list to the lens (a new facet in the TUI model, hl-1's area and out of scope) or mapping `--kind dok` to Docs (it would silently list sources and sessions too).

#### 2026-12-03T01:39:06Z

*views-1*

Decision: `view save` of an existing name replaces that view in place (key, place and tab kept; `--pin` only adds a tab), and a built-in's name is refused, as is `rm` on one. Rejected: erroring on a duplicate (agents re-run `save`), and letting `save` rename or overlay a built-in (the store keeps only name and pin for a built-in, so the flags would be dropped).

#### 2026-12-03T01:39:07Z

*views-1*

Decision: `view show` prints the view as `list` flags (the All view's every-status filter reads as `--all`, which `list --view` and `view save --all` honour), with a `note:` for what no flag says (the Pinned working set, the status order, a direction against the key's default). Rejected: printing the raw stored JSON (not what an agent can paste) and inventing flags for the star order.

#### 2026-12-03T01:39:08Z

*views-1*

Decision: the views file is written through a temp file and a rename, and a write failure is an error in the CLI (`let _ =` in the TUI, as before). Rejected: keeping the TUI's in-place `fs::write` (a CLI run racing a TUI save could leave half a file). Known limit, in `docs/cli.md`: a running TUI holds its own list and rewrites the file when the tabs change, so save from the CLI while no TUI is open; showing a view in a running TUI is yaks-5ac3.

#### 2026-12-03T01:45:11Z

*views-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-03T01:45:56Z

*views-1*

Summary (views-1): `yaks view list|show|save|rm` and `yaks list --view NAME` are in, on one store in `src/views.rs` that the TUI also calls (same file, same place, no migration).

- Gate: `yaks verify yaks-c2db` PASS (its recorded command is `cargo test -p yaks`, all unit and integration tests, including the new `tests/views.rs`). `cargo fmt --check` clean.
- Evidence: unit tests in `src/views.rs` and `src/filter.rs`; `tests/views.rs` (save then `list --view` equals the flags as text and `--json`; flag overrides; built-ins listed and refused by `rm`/`save`; show/save/rm; the headless TUI loads a CLI-saved pinned view as a tab and the picker lists an unpinned one). Attached: a CLI transcript on a scratch farm and a 130x32 headless frame (text, SVG, PNG) with CLI-saved `cli-bugs` and `cli-tree` as tabs.
- Not done, by scope: a running TUI does not see a CLI save until restart, and writes its own list back when tabs change (documented in `docs/cli.md`; yaks-5ac3); the file's location (yaks-0ef9); pre-existing clippy warnings in code that moved are untouched.

#### 2026-12-03T01:45:57Z

*views-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJQCp5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T01:45:57Z

*views-1 · kind: change*

Named views from the CLI: `yaks view list|show|save|rm` and `yaks list --view NAME`, sharing one saved-views store with the TUI's tabs.

#### 2026-12-03T02:27:51Z

*nav-design · kind: landed · commit: ca51198bcf0a9bec0f2809aa156260339a67d377 · source: 03fc1959613c2709aeb06cc235cc956d775bc5b3 · branch: main*

landed: [ca51198b](https://github.com/joelgwebber/yaks/commit/ca51198bcf0a9bec0f2809aa156260339a67d377) yaks-c2db: named views from the CLI (yaks view list|show|save|rm, list --view), one saved-views store shared with the TUI

#### 2026-12-03T02:37:26Z

*sched-1*

Yakherd check (nav-design): landed as `ca51198b`, the full commit `03fc1959` (`b0036f73` was an earlier, partial version of it). On a scratch farm: `view list` shows the 9 built-ins with their flags; `view save nav --parent-of yaks-cdcb --tree --family remaining --pin`, then `list --view nav`, gives the same rows as the flags; `view rm hairy` is refused. `show` leaves out `--family` when it is the default (remaining), by design. Gate: 1905 passed, 0 failed. Joel tested it: 'works a charm'.
