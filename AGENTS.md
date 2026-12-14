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

A single Cargo package (the `yaks` binary); the root keeps a `[workspace]` table
only to exclude the local `.edtui` clone. The module map, with what each owns,
is the farm dok `/doks/design/code-layout.md` (`yaks peek` it before changing
the index, the store, git calls, the CLI or the TUI). What holds for every
change, and is easy to miss:

- **The index is derived.** `src/index/` is a per-user cache read only through
  `lookup.rs`, which *narrows* and lets the command's own evaluator decide, so a
  failure or `YAKS_NO_INDEX=1` is a scan. A new bulk rewrite stamps itself with
  `autocommit::mechanical("why")` (the `Mechanical:` trailer).
- **Git starts in one place:** `src/git/` (`git::command`, `git::farm_command`,
  the commit builder). Writing and reading yak files goes through `store.rs` and
  the modules it re-exports; new code names the owner (`layout`, `farmlock`,
  `farmschema`, `notes`, `discovery`).
- **Keys are one table:** `src/tui/keymap.rs` (`BINDINGS`) generates the `?`
  overlay, the `?` popup and the bottom hint. A new jump goes through
  `App::jump`; the TUI re-reads the farm only through `App::apply`.
- **`toque`** (headless driving of any ratatui app, with SVG frames) lives at
  <https://github.com/joelgwebber/toque>; fix it there, then `cargo update -p toque`.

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

Calls on the farm's own worktree use `git::farm_command` (it turns fsmonitor
off, yaks-df12). A TUI write is committed on a worker thread that holds the farm
lock (`farmlock::FarmLock`), so anything that reads git state right after a write
must check `Farm::commits_pending` or take the lock. The details, and the TUI's
`ChangeSet` re-read, are in `/doks/design/code-layout.md`.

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
the farm (`yaks commit`). Any actor, agents included, syncs it (`yaks sync`)
often: after a note, a shear or a round, not once a session. Code still lands
only on the human's say.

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
