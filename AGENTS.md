# AGENTS.md — yaks

yaks is a filesystem-native task tracker: a single self-contained Rust binary.
Tasks are markdown files with YAML frontmatter at the root of its own branch (before schema 9, under `.yaks/`); a
task's status is a frontmatter field; each yak is one file, `<herd>/yaks/<s1>/<id>.md`
(`<s1>`, a shard: the id's first two digits, one more level per two more; schema 11).

## Invariants

- **Files are authoritative.** Status is a frontmatter field (`status: hairy|
  shaving|shorn|dead`) and each yak is one file at the stable path
  `<herd>/yaks/<s1>/<id>.md` (attachments in `<herd>/yaks/<s1>/<id>/`; one function,
  `layout::yak_rel_dir`, writes the path and one, `layout::yak_path_parts`, reads it); a
  status change edits the
  file in place. (A farm from before 0.0.16, with status directories, refuses
  to open; 0.0.16's `yaks migrate` converts it.) Parentage is a frontmatter `parent:`
  field; ids are flat and stable (any legacy dotted ids are inert — the `parent:`
  field is the only source of hierarchy).
- **Any index is derived.** If a lookup index is added, it must be a per-user,
  rebuildable cache — never committed, never a second source of truth.
- **Mutations hold the farm lock.** Any new `Farm` method that reads then
  writes must take `farmlock::lock` first (`.lock`, advisory, not
  re-entrant: lock once, at the outermost method). It keeps `.lock` in
  `.gitignore`.
- **Don't change the on-disk format lightly.** The farm layout is the
  contract; task files are meant to be readable, greppable, and diffable.

## Farms, herds, families

The vocabulary and the user-facing rules are in the `yaks` skill; this is where
they live in the code.

- **Herds:** per-herd config cascades one level, herd value else global
  (`farmconfig::Config::{default_type_for, default_priority_for, resolve_verify}`,
  `known_herds`). Add new per-herd settings through that cascade. A **family**
  is `view::FamilyScope`.
- **Discovery** (`discovery::discover`): `$YAKS_DIR` (a farm dir), else `git config
  yaks.farm` (another repo's farm branch, `discovery::farm_repo`), else this repo's
  farm branch (`discovery::farm_branch_worktree`; `discovery::farm_branch(root)` says
  whether a root is one). Nothing in a checkout's tree is read: in-tree `.yaks/`
  and `.yaks` pointer files were removed (yaks-a99f). Repo settings are git
  config read through the host repo (`discovery::repo_config`), so Delta clones see
  them. `create` routes a herd as `--herd` > `yaks.herd` > config. Tests use
  `discover_with` (or `Farm::at` for a scratch farm dir), never `set_var`.
- **This repo's farm is the branch `yaks`**, checked out at `yaks path`; `main`
  has no farm files, and no code commit ever contains it.

## Layout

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
- `toque` — library to drive any ratatui app headlessly (inject keys, capture
  LLM-/test-legible plain-text snapshots, and render frames to SVG for visual
  inspection). Extracted from yaks; now lives at
  <https://github.com/joelgwebber/toque> and is a git dependency (fix it
  there, then `cargo update -p toque`). The farm dok
  `/doks/research/tui-style-eval.md` archives the now-retired text
  style-encoding research.

## Build

```sh
cargo build --release
cargo test
```

`.cargo/config.toml` turns `core.fsmonitor` off for every `git` the suite runs
(yaks-798d: with it on, `git status` misses fresh writes under the parallel
suite). `.github/workflows/ci.yml` runs `cargo fmt --check` and the suite on
every push to `main` and every pull request, plus the one clippy lint that
guards the git boundary:

```sh
cargo clippy --bin yaks --locked -- -A clippy::all -D clippy::disallowed_methods
```

Every `git` process starts at `crate::git::command` (`src/git/`), which says
per call what the child inherits of `GIT_DIR`, `GIT_WORK_TREE` and
`GIT_INDEX_FILE`. Any other `Command::new` is a reviewed exception marked
`#[allow(clippy::disallowed_methods)]` with its reason.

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

## Architecture boundaries

The core is being layered (yaks-4df8; the plan is the farm dok
`/doks/design/architecture-boundaries.md`). `tests/architecture.rs` is the
ratchet: it places every top-level module in a layer (vocabulary, git, farm
read, farm writes, the `Farm` handle, commands, frontends) and fails on an edge
that points up, a `Command::new("git")` or a path into `.git/` outside the git
module, a new process-wide `static` cache, a new `read_dir` walker, or the TUI
reaching around `Farm`. No module edge points up (yaks-a19a). Today's other
exceptions are its allowlists, with counts. A
new module goes in `LAYERS`; a new exception is a decision, not a count bump:
use the module that owns the thing instead. When you remove an exception,
lower its count in the same change (the test fails until you do).

## Verifying changes

Verify against the real artifact via the project's lever, not "tests pass"
alone. A TUI change is verified by driving `toque` to the relevant state and
LOOKING at the rendered frame (and via `cargo test -p yaks docshots --
--ignored`, which renders color SVG frames to `docs/assets/`, plus the `insta`
snapshots in `src/tui.rs`). If a change has no lever to see its effect,
`yaks ask` rather than declare it done on faith.

Don't keep that frame to yourself: `yaks attach` the rendered frame to the yak
as evidence (a text frame alongside is welcome, never instead), so a reviewer sees
what you saw. `yaks tui --headless` writes one with `svg target/x.svg` in its
script — the shipped `.agents/skills/yaks` "Evidence before you shear" rule, applied here.
For a durable UI state, prefer a `docshots` scene + a `docs/` embed over a
one-off frame.

To actually *look* at an SVG frame, `yaks render <svg> -o target/svgcmp/x.png`
rasterizes it with the embedded fonts (toque's `png` feature, the TUI image
viewer's rasterizer), the same on every machine. Headless Chrome (recipe in
`docs/tui.md`) remains the check for what a browser, and GitHub, shows.

**Hand the human a build to try.** After landing any significant change, the
main (coordinating) thread installs the landed tree with Cargo, which puts the
binary in `~/.cargo/bin` (a developer who wants a local build to win over an
npm-installed `yaks` puts that directory first on their `PATH`):

```sh
cargo install --path .
```

Never copy a binary anywhere else by hand. Workers never do this (their clones are not what lands); the coordinator does it
once their work is merged and the gate is green, and says so in its report. A
running `yaks tui` keeps the old binary until it is restarted, so say that too
when the change is in the TUI.

## Keeping docs current

A product fact has one home: `docs/` (`docs/cli.md`, `docs/tui.md`,
`docs/README.md`). A user-facing change is not done until its home in `docs/`
**and its own in-app help** (`--help`, TUI keys) are updated, in the **same**
change — never a follow-up. A bundled skill or `README.md` changes only when an
agent's or a newcomer's *procedure* changed; it links to `docs/` and does not
restate it. (A skill is read in other projects, where a link into this repo's
`docs/` cannot be followed, so it keeps the short form and the command to run.)
The mechanics, by kind of change:

- for a CLI change: the clap `--help` text — the `///` doc comments and
  `#[arg(...)]`/`#[command(...)]` help on the command/flag in `src/main.rs`.
- for a markdown rendering change (what the TUI renders, a dialect choice, a
  link form): the `yaks` skill's "Notes and descriptions" section, which is
  how agents learn what to write, plus the notes line in `src/brief.rs`.
  Keep it to the rule an agent needs; the full behaviour lives in `docs/tui.md`.
- for a TUI key/behavior: a binding in `src/tui/keymap.rs` (`BINDINGS`: its
  `Cmd`, keys, help line and, for the common keys, hint label). The `?` overlay
  (`help_content`) and the compact bottom help bar (`help_hint`) are generated from
  the table, so a bound key with a help line is listed; the rows that are not
  bindings (editor keys, files and links, mouse) are the `EXTRAS` there. A key in
  a modal overlay's handler is not in the table: add its row to `EXTRAS` by hand.

**Key bindings.** Every key is a row of `BINDINGS` in `src/tui/keymap.rs`, and
these rules decide where a new one goes (the full text, with the reasons, is in
`docs/tui.md`, "Key families and rules"):

- *Case is a tier.* Lowercase looks and moves; `Shift` changes an existing yak
  (or dok); `Ctrl` is the app and the farm. A command that writes must say so in
  `Cmd::writes` (an exhaustive `match`, so a new command is forced to choose);
  `no_lowercase_key_changes_an_existing_yak` fails when one sits on a lowercase
  key, bar its listed exceptions (`c`, `a`, `m`, `*` add or mark; `r` has a
  prompt). A new exception is a decision: argue it in the test.
- *Two families, chosen once* (`keys: vim|standard`, `Family`). A key that
  belongs to one family goes in `VIM_ONLY` / `STANDARD_ONLY` (toque's, overridable
  per app through `Command::VIM_ONLY`); every command
  keeps a key in both, which `every_command_stays_bound_in_standard_mode`
  enforces. Give a vim-only key an arrow, `PgUp`/`PgDn` or `Home`/`End` beside it.
- *Enter goes in, `Esc` comes out*; `h`/`l` never move between list and pane.
- *One command per intent*, grouped for `?` by `Cmd::group`; the editors' own keys
  are edtui's, listed by hand in `src/tui/keymap/editor.rs` for `F1`.

**Careful with the skills source.** `.agents/skills/` holds this repo's skills
as real files, the only copy (no symlinks: Delta skips symlinked skill dirs).
The explicit `BUNDLED` list in `src/skills.rs`, not the directory, decides what
is embedded and installed (`RETIRED` lists skills it removes); `cargo test -p
yaks skills` guards it. `yaks skills install` refuses to write into a yaks
checkout's `.agents/skills/`, even through a `~/.agents/skills` symlink
(yaks-d8e9). If `git status` ever shows an unexplained `metadata:` stamp in
`.agents/skills/`, `git checkout -- .agents/skills/`.

The other surfaces have no gate, so docs/help parity is part of the change's
evidence: grep for the old name or key across `docs/`, `.agents/skills/`,
`README.md` and `src/`.

## Releasing

`.github/workflows/release.yml` builds the 5-platform binaries and publishes the
`@j15r/yaks` npm packages on a `vX.Y.Z` tag (dry-run on manual
dispatch). See `RELEASING.md`.

## Task tracking

This project tracks its own work with yaks; the `yaks` skill is the workflow.
Repo specifics: never code without a shaving yak; check existing yaks before
creating one; run `yaks next` when unsure what's next. The coordinator commits
the farm (`yaks commit`); publishing it (`yaks sync`) is the human's call.

This is the farm where yaks itself is tracked: upkeep friction with yaks goes
straight into yaks here, not into a `/doks/feedback-to-yaks.md`. Other farms'
feedback doks are collected weekly by yaks-feaf (design: yaks-20fe).

**Design docs and research go in the farm doks, not `docs/`.** A design is a
dok under `doks/design/`, research under `doks/research/` (the `yaks-research`
skill has the how), each linked from its yaks and linking back. Read them with
`yaks dok list` and `yaks peek`. `docs/` is the product's user documentation
only; when a design ships, its user-facing behaviour goes there.

## Delegating to cheaper models

This is the standing instruction: delegate well-scoped yaks to subagents on a
cheaper model without being asked each time (here, `claude-sonnet-5-5`). The
`yaks-coordinating` skill's "Choosing a model" is the rule (what to delegate,
what to keep, why review is the cost). In yaks-a3d2 six Sonnet workers landed
cleanly, but the coordinator's own run of each command found two bugs their
tests missed: the review is part of the job.

- **Brief extras** beyond `yaks brief`: build and use your own binary; the full
  gate; the docs-and-help rule; which `src/main.rs` regions each parallel worker
  owns.
- **Cold-read prose with a cheap model** after a skills change: a scout that
  reads only the skill files and answers scenario questions finds the gaps.
  Trust it to find them, not to pick the fix.
- **`main` is `cargo fmt` clean** (yaks-b89d): run `cargo fmt`, and
  `cargo fmt --check` before landing. A file it rewrites that you never touched
  means someone landed unformatted code: format it in its own commit rather
  than reverting it.
