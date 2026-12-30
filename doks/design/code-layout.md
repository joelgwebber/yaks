---
type: topic
title: 'Code layout: the module map, and the build internals behind it'
created: '2026-12-14T02:16:07Z'
tags:
- design
- architecture
stale_after: P3M
description: The yaks code base module map and the notes on git calls, deferred commits and the TUI re-read path; read before changing the index, store, git, CLI or TUI modules.
---

# Code layout: the module map, and the build internals behind it

Moved out of `AGENTS.md` ([yaks-113d](/yaks/yaks/11/yaks-113d.md)), which every session reads, so the always-loaded text stays small; the text below is the former "Layout" section and the deeper notes of "Build", unchanged. `AGENTS.md` keeps the invariants, the rules that apply to every change, and a pointer here. Read this before changing the index, the store, git calls, the CLI, or the TUI. The code is the source of truth: a module's own doc comment says more than this page, and this page goes stale (it has a `stale_after`).

## Modules

A single Cargo package (the `yaks` binary). The root keeps a `[workspace]`
table only to exclude the local `.edtui` clone.

- `src/model.rs` — `Status`, `Task`.
- `src/index/` — the derived per-user index over tantivy (yaks-9bcd):
  `Index::{open, refresh, search, candidates, mentions_of, backlinks, outgoing, modified,
  times, scan_times, status}`. It lives in the per-user cache dir (`cache.rs`), never in the
  farm; `refresh` stat-validates each markdown file and writes the changed ones in one
  commit, and takes modified times from an incremental `git log <last>..HEAD` (`git.rs`).
  Text is tokenized by `matcher::tokenize` (`tokenizer.rs`); `schema::VERSION` is bumped
  when what a document holds changes. Commands reach it only through `lookup.rs`, which
  *narrows*: the index names the files that can match (a superset, built from the same
  `Subject::text_fields` a scan evaluates), the command reads those and runs its own
  evaluator, so the answer is the scan's, and any failure or `YAKS_NO_INDEX=1` is a scan
  (`layout::load_skipping`, `query::load_docs`, `links::edges_among`). `tests/index.rs`
  runs each command both ways. `yaks index status|rebuild|clear` is `run_index` in `main.rs`.
  The TUI (`src/tui/indexed.rs`) uses it twice: All is ordered by `Index::times` and `/`
  narrows through `Index::candidates` (`App::matches_query`, the one entry every view's
  query goes through); it is built on a thread (`lookup::refreshed`,
  `App::settle_index`), never on the UI thread.
  **`Mechanical:` trailer:** `autocommit::MECHANICAL_TRAILER` is the one definition; a
  command that rewrites many files without changing meaning takes
  `let _m = autocommit::mechanical("why")` before its farm lock, and the commit it makes
  (per-change, `commit::run_as`, `migrate`) carries `Mechanical: why` beside `Yaks-Actor`.
  The index skips those commits when it dates a file (a rename carries the old time over).
  A new bulk rewrite stamps itself.
- `src/store.rs` — writing yak files (`store::write`), status moves, deps and
  reparenting; it re-exports what was split out of it (yaks-f734), so `store::x`
  still resolves, but new code names the owner: `src/discovery.rs` (finding the
  farm, `farm_git`), `src/layout.rs` (path rules, listing and loading yak files,
  ids), `src/farmconfig.rs` (`config.yaml`, init), `src/farmlock.rs` (the lock
  and its per-change commit), `src/farmschema.rs` (schema number, refusals),
  `src/notes.rs` (the note format), `src/times.rs` (timestamps, durations).
  A yak's or document's attachments are `src/attachments.rs`; commit listings
  (`git_commits`, `farm_commits`) are `src/gitrepo.rs`.
- Links and the lint (the [links plan](/doks/design/writing-links.md)):
  `src/markdown_lint.rs` (findings over prose, `apply_fixes`) and
  `src/lintfacts.rs` (what confirms them: ids, `git ls-files`, one batched
  `git cat-file`), hooked into every writer at `Farm::stored`;
  `src/neighbors.rs` (`neighbors:`, short forms to host URLs and back,
  `Link::Foreign`); `src/farms.rs` (this machine's farms, `yaks farms`,
  lookups by repo URL and herd).
- `src/git/` — the one place a `git` process starts (`git::command`), the
  one registry of git facts (`git::facts`), and the one builder of farm commits
  (`git::write`: a caller passes `Stage`s and never names the plumbing).
- `src/main.rs` — clap CLI + command dispatch. Shared flag sets (`FilterFlags`,
  `PathFlags`, `BodyFlags`, `NoteFlags`) are declared once with a `help_heading`;
  `-C`, `--as`, `--json` are global on `Cli` (`--json` refused where a command has
  no own `json` arg).
- `src/help.rs` — the grouped `yaks --help` (`GROUPS`): a new visible command
  goes in exactly one group (a test enforces it).
- `src/views.rs` — named views: `View`, the built-in table (`default_views`) and the user's saved ones (`load_views`, `save_views`, `upsert`, `remove`, `find`) in `$XDG_CONFIG_HOME/yaks/<hash>/views.json`, the one store `yaks view`, `list --view` and the TUI (`src/tui/views_store.rs` keeps only the working set and the picker's list edits) share; `as_flags` prints a view as the `list` flags that make it. A new facet of a view goes in its `spec_to_json`/`spec_from_json`, once.
- `src/farm.rs` — the core facade the CLI and TUI both call.
- `src/tui/keymap.rs` — the TUI's command table: `Cmd` (dotted names), `Ctx` (a key's
  surface), the static `BINDINGS`, `lookup` and `App::run_cmd`. The non-modal surfaces'
  keys (list, detail, text/image viewers, Doks and Sheds tabs) dispatch through it, and
  the `?` overlay (`help_content`), the `?` popup (`popup_entries`) and the bottom hint
  (`help_hint`) are generated from it: a key change is one edit there. Modal overlays
  are not in it. The mechanism (`Key`, `Family`, `Keymap`, the lookup, overrides, the
  popup and reference layout, the rule checks) is `toque::keys`, shared with canon; a
  change there is made in toque. `Keymap` is the table with the user's `keys:` overrides
  applied (`keymap/overrides.rs`; read from `$XDG_CONFIG_HOME/yaks/config.yaml` by
  `App::with_farm`, never by `App::new`): every read of a key goes through it.
  It also holds the key `Family` (`App::editor_vim()` reads it; there is no other
  copy), and the `?` popup keeps its state in `App::keys_popup`.
- `src/tui/history.rs` — the TUI's one history of locations (`o`/`i`): `Location`,
  `History`, `App::jump` (wrap a jump in it and it pushes the place left),
  `history_back`/`history_forward` and `restore`. A new kind of jump goes through
  `App::jump`; nothing else keeps a back stack.
- `src/tui.rs` (+ `src/tui/`) — the interactive TUI. `tui.rs` is a thin root (the
  `App` struct, the `Focus`/`Overlay`/`PickAction`/`ConfirmAction` enums, the
  `DocPane` (the text or image viewer open in the right pane: `App.doc`, not an
  `Overlay`, so the global keys work with a dok open), the
  constructors, and shared form helpers/consts); behavior lives in focused
  submodules (split out under yaks-b1cc): `render` (all `render_*` + shared render
  helpers), `editor` (edtui glue), `drawer`/`create`/`fuzzy` (overlay forms +
  pickers), `viewmodel`/`detail_nav`/`actions`/`handlers` (the `impl App` split by
  concern, each an `impl App` block using `use super::*`), and `runtime`
  (`run`/event loop/terminal setup) — alongside the existing
  `detail`/`tree`/`content`/`markdown`/`views_store`/`cache` models +
  persistence. `src/tui/headless.rs` is a thin adapter implementing
  `toque::HeadlessApp` for `App`; `src/tui/docshots.rs` renders doc SVGs. The
  whole-frame integration tests + their insta snapshots are central in
  `src/tui/tests.rs` + `src/tui/snapshots/`; shared test helpers live in
  `src/tui/test_support.rs`.
- `src/context.rs` — `yaks context` (yaks-c720): `build` is pure over loaded yaks (so it is tested with
  a fixed clock), `render` the text, `to_json` the contract-7 shape. It reuses the definitions of
  what it summarises (`tick`'s overdue, `sheds`' claims, `status`' sync state, `inbox`, `next`); a
  row is a summary, never a yak document. A command-layer module in `tests/architecture.rs`.
- `src/tui/solo.rs` — the single-yak view (`yaks tui --open <link>`, yaks-c701): `App.solo`
  (`Option<Solo>`), `open_solo`, `solo_expand` (`e`, `Cmd::SoloExpand`), `close_doc_by_key`,
  `solo_refuses` (the list-only commands say so). It is the ordinary app with its list out of
  sight: `render` drops the tab row and forces the pane over the whole area, and the pane *owns*
  its yak (`show_yak_at`), so a yak that changes does not slide the view to another. `--view`
  (`App::start_in_view`) resolves through `views::find`.
- `src/tui/termquery.rs` — the terminal's image capabilities (yaks-4f0b). `Picker::from_query_stdio`
  strands a thread blocked on stdin when the terminal does not answer, which ate the next key; the
  query is made only after a status report (`CSI 5 n`, wrapped for tmux as the library wraps its
  own) is answered. Fd 0 cannot be swapped under it (the library takes termios from fd 0;
  crossterm's reader has registered it). `tests/tty.rs` drives the real binary on a pty.
- `src/tui/row.rs` `Frame::fitted` and `render_tabs` — the narrow-pane layout (yaks-c686): under 72
  columns a yak row drops the type and caps the key, under 46 no key; tabs that do not fit shrink to
  icons, farthest from the active one first.
- `npm/yaks/extensions/` — the Pi extension, TypeScript, shipped in the launcher package with no
  build step (Pi loads `.ts` with jiti). `yaks.ts` wires Pi (footer, `/yaks`, digest, widget, link
  rewriting); the rest is pure so `node npm/yaks/test-extension.mjs` loads it without Pi: `open.ts`
  (request line, view-or-link, placement order, pane commands, completion), `digest.ts`, `claims.ts`,
  `links.ts`, `status.ts`, and `embed.ts` (the toque embed stream painted by Pi, kept for
  experiments). It reads the farm only through `yaks ... --json`. There is no typecheck in CI
  (yaks-5c24): `tsc` against Pi's own `.d.ts` is clean today. Design: `/doks/design/pi-integration.md`.
- `toque` — library to drive any ratatui app headlessly (inject keys, capture
  LLM-/test-legible plain-text snapshots, and render frames to SVG for visual
  inspection). Extracted from yaks; now lives at
  <https://github.com/joelgwebber/toque> and is a git dependency (fix it
  there, then `cargo update -p toque`). The farm dok
  `/doks/research/tui-style-eval.md` archives the now-retired text
  style-encoding research.

## Build internals: git calls, deferred commits and the TUI's re-read path

A call on the farm's own worktree, or on the plumbing that builds its commits,
uses `git::farm_command`, which adds `-c core.fsmonitor=false` (yaks-df12): yaks
writes a file and asks git about it at once, and with fsmonitor on git waits
for the daemon to see the write (about 0.6 s per write on a 1500-file farm, and
a `status` that can miss the file). A call on a user's code repository keeps
their config. The farm helpers that use it are `changes::git`,
`autocommit::git_in`, `git::write::git_in` and `index::git::run`.

The TUI commits a write on a worker thread (yaks-768f): `farmlock::FarmLock`'s
`Drop`, when `autocommit::set_deferred` is on (the interactive TUI only, set in
`main.rs`; the CLI and `--headless` commit before they return), hands the lock
file and the snapshot to a worker that runs the same `autocommit::finish` and
then lets go. The commit is still made under the lock, so the next write, `yaks
commit`, `yaks undo` and a sync wait for it; the change is in its file before
the commit, so a crash loses only the commit. Two things follow for new code:
the `Mechanical:` stamp is per thread, so `Snapshot` carries it to the worker; and
anything that reads the farm's git state right after a write must check
`Farm::commits_pending` (the TUI's chip does; it is read when the commit has
landed, `App::settle_commits`) or take the lock, which is waiting for the commit.

The TUI re-reads the farm only through `App::apply` (`src/tui/refresh.rs`),
which takes a `ChangeSet` (`src/changeset.rs`) and re-reads what its `scope`
says: a handful of yak files by id (`Farm::refresh_yaks`, no other yak and no
doks read), else the whole farm. The watcher's paths and a writer's own set
(`ChangeSet::yaks(root, ids)`) go the same way, so a handler that knows which
yaks it wrote should say so instead of `apply_write` (which is "everything").
Lock and temp files are not changes. A path that is not a yak's file is the
whole farm, never a guess.
