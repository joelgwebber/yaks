# yaks

A task tracker made of markdown files. Each task (a **yak**) is one file with
YAML frontmatter. The files live on their own git branch, so every checkout of
your repo shares one live task list and your code branches carry no task churn.
No database, no daemon, no server: one self-contained binary.

```text
yaks branch  ->  ~/.local/share/yaks/farms/<repo>-<hash>/   (the branch root)
  config.yaml
  yaks/yaks/yaks-1a2b.md     one file per yak; `status: hairy|shaving|shorn|dead`
  yaks/yaks/yaks-1a2b/       its attachments
```

## Install

**npm** (prebuilt binary for your platform; the command is `yaks`):

```sh
npm i -g @j15r/yaks     # then: yaks --help
# or zero-install:
npx @j15r/yaks list
```

**From source** (needs a Rust toolchain):

```sh
git clone https://github.com/joelgwebber/yaks
cd yaks
cargo install --path .   # installs to ~/.cargo/bin
yaks --help
```

Re-run `cargo install --path .` to pick up local changes. If you also have the
npm package installed, put `~/.cargo/bin` ahead of npm's bin directory on your
`PATH` so your local build wins. `cargo build` / `cargo test` are the usual
inner loop (`./target/debug/yaks`).

## Quick start

```sh
cd my-repo
yaks init                  # farm on the `yaks` branch + the agent skills
yaks create "Wire up the login form" --type feature --priority 2
yaks list
yaks shave <id>            # start work  (hairy -> shaving)
yaks shorn <id>            # finish      (shaving -> shorn)
yaks commit                # commit hand edits (each yaks write commits itself)
yaks sync                  # pull + push it (or `yaks private` to keep it local)
```

**Shave** a yak before you work on it, **shear** it (`shorn`) when it's done.
A farm groups yaks into **herds** by id prefix (`yaks create --herd web`); a
parent with its descendants is a **family**.

## Concepts

**States are adjectives, verbs are transitions.** A yak is *hairy* (todo),
*shaving* (in progress), or *shorn* (done); *slaughtered* yaks are `dead`,
hidden from normal queries. You **shave** (hairy→shaving), **shear** / mark **shorn**
(shaving→shorn), **regrow** (shorn→hairy), **slaughter**, and **revive**.

**Task file.** Frontmatter for metadata, the markdown body for the description:

```markdown
---
id: yak-a1b2
title: Wire up the login form
status: shaving        # hairy | shaving | shorn | dead
type: feature          # bug | feature | task | idea
priority: 2            # 1 urgent … 5 lowest (default 3)
created: "2026-02-16T10:00:00Z"
parent: yak-c3d4       # optional; only on child tasks
depends_on: [yak-e5f6] # optional
tags: [auth]         # optional
source: https://…      # optional external issue URL
prs: [https://…]       # optional pull-request URLs (a list)
---

Longer description goes here.
```

IDs are flat and stable (`{prefix}-{4hex}`). Hierarchy lives in the `parent:`
field, not in the ID. Dependencies are ids in `depends_on:`; a yak is *ready*
when all of them are shorn (or dead), and *tangled* otherwise.

## Commands

`yaks --help` lists the commands in five groups (Yaks, Find, Documents and
links, Coordinate, Farm); `yaks <command> --help` lists every flag a command
takes. Three flags are global, before or after the command:
`-C <path>` (like `git -C`) runs it as if started in `<path>`; `--as <actor>`
attributes its writes; `--json` asks for machine output (refused by a command
with no JSON form).

**Yaks**

| Command | What it does |
|---------|--------------|
| `yaks create` | Create a task; the title is positional (`yaks create "Fix login"`). Flags: `--type`, `--priority`, `--parent`, `--tags` (comma- or space-separated), `--depends-on`, `--source`, `--key <url>` (find-or-create by `source:`: an existing yak in any state is returned, nothing is made), `--pr` (repeatable), `--description` (`-` reads stdin; `--description-file PATH`), `--json` (emit the new id + file path) |
| `yaks update <id>` | Change fields/tags, add/remove pull requests (`--pr URL`, `--remove-pr URL`), set `--description` (replaces the description, keeps the notes), or append a `--note` (`-` reads stdin; `--note-file PATH`: multi-line markdown without shell quoting; `--commit [REV]` records a pushed code commit on it) |
| `yaks shave <id>` | hairy → shaving (alias: `work`) |
| `yaks shorn <id> [--change "<line>"\|--no-change]` | shaving → shorn (alias: `close`); the change line is a `kind: change` note |
| `yaks regrow <id>` | shorn → hairy (alias: `reopen`) |
| `yaks snooze <id>… [--to +2d]` | move an open yak's `due:` (`+Nd`, `+Nw` from today, or a date; default `+1d`), leaving a note |
| `yaks context [--limit N] [--json]` | one read-only digest to start a session from: the farm and its sync state, who you are, the yaks you hold, the inbox, what is ready and overdue, what to read |
| `yaks tick [--dry-run] [--within 3d] [--json]` | the scheduling round you kick off by hand: `regrow-due`, then one report: what regrew or was held, overdue and due-soon yaks, the inbox (human and agent), stale claims, a `check` count. Never syncs, runs commands or notifies |
| `yaks regrow-due` | reopen every shorn yak with `every:` (an ISO 8601 duration, e.g. `P1W`) whose next occurrence has arrived; sets the next `due:`; idempotent (`--dry-run`, `--json`). With `create`/`update --due DATE --every DURATION` and `list --due [--before DATE]` (open dated yaks, and shorn recurring ones at the date they regrow, marked `regrows DATE`); an open yak past its `due:` is `overdue` |
| `yaks slaughter <id>` / `revive <id>` | set the status to / from the hidden `dead` (`slaughter --family` also takes hairy and shaving descendants; shorn ones stay shorn) |
| `yaks dep` / `reparent` | edit dependencies / move under a new parent |
| `yaks bulk` | Apply one field edit (and/or reparent, and/or `--request <kind>`) to every yak matching a filter. **Dry-run by default** — pass `--yes` to apply (`--commit` is the old name). Requires a filter *and* a mutation flag |

**Find**

| Command | What it does |
|---------|--------------|
| `yaks list` | List tasks; filter by `--status/--type/--priority/--tag/--search`, `--where key=[op]value`, `--ready`, `--tangled`, `--parent-of`, `--all`; `--kind dok\|session\|source` lists those documents through the same filters; `--view <name>` starts from a saved view |
| `yaks view list\|show\|save\|rm` | Named views, shared with the TUI's tabs: `view save <name>` takes `list`'s filter, `--sort`, `--tree`/`--group`, `--family` flags and `--pin` (a tab); `view show <name>` prints one as those flags; built-ins are listed read-only; `yaks list --view <name>` applies one |
| `yaks show <id>` | Full detail for one task, with parent + children |
| `yaks refs <id>` | List what a task points at (parent, deps, and in its text every link to a yak, short or path form, and bare id mention), flagging any that dangle; `--incoming` lists what points AT it instead (children, dependents, mentions in titles/descriptions/notes, each saying how; then the doks and session notes that link it; `--json`) |
| `yaks inbox` | The `needs` queue, two sections: awaiting a human (`replied` marks a plain-note reply that skipped `answer`) and awaiting an agent (marked `answered` or `requested`); `--for human\|agent`, `--json`; `--farm <dir>` / `--all-farms` list several farms, each row naming its farm |
| `yaks next` / `tangled` | ready tasks / dependency-blocked tasks |
| `yaks search <q>` | search yaks (or `--kind dok`) with a query: whole words, accents and case ignored, `"phrases"`, `-word`, `tag:`/`status:` scopes; best match first, dead yaks included; `list`/`search --sort modified\|created\|priority\|due\|title\|key` orders by one key (`modified`: newest change first) |
| `yaks find <pattern>` | full-text search over yak bodies and notes, doks, sources' text and sessions, with the same query as `search` (or `--regex`): `path:line: text` per match; `--path`, `--kind`, `--regex`, `--json` (exit 1 when nothing matches) |
| `yaks log` | timestamped notes and status moves across a filtered set, oldest first (an activity log); `--since`/`--by`/`--kind`/`--grep` narrow it |
| `yaks stats` | task statistics |

**Documents and links**

| Command | What it does |
|---------|--------------|
| `yaks path [<id>…]` / `path <filters>` | each yak's (or document's, by farm path) current absolute file path (for a precise `git add`); no arguments: the farm root in use |
| `yaks show\|update\|mv\|refs <id-or-path>` | the verbs take a yak id or any document's farm path (`doks/x.md`, `sessions/…`, `sources/YYYY/MM/<id>`): `show <path>` prints the document and its hash, `update <dok>` edits its fields and body (`--set`, `--old/--new`, `--if-hash`; `dok set` is the old spelling), `mv <id> <new-id>` renames a yak (old: `rename`) and `mv <dok> <path>` moves a dok, links following |
| `yaks attachment list\|rename\|promote <owner>` | the attachments of a yak, dok or session note: list them, rename one (links follow), make one a source (old: `rename-attachment`, `promote`) |
| `yaks archive <path>…` / `unarchive` | take doks and sources out of search, listings and agent context into `.archive/`, keeping them readable by path; bring them back |
| `yaks peek <link>` / `url <link>` | print just what a link names (lines, a section, a dok's head); its web URL on the repository's host |
| `yaks source set <id> [--title <title>] [--text <file>]` | correct a source in place: its title (the file keeps its name; `source add` of the same bytes keeps the old title and says so) and/or its text, the body (a scan OCR'd later) |
| `yaks source mark <id> (--uncited <why>\|--superseded-by <id>\|--clear)` | keep a source on purpose: sets the `uncited:` / `superseded_by:` mark in its file that `yaks check` honours |
| `yaks dok define <kind> --field name=type[!]...` | write or extend a typed kind's `schemas/<kind>.md` (`!` = required; `--title`, `--description`, `--stale-after`; `--replace` to change an existing field's type) |
| `yaks session note\|touched\|list\|promote` | session notes: a short account of a working session under `sessions/`, its `## Saved` written from the yak notes and doks you wrote; list the unreviewed and mark them reviewed (the `yaks-session` and `yaks-upkeep` skills) |

**Coordinate**

| Command | What it does |
|---------|--------------|
| `yaks ask <id>` / `answer <id>` | Block a yak on a human (sets `needs: human`, drops it from `next`) / answer it (sets `needs: agent`, so the answer cannot get lost; `--done` clears instead), each recording a `--note` |
| `yaks request <id>` | Hand a yak to an agent with no prior question (sets `needs: agent`, recording the `--note`, or a canned `--kind tidy\|summarize` instruction); refuses a yak awaiting a human |
| `yaks pickup <id>` | An agent takes on a yak awaiting it (answered or requested): clears `needs: agent` with an attributed note (`--drop-request`: removes a done request's note instead). The only thing that clears it |
| `yaks wait` | Block until the inbox has something (`--for human\|agent`, filters), then print it like `inbox`; `--timeout 10m` exits 2 when nothing came, `--new` ignores what was already there |
| `yaks sheds [--all]` | who is working on what, read from the farm alone: one row per actor (the `[actor]` stamp on notes and moves), so a synced farm reads the same on every machine. Per actor: `shaving` the yaks it holds the claim on (the most recent writer since the yak moved into `shaving`, or the `for:` of that move), `asking` its yaks with `needs: human`, `recent` the others it wrote (newest first, status now), and `active` (wrote within 2 hours) / `stale` (holds a shaving yak, quiet longer) / `idle`. Each actor's latest checkpoint branch shows as `branch <b> @ <sha> (<ago>)`. A first line says how far the farm branch is ahead of or behind its upstream, when the upstream last changed and when this farm last fetched (never fetches). Idle actors with no claim and no ask are only counted unless `--all`. Read-only; `--json` (`farm`, `sheds[]` with `checkpoint`, `working`, `asking`, `touched`) |
| `yaks whoami [--set <name>]` | the actor this checkout's notes are stamped with, and why; `--set` stores one per checkout, so fresh shells keep it |
| `yaks brief <id> --as <name>` | print the worker brief for a yak: the actor prefix, the gate (`verify:`), how to finish, how to ask |

**Farm**

| Command | What it does |
|---------|--------------|
| `yaks commits <id>` | Show the git commits linked to a yak — shas recorded in its notes (`yaks land` writes them), those naming its id in the code repository you run it from (all branches), then the yak file's own history on the farm. A branch the notes record (`--meta branch=<b>`) is listed with its commits since the base and the recorded checkpoint marked, from the remote-tracking ref as of the last fetch; `--fetch` fetches it first; `--json` |
| `yaks release changes [<range>]` | What a release's commits name: shorn yaks with a change line by section, shorn yaks with none (gaps), open yaks the commits name, commits naming no yak. The range is `A..B`, a tag `T` (previous release tag..`T`), or the latest tag..`HEAD`; release tags are `v*` unless `git config yaks.releaseTags`. `--check` exits 1 on a gap; `--json` |
| `yaks release changelog [-o <file>] [--release <version>]` | A Keep a Changelog file for the checked-out branch, projected from the farm's release doks: the release tags `HEAD` reaches (newest first) plus `Unreleased`, headings demoted, farm links as web URLs (plain text when the farm is not pushed), pinned images as the host's raw URL. `-o CHANGELOG.md` writes it (commit it with the version bump); `--release vX.Y.Z` prints one section, the GitHub Release body |
| `yaks release dok <version> [<range>] [--dry-run]` | Write the release's dok, `doks/releases/<version>.md`: kind `release`, a placeholder for the headlines, and a generated block of its change lines by section (families nested, each entry linking its yak; shorn yaks with no line under `Not described`). A rerun rewrites only the block; `yaks check` flags a stale one. The range is the version's tag range, else the latest tag..`HEAD`, else `<range>` |
| `yaks rollup` | group yaks by the external issue they roll up to (`--keys` for a PR body) |
| `yaks doctor` | read-only farm-integrity check (an invalid `status:` value, one id in two yak files, dangling parent/dep refs, `needs:` out of step with the latest ask/answer/request/pickup note); exits non-zero on problems, so it's CI-usable. `--json` for machine output |
| `yaks doctor --strict` | also flags shorn yaks with no recorded note — a shear without evidence (the evidence-before-shear rule) |
| `yaks check` | read-only upkeep check on doks and sources: doks past `stale_after`, sources no dok or yak cites, dok kinds that differ only by plural or hyphens, doks citing `code:` paths with commits since their `verified:` date (pinned citations are snapshots), plus doctor's broken links, schema mismatches and merge conflicts; exits 1 on a finding. `--json` for machine output |
| `yaks preflight [<id>...]` | read-only landing check: each shorn yak's `verify:` last PASSed, no invalid `status:` or duplicate id, no merge conflict in the farm; `--push-main` also checks `local` is the human's checkout |
| `yaks api [--json]` | the yaks version and the `--json` contract number a harness checks at start (the shapes are in [`docs/cli.md`](docs/cli.md#json-contract)) |
| `yaks status [--check] [--json]` | the farm's uncommitted changes, one line per yak, and whether its branch is published / ahead / behind |
| `yaks sync` | commit, pull (a merge driver merges two machines' edits to one yak or dok field by field; prose both changed keeps conflict markers, listed by `yaks conflicts`; two machines that minted one id for different yaks get the local one renamed) and push the farm branch; never pushes a private farm |
| `yaks weight` / `yaks lfs` | what the farm costs each clone of the repository; store its images, PDFs and archives in Git LFS |
| `yaks private [--off]` | keep the farm on this machine: `sync` never pushes it, a `pre-push` hook refuses a manual push |
| `yaks init [--farm <checkout>]` | start the farm branch (or share another repo's) and install the skills |
| `yaks commit [-m <msg>] [--as <actor>]` | commit the farm on its branch with a generated message (`yaks: shorn yaks-abc1; updated yaks-def2`); `--as` stamps it with a `Yaks-Actor` trailer so an agent's hand edits are attributed to it; never pushes |
| `yaks scan-ids [file]` | flag real yak-ids in text (file and/or stdin) — a leak check for a pre-commit / PR gate; exits non-zero if any are found |
| `yaks tui` | open the interactive terminal UI |

Add `--json` to any query command for machine-readable output; the document shapes are a [contract](docs/cli.md#json-contract) (`yaks api --json` says which). The
state-transition verbs (`shave`, `shorn`, `regrow`, `slaughter`, `revive`) plus
`update` and `reparent` accept **multiple ids** and apply the same change to
each. Every write takes `--as <actor>` to attribute the note, move or farm commit (falling back to
`$YAKS_ACTOR`, then the checkout's `git config yaks.actor` from `yaks whoami
--set`, then the harness identity, then the git user). Every move appends
a `moved: <from> -> <to>` entry to the yak, stamped like a note.

`yaks bulk` is a filter-driven mass edit: the standard query filters
(`--status`, `--type`, `--priority`, `--tag`, `--search`, `--where`, `--ready`,
`--tangled`, `--needs`, `--run-on`, `--parent-of`) *select* the set, and a mutation flag
(`--add-tag`, `--remove-tag`, `--set-priority`, `--set-type`, `--set`, `--unset`,
`--reparent`, `--unparent`, `--request tidy|summarize`) *applies* the change to each;
`--kind dok` edits doks the same way (tags, type, `--set`/`--unset`). It is
**dry-run by default**: without `--yes` it just prints the matched set and
the intended mutation, changing nothing. It refuses to run without at least one
filter flag (so it never touches the whole farm) and without at least one
mutation flag. It only edits fields, reparents and queues requests (skipping a
yak awaiting a human) — no state transitions (use `shave`/`shorn`/etc. for
those). Example: `yaks bulk --tag auth --set-priority 1 --yes`.

## Interactive TUI

`yaks tui` opens a full-screen browser over the farm — views by state, a detail
pane, inline create/edit, dependency and reparent pickers, search, and an
embedded modal editor (the `vim` or `standard` key family, per your `config.yaml` or the farm's). It
auto-refreshes when the files change underneath it, so it stays in sync if you
(or an agent) edit yaks from elsewhere. It takes the mouse too (wheel scroll,
click to select / open / switch view). Mark rows with `m` for a bulk state
change over the selection; `a` answers a yak awaiting a human, or else requests agent work on it (both hand it to an agent: `needs: agent`), and `Q` asks a question;
`/` is one global query: it follows you from tab to tab, highlights the
matching rows (`n`/`N` step through them; `z` narrows the list to them, as All
does from the start), matches doks and sources by their text too, and shows on the tab row with its count in the
**All** view (every yak, dok and source, newest change first); `s` (or a click on that count) widens the search to All as a tree, each match under its parents;
and an **Inbox** view lists every yak with a `needs` value, each flagged inline
with a ⏳ badge and a warning accent (awaiting a human) or a ✅ badge (answered or
requested, awaiting an agent). A **Doks** tab is a tree of the farm's doks,
sources and session notes by directory, opens them rendered (links between doks
followed, with a peek of the target), and edits or creates doks in place, and a
**Sheds** tab groups the yaks by each worker (actor) in the farm that has been
writing them, each worker's yaks a tree that `F` widens to their families
(`yaks sheds`, refreshed in the background).

![The yaks TUI list view: a parent yak with children across statuses, tags, a dependency, and a ⏳ needs badge](docs/assets/tui-list.svg)

Open a yak (`l`) for its metadata, relations, description and attributed notes:

![The yaks TUI detail pane for a yak awaiting a human, with attributed notes](docs/assets/tui-detail.svg)

These screenshots are rendered headlessly, and the same machinery lets an agent
drive the TUI: `yaks tui --headless` reads one action per line on stdin (keys, and
mouse clicks, drags and scrolls) and prints a text snapshot after each, via [toque](https://github.com/joelgwebber/toque) (its
README walks through a short session). `?` shows the keys of the current
context in a popup, grouped, where a key you press runs it (a second `?` opens
the full reference; `F1` does the same in every editor, listing the editor's keys),
and your own `~/.config/yaks/config.yaml` picks the key family (`keys: standard`
for arrows instead of `hjkl`, emacs-style editors) and rebinds commands with a
`keys:` map. See [docs/tui.md](docs/tui.md)
for the keys and [Customising keys](docs/tui.md#customising-keys).

## Use with an AI coding agent

yaks ships **agent skills** so assistants drive it correctly (shave before
coding, shear when done, keep task state honest, coordinate parallel workers).
They are plain skills — they just shell out to the `yaks` CLI (or `npx`), so
there's nothing to run as a plugin.

Install the skills straight from the binary — no clone required:

```sh
yaks skills install                          # -> ./.agents/skills in the git repo you're in (all ten skills)
yaks skills install --user                   # -> ~/.agents/skills (also the default outside a git repo)
yaks skills install --dir ~/.claude/skills   # any agent's skills dir; --force to overwrite
yaks skills status                           # current / stale / edited, same directory rules
```

Inside a git repo the default is project-local (`.agents/skills` in the repo's
top-level), so agents working in the project find the skills and you can commit
them; it prints where it wrote. Project-local installs are never updated behind
your back, but an ordinary `yaks` command tells you (one stderr line, once per
yaks release per checkout) when they are `stale`; `yaks skills status` and
`yaks doctor` say it any time, and you re-run `yaks skills install`.
`YAKS_SKILLS_AUTOSYNC=0` silences the notice.
`--user` / outside a repo, `~/.agents/skills` is the **cross-client convention**:
the [Agent Skills](https://agentskills.io) client-implementation guide tells
agents to scan it in addition to their own native directory, so one install
reaches every compliant client. (The spec defines the `SKILL.md` format, not
where skills live — there is no official installer.) **Claude Code is the
exception**: it reads `~/.claude/skills` and does *not* scan `.agents`, so
install there explicitly with `--dir`.

It shells out to the `yaks` binary (or `npx @j15r/yaks`), so make sure one of
those is on the agent's `PATH`.

Prefer a universal, multi-agent skills manager? The skills are plain
spec-compliant `SKILL.md` files, so [openskills](https://github.com/numman-ali/openskills)
installs them too (note it uses `.agent/` — singular — for its `--universal`
mode, which is its own convention rather than the `.agents/` one above):

```sh
npx openskills install joelgwebber/yaks
```

### In the Pi coding agent

`pi install npm:@j15r/yaks` adds an extension to [Pi](https://pi.dev): the farm's counts in Pi's
footer, a digest of the farm (`yaks context`) in the first prompt of a session, `/yaks <yak | dok | view>`
to open the yaks TUI on what you name (in a tmux or Rex split beside Pi, over the conversation, or
full-screen, in the order you choose, with completion from what the conversation mentions), the
yaks the session holds above the editor, and clickable yak links. It runs the `yaks` on your `PATH`, so install the command too. See [docs/pi.md](docs/pi.md).

## Where the farm lives

The farm is an orphan branch (`yaks`) whose root is the farm (since schema 9, so
GitHub and similar hosts render it: browse the branch, links follow), checked out once
per machine under `~/.local/share/yaks/farms/`. Every checkout of the repo
(the main one, git worktrees, agent clones, and Delta's own copy of the repo,
which shares it by `origin` URL) finds it, so edits are live everywhere and no
code commit ever contains a yak.

```sh
yaks init                          # new repo: create the `yaks` branch + worktree
git clone <repo> && yaks list      # a clone of a repo with `origin/yaks`: no setup
yaks path                          # which farm am I on?
yaks commit && yaks sync           # commit the farm, then pull + push it
yaks private                       # never push it (a pre-push hook guards it)
yaks init --branch yaks/team-a     # name the farm branch (saved as git config yaks.branch)
```

**Several repos, one farm.** Point a repo at another repo's farm with git
config; it travels with every clone and worktree of that repo, Delta clones
included:

```sh
cd ~/src/web
yaks init --farm ~/src/api --herd web    # sets yaks.farm + yaks.herd
yaks create "Fix the header"             # -> web-xxxx, in ~/src/api's farm
```

`git config yaks.farm <checkout>` / `yaks.herd <prefix>` by hand does the same.
`YAKS_DIR=<dir>` overrides everything for one command (the farm directory, or
a directory containing one). `yaks merge <farm>` folds another farm in.

## Configuration

The farm's settings live in its `config.yaml`:

```yaml
herd: yak              # default herd / id prefix (`yaks init` writes it; `create` errors without one)
default_type: task     # default --type
default_priority: 3    # default --priority
vim_mode: true         # TUI keys: vim (true) or standard (false); a `keys:` family in your own config.yaml wins
inline_images: true    # TUI: draw body images in place (false: a link row)
sync_interval: 5m      # TUI: sync the farm in the background this often (30s, 5m, 2h; 0 or off: never)
timezone: America/New_York  # the farm's calendar: "today", `+2d`, date-only `due:` and what `every:` keeps (IANA name; absent: this machine's zone)
min_version: 0.0.31    # an older yaks warns (and names the upgrade) on every command
```

Repo settings are git config: `yaks.branch` (the farm branch, default
`yaks`), `yaks.farm` and `yaks.herd` (share another repo's farm),
`yaks.private` (set by `yaks private`), `yaks.host` (the kind of a custom
git domain for `yaks url`: `github`, `gitlab`, `gitea` or `forgejo`).

## Contact

Questions, bugs and ideas: [open an issue](https://github.com/joelgwebber/yaks/issues), or write to
Joel Webber at <jgw@pobox.com>.

## License

Apache-2.0.
