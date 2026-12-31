# CLI reference

Run `yaks <command> --help` for full flags. `yaks --help` lists the commands in
five groups: **Yaks** (create and move yaks), **Find**, **Documents and links**,
**Coordinate** and **Farm**. A command's own `--help` lists every flag it takes,
each with a line saying what it does: its own under `Options`, then the shared
sets it takes (`Filter`, `Write`, `Output`), then the global ones.

**Global flags** (accepted before or after the subcommand, by every command):

- `-C <path>` (like `git -C`). Every command runs as if started in `<path>`:
  farm discovery, `status`, `commit`, `init`, `skills`, `tui`. A relative
  `<path>` is resolved against the real cwd; repeated `-C` compose, each
  relative to the previous (`yaks -C a -C b list` runs in `a/b`). A missing path
  is an error naming it. `$YAKS_DIR` still wins over discovery (a relative one is
  read from `<path>`).
- `--as <actor>` attributes every write the command makes to `<actor>`: notes,
  moves, the `Yaks-Actor` trailer of its farm commit (`dok new`, `source add`,
  `create` too). It wins over `$YAKS_ACTOR`, `git config yaks.actor`, the
  harness and the git user (`yaks whoami` shows which applies). `brief --as
  <name>` is different: the worker being briefed.
- `--json` asks for machine output. A command with a JSON form prints it; one
  without (yet) refuses with `` `yaks <command>` has no JSON form yet `` and
  exit 2, writing nothing. Which shapes a harness can build on is the
  [JSON contract](#json-contract).

**One body flag.** Everywhere a body is written (`create`, `update`, `dok new`,
`dok set`, `session note`, `source set`) it is `--description <text>` or
`--description-file <path>` (`-` reads stdin): the text before the notes.
`--body` / `--body-file` and `source set --text` are the old names, kept as
aliases. **Preview by default:** `bulk` and `undo` show what they would do and
apply with `--yes` (`bulk --commit` is the old name; `update --commit` is a
code sha).

## Common to many commands

How commands find the farm, the flags many of them share, and how text, attribution and JSON work everywhere.

### Which farm a command uses

Every farm is a **farm branch**: an orphan branch (`yaks`, or `git config
yaks.branch`) whose root is the farm (schema 9; before it, the tree was only `.yaks/`), checked out once per machine at
`$XDG_DATA_HOME/yaks/farms/<repo>-<hash>` (`~/.local/share/...`; see "One
worktree per repository" below). Every command
except `init` uses the first of:

1. **`$YAKS_DIR`**: a farm directory (the branch root, or a pre-schema-9 `.yaks/`), or a directory containing one
   (relative to the cwd). A value that names no farm is an error.
   A value that names the schema stub `yaks migrate` leaves at `<root>/.yaks/` (a
   `schema` and a `README.md`, nothing else, under a directory with a `schema`) is
   refused as "not a farm root", naming that parent: the stub's schema number says
   nothing about the farm, so no migrate or pull advice is given.
2. **`git config yaks.farm <checkout>`**: another repository's farm branch
   (any checkout of it). `git config yaks.herd <prefix>` is this repo's default
   herd for `create`. Set both with `yaks init --farm`.
3. **This repository's farm branch.**

Both git settings, and `yaks.branch`, are read from a Delta clone's host
repository too, so agent clones need no setup. `git config yaks.host github|gitlab|gitea|forgejo` names the kind of a custom git domain for [`url`](#links). Nothing in the checkout's own
tree is read: a leftover `.yaks/` directory or file there is ignored.

```sh
yaks path                              # the farm this command resolves
yaks init --farm ~/src/api --herd web  # use api's farm from this repo
git config --unset yaks.farm           # back to this repo's own
YAKS_DIR=~/scratch/.yaks yaks list     # one-off: any farm directory
```

A clone whose `origin/yaks` exists but has no worktree gets one on the first
command (one stderr line says where). A Delta clone whose host is a checkout
never makes one itself: it names that checkout instead. A Delta clone whose host
is a BARE repo (a cloud runner's managed repo, which nobody works in) adds the
worktree to the host, so every clone of it shares the farm; when the host lacks
the farm branch it is fetched from the host's `origin` first. `YAKS_NO_BOOTSTRAP=1`
turns all of that off.

**One worktree per repository.** The farm home is named after the
repository's `origin` URL (`schism-<hash>` for
`github.com/rocketsurgery-games/schism`, whatever the scheme or `.git`
suffix), so separate git dirs holding one repository, such as your own
checkout and the bare repository Delta manages for it, share one farm
worktree: a repository with no worktree of its own uses the one at its farm
home when that is on the farm branch and has the same `origin`. Writes from
your checkout and from Delta's clones meet at once, with no `yaks sync` between
them. A repository with no `origin` is named by its git dir, as before.

A machine that already has two worktrees for one repository (made before
this) keeps using both until you merge them. Get them in step first: `yaks
sync` in each until both are committed and at the same commit (`git -C
<worktree> log -1`). Then remove both worktrees (the `yaks` branch and its
commits stay in each git dir) and run any yaks command in your checkout, which
makes the one shared worktree at the new farm home; Delta's clones find it from
then on:

```sh
git -C <other git dir> worktree remove <its farm worktree>
git -C <checkout> worktree remove <its farm worktree>
yaks -C <checkout> path   # prints "created the farm worktree ..."
```

Restart a running `yaks tui` afterwards.

### Filter flags (shared)

`--status <s>` · `--type <t>` · `--priority <n>` · `--tag <l>` · `--herd <h>`
(id prefix) · `--path <prefix>` (the document's farm path is `<prefix>` or under it, by whole segments: `doks/topics` keeps `doks/topics/a.md`, never `doks/topicsx/`; a herd name keeps its yaks and doks; repeatable, as `path:` in a query) · `--search <query>` · `--where <key=[op]value>` · `--source <url>` (the yak whose own `source:` is that URL) · `--parent-of <id>` (descendants at any depth) · `--ready` ·
`--tangled` (both imply `--status hairy`: a `--status` that excludes hairy leaves nothing, as `next` and `tangled` do) · `--needs` (any `needs` value, `human` or `agent`) · `--run-on` (the description or a note has
run-on lines: adjacent lines that markdown joins into one paragraph, which a tidy splits into blocks; a hard
break, a list or a code fence is not run-on) · `--lint [<kind>]` (the description or a note has a
[lint finding](#lint-on-write) of that kind, or of any kind without one; `--lint run-on` is `--run-on`; not in a saved view). They compose (AND across flags, OR within a repeated
flag), and back `list`, `search`, `next`, `tangled`, `path`, `log`, `inbox`, `rollup` and the
`bulk` selector.

They all build one [query](#queries): each flag is a field test or a relation. `--status`,
`--type`, `--priority`, `--tag`, `--herd` and `--source` are equality tests that ignore case
and accents (`--tag TUI` finds `tui`).

#### Queries

One query language and one matcher back `--search`, `yaks search`, `yaks find`, the TUI `/`
and the pickers.

- **Words** are ANDed and must appear as whole words: case and accents are ignored (`cafe`
  finds `café`, `strasse` finds `Straße`), and a word never matches inside another (`earch`
  does not find `search`). An identifier is found whole or by its parts: `issues/123`, `123`,
  `yaks-ca59`, `ca59`. In the TUI and the pickers the last word is a prefix while you type.
- **`"a phrase"`** is consecutive words, across line breaks and punctuation (not across two
  fields).
- **`-word`** (or `-"a phrase"`, `-tag:x`) excludes.
- **`field:value`** looks in one field: `title:crash`, `source:123`, any frontmatter key.
  `tag:` `type:` `status:` `kind:` `herd:` `priority:` are equality tests, as the flags are
  (`tag:ui` does not find a `ui-design` tag).
- What is searched: a yak's id, title, tags, every frontmatter field and body (notes
  included); a document's path, title, kind, tags, frontmatter and body.

`--where key=[op]value` tests one frontmatter field (repeatable, ANDed), on any kind:

| Form | Matches |
|---|---|
| `key=x` | some value equals `x`, ignoring case and accents (a list matches when any item does) |
| `key=~x` | some value contains `x`, ignoring case and accents |
| `key=<x` `key=<=x` `key=>x` `key=>=x` | compares: numbers numerically, otherwise as text, so `YYYY-MM-DD` dates order right |
| `key=!x` | no value equals `x` (a missing field matches) |
| `key=` | the field is missing or empty |

Keys: any frontmatter key, plus `kind` (`yak`, `dok`, `session`, `source`), `herd`, `path`;
`tag`/`label` mean `tags`, `deps` means `depends_on`. A dotted key (`a.b=x`) is an error:
fields are flat. A field holding a map has no value (`key=` matches it).

### Multi-line text

Shell quoting makes multi-line markdown awkward as an inline `--note "..."` /
`--description "..."` argument (and the TUI renders a one-line blob as a single
wrapped paragraph). `create`, `update`, `ask`, `answer` and `request` therefore take the
text from stdin or a file instead:

````sh
yaks update <id> --note - <<'EOF'
## Findings
- `foo` is called from "bar" and costs $5

```sh
cargo test
```
EOF
yaks create "Title" --description-file body.md
yaks ask <id> --note-file question.md
````

| Flag | Source |
|---|---|
| `--note -`, `--description -` | stdin (`--note-file -` / `--description-file -` mean the same) |
| `--note-file PATH`, `--description-file PATH` | the file at `PATH` |

Rules, the same for all four commands:

- The text is stored exactly as given — backticks, quotes, `$`, blank lines and
  interior newlines survive — except that trailing newlines are trimmed (a
  heredoc always adds one).
- Empty (or whitespace-only) stdin or file is an error, never an empty note.
  Inline `--description ""` on `update` clears the description (the notes stay).
- Stdin can be read once: `--note -` together with `--description -` is an error.
  A `-` note with a `--description-file` is fine.
- A flag given both inline and as a file (`--note x --note-file f`) is an error.
- A missing, unreadable or non-UTF-8 file is an error naming the flag and path.
- `-` with stdin attached to a terminal is refused with a message rather than
  waiting silently; pipe or redirect the text in.
- `update` with several ids applies the same text to each.
- Inline values are unchanged: the only inline value with a new meaning is the
  literal `-`.

### Lint on write

Prose is easier to read and to keep true when what it names is a link and what it
enumerates is a list. So every command that stores prose (`create`, `update` with
`--note` or `--description`, a dok's `--old`/`--new`, `ask`, `answer`, `pickup`, `request`,
`shorn --change`, `dok new`, `dok set`, `session note`) lints the text it was given and prints
what it found on stderr, one finding per line, never refusing and never changing what is written:

```text
warning: yaks-87b1 1:15: `src/main.rs` is a file of the code repository: link it
  → [src/main.rs](code:src/main.rs)
```

The line is `warning: <yak id or document path> <line>:<column>: <message>`, the column in
characters; the second line is the exact replacement, when there is one. A finding is only made
when it is confirmed, so a word that merely looks like an id, a hash or a path stays quiet. Code
spans, code blocks, link text and destinations, headings and HTML are never read. The kinds:

| Kind | What it finds | Fix |
|---|---|---|
| `enumeration` | `(1) ... (2) ...` in one paragraph | none: make it a list |
| `run-on` | adjacent lines that render as one paragraph (what `--run-on` selects) | none: a blank line, or a list |
| `yak-id` | the bare id of a yak of this farm, any herd, or of a herd a [neighbour](#links) holds (not checked: its farm is not here) | `[id](id)` (stored as the yak's file path) |
| `commit` | a bare 7 to 40 digit hash (a digit and a letter among them) of a commit of the code checkout; one batched `git cat-file --batch-check`, and no checkout means no finding | `[sha7](commit:sha)` |
| `repo-path` | a bare path in `git ls-files` of the code checkout, a directory too, with an optional `:12` or `:12-40` | `[path](code:path)` (a directory `code:dir/`) |
| `farm-path` | a bare farm path (`/doks/...`, `doks/...`, `sources/...`, `sessions/...`, `<herd>/yaks/...`) that exists, with an optional `#anchor`; one cut off with `...` completes when exactly one file has that prefix | `[title](/path)` (a yak: `[id](id)`) |
| `code-text` | a `--flag`, `~/...`, `/Users/...` or `/home/...` outside code | the same text in backticks |

`--fix-links` on those commands applies every fix before writing (the findings it settled print
as `fixed:`, the others as `warning:`). It never rewrites an enumeration or a run-on, which need a
person. When a warning has a fix, the block ends with `fix them in place: yaks update <id> --fix-links`
(`<id>` a dok's path for a dok): the fix for text already stored.

`update <id-or-dok> --fix-links` with nothing else to write applies the same fixes in place, to
what was just stored: the yak's latest note (its description while it has no notes), or a dok's
body. `--all-notes` widens it to the description and every note (a dok's notes too). Only the text of
those blocks is rewritten, never a note's heading, actor or metadata, and the file is written once,
under the farm lock, as one commit. It prints what it fixed (`fixed: <id>#<note> <line>:<column>: ...`,
the line counted in that note's text) and what it left (`warning:`: an enumeration or run-on lines,
yours to restructure), then `Fixed <n> in <id>`, or `nothing to fix in <id>` and no write when
the text is clean. With any text to write in the same command, `--fix-links` is the flag of that text
and `--all-notes` is refused.

The commit and repo-path kinds look in the code checkout: the one `code:` links resolve in
(see [Links](#links)), and, for a `$YAKS_DIR` farm whose parent directory is no git checkout, the
checkout of the current directory. `list --lint [<kind>]` finds the yaks that already have findings (the kinds are the names above,
`--run-on` is `--lint run-on`), and [`check`](#check) prints how many there are, as a note: it never
changes its exit code.

### Attribution

`--as <actor>` on note-writing commands stamps the note's actor (`*actor*` under its heading; `▸ <ts> [actor]` in a farm below schema 9), and on
the state-transition verbs stamps the `moved: <from> -> <to>` entry the same
way. The
actor resolves `--as` → `$YAKS_ACTOR` → this checkout's `git config yaks.actor`
(set by [`whoami --set`](#whoami)) → the harness identity → git `user.name`.
Under Delta the harness identity is derived from its terminal environment: a
thread title that starts with a worker name (`door-2: add doors`: one token of
letters, digits, `.`, `_`, `-`, then `: `) gives `delta:door-2`; any other title
gives `delta:<thread title>` (`$DELTA_THREAD_TITLE`, whitespace collapsed, cut
to 40 characters); with no title, `delta:<thread id>` (`$DELTA_CURRENT_THREAD_ID`).
Under Pi, the agent's bash tool exposes the session that ran the command as
`$PI_SESSION_ID`, which gives `pi:<last 8 hex digits of the id>` (a UUIDv7 starts with
a timestamp, so its tail is the part that tells sessions apart; a value that is not a
UUID is used whole). Only the agent's commands have it: a person's `!` commands in
Pi and the TUI the [Pi extension](pi.md)'s `/yaks` opens do not, and keep the git name. A
sub-agent session has its own id, so it is its own actor. Delta's variables are
read first, so a Delta thread that is also a Pi session keeps its `delta:` name.
The `delta:` and `pi:` prefixes mark a derived, non-human actor, and the CLI says so on
stderr, once per command, when a write's actor was derived. A chosen name is
still preferred: it is stable, where a thread title can be renamed. In a
harness where every terminal call is a fresh shell, `export YAKS_ACTOR` does not
last; `yaks whoami --set <name>` does. Inside a harness thread, every state move
also records `thread: <id>` metadata (the id is `$YAKS_THREAD`, which any harness
can set, else Delta's `$DELTA_CURRENT_THREAD_ID`), so a name can be traced back
to the thread that used it. (The git author, the human under Delta, is not what attributes
a move: the entry in the yak file is.) Attribution, never
ownership — a yak belongs to no one.

### Every change commits

On a farm branch, every command that writes the farm commits what it wrote as one commit on that branch, with a `Yaks-Actor: <actor>` trailer naming who made it (yaks-a838). Nothing is pushed: `yaks sync` publishes.

- The commit holds only the paths the command wrote. Anything else dirty in the farm (a dok you are editing by hand, a scratch file) is left exactly as it was, staged or not.
- If the command rewrites a file that held an uncommitted hand edit, that edit is committed first, by itself (`yaks: hand edits to ...`), so undoing the command never takes the hand edit with it.
- In `yaks tui`, a quick burst of saves to the same files by the same actor (within 5 seconds, not yet pushed) folds into one commit.
- A commit that fails never fails the command: the change is written, the reason is printed (in the TUI, the status line), and `yaks commit` commits it later. Nothing is committed while a merge or cherry-pick is in progress in the farm worktree.
- `YAKS_NO_AUTOCOMMIT=1` turns it off for one command. A `YAKS_DIR` farm outside git never commits.

`yaks commit` remains for hand edits (a dok edited in your editor) and anything else left dirty. A hand edit is the person's by design, so that commit carries no `Yaks-Actor`; an agent that edited a dok by hand commits it with `yaks commit --as <actor>` to own it (see [`commit`](#commit)).

### Arrangements

`list` and `search` lay their rows out as the TUI's views do (one lens, the
same code):

- `--tree`: each row under its parent, two spaces a level. A yak's parent is
  its `parent:` yak, a dok's, source's or session note's its directory, which
  is a row of its own (`design/`). An ancestor that is no match, or a family
  row, ends in `(context)`.
- `--family lone|remaining|all` (with `--tree`): lone, only the matches and
  the ancestors rooting them; remaining (the default), their open
  descendants too and the finished ones that connect them; all, every
  descendant. Only a yak can be finished, so on documents remaining is all.
- `--group <field>`: a `value (count):` header per value of any field
  (`tags`, `type`, `status`, `herd`, `kind`, `priority`, a frontmatter key),
  `needs` (a human, then an agent) or `actor` (the yak's note authors, each
  headed by its shed summary as `yaks sheds` prints it). A row with several
  values is under each; a row with none under `(none)`. With `--tree` each
  group is a tree.
- `--json` keeps every row's keys and adds `depth`, `parent` (the key of the
  row above it) and `context` with `--tree`, `group` with `--group`; a
  directory row is `{"kind": "dir", "path": "doks/design/"}`.

```sh
yaks list --tree --family remaining --tag tui
yaks list --group tags --status shaving
yaks list --kind dok --tree --path doks/design
yaks search lens --group type
```

### Named views

A view is a name for a lens: a filter, the kinds it lists, an arrangement
(flat, `--tree`, `--group`), a sort and a family scope, the flags of `list`.
The TUI's tabs are views (Hairy, Shaving, Shorn, All, Inbox, Due, Pinned, Doks,
Sheds, and any the user saves), and the CLI reads and writes the same file,
so a view saved here is in the TUI's view picker (`` ` ``) and, with `--pin`,
on its tab bar the next time it starts. A running TUI reads the file only at
start-up and writes its own list back when you change the tabs, so save views
from the CLI while no TUI is open, or the TUI's list replaces yours. The file is per-user, outside the farm
(`$XDG_CONFIG_HOME/yaks/<farm>/views.json`; `~/.config` by default), so views
are not shared by `sync`.

```sh
yaks view save cli-bugs --tag cli --type bug --sort priority --pin
yaks view save plan --tag cli --tree --family all
yaks list --view cli-bugs                 # the rows those flags list
yaks list --view plan --family lone       # a flag given replaces that part
yaks view show cli-bugs                   # name, lens and the flags that make it
yaks view list --json
yaks view rm plan
```

- `view save <name>` takes `list`'s filter flags, `--kind`, `--due`,
  `--sort`, `--tree`, `--group`, `--family` and `--all`, plus `--pin` (a tab; a
  view saved again keeps the tab it has). The same name replaces the view in
  place, keeping its place in the list. A view's scope is yaks, every kind or
  the documents (`--kind dok --kind session --kind source`), so other `--kind`
  sets are refused. `--all` is every status, dead included (as the All view).
- `list --view <name>` takes the view's filter, kinds, arrangement, sort and
  family scope; each flag given beside it replaces that part (a filter flag
  its facet, `--tree`/`--group` the arrangement, `--sort` the sort, `--family`
  the scope of the view's tree). A name is matched ignoring case and a
  built-in's icon (`hairy` is the Hairy view), or by key (`status:hairy`).
- The built-ins are listed and shown, never changed: `view rm` and `view save`
  refuse them. The Pinned view is the TUI's working set, which no `list` flag
  selects, so `list --view pinned` refuses it; `view show` says so in a `note:`.
- `view show` prints `name`, `key`, `kind` (built-in or saved), `tab`, `scope`,
  `arrange`, `family`, `sort`, `flags` (paste them after `yaks list` or `yaks
  view save <name>`) and a `note:` for what no flag says. `--json` is
  `{name, key, builtin, pinned, scope, arrange, family, sort: {by, dir,
  status_first}, filter, flags, notes}`; `view list --json` is an array of
  them. The `filter` object holds `statuses`, `types`, `priorities`, `tags`,
  `herds`, `search`, `ready_only`, `tangled_only`, `needs_only`, `due_only`,
  `run_on`, `parent`, `source`, `wheres` and `paths`.

### Rows

Every listing (`list`, `search`, `next`, `tangled`, `inbox`, `rollup`, `tick`,
`dok list`, `dok query`) prints one row per yak or document, in the same five
columns the TUI's lists draw:

```text
  <key>  <meta>  <title>  <tags>  <badges>
  fix-0002  p1 feature  [S]  Beta: colon in title  #core #ui  deps: fix-0001
  doks/design/navigation.md  topic  Navigation: one model for finding …  #tui #design
```

- **key**: a yak's id; a document's farm path. On a terminal a document's key
  is its display key instead: the path minus its kind's root
  (`design/navigation`, a herd dok `yaks/tui-layout`, a session note its file
  name, a source its name without the `YYYY-MM-DD-<hash>-` prefix), and in a
  `--tree` its file name; one too wide is cut in the middle with `…`.
- **meta**: a yak's priority, type and status (`[H]`/`[S]`/`[N]`/`[X]`:
  hairy, shaving, shor**n**, dead); a document's kind.
- **tags**: `#a #b`.
- **badges**, in this order: context (`(context)`, `via <yak>`, `↩ replied`),
  `⚠ needs:<who>`, `✓ answered (needs:agent)` or `✓ requested (needs:agent)`,
  `due <day>` (`overdue` after it when an open yak is late), `deps: <ids>`
  (`waiting on: <ids>` in `tangled`: the unresolved ones).

Piped, a row is its fields joined by two spaces, nothing padded or cut, so
`grep` and `awk` read it. On a terminal the key column is as wide as the
widest key (at most 24 cells), the meta column aligned, and the title cut so
the row fits the window. `--json` is unchanged.

### Modified time

A document's modified time is when git says it last changed *on purpose*: the time of the newest commit that touched its file, skipping any commit with a `Mechanical:` trailer. A file with uncommitted changes (or outside git) counts as of its own file time. It is what `--sort modified` orders by and what `modified` (RFC 3339, UTC) holds in the `--json` rows of `list` and `search`, for yaks and every other kind. A yak has no `updated:` field since schema 11: this is when it last changed. A yak's `--json` keeps an `updated` key for one release, holding the same time as `modified` (contract 3).

`Mechanical: <why>` is a git trailer yaks writes on the commits that change many files without changing what any of them says: `mv` (and `rename`), `rename-herd`, `attachment promote`, `attachment rename`, `bulk --yes` (yaks and doks), the id-clash repair `sync` makes, and `migrate`. It sits beside `Yaks-Actor:`. A file renamed by such a commit keeps its old file's time, so renaming a yak does not make it the newest. Stamp your own bulk rewrite the same way (`git commit -m '...' -m 'Mechanical: reformat'`); any value counts.

### JSON contract

A harness that reads `--json` needs to know which shapes it may build on. The
**contract shapes** below only ever gain keys: a key is never renamed or
removed without a line in the release notes (the changelog says "JSON
contract"), and `yaks api` prints the version and the **contract number**, which
goes up whenever a contract shape gains a key or changes. Check it once at
start:

```sh
yaks api --json    # {"version": "0.0.53", "contract": 8}
```

A harness written for contract `N` runs on any contract `>= N` (new keys are
ignored) and should stop on a lower one.

**One shape per kind of document.** Every command that prints a document as
JSON prints the same object for a document of that kind, whichever command it
came from (`show`, `list`, `search`, `next`, `tangled`, `create`, `inbox`,
`tick`, `dok list`, `dok query`, `session list`, `source list`):

| Key | Every kind | Meaning |
|---|---|---|
| `kind` | yes | `yak`, `dok`, `session`, `source` or `release`: the document's kind, singular |
| `path` | yes | farm-relative, `/`-separated (a yak's is `<herd>/yaks/<s1>/<id>.md`) |
| `title` | yes | |
| `tags` | yes | a list, `[]` when none |
| `fields` | yes | the whole frontmatter, parsed |
| `modified` | where the command reads the farm's times | RFC 3339, UTC ([modified time](#modified-time)) |

Then the kind's own keys:

- **yak**: `id`, `status`, `type`, `priority`, `created`, `updated` (where `modified` is, the same time; kept one release after schema 11 retired the field), and when set
  `parent`, `depends_on`, `source`, `prs`, `needs`, `overdue`, `description` (the
  whole body, notes included). `show` adds `notes` and `children` (each a yak
  with `kind`, `path`, `id`, `status`, `title`); `inbox` and `tick`'s inbox
  sections add `replied` and `why`; `tangled` adds `unresolved_deps`; `create`
  adds `file` (below). `extra` (the frontmatter that is not built-in) is the old
  spelling of part of `fields`, kept for one release.
- **dok**, **release**, **session**: `type` (the document's own `type:`),
  `description` (a dok's one-line index entry, or null), `herd` (or null). `show`
  adds `hash` and `body`, and, for a dok or release dok with notes, `notes`
  (`[{ts, actor, meta, text}]`, as a yak's `show` has them).
- **source**: the dok keys, plus `media_type`, `resource` (what it is a copy
  of) and `dir`, the path without `.md` (the old key of `source list`, kept for
  one release).

`path` is always the farm-relative path; where a command also knows the file on
this machine, that is `file` (`create`, `attachment list`). Before the contract
`create --json` and `attachment list --json` put it in `path`.

**Other contract shapes**

| Command | Shape |
|---|---|
| `find` | `[{kind, path, title, line, text, found_in}]`; `kind` is the kind of the document the line is in, and a yak's hit also has `id`. `found_in` is the old `kind`, the plural `--kind` value (`yaks`, `doks`, `sources`, `sessions`), kept for one release |
| `refs <id> --incoming` | `{kind, path, id, title, incoming: [...], docs: [...]}`. An `incoming` row is a yak (`kind`, `path`, `id`, `title`, `status`) with `via` (`child`, `depends` or `mention`) and, for a mention, `in`, `line` or `ts` and `actor`. A `docs` row is `{kind, path, line, note}` with `kind` `dok` or `session`. `via` is the old `kind` of an `incoming` row: that key now says it is a yak, so the old value is not kept |
| `refs <dok path> --incoming` | `{kind, path, title, incoming: [...], releases_checked}`. An `incoming` row is one link: `{from, line, dest, target, exists}`, and when `from` is a yak also `title`, `status`, `closing` (`{ts, actor, text}`, or null) and `release` (the tag, or null). `releases_checked` is false when no code repository was available, so a null `release` means unknown, not unreleased |
| `attachment list` | `[{kind: "attachment", path, name, owner, file}]` (`path` farm-relative) |
| `tick` | the `regrow-due` keys, then `within`, `overdue`, `due_soon`, `awaiting_human`, `awaiting_agent` (yaks), `stale`, `findings`, `unreviewed` (a count; null when unreadable), `unnoted` (`{actor, notes, last}`), `quiet` |
| `context` | `{version, contract, limit, farm, actor, claims, inbox, next, overdue, shaving_others, read}`. `farm` is `{path, branch, herds, sync, uncommitted}` (`sync` is `{upstream, ahead, behind}` as of the last fetch, or null), `actor` is `{name, source, derived, thread, warnings}` or null, `claims` are the yaks this actor holds. `inbox` is `{awaiting_human, awaiting_agent}`, and with `next` (which also has `by_priority`) and `overdue` each is `{count, rows}`, `count` being the whole farm's and `rows` the first `limit`. A row is a **summary**, not a yak document: `{id, path, title, status, type, priority}` and, when set, `needs`, `why` and `due` (a claim adds `last_note`); `yaks show` has the rest. `read` is `[{path, why}]` |
| `goto` | `[{kind, key, title, status, priority, tags, link}]`: `kind` is `yak`, `dok`, `source`, `session` or `view`; `key` is the id, the farm path or the view's key; `status` is a yak's status or a document's type (null for a view); `priority` is null for all but yaks; `link` is what `open` takes |
| `open` | `{target, placement, via, opened, reused, pane, direction, argv, exe}`. `target` is `{kind: tui}`, `{kind: view, name}` or `{kind: link, link}`; `placement` is `split` or `full`; `via` is `tmux`, `rex`, `command` or null (full); `opened` is false for `full` and for `--dry-run` (the caller runs `argv` with `exe`); `reused` says an earlier yaks pane was replaced; `pane` is the multiplexer's id for it; `direction` is the resolved side (`right`, `left`, `below`, `above`) of a new split, and null for a pane replaced in place, which keeps the side it had |
| `inbox`, `wait` | an array of yaks; `inbox --farm` and `--all-farms` add `farm` (name), `farm_path` and `checkout` (null when none) to each |
| `api` | `{version, contract}` |
| `farms` | `[{name, farm_path, checkout, origin, herds, inbox, error}]` (`farm_path` is what `yaks path` prints there, the same key the rows of `inbox --all-farms` carry); `inbox` is `{awaiting_human, awaiting_agent}`, or null when the farm cannot be read (`error` says why); `checkout` and `origin` are null when there is none |

**Diagnostic, not a contract.** The rest (`status`, `check`, `doctor`, `sheds`,
`weight`, `index status`, `stats`, `rollup`, `commits`, `release changes`,
`log`, `tags`, `conflicts`, `scan-ids`, `session touched`, `land`, `regrow-due`
on its own) describe the machine or the moment. Their keys may change in any
release; read them by key, not by position, and do not build a long-lived
integration on them. One that a harness needs is promoted here, with a test.

`tests/json_contract.rs` asserts each shape's required keys against the real
binary, so a removed key fails a test. Adding a key does not: add it to the
tables above and bump `CONTRACT` in `src/json.rs`.

## Yaks

Making yaks and moving them through their states, families, schedules and evidence.

| Command | What it does |
|---|---|
| `create '<title>'` | New hairy yak. Title is positional or `--title`; `--type`/`--priority`/`--parent`/`--herd`/`--tags`/`--depends-on`/`--source`/`--key`/`--pr`/`--description`/`--description-file`/`--verify`/`--due`/`--every`/`--wake`; `--set key=value` (repeatable) for any other frontmatter field; `--json` prints id + file path. `--description -` reads stdin (see [Multi-line text](#multi-line-text)). [Details](#create) |
| `update <ids…>` / `update <dok path>` | On a dok, edit its fields and body as `dok set` did (`--set`/`--unset`, `--title`, `--type`, tags, `--description` for the body's text before its notes, `--old`/`--new`, `--if-hash`, and `--note` to append to its note log). On yaks: update fields/tags, replace the description, keeping the notes (`--description`/`--description-file`) or append a `--note`/`--note-file` (with `--meta key=value`, repeatable, for the note's [metadata](#note-metadata)); `--set key=value` / `--unset key` for any other frontmatter field; the same edit applies to every id. `--note -` reads stdin (see [Multi-line text](#multi-line-text)). [Details](#update) |
| `dep add\|remove <id> <dep>` | Add / remove a dependency. |
| `reparent <ids…> --parent <id>` | Move yaks under a new parent (or `--unparent` to top-level). |
| `bulk <filter> <mutation>` | Filter-driven field edit. **Dry-run by default**: changes nothing without `--yes` (`--commit` is the old name). Requires ≥1 filter flag and ≥1 mutation flag. Field edits, reparent, and `--request <kind>` only. [Details](#bulk) |
| `verify <ids…>` | Run each yak's verification command with live output, and record `verify: <cmd> -> PASS/FAIL (exit N)` as an attributed note. Exits non-zero if any fails. Explicit only. [Details](#verify) |
| `shave <ids…>` (alias `work`) | Start shaving: → shaving (it shaves hairy ancestors too). |
| `shorn <ids…>` (alias `close`) | Done: → shorn; `--change "<line>"` / `--no-change` write the [change line](#the-change-line) |
| `regrow <ids…>` (alias `reopen`) | Reopen: shorn → hairy. |
| `slaughter <ids…>` | Abandon: → dead (`--family` takes open descendants). |
| `revive <ids…>` | Bring back: dead → hairy. |
| `snooze <ids…>` | Move an open yak's `due:` (`--to +2d`, `+1w`, a date; default `+1d`), with a note ([below](#due-dates-and-recurring-yaks)) |
| `regrow-due` | Every shorn yak with `every:` whose next occurrence has arrived → hairy ([below](#due-dates-and-recurring-yaks)) |

### `create`

`create '<title>'`

New hairy yak. Title is positional or `--title`; `--type`/`--priority`/`--parent`/`--herd`/`--tags`/`--depends-on`/`--source`/`--pr`/`--description`/`--description-file`/`--verify`; `--json` prints id + file path. `--description -` reads the body from stdin (see [Multi-line text](#multi-line-text)).

`--key <url>` is find-or-create by external key, for a script that mirrors an outside queue (pull requests, issues) into yaks and must run twice safely. If any yak, in **any state, dead included**, already has that `source:`, nothing is created: it prints `Exists <id>: <title>` and exits 0, leaving the yak as it is (a dead one stays dead and a shorn one stays shorn, so the caller decides whether to revive or regrow). Otherwise it creates the yak with `--key` as its `source:` and prints `Created`. The check and the create happen under one farm lock, so concurrent callers make one yak. With `--json` the output gains `created: true|false`. Not with `--source` (the key is the source), and an empty key is refused. `list --source <url>` is the read side.

`--tags` (like `--add-tag`/`--remove-tag`/`--tag` everywhere) splits on commas and whitespace — a tag may contain neither, so `--tags ui,docs`, `--tags 'ui, docs'`, and `--tags ui docs` all give `[ui, docs]` (duplicates dropped).

A tag the farm's vocabulary does not list (`schemas/tags.md`; see [`tags`](#tags)) is still written, but `create --tags`, `update --add-tag`, `bulk --add-tag` and `dok new`/`update <dok>` with `--set tags=...` or `--add-tag` print `warning: tag "foo" is not among this farm's known tags (`yaks tags` lists them, schemas/tags.md defines them); known: a, b, c` on stderr, naming the five nearest known tags by edit distance. It is advice, never a refusal, and a farm with no known tags says nothing. The warning is the same for every kind of document.

`--pr <url>` (repeatable) lists a pull request in the yak's `prs:` (see [`update`](#update)).

`--due <date>` and `--every <duration>` set the yak's `due:` and `every:` fields ([Due dates and recurring yaks](#due-dates-and-recurring-yaks)).

`--set key=value` (repeatable) writes any other frontmatter field in the same commit as the create, with exactly [`update --set`](#update)'s rules: `--set person=joel`, `--set 'commit=[3f2a9c1, e99754d]'` (a list), `--set 'owner={team: web}'` (a map); an empty value sets nothing. Built-in fields (`title`, `tags`, `status`, ...) and malformed keys are refused before anything is written. A later `--set due=...` wins over `--due`. With `--key`, a yak that already exists keeps its fields: `--set` is not applied to it. A harness that tags new yaks with its own fields no longer needs a `create` then an `update`.

`--herd` sets the new yak's herd (id prefix; default: `git config yaks.herd`, else the farm config's `herd:`), so one farm can hold several herds.

With neither `--herd` nor a default herd, `create` fails (non-zero) rather than silently minting a `yak-` herd.

### `update`

`update <ids…>` / `update <dok path>`

**On a dok** (or a release dok), given its farm path, `update` is what `dok set` was (`dok set` stays as the old spelling, with `--body`):

- `--set key=value` (repeatable; an empty value removes the field), `--unset key`, and as sugar `--title`, `--type` and `--add-tag`/`--remove-tag`: only those keys' lines are rewritten.
- `--description TEXT` / `--description-file PATH` (`-` is stdin) replaces the body (the text before the dok's notes; the notes are kept byte for byte, as for a yak).
- `--note TEXT` / `--note-file PATH` (`-` is stdin) appends a note to the dok's log, with `--meta key=value` and `--commit [<rev>]` as on a yak: the same `#### <timestamp>` heading and italic metadata line ([Note metadata](#note-metadata)), attributed to you (`--as`). A dok and a release dok have a note log, so a design dok can hold its own review thread; a session note and a source do not (yaks writes them). The note's link is `/doks/x.md#<timestamp-slug>`. `--note` alone is an edit.
- `--old TEXT --new TEXT` (or `--old-file`/`--new-file`; `-` reads stdin for one of them, trailing newlines are dropped, `--new ''` deletes) replaces one exact piece of the body, which must match exactly once: no match, or several, is refused saying how many, and nothing is written. An agent edits one passage without rewriting the body.
- `--if-hash H` refuses (exit 1, nothing written) unless the file's hash is still `H` (as `show` or the last `update` reported it), naming the current hash: an edit built from a stale read never overwrites a newer body. It combines with any other flag.

It prints `Updated <path>` (or `No changes to <path>`) and `hash: <h>`, the file's new hash, so a second edit can chain on it. One document per command. The yak-only flags (`--priority`, `--due`, `--every`, `--wake`, `--pr`, `--remove-pr`, `--verify`, `--source`) are refused on a document, and `--old`/`--new`/`--if-hash` on a yak, naming the flag; a session note or source is refused (yaks writes their frontmatter: `source set` corrects a source).

**On yaks:**

Update fields/tags, replace the description (`--description`/`--description-file`: the text before the first note; every note is kept byte for byte, so each id keeps its own) or append a `--note`/`--note-file`; the same edit (and the same text) applies to every id. A description edit is refused (exit 1, nothing written) if the yak was rewritten, not just noted, while the command ran.

Every write (this, a status move, any command) rewrites only the frontmatter lines of the keys it changed: other keys, their order, quoting and comments, and the file's blank lines and final newline stay as they were. A key the yak did not have is added after the built-in keys that precede it (`id`, `title`, `status`, `type`, `priority`, `created`, `updated`, `parent`, `depends_on`, `tags`, `source`, `prs`, `needs`, `verify`, the order a new yak is written in).

`--note -` / `--description -` read stdin (see [Multi-line text](#multi-line-text)).

`--meta key=value` (repeatable) puts `key: value` lines under the note's marker (see [Note metadata](#note-metadata)). It needs a note (`--note`, `--note-file` or `--note -`); a missing `=`, a key that is not `[A-Za-z_][A-Za-z0-9_-]*`, or no note is an error and nothing is written. The value is everything after the first `=`.

`--commit [<rev>]` (yaks-f009) records a code commit on the note as `commit: <full sha>`, so nobody types `--meta commit=$(git rev-parse HEAD)`. `--commit` alone is `HEAD`; `<rev>` is any rev, read in the code checkout (the current directory's, else the farm's host). It needs a note, and it conflicts with `--meta commit=...`. Put it after the yak id (`update <id> --commit`) so the id is not read as the rev. It refuses, writing nothing, a rev that does not resolve, and (yaks-ab81: runners lost work to checkpoints that were never pushed) a commit that is on no branch of the remote the checkout syncs with, as of the last fetch or push, naming the push command (`git push origin main`). It asks nothing of the network, so after pushing from elsewhere `git fetch` first. A checkout with no remote at all has nothing to have pushed to: it records the commit and warns.

`--fix-links` alone (no text, field or note to write) fixes what is already stored, a yak's or a dok's, in place; `--all-notes` widens it ([Lint on write](#lint-on-write)).

`--as <actor>` attributes the note. `--verify '<cmd>'` sets (or, empty, clears) the yak's verification command; `--source <url>` likewise sets (or, empty, clears) its external `source:`.

`--pr <url>` adds a pull-request URL to the yak's `prs:` frontmatter list and `--remove-pr <url>` removes one; both repeat, and adding a URL already listed (or removing one that is not) changes nothing. `prs:` is the yak's current PRs, a list (one yak often has several), where `source:` is a single external issue; it is written as a block list after `source:` and omitted when empty. The merge driver merges it like `tags`.

`--due <date>` / `--every <duration>` set (an empty string clears) the yak's `due:` and `every:`; an unreadable value is refused before anything is written (`--set due=...` writes whatever it is given, and `doctor` flags it against a `date` schema) ([Due dates and recurring yaks](#due-dates-and-recurring-yaks)).

`--set key=value` (repeatable) sets any other frontmatter field: `--set due=2026-11-05`, `--set 'commit=[3f2a9c1, e99754d]'` (a list), `--set 'owner={team: web}'` (a map). `--unset key`, or an empty value, removes it. A field already in the file is rewritten in place; a new one goes after the built-in fields. Built-in fields (`title`, `tags`, `status`, ...) are refused: they have their own flags. Every other field round-trips exactly as written, hand edits and comments included, and `show --json` lists them parsed under `extra`.

### `bulk`

`bulk <filter> <mutation>`

Filter-driven field edit. **Dry-run by default** — prints the matched set + the mutation and changes nothing without `--yes` (`--commit`, the old name, still works).

Requires ≥1 filter flag (never the whole farm) and ≥1 mutation flag (`--add-tag`/`--remove-tag`/`--set-priority`/`--set-type`/`--set key=value`/`--unset key`/`--reparent`/`--unparent`/`--request`). Field edits, reparent, and requests only — no state transitions. `--set`/`--unset` on a yak take any key but a built-in one, as `update --set` does.

`--kind dok` edits doks instead: the filter flags select doks by their fields (`--type`, `--tag`, `--where`, `--search`), and the edits are `--add-tag`, `--remove-tag`, `--set-type`, `--set` and `--unset`, each written as `dok set` writes it. Session notes and sources are refused (yaks writes their frontmatter). Example: `yaks bulk --kind dok --type appliance --where 'renews=<2027-01-01' --add-tag renew-soon --yes`.

`--request tidy|summarize [--note '<extra>']` queues that canned request on every matched yak, exactly as [`request --kind`](#request) does (one `request` per yak). It combines with the field edits or stands alone. A yak awaiting a human is skipped and listed as skipped (answer it instead); the dry run marks it `(awaiting a human: request skipped)`. Example: `yaks bulk --tag docs --request tidy --yes`.

### `verify`

`verify <ids…>`

Run each yak's verification command with live output, and record `verify: <cmd> -> PASS/FAIL (exit N)` as an attributed note. Exits non-zero if any fails. Explicit only — never auto-run.

The command is the yak's own `verify:` field if set, else the config default resolved by the yak's tags (see below).

The scriptable form of a yak's evidence contract: a check anyone (or CI) can re-run.

Default verify commands live in `config.yaml` under a nested `verify:` map (tag → command, plus an optional `default`); a yak with no explicit `verify:` field resolves its command from the first of its tags with an entry, else `default`. Name the project's levers once:

```yaml
verify:
  ui: cargo test -p yaks
  cli: cargo test -p yaks
  default: cargo test --workspace
```

Per-herd overrides live under a `herds:` map (one entry per id prefix), each optionally setting `default_type`, `default_priority`, or its own `verify:` map. Any setting cascades a single level — the herd's value if present, else the farm-global — and the `herds:` keys are the known-herd set the create/TUI picker offers:

```yaml
herd: core
verify:
  default: cargo test
herds:
  core:
    verify: { default: cargo test --workspace }
  web:
    default_type: feature
    verify: { default: npm test }
```

A lever is the pass/fail **gate** for its tag — what `doctor --strict` enforces at shear. For UI yaks that's the tui snapshot tests (`cargo test -p yaks`); the SVG docshots are a separate *visual* channel, generated on demand (`cargo test -p yaks docshots -- --ignored`) and attached for human review, not a gate.

### Due dates and recurring yaks

Three extra yak fields, no new file format (they are written like any `--set` field and listed under `fields` in `show --json`, and under the old `extra`):

- `due:` — a date (`2026-11-15`) or an RFC 3339 datetime: when the yak should be done. `--due <when>` sets it; besides a date or datetime it takes `+Nd` or `+Nw` (N days or weeks from today, stored as that date; no months, no `-`, no weekday words). A **hairy or shaving** yak past it is **overdue**: `list` and `next` print ` due 2026-11-15 overdue`, `show` prints `due ... (overdue)`, `--json` adds `"overdue": true`, and the TUI shows the date in red. A date is overdue once its day has passed; a datetime the moment it does. A shorn or dead yak is never overdue.
- `every:` — an ISO 8601 duration only: `P1D`, `P2W`, `P1M`, `P3M`, `P1Y`, or a run of them in Y M W D order (`P1Y2M`). `--every <duration>` sets it; zero (`P0D`) and words (`monday`) are refused. It makes the yak recur.
- `wake:` — `agent` or `human`: who a recurring yak goes to when it regrows. `--wake <who>` sets it (an empty string clears it). Without it the yak only becomes hairy, as before. See [`regrow-due`](#due-dates-and-recurring-yaks) below.
- `regrown:` — a datetime yaks writes when `regrow-due` reopens the yak. Not for hand editing.

**The farm's time zone.** `timezone: America/New_York` in the farm's `config.yaml` (an IANA name; the tz database is built into yaks, so every machine agrees) is the clock for every calendar date: "today" for `+2d` / `+1w`, which day a date-only `due:` ends on (overdue from the start of the next day in that zone), the day `list` and the TUI show for a datetime, `regrow-due` / `tick`, and the day and file name of a [session note](#session). It is farm-wide: there is no per-herd zone, and a family spread over zones still works because a datetime `due:` keeps the offset it was written with (`2026-11-15T19:30:00-05:00` stays that, never rewritten to `Z`). Without `timezone:` the farm uses the machine's zone, as before. A name the database does not know is warned about once per command on stderr and by `doctor` (`bad-timezone`), and the machine's zone is used meanwhile. Machine-written stamps (`regrown:`, `created:`, note headers) stay UTC.

`every:` steps on the wall clock in that zone, counted from the anchor (`due:`), so a `19:30` reminder stays `19:30` across a daylight-saving change and a `P1D` across it is 23 or 25 hours; the regrown `due:` carries the offset in force then (`...T19:30:00-04:00` before the change, `...-05:00` after). A time that does not exist (02:30 on the spring-forward day) moves on by the gap that day; one that happens twice is the first. A month-end start still clamps (`P1M` from Jan 31 is Feb 28, then Mar 31), and a date-only `due:` steps on the calendar. Without a `timezone:`, the machine's zone is the farm's.

`list --due [--before <date>]` keeps the **due** yaks (before the date, exclusive, when given), sorted by date, then by id: the open ones that have a `due:`, and the shorn ones that have `every:`, at the occurrence `regrow-due` will reopen them for (the TUI's Due view lists the same). A regrowing row says ` regrows 2026-12-08` after its own `due:` mark, and `--json` gives it a `regrows` field (the same date as `YYYY-MM-DD`, or the full datetime when `due:` has a time), present on those rows only. A shorn yak without `every:`, or with an unreadable one, is not listed.

`snooze <id>... [--to <when>] [--as <actor>]` puts off open yaks: it moves `due:` to `<when>` (a date, a datetime, or `+Nd`/`+Nw` from today; default `+1d`) and appends a `kind: snooze` note (`snoozed until 2026-11-11 (was due 2026-11-06)`), so the history shows each put-off. A shorn or dead yak is refused (nothing to put off; `regrow` it first). Every id is tried; the exit is non-zero if any was refused or missing.

`regrow-due [--dry-run] [--json] [--as <actor>]` — the clock lives outside yaks; `yaks tick` (below) calls this by hand, as does the TUI (on load and each sync tick) while it is open. For each **shorn** yak with `every:` it finds the schedule's latest occurrence that is not in the future. If there is one it moves the yak to hairy (like `regrow`), sets `due:` to that occurrence plus one period (the next deadline) and `regrown:` to now, and adds a `kind: regrow` note (`regrew for the 2026-11-15 occurrence (1 skipped)`, with `occurrence` in its metadata). Occurrences are `start + k × every`, counted from the start so a month-end keeps its day (Jan 31 + `P1M` is Feb 28, then Mar 31). The start is `due:` (k from 1) for a yak never regrown, else its shear time. A regrown yak already carries `due:` = its next occurrence, so that is the start and k counts from 0: a late run never pushes the schedule later. Occurrences missed while the yak stayed shorn don't pile up: one regrow covers them all, and the note counts the skipped. It is idempotent (the new `due:` is in the future, and a hairy yak is not a candidate), so a second run does nothing.

**Waking someone.** A yak with `wake: agent` or `wake: human` goes, when it regrows, to the inbox like any other work: `needs:` is set to that value and a note is written under the marker the same command uses (`requested: needs agent`, the one `request` writes, or `asked: needs human`, the one `ask` writes), so `yaks inbox --for agent|human`, `wait` and the TUI Inbox list it and say why, and `doctor` sees no drift. The note text says it is the recurring yak's standing instruction: **the yak's description is the task**. An agent runs `pickup` (a human, `answer --done`) to clear it, and shears the yak when done; the next round wakes it again, because `wake:` stays. A question or request from an earlier round that nobody has cleared is **kept, not stacked** (the yak keeps its `needs:` and gets no second note; the report says `already awaiting`). `wake:` is checked: anything but `agent` or `human` holds the yak, reported like an unreadable `every:`. `--json` adds `wake` and `awaiting` (`who`, `already`) to each `regrew` entry.

**`tick`: a round by hand.** `tick [--dry-run] [--within <span>] [--json] [--as <actor>]` is the one command for "do whatever is due, then show me what needs me". It runs `regrow-due` (the same code the TUI's tick calls), then prints a summary line and a section for each of: what regrew and what was held; **overdue** yaks (open, past `due:`, most overdue first); yaks **due within** `--within` (default `3d`; a number then `m`/`h`/`d`/`w`; a yak already in the inbox is listed there, not twice); **awaiting you** and **awaiting an agent** (the inbox, as `yaks inbox` prints it, so a woken recurring yak shows up here); **stale claims** (a `shaving` yak whose holder has written nothing for two hours, as `sheds` reads them); a count of `yaks check` findings; and two lines about the knowledge loop: how many session notes are **unreviewed** (`session list --unreviewed`), and the **actors with no session note**: those who wrote three or more yak notes (moves aside) in the last seven days after their newest session note, or with none. It reports only; the session's own agent writes the note (`yaks-session`), since the note needs the session's context, and a worker's work is covered by its coordinator's note. A farm with nothing to say prints `tick: nothing needs you.` It is idempotent (a second tick regrows nothing and writes nothing), and it **never syncs, runs a command or posts a notification**: the clock is yours, and so is `yaks sync`. `--dry-run` reports what would regrow and writes nothing. `--json` is the shape for a harness: the `regrow-due --json` keys (`dry_run`, `regrew`, `held`), plus `within`, `overdue` and `due_soon` (task objects as `list --json`), `awaiting_human` and `awaiting_agent` (as `inbox --json`), `stale` (`actor`, `id`, `title`, `last`), `findings` (a count, or null when `check` could not run) and `quiet`. It exits 0 unless a write failed; a bad `--within` is refused before anything is written.

A recurring yak under a shorn parent reopens the parent first (the move note carries `child:`, like `shave`'s lifts), so the family rule holds. One under a dead parent, or with an unreadable `every:`/`due:`/`regrown:`, is **held**: reported, left shorn. Dead yaks never regrow. Each yak is one commit. `--dry-run` writes nothing; `--json` gives `dry_run`, `regrew` (`id`, `title`, `occurrence`, `skipped`, `due`, `reopened`) and `held`. Word schedules (`monday`, `1st`) are not supported.

The notes keep every round, so a recurring chore accumulates one shear note per occurrence, with its links.

`yaks doctor` never reports `due`, `every`, `wake` or `regrown` on a yak as missing from `schemas/yak.md`; on a dok, session note or source they are reported as having no behaviour there.

### The change line

`yaks shorn <id> --change "<line>" [--section <section>]` writes the yak's
**change line** with the shear: a note with `kind: change` whose text is one
line of markdown saying what changed for a reader (it may link an image),
under the same farm lock as the move. Nothing is written for a shear that is
refused. The latest `kind: change` note wins, so a correction is a newer one
(`yaks update <id> --note "<line>" --meta kind=change`).

- `--section added|changed|deprecated|removed|fixed|security` is stored on the
  note only when given. Without it, the section is read from the yak's type:
  `feature` is added, `bug` is fixed, anything else is changed.
- `--no-change` writes a `kind: change` note with `section: none` ("No
  user-facing change."), for internal work: a refactor, a test, farm upkeep.
  It conflicts with `--change`.
- `--change` takes one id, since a line describes one yak; `--no-change` may
  name several.

### Families stay consistent

A finished yak (shorn or dead) never has an open (hairy or shaving) child.
The moves keep it that way, in the CLI and the TUI alike, and `yaks doctor`
flags a farm that holds it anyway (`unfinished-children`):

- `shorn` refuses a yak with open children. It names them and the fix, and the
  batch exits non-zero after the other ids. Shear the children in the same call
  (a batch takes children before their parents, whatever order the ids are
  given in), or graduate them out of the family first with `yaks reparent
  <child> --parent <other>` or `--unparent`.
- `slaughter` refuses a yak with open descendants the same way.
  `slaughter <id> --family` takes them along instead: every open descendant,
  deepest first, then the yak itself. Shorn descendants are finished work: they
  never block a slaughter and stay shorn.
- `shave` takes hairy ancestors along: shaving a yak also shaves its parent if
  hairy, that one's parent if hairy, and so on (`Shaving <parent> (parent of
  <id>)`; the parent's move entry carries `child: <id>`). Starting part of the
  work starts the whole.
- Nothing opens under a finished parent: `create --parent`, `reparent
  --parent` (and `bulk --reparent`) onto a shorn or dead yak refuse an open
  yak, and so do `regrow`, `revive` and `shave` of a child of one. The message
  names the parent and the fixes: reopen it first (`yaks regrow` or `revive`;
  a batch takes parents before children), or put the yak under an open
  ancestor or at the top level.

The TUI's moves refuse the same things (a bulk move of marked yaks reports
them as skipped), and a refused shear leaves its comment unwritten.

Every move appends an entry to the yak's body in the note shape,
a heading `#### <ts>` and the `*actor · kind: move · from: … · to: …*` line ([metadata](#note-metadata)), a blank line, then `moved: <from> -> <to>` (one per yak moved, so
`slaughter --family` writes one on each), and each verb takes `--as <actor>`
like the note commands. The file alone says who moved the yak and when, and
`yaks log` lists moves with the notes. A yak moved by an older binary simply has
no entry.

See [Note metadata](#note-metadata) for the `kind: move` fields each entry also carries.

### Note metadata

A note, on a yak or on a dok (`update <dok> --note`), has a `#### <timestamp>` heading, then an italic line `*actor · key: value · key: value*` (the actor and the metadata, split on ` · `, then on the first `: `), then the text:

```markdown
#### 2026-10-31T15:20:00Z

*tex-1 · kind: checkpoint · commit: 47076b0*

Atlas and UVs done.
```

A note with neither actor nor metadata has no italic line. A value that holds ` · ` or starts with a quote is quoted like a frontmatter value. The heading's slug (`2026-10-31t152000z`, `-1`, `-2` for notes of one second) is the note's anchor on GitHub and other markdown hosts, and `yaks update --note` prints the link built from it. A note text may hold its own headings; only a `####` line whose text is an RFC 3339 timestamp, outside a code fence, starts a note, so a description cannot hold one.

**The file shape changes with the farm's schema.** A farm below schema 9 keeps the older shape, readable by every yaks that wrote it: `---`, `▸ <ts> [actor]`, the metadata as `key: value` lines closed by a second `---`, then the text. Migrating a farm to schema 9 converts every yak's notes to the new shape (a body that cannot be converted without changing what it parses to is left as it is). Every reader accepts both shapes (a body is read in the shape of its notes, and a body is never written in a mix), and note links take either form of anchor, the timestamp (`yaks-1a2b#2026-10-31T15:20:00Z`) or the slug (`yaks-1a2b#2026-10-31t152000z`).

A note without them is still valid, and unknown keys are kept. The commands that write a conventional note stamp its `kind`, and keep the body text they always wrote (`moved: a -> b`, `asked: needs human`, …) so anything matching on text keeps working:

| Command | `kind` | Other keys |
|---|---|---|
| a move (`shave`, `shear`, `regrow`, `slaughter`, the TUI) | `move` | `from`, `to` (statuses); `thread` (the harness thread id) when made inside one; `child` (the yak it moved for) on an ancestor `shave` took along |
| `ask` | `ask` | `needs` (who it waits on) |
| `answer --note` | `answer` | `needs` (what it leaves: `agent`, or `none` for `--done` or a yak with no `needs`) |
| `request` | `request` | |
| `snooze` | `snooze` | |
| `pickup` | `pickup` | |
| `verify` | `verify` | `result` (`pass` or `fail`) |
| `shorn --change` / `--no-change` (and the TUI shear) | `change` | `section` only when chosen (`--section`, or `none` for `--no-change`); [the change line](#the-change-line) |

Add your own with `update --meta` (`kind=checkpoint`, `branch=…`), and `update --commit` for a pushed `commit` (see [`update`](#update)). The TUI shows a comment's metadata after `actor · when` in its header, `kind` first (`checkpoint · commit 47076b0`), and editing the comment keeps it. `doctor` checks the notes against `needs:` (see [`doctor`](#doctor)).

## Find

Reading the farm: lists, queries, text search, references and the inbox.

| Command | What it does |
|---|---|
| `list` | List tasks (non-dead by default; `--all` includes dead), by status (shaving, hairy, shorn, dead) then id. `--sort modified\|created\|priority\|due\|title\|key` orders by one key instead: `modified` (the most recently changed first) and `created` newest first, `priority` p1 first, `due` soonest first (undated last), `title`, `key` (id or path); ties fall back to the id or path, and a file with no time counts as the newest. `--json` rows carry a `modified` time ([modified time](#modified-time)). Rows are the [one row](#rows) every listing prints; status renders as `[H]`/`[S]`/`[N]`/`[X]` — hairy / shaving / shor**n** / dead. `--due [--before <date>]` keeps the yaks with a `due:`, soonest first; a hairy or shaving one past it reads `overdue`. `--kind dok\|session\|source` (repeatable, or `--kind yak,dok`) lists those documents through the same filter flags, one [row](#rows) each (`path  kind  title`, then tags) (`--json`: the yaks, then each document as `show <path> --json` gives it plus `kind`); the yak relations (`--ready`, `--tangled`, `--parent-of`) hold only for yaks. `--tree` nests each row under its parent (a yak under its `parent:`, a document under its directory, a row of its own), indented two spaces a level as in the TUI; ancestors and family rows that are not matches end in `(context)`. `--family lone\|remaining\|all` (with `--tree`) says how much of a match's family comes along below it (default remaining; on documents only, remaining is all). `--group <field>` puts a `value (count):` header over each value of a field (`tags`, `type`, `status`, `herd`, `kind`, `priority`, any frontmatter key, `needs`, or `actor`: the note authors, headed by their shed summary); a row with two values is under both, one with none under `(none)`; with `--tree` each group is a tree. `--json` keeps every key and adds `depth`, `parent` and `context` (a tree) and `group`. `--view <name>` starts from a [saved view](#named-views). [Arrangements](#arrangements) · [Due dates](#due-dates-and-recurring-yaks) · [Queries](#queries) |
| `show <id-or-path> [--json]` | Show one yak: fields, references, children, body + notes; or any farm document by its path (`doks/x.md`, a session note, `sources/YYYY/MM/<id>`): its file and its hash. [Details](#show) |
| `next` (alias `ready`) | Hairy yaks whose dependencies are all resolved — the work queue. Leaves out `needs: human`; includes answered yaks (`needs: agent`), marked `✓ answered (needs:agent)`. [Details](#next) |
| `tangled` (alias `blocked`) | Hairy yaks with at least one unresolved dependency, each row ending `waiting on: <ids>`. |
| `search <query>` | Search with a [query](#queries), best match first: an id prefix, then title, tag and other hits. Dead yaks are included (narrow with `--status` or `-status:dead`); `--kind dok\|session\|source` searches documents too; `--sort <key>` (any of `list`'s keys; `rank`, best match, is the default) orders them by that key instead; `--tree`, `--family` and `--group` arrange them as `list` does. |
| `view list\|show\|save\|rm` | Named views, the saved lenses the TUI's tabs and `list --view` share. `view list [--json]` lists the built-ins (read-only), then the saved ones; `view show <name> [--json]` prints one as the `list` flags that make it; `view save <name> [filter flags] [--kind] [--sort] [--tree\|--group] [--family] [--all] [--pin]` saves one (the same name replaces it in place); `view rm <name>` deletes a saved one and refuses a built-in. [Details](#named-views) |
| `tags [--json]` | The farm's tag vocabulary, each tag with its description and how many yaks, doks, session notes and sources carry it. [Details](#tags) |
| `log` | Timestamped notes and status moves (`moved: <from> -> <to>` entries) across a filtered set, oldest first (`--since <2h\|3d\|date>`, `--by <actor>`; `--kind <kind>` keeps notes of that [kind](#note-metadata), `plain` for a note with none; `--grep <text>` keeps notes containing the text, ignoring case and accents; each repeatable, ORing within the flag). |
| `refs <id>` | The yaks a task points at (parent, deps, and in its title and body every link to a yak in any form, path links included, and every bare id mention), flagging danglers. |
| `refs <id> --incoming [--json]` | The reverse: every yak that points AT this one, one line per reference (`child`, `depends` or `mention`), then the doks and session notes that link it. Reads only the files the [index](#index) says can refer to it (the whole farm without one: same answer). `--json`. The TUI's `B` key opens the same list. [Details](#refs) |
| `open [<target>] [--in split\|full] [--dir auto\|right\|left\|below\|above] [--size PCT] [--dry-run] [--json]` | Open a yak, note, dok, commit, code range or view where your setup says: a split beside you in tmux or Rex (or your own command), or this terminal. Checks the target first; one yaks pane per window, replaced by the next open. [Details](#open) |
| `goto [<words>] [--kind yak,dok,source,session,view] [--limit N] [--ids a,b] [--json]` | Find a yak, document or view by name: the TUI's `#`, as a command (one process, about 0.1 s on a farm of a thousand yaks). Each answer has the `link` that `open` takes. [Details](#goto) |
| `find <pattern> [--path P] [--kind K] [--regex] [--json]` | Full-text search over yaks, doks, sources' text and sessions. [Details](#find) |
| `inbox [--for human\|agent] [--json]` | Every yak with a `needs` value, across all statuses: **Awaiting a human** and **Awaiting an agent** (each marked `answered` or `requested`). `--for` shows one section; `--json`. [Details](#inbox) |

### `show`

`show <id-or-path> [--json]`

Show one yak: fields, references, children, body + notes. An unknown id exits 1.

**Any address.** `show`, `update`, `mv`, `refs`, `path`, `attach` and [`attachment`](#attachment) take a yak id or the farm path of a document: a dok (`doks/x.md`, `<herd>/doks/x.md`), a session note (`sessions/YYYY/MM/x.md`), a source (`sources/YYYY/MM/<id>`, with or without its slug or `.md`) or a release dok. The `.md` may be left off any of them, with or without a trailing `/` (`doks/x`, `sessions/2026/11/n/`, `<herd>/yaks/<s1>/<id>`), the way a yak's id and a document's attachment directory leave it off: it names `<path>.md` when that file exists, and messages keep naming the `.md` path; this is for arguments only, a link keeps its `.md` so a markdown host follows it, and a path with no `<path>.md` beside it (a directory, say) is refused. A leading `/` (the link form) is accepted, a yak's own file (`/<herd>/yaks/<s1>/<id>.md`, or the unsharded path of schemas 6 to 10) is the yak, and an absolute path inside the farm (what `path` prints) reads as its farm path. Anything else is refused, naming the forms. What each verb does with each kind:

| | yak | dok, release dok | session note | source |
|---|---|---|---|---|
| `show`, `refs`, `path` | yes | yes | yes | yes |
| `update` | yes | fields and body ([below](#update)) | refused | refused (`source set`) |
| `mv` | renames the id | moves the file | refused | refused |
| `attach`, `attachment` | yes | yes | yes | refused (no attachments) |

Given a document, `show` prints its file text, with the file's **hash** (the first 12 hex digits of the sha256 of its bytes) on stderr as `hash: <h>`, so stdout stays the file; `--json` gives the document's [contract shape](#json-contract): `kind`, `path`, `hash`, `type`, `title`, `description` (null when none), `herd` (null outside a herd), `tags`, `fields` parsed, `modified`, `body` and, when the dok has a note log with notes, `notes`. Pass the hash to `update <path> --if-hash`. `dok show <path>` is the old spelling (doks only).

The text header lists `prs:` (comma-separated) after `source:`. `--json` is the task object (with `prs: [...]` when the yak has any, like `source`) plus, when the yak has notes, `notes: [{ts, actor, meta, text}]` in file order (`meta` is an object of the note's [metadata](#note-metadata), `{}` for a plain note; `actor` is null for a bare note). `description` still holds the whole body, notes included. `yaks log --json` entries carry the same `meta`.

### `next`

`next` (alias `ready`)

Hairy yaks whose dependencies are all resolved — the work queue. A yak awaiting a human (`needs: human`) is left out; one that has been answered (`needs: agent`) is included, marked `✓ answered (needs:agent)` (`yaks pickup <id>` when you take it on). `--status` narrows it, never replaces hairy: `next --status shorn` lists nothing, and `list --ready` lists exactly what `next` does. `tangled` is the same.

### `refs`

`refs <id> --incoming [--json]`

Given a document's farm path instead (a dok, session note, source, release dok), `refs` lists the links the document holds (marking any that lead nowhere), and `--incoming` every yak and document that links to it; a source linked by its bare id (`/sources/YYYY/MM/<id>`) counts.

`--incoming` on a document says what came of it. Each yak that links it is one entry (its several links grouped), `<id>  <status>  <release>`, then `closed: <closing note>` and one `L<line>  <link>` row per link:

```text
  yaks-045c  shorn  v0.0.41
    closed: Landed 5d8a524c (herd-files). Reproduced with my build: ...
    L1  /doks/design/changelog.md#2-release-membership-is-computed-never-stored
  yaks-c059  hairy  unreleased
    L1  /doks/design/changelog.md#archaeology-later
```

- The **closing note** is the yak's last note that says something, by anyone, whenever: a plain note, or a change line (not the `--no-change` marker); status moves, `verify`, `landed`, `ask`/`answer`, `checkpoint` and other bookkeeping notes do not count. For a shorn yak that is the verdict (what `shorn --change` wrote, or what was said after the shear); for a dead one, the reason given before `slaughter`, which writes only the move. A yak still hairy or shaving has none, and a finished yak nobody wrote to shows none. The line shows the note's first line; `--json` has all of it.
- The **release** is the earliest release tag whose history holds a commit that names the yak, by the rule of [`release changes`](#release): its id in a non-merge commit's message, or a sha its notes record. `unreleased` when no release tag has one. Release tags are `v*` unless `git config yaks.releaseTags` says otherwise. Run outside a code checkout (from the farm's own worktree) there is no repository to read, and the release is left out rather than saying `unreleased`.
- All the releases come from one `git log` over the release tags, not one call per yak.
- Doks, session notes and attachments that link the document keep one row per link, `path  L<line>  link`.

The reverse: every yak that points AT this one, one line per reference saying how: `child` (its `parent:`), `depends` (its `depends_on:`), or `mention` with where (`title`, `body:L<n>` for a description line, `note:<ts> [actor]` for a note). Then the doks and session notes that link it, one line per link: `dok` or `session`, the path and `:L<line>`, and `<id>#<ts>` when the link names one of the yak's notes. Only markdown links count there (`[x](<id>)`, `[x](<id>#<ts>)`), not a bare id in a dok's prose.

A mention in a yak's description or note is a markdown link that resolves to the subject in any form (`[x](yaks-1a2b)`, the stored `/yaks/yaks/1a/yaks-1a2b.md`, a `#note` link, a link to one of its attachments), or a bare id in the prose around links (plain text in the TUI and on a host since schema 11, but still a reference here); a title mention is a bare id. Ids are whole real ids, matched exactly as `refs` does. Only the files the [derived index](#index) says can refer to the subject are read, and the whole farm when there is no index; the answer is the same either way.

`--json` emits `{kind, path, id, title, incoming: [{kind, path, id, title, status, via, in?, line?, ts?, actor?}], docs: [{kind, path, line, note}]}` (`via` is `child`, `depends` or `mention`; `docs` are the doks and session notes, `kind` `dok` or `session`, `note` the linked note's timestamp or null). Before the [JSON contract](#json-contract) `via` was an `incoming` row's `kind`. The TUI's `B` key opens the same list as a picker.

### `tags`

`tags [--json]`

The farm's one tag vocabulary: each known tag with its description, then the tags in use that the vocabulary does not list, with how many yaks, doks, session notes and sources carry each (`--json`: `[{tag, description, known, yaks, doks, sessions, sources}]`). The vocabulary is the `tags:` map of `schemas/tags.md` (`tag: what it means`), one file for every kind of document; a farm from before it keeps the map in `schemas/yak.md`, which is read too until schema 11, and a tag in both takes the first description. Tags are normalized the same way everywhere: split on commas and whitespace, duplicates dropped, so `dok set --set tags=a,b` writes two tags. Pick from the vocabulary before inventing a tag; the TUI shows tags as `#tag` on every surface.

### `find`

`find <pattern> [--regex] [--path <prefix>]... [--kind yaks|doks|sources|sessions]... [--case-sensitive] [--json]`

One search over the farm's prose. It reads yak files (title, description and notes: the whole file), doks (frontmatter and body), each source's file (`sources/YYYY/MM/<id>.md`, its provenance and text) and the text files beside it (a directory source's tree, a JSON or code original), and `sessions/**.md`. Binary files and files that are not UTF-8 are skipped. It reads only the files the [derived index](#index) says can match (every file when there is no index, with the same result): on this farm's ~700 yaks (about 10 MB) a search takes well under 0.1 s either way, and on a synthetic 10,000-yak farm about 0.15 s with the index against 0.3 s scanning.

- The pattern is a [query](#queries): whole words, case and accents ignored (`find cafe` finds `café`), `"a phrase"` (found across a line break, reported on the line it starts), `-word` (files without it) and `field:value` scopes on the file's document (`type:topic`, `tag:cli`, `status:shaving`). A file is reported when the whole query matches it, at each line where a word or phrase of it starts (line 1 when only field tests or negations matched). A pattern with no letters or digits is refused.
- `--regex` searches line by line with a regular expression: `. [a-z] [^x] \d \w \s \b ^ $ ( ) (?: ) | * + ? {n,m}`, ignoring case. A pattern with a lookaround, backreference or inline flag is refused. Matching is linear in the line, so a pattern cannot hang. `--case-sensitive` searches line by line for the literal text, case exact (with `--regex`, the expression matches case exactly). `-i` is accepted and changes nothing.
- `--path` keeps paths under a prefix of the farm, by whole segments, repeatable: `doks`, `sources`, a herd name (its yaks and its doks), or a longer one such as `doks/topics`. `web` does not match `webby/`, and `doks/topics/vec` does not match `doks/topics/vector.md`. `--scope` is the old name.
- `--kind` keeps one kind of file, repeatable.
- Output is a header per file, `path  title` (the yak's, dok's or source's title), then `path:line: text` per matching line (`line` counts the file's own lines, frontmatter included), text trimmed to about 160 characters around the match. Files come yaks, doks, sources, sessions, each sorted by path.
- `--json` gives `[{kind, path, title, line, text, found_in}]` (a yak's hit also has `id`); `kind` is the kind of the document the line is in, `found_in` the old `kind`, a `--kind` value, kept for one release ([JSON contract](#json-contract)); `[]` when nothing matched.
- Exit 1 when nothing matches, like `grep`; 1 with `error: invalid pattern: ...` when a regex does not parse.

`yaks search` runs the same query over yaks (or `--kind` documents) with the shared filters and lists matching yaks, best first, rather than lines.

### `goto`

`goto [<words>] [--kind yak,dok,source,session,view] [--limit N] [--ids a,b,...] [--json]`

Finds a thing by its name, as the TUI's `#` picker does, and says what to open it with. It is for programs that complete a name as you type (the Pi extension's `/yaks ` menu), and for a person who wants the id of a yak they half remember.

What you type is read as `#` reads it: whole words, the last one a prefix, case and accents ignored; `tag:x` and `status:done`-style scopes work. It matches an id or path, a title and tags, not bodies (that is [`find`](#find)). The answers are ranked as `#` ranks them, because they are the same code: an id or path prefix first, then a title, then a tag; among equals the yaks come first by priority, then the most recently changed. Views whose name starts with what you typed come first; with nothing typed you get the views, then the top yaks. `--limit` (default 14) caps the answers; `--kind` narrows what is searched. Each answer has a `link`: the id for a yak, `/<path>` for a document, the name for a view, all of which [`open`](#open) and `yaks tui --open` take.

`--ids` answers for exactly the ids, farm paths or view names you give, in that order, and leaves out what it does not find: a caller that has some ids (the ones a conversation mentioned) and wants their titles. It does not search.

It reads the farm once and writes nothing; it does not fetch. Nothing is cached or kept running: on this farm (about 1,100 yaks and 250 documents) a call takes about 0.1 s, of which more than half is the git processes every command starts to find the farm (the same on `yaks list`). The [JSON contract](#json-contract) has the shape.

### `open`

`open [<target>] [--in split|full] [--dir auto|right|left|below|above] [--size PCT] [--dry-run] [--json]`

Puts what you name where you work. `<target>` is anything `yaks tui --open` takes (a yak id, `<id>#<note>`, `/doks/x.md#heading`, `commit:<sha>`, `code:path#L10-L14`) or a view by name (`inbox`, `shaving`, `hairy`, `sheds`, `overdue`, or one you saved); with none it opens the whole TUI. It is checked first: an unknown yak or path is an error on stderr, exit 1, before anything opens.

Where: the first of `--in` or the `open.in` of your config that applies. **`split`** is a split of the multiplexer you are in: your own `open.split.command` if you set one, else tmux (`$TMUX`), else Rex (`$REX_BLOCK`). It runs this same `yaks`, in this directory (with `YAKS_DIR`), takes focus, and replaces the previous yaks pane of the window (tmux marks it with the pane option `@yaks_open`, Rex labels the block `yaks-open`). **`full`** runs the TUI in this terminal, in place of the command.

`--dir auto` (the default) goes right when the terminal is wide (at least twice as many columns as rows, and room for a 48-column pane) and below otherwise: the shape of the terminal it runs in, which is the pane you are in. `--size` is the percent of the space the split takes (default 40). That is why `--dir` and `--size` apply to the *first* open only: reopening replaces the yaks pane **in place**, with the side and share it already has (a tmux pane is respawned; a Rex block is split from the old one and the old one closed, so the new takes its slot), and does not decide again from a Pi pane that the first split made narrower. To move it, close it (`q` in the TUI) and open again.

The settings are the `open:` section of `~/.config/yaks/config.yaml`; a flag overrides it:

```yaml
open:
  in: [split, full]       # the places to try, in order
  split:
    direction: auto       # auto | right | left | below | above
    size: 40              # percent
    reuse: true           # replace the yaks pane instead of splitting again
    focus: true           # the new split takes the keyboard
    command: ""           # your own split, `{cmd}` where `yaks tui ...` goes:
                          #   zellij run --direction right -- {cmd}
```

`--json` never takes the terminal: it reports what happened and, for `full`, leaves running `argv` to the caller (the Pi extension hands over its own terminal this way). `--dry-run` decides and checks and changes nothing. The [JSON contract](#json-contract) has the shape.

### `inbox`

`inbox [--for human|agent] [--farm <dir>... | --all-farms] [--json]`

Every yak with a `needs` value, across all statuses, in two sections: **Awaiting a human** (`needs: human`; marked `↩ replied` when its latest note after the ask is from someone other than the asker, i.e. a plain-note reply that did not use `answer`) and **Awaiting an agent** (`needs: agent`), each row marked `answered` or `requested`: whichever of an `ask` or a `request` note came last (a hand-set `needs: agent` with neither counts as `answered`).

`--for` shows one section. `--status` narrows to yaks in that status (`inbox --status shorn`); without it every status is listed.

`--json` is one array of [yaks](#json-contract), each with `needs`, a derived `replied` boolean, and a derived `why`: `"answered"` or `"requested"` for a yak awaiting an agent, else `null`.

**Several farms.** `--farm <dir>` (repeatable; each directory is resolved the way [`farms`](#farms) resolves one) or `--all-farms` (every farm of this machine) lists their inboxes in one go, from any directory, farm or not (the two do not combine). Each farm that has rows gets a heading, `<name> (<checkout>)` (`<name> (no checkout; farm <path>)` when its repository has none here), over the usual two sections; farms with nothing waiting are left out, and farms come sorted by name as in `farms`. The checkout is what to give `yaks -C <checkout> tui --yak <id>` to open a row. `--for`, `--status` and the other [filter flags](#filter-flags-shared) apply in every farm (a `--where` or `--lint` is read against each farm's own files). A farm this yaks cannot read (a schema newer than it supports, or one that needs `yaks migrate`) and a `--farm` directory that is in no farm are a `warning:` on stderr, never a failure, and the exit status is still 0. With these flags `--json` is still one array of yaks, the farms' rows one after another, each also with `farm` (the farm's name), `farm_path` (what `yaks path` prints there) and `checkout` (`null` when there is none); the rows of a plain `inbox` do not have these keys ([JSON contract](#json-contract), contract 6). [`wait`](#wait) watches the current farm only.

`ask` records an `asked: needs <who>` first line in its note: that is what `replied` is measured from, so a yak whose `needs:` was set by hand has no known asker and is never `replied`.

## Documents and links

Doks, sources, session notes and attachments, and the links between everything.

| Command | What it does |
|---|---|
| `path [<id-or-path>...]` / `path <filters>` | Print each yak's (or document's) current file path (absolute, one per line), by id or farm path, or by the shared filter flags (`--all` adds dead yaks; alone, it prints every yak). With neither, prints the farm root this command resolved. [Details](#path) |
| `render <svg> [-o PNG] [--scale N]` | Rasterize an SVG (a file, farm path or attachment) to a PNG with the built-in fonts. [Details](#links) |
| `peek <link>` | Print only what a link names: lines, a section, a dok's head. [Details](#links) |
| `url <target> [--pin]` | Print the web URL (GitHub and GHES, GitLab, Gitea/Forgejo) of a link, yak, attachment or file. A farm file is on the farm branch's remote, a `code:` file on the code repository's. [Details](#links) |
| `mv <from> <to>` | Move a dok, or rename a yak's id (`mv <id> <new-id>`; `rename` is the old spelling), and rewrite every link to it. [Details](#moving-things-keeps-links-right) |
| `archive <path>... [--dry-run]` / `unarchive <path>...` | Take doks and sources out of the farm's knowledge into `.archive/`, keeping them by path; bring them back. [Details](#archive) |
| `source add <path> \| list \| mark <id>` | Save outside material as a write-once source; list them; mark one kept on purpose. [Details](#source) |
| `session note\|touched\|list\|promote` | Session notes: save one at the end of a working session, see what you wrote, list the unreviewed, mark them reviewed. [Details](#session) |
| `dok list\|new\|query\|row\|types\|define` (and `show`/`set`, the old spellings of `show`/`update`) | The farm's doks: markdown documents under `doks/` or `<herd>/doks/` that are not yaks. [Details](#dok) |
| `attach <id-or-doc-path> <path>...` | Copy local files (or a directory, with its layout) under `<herd>/yaks/<s1>/<id>/` and link each in the yak's body — artifact evidence a human can view; given a dok or session note path, into its sibling directory (`doks/x/`). `--no-link` stores them without a body link (the parts of a document that links them itself); `--caption` captions the image it links; `--name` renames a single file; `--note`/`--as` record an attributed note. [Details](#attach) |
| `attachment list <owner> [<file>]` | Print the absolute path of the attachments of a yak, dok, session note or release dok (all, or the one named; a directory is one entry ending in `/`, `-r` lists the files below). `--json`. Read-only. [Details](#attachment) |
| `attachment rename <owner> <old> <new>` | Rename an attachment and rewrite every link to it across the farm. Refuses to overwrite an existing attachment. [Details](#attachment) |
| `attachment promote <owner> <file> [--dok <path>]` | Move an attachment into a source (or, a yak's markdown attachment, a dok), rewriting links. [Details](#attachment) |

### `path`

`path [<id>...]` / `path <filters>`

Print each yak's current file path (absolute, one per line), by id or by the shared filter flags (`--all` adds dead yaks; `yaks path --all` alone prints every yak's path). Each yak's file is `<herd>/yaks/<s1>/<id>.md`, the same path for its whole life (a status move edits it in place); its attachments are in `<herd>/yaks/<s1>/<id>/`. `<s1>` is a **shard**: the first two digits of the id after its herd (`yaks-1a2b` is `yaks/yaks/1a/yaks-1a2b.md`), one more level for each two more digits (`yaks-1a2b3c` is `yaks/yaks/1a/2b/yaks-1a2b3c.md`), so no directory passes the 1,000 entries a host lists. New ids get a fifth hex digit once a herd holds 4,096 yaks, a sixth at 65,536 (a herd stays at most 1/16 full); an id never changes.

A document's farm path (`doks/x.md`, `sources/YYYY/MM/<id>`) prints its file's absolute path; ids and paths mix. An unknown id or missing document goes to stderr with a non-zero exit (known ones still print). Ids or filters, not both; with neither, prints the farm root this command resolved (the farm branch's worktree, when the farm is a branch): which farm am I on?

### `dok`

`dok list [<prefix>]` · `dok new <path>` · `dok query` · `dok row set|delete` · `dok types` · `dok define <kind>` · (`dok show <path>` and `dok set <path>`, the old spellings of [`show <path>`](#show) and [`update <path>`](#update))

Doks are the farm's other documents: research, decision records, design notes, anything that should outlive one yak and stay beside the work. A dok lives under `doks/` (farm-wide) or `<herd>/doks/` (one herd's), at any depth, and is named by its path from the farm root: `doks/topics/vector-search.md`. A leading `/` is accepted (`/doks/x.md`, the form links use). Product docs that ship with the code stay in the code repo's `docs/`.

A dok is markdown with YAML frontmatter in OKF's shape: `type:` (`note`, the default; `topic`, a living dok about one subject; `howto`; `summary`, a digest of one source; or a typed kind), `title:`, and any other field (`description`, `tags`, `sources`, `status`, `stale_after`, ...). Every field round-trips exactly as written. A dok has a note log like a yak's (`update <path> --note`, see [`update`](#update)) but no `updated:` field: git says when one changed.

- `dok list [<prefix>]` prints a [row](#rows) per dok (path, type, title, tags), sorted by path, with the dok's `description:` (its index line: when to read it) on the line below when it has one; `<prefix>` narrows it (`doks/topics`, `yaks/doks`). `--json` adds a `description` (null when none) to each dok, as `show <path> --json` does. `yaks check` lists doks with none.
- `show <path>` prints the dok (see [`show`](#show)); `dok show <path>` is the old spelling.
- `dok new <path> [--type T] [--title T] [--set key=value ...] [--description TEXT | --description-file PATH]` creates a dok. The path must be `doks/<parts>.md` or `<herd>/doks/<parts>.md`, every part lowercase-kebab (`a-z`, `0-9`, `-`, and a `.` inside a name, for a version); an existing file is refused. The title defaults to the file name (`heat-pump.md` → `Heat pump`). It is stamped `created:` with the time it was made (UTC, as a yak's), unless `--set created=...` gives one; nothing stamps an `updated:`, which hand edits would leave stale.
- `update <path>` edits a dok's fields and body (see [`update`](#update)); `dok set <path>` is the old spelling, with `--body`/`--body-file` as old names for `--description`/`--description-file`.
- `dok query [--type T] [--where key=[op]value ...] [--path P]` lists doks whose fields match, all tests ANDed, with the shared [`--where` operators](#queries): `key=x` equals (ignoring case and accents; a list field such as `tags` matches when any item does), `key=~text` contains, `key=<x` `<=x` `>x` `>=x` compare (numbers numerically, otherwise as text, so `YYYY-MM-DD` dates order correctly: `--where "renews=<2026-12-01"`), `key=!x` is not equal (a missing field, or a list without `x`, matches), and `key=` is missing or empty. A dotted key (`engagement.pct=>90`) is an error: fields are flat. The same tests filter `--rows` on a column. `yaks list --kind dok --where ...` runs the same query.
- `dok row set <dok>#<key> [--set column=value ...]` creates or updates the row of a **table dok** whose first column is `<key>`; `dok row delete <dok>#<key>` removes it. Only the table's lines change: the rest of the dok is kept byte for byte, untouched rows keep their text, a `|` in a value is written `\|` (and read back), and a column the table lacks is appended to the header, the separator and every row (empty cells). A new row goes at the end, or in place when the rows are already sorted by key (ignoring case). Refused, with what to do, when the dok has no table (the first line starting with `|`, followed by a `| --- |` line) or two rows share the key; `--set` cannot change the key column (delete the row and set a new one); a value is one line.

`--set` values parse like `update --set`: `[a, b]` is a list, `{a: b}` a map. `--description -` reads stdin (`--body` is the old name). `dok query --path` keeps doks under a prefix by whole segments (`--prefix` is the old name). Editing a dok by hand is fine; `yaks doctor` checks doks (below). `list` and `query` take `--json`.

**Typed doks.** A kind other than the untyped four can have a schema, `schemas/<type>.md`, saying which fields its doks have, in Hearth's format:

```markdown
---
type: Dok Type
title: Appliance
fields:
  name: {type: text, required: true}
  purchased: date
  warranty: {type: text, default: none, description: Until when}
---
```

A field is `{type, required, default, description}` or the shorthand `name: <type>`; types are `text`, `number`, `bool`, `date`, `datetime`, `money` (`649.00 USD`), `link`, `list` (anything else reads as text, with a warning). Schemas only advise: `dok new` fills in defaults, `dok new`/`dok set` print warnings (a usually-set field missing, a value of the wrong type, a field the schema does not list), and `doctor` reports them as `schema-mismatch`. No write is ever refused. `dok types` lists the untyped kinds and every schema with its fields. A small list whose rows aren't doks of their own is a **table dok**: a dok of that type whose body holds a markdown table; `dok query --rows [--type T] [--where column=value]` lists its rows, and `dok row set|delete <dok>#<key>` writes one.

`dok define <kind> --field name=type[!] ... [--title T] [--description D] [--stale-after P1Y] [--replace]` writes the schema, so you need not write it by hand:

```sh
yaks dok define appliance --field name=text! --field purchased=date --stale-after P1Y
```

- `--field name=type` is repeatable; a trailing `!` (`name=text!`) marks the field required. The types are those above; any other type, a field name that is not letters, digits, `_` and `-`, or a field given twice is refused. A new file gets `type: Dok Type`, a `title` (`--title`, else the kind's name capitalised), and the fields in the shape `dok types` reads (`name: date`, or `{type: text, required: true}`).
- **It merges into an existing schema.** Fields the file has are kept as written, and so is every other key (`tags:`, comments) and its prose; new fields are appended. `--title`, `--description` and `--stale-after` (a duration such as `P6M`, or a date) are written only when given. A field that already exists with a different type or required flag is refused, with nothing written, unless you pass `--replace`; its `default` and `description` then stay. A field's `default` and `description` have no flag: edit the file for those.
- The kind is lowercase letters, digits and `-`. The untyped kinds (`note`, `topic`, `howto`, `summary`) are refused. Saying nothing to define (no field, title, description or `--stale-after`) is refused. It prints `Created`, `Updated` (what was added, changed or set) or `No changes to` the file. One commit.

`schemas/yak.md` extends yaks the same way: its `fields:` describe extra yak fields (`commit: text`) and may document a built-in one (`priority: {type: number, description: ...}`), checked by `doctor`. Session notes and sources are checked too: `schemas/session-review.md` (a session note's `type`) and `schemas/source.md` apply to their files like any other schema, with each kind's own fields (`actor`, `day`, `media_type`, `sha256`, ...) never reported as unlisted.

**Kinds.** Every farm document is one of five kinds, registered in Rust (`src/kinds.rs`): yak, dok, session, source and release (a dok of `type: release`). A kind has a path rule, an identity and *capabilities*: a lifecycle, notes (the `#### <timestamp>` log: a yak, a dok and a release dok have it), dependencies (`parent`, `depends_on`), recurrence and `needs` (`due`, `every`, `wake`, `regrown`, `needs`), freshness (`stale_after`, `verified`), table rows and provenance. A schema adds fields; it cannot add a capability. A field that has behaviour only on kinds with a capability, sitting on a kind without it, is reported (`doctor` as `schema-mismatch`, and `dok new`/`dok set` on stderr): ``doks/a.md: `due:` has behaviour only on kinds with recurrence and needs (yak); a dok has none, so it does nothing here``. Plain data fields with common names (`status`, `priority`, `source`) are never reported.

### `source`

`source add <path> [--title T] [--url URL] [--text FILE] [--part-of sources/YYYY/MM/<id>.md] [--refresh] [--text-only]` · `source list [--json]` · `source set <id> [--title T] [--description-file FILE]` · `source mark <id> (--uncited WHY | --superseded-by <id> | --clear)` · `promote <id>/<file> [--dok <path>]`

A **source** is a snapshot of material from outside the farm, written once and cited from doks (`sources:`) and yaks (a link). It is one markdown file, `sources/YYYY/MM/<id>-<slug>.md`, the **id** being `<YYYY-MM-DD>-<first 8 hex of its sha256>` and the **slug** a readable suffix from its title (lowercase ASCII letters and digits joined by hyphens, at most 48 characters cut on a word, `untitled` when the title has none; `Hello, World!` gives `-hello-world`). The id is the source's identity; the slug only makes a tree listing readable. The file's frontmatter says what it is and where it came from: `type: source`, `title`, `description`, `file` (the original kept beside it, when there is one), `file_count` (a directory), `media_type`, `size`, `sha256`, `previous_sha256` (after a refresh), `part_of`, `skipped:` (what a directory's walk left out), a `sources:` entry (`resource`, `last_modified`, `retrieved`; a local file's `resource` is its file name, never an absolute path, and no `host` is recorded, since a shared farm's readers can use neither; `--url` or, for `promote`, the attachment's `<id>/<file>` is the resource when there is one) and `generated: {by, at}` (Hearth's fields). Its body is the text you read: a markdown or plain-text original is the body itself and is not kept twice; with `--text` the body is your conversion (HTML and PDF are not text: yaks never treats markup as its text) and the original is kept; another text type (JSON, CSV, code) is kept, with a fenced copy as the body; a binary with no text is kept, and the body says to save it again with `--text`. What is kept goes in the directory beside the file, `sources/YYYY/MM/<id>-<slug>/`, the pattern a dok's and a yak's attachments follow; a directory source's tree goes there as it was, so its own relative links work, and its body links the tree (or is your `--text` summary of it). A link to a heading of the text is `/sources/YYYY/MM/<id>.md#heading`, and whoever follows it sees the provenance at the top of the same page.

- `source add <path>` saves a file (up to 20 MiB; larger is refused) or a small directory (up to 200 files and 5 MiB). A directory keeps its dot files and dot directories (`.github/`, `.agents/`, `.gitignore`) and leaves out only `.git`, `.DS_Store`, `node_modules`, `target`, `__pycache__`, `.venv`, `venv`, `dist` and `build`, wherever they occur, and never follows a symlink (a link to a file or a directory is not copied, whatever it points at, and is listed as skipped, without a trailing `/`); the command prints what it left out (`Saved sources/YYYY/MM/<id>.md (168 files; skipped 3: .git/, node_modules/, target/)`, at most five named) and the source's `skipped:` field lists every one, so a snapshot never looks more complete than it is. Saving the same content again, on any day and whatever `--title` says, reports `Already saved:` with the existing source and writes and renames nothing (when `--title` names a different title it says so: `Already saved: sources/YYYY/MM/<id>.md (kept the title "Old"; --title "New" ignored: `yaks source set <id> --title ...` changes it)`): it matches the `sha256:` in each source's frontmatter, never a name. Two different sources with the same title have different ids, so their names never clash. Bytes whose id (`<date>-<sha8>`) a different source already has (a 32-bit hash-prefix collision on one day) are refused rather than overwriting it; save them on another day. A path already inside the farm is refused: link it instead.
- **Ids with or without the slug.** Everywhere a source is named (`source mark`, `--superseded-by`, `--part-of`, a `sources:` entry, a link such as `/sources/YYYY/MM/<id>`, `/sources/YYYY/MM/<id>.md` or `/sources/YYYY/MM/<id>/<file>`, `peek`, `doctor`), `<date>-<sha8>` finds the source whether it is named `<id>` or `<id>-<slug>`, and the full `<id>-<slug>` works too. A wrong slug on a real id does not resolve. `part_of` is stored as the path that exists.
- yaks fetches nothing and converts nothing. To save a web page, download it (or have your agent do so), convert it to markdown, and save it **once**: `source add page.html --url <page> --title "<what it is>" --text page.md`. The URL becomes the resource, your conversion the body, and the original is kept beside the file. `--text` takes a file and is refused for one that is not UTF-8; on a directory it becomes the body in place of the link to the tree. `--part-of` records which source a part (a screenshot of that page) belongs to, never a conversion of the same thing.
- The description is built from the URL or the file's name, never from a path on your machine. Neither is the path or the machine's host name recorded in the `sources:` entry (earlier versions recorded both for a file outside a temp directory; existing sources are not rewritten).
- **One file for text.** A markdown or plain-text original is the source's body, kept once. `--text-only` does the same for any text file (a JSON export, a code file) whose text is all you want: no copy of the original is kept beside it. It is refused for a directory, for a file that is not text or not UTF-8, and together with `--text`; it works with `--refresh`.
- **Living sources.** A source is a snapshot, so by default a changed page is a second source. For material that changes under a stable URL (a shared document, a wiki page), `source add <file> --url <URL> --refresh` updates in place: the source whose resource is `<URL>` keeps its name and id (the slug is not changed when the title is: a rename would break every link), takes the new text, original, `sha256` and `size`, and records the hash it replaced as `previous_sha256`; its title and `part_of` are kept unless you give new ones; the file has the current title, which `source list` and `mark` show. Unchanged content reports `Already saved:` and writes nothing; a new URL is saved as a new source (so one command creates and refreshes), and `--refresh` without `--url`, or with a URL that more than one source names, is refused. Citations of the source stay valid, and the farm's git history keeps the earlier versions. The id's `-<sha8>` is the hash it was first saved with, so saving the same content again finds a source by the `sha256:` in its frontmatter, not by its id. yaks still fetches and converts nothing: a skill (or you) fetches the document and hands yaks the file, and nothing refreshes by itself.
- `source list` prints the directory, media type, title and resource, oldest first. A part (saved with `--part-of`) is indented under its source with `└`, and a marker ends the row of a source `yaks check` would act on: `[uncited]` on the head of a family that no dok or yak cites (the parts have none: the family is one), `[kept uncited: <why>]` and `[superseded by <id>]` for the marks `source mark` sets. The citation rule is `check`'s own, so the two agree. `--json` is the [contract shape](#json-contract) of a source (`kind: source`, `path`, `title`, `media_type`, `resource`, `fields`, `modified`; `dir` is the old key, kept for one release); `fields.part_of`, `fields.uncited`, `fields.superseded_by` carry the marks.
- `source set <id> [--title <title>] [--description-file <file> | --description <text>]` corrects a source in place, as one commit: its title, the one field a person would fix, and/or its text, the body (`--description-file -` reads stdin; `--text` is the old name). New text is for a source that had none or had a poor one (a scan OCR'd later, a better conversion): it replaces the body and stamps `text_updated: {by, at}`; the provenance, `sha256` and any original kept beside the file stay as saved, so a save of the same bytes still finds the source. Give at least one of the two. `<id>` is as for `source mark`: the id with or without its slug, `sources/YYYY/MM/<id>`, or `sources/YYYY/MM/<id>.md`. The file keeps its name, slug and all, since a rename would break every link to it, so `source list` shows the new title and the tree still shows the old slug. An empty or multi-line title, empty text and a missing source are refused, with nothing written; the same title reports `No changes`. `source add` of the same bytes never retitles (see above).
- `source mark <id> (--uncited "<why>" | --superseded-by <id> | --clear)` keeps a source off `yaks check`'s list of uncited sources, by writing the field it honours in the source's file (`uncited: <why>` or `superseded_by: /sources/YYYY/MM/<id>.md`, a link) as one commit. `<id>` is the source's id (with or without its slug), `sources/YYYY/MM/<id>`, or `sources/YYYY/MM/<id>.md`; `--superseded-by` takes the same forms for the newer source. One mark at a time: setting one replaces the other, and `--clear` removes either. A missing source, a `--superseded-by` that does not exist or names the source itself, and an empty reason are refused, with nothing written. Marking one source of a `--part-of` family keeps the whole family off the list, as a citation would. It is only a mark: the source stays, and so does its history.
- `attachment promote <owner> <file>` (old spelling `promote <id>/<file>`) turns an attachment of a yak, dok or session note into a source (resource `<owner>/<file>`). `<file>` is one file: its name, a path inside an attached directory (`hoa/Board/x.pdf`), or the absolute path `attachment list` prints (`rename` and the `list` FILE take those too); directories the move leaves empty are removed, and an attached directory is refused (promote its files one at a time); `--dok doks/<path>.md` turns a markdown attachment into a dok instead (given `type: note` and a title when it has no frontmatter). The attachment is removed and every link to it, in any yak, markdown attachment, dok, session note or source, now points at the new place (see [moving things](#moving-things-keeps-links-right)); a markdown attachment promoted to a dok has its bare sibling links (`shot.png`) rewritten to the farm-root path (`/<herd>/yaks/<s1>/<id>/shot.png`) so they keep naming the yak's attachments.

### `archive`

`archive <path>... [--dry-run]` takes doks and sources out of the farm's knowledge without deleting them. Each moves under one `.archive/` directory at the farm root, at the path it had (`doks/topics/x.md` to `.archive/doks/topics/x.md`; a source, named by its id with or without the slug or as `sources/YYYY/MM/<id>.md`, to `.archive/sources/YYYY/MM/<id>-<slug>.md` with the directory beside it). A dok's attachment directory goes along; `archive` refuses one that also holds doks, unless they are archived with it.

`find`, `dok list`, `dok query`, `source list` and `check`'s citations skip `.archive/`, as they skip every dot path, so an archived item is out of search, listings and an agent's context. It is still a file of the farm: `peek /.archive/doks/topics/x.md` reads it, `doctor` checks its links, and git keeps it.

The whole batch is one commit, so archive things that link to each other together:

- links among the items archived together, and to items already archived, are rewritten to their `.archive/` paths and keep working;
- links from live yaks, doks, sources, session notes and markdown attachments to an archived item are **removed**, keeping their text (`[the deed](/sources/YYYY/MM/<id>.md)` becomes `the deed`; a pinned `@rev` link too), and so are frontmatter entries naming it (`sources:`, `part_of:`, `superseded_by:`, a schema's link fields), so nothing live points into the archive;
- a live document that still names an archived item in plain text is listed, not edited;
- an archived dok's links to live documents stay as they are.

`--dry-run` prints the same lists and writes nothing.

`unarchive <path>... [--dry-run]` moves items back, given by their live path or their `.archive/` path. Links among archived items follow them back; a restored document's links to items still archived are removed. Links `archive` removed are not restored (it says so): add back the ones you want.

`check` reports `archived-link` for a live document that links into `.archive/` (a hand edit, or a link written after the archive).

### `session`

`session note --title T (--description - | --description-file F) [--since WHEN] [--harness H]` · `session touched [--since WHEN] [--by ACTOR] [--json]` · `session list [--unreviewed] [--since DATE] [--where key=[op]value ...] [--json]` · `session promote <path>...`

A **session note** is a short account of one working session, kept so a later review can move what it learned into doks and a weekly reflection can learn from how sessions go. The `yaks-session` skill says when to write one and what goes in it; this is the mechanics.

- `session note` saves `sessions/YYYY/MM/<actor>-<day>-<hhmm>-<slug>.md` (the date and time in UTC, the same instant as `day:` and `written:`) as one commit and prints its path. The body is markdown with `## Summary`, `## Turns` (one `- <verdict>: <reason>` per request; verdict `good`, `partial`, `failed` or `unclear`), `## Lessons` (`- none` when none), and optionally `## Discussion` and `## Saved`. A turn without a verdict, a missing section or a body over 12,000 characters is refused, and nothing is written.
- yaks writes the frontmatter: `type: session-review`, `title`, `source: session-note`, `actor`, `person` (git `user.name`), `host`, `harness` (`--harness`, else `delta` or `claude-code` when the environment says so), `thread` (`$YAKS_THREAD`, else the Delta thread id: the way back to the transcript), `day` (the UTC date), `written` (when it was saved, UTC: `2026-11-06T23:30:56Z`) and a count of each verdict. Older notes call that field `reviewed`; yaks still reads it, and does not rewrite those notes. A review's stamp is `promoted`, not `written`.
- Without a `## Saved` section, yaks writes one before `## Lessons` from `session touched`.
- `session touched` lists what an actor (you, else `--by`) wrote in the farm since `--since` (`2h`, a date or an RFC 3339 time; default: its latest session note, at most 12 hours back): each yak it created, moved or noted, with a [link to each note](#links), then the doks, sources and schemas its commits created or changed. A hand edit committed with a plain `yaks commit` carries no actor, so it is not listed; `yaks commit --as <actor>` stamps it.
- `session list` prints path, day, actor, verdict counts and title, oldest first; `--unreviewed` keeps the agents' own notes (`source: session-note`) without `promoted:`. `--since <date>` keeps the notes whose `day` is on or after it, reviewed or not (a duration such as `7d` counts back from today): a reflection round's notes. `--where` tests any frontmatter field, as the [shared `--where`](#queries) does (`--where actor=qtree-1`).
- `session promote <path>...` stamps `promoted: <today>` on each, in one commit, once the review has kept what they learned; one already stamped is reported and left alone.
- `doctor` checks the links in session notes, and `find --kind sessions` searches them.

### Links

Yaks and doks link with ordinary markdown links, in one grammar: `<target>[@<rev>][#<anchor>]`.

| Target | Form | Example |
|---|---|---|
| a yak | a link: its full id, or its file path from the farm root, which a markdown host follows (a bare id in prose is plain text) | `[x](yaks-1a2b)`, `/yaks/yaks/1a/yaks-1a2b.md` |
| one note of a yak | the id, `#` and the note's timestamp; or the file path and the heading's slug | `[the answer](yaks-1a2b#2026-11-04T22:13:03Z)`, `/yaks/yaks/1a/yaks-1a2b.md#2026-11-04t221303z` |
| a farm document | path from the farm root, leading `/` | `/doks/topics/x.md`, `/sources/YYYY/MM/<id>.md` |
| inside an archive | the path goes *through* an attached `.zip`, `.tar`, `.tar.gz` or `.tgz`, as through a directory: `<id>/<archive>/<path>` (a file, with `#L12`), `<id>/<archive>/<dir>/`, `<id>/<archive>/` (its top), or the same from the farm root | `yaks-1a2b/code.zip/src/main.rs#L12`, `/doks/x/b.tar.gz/dir/` |
| a farm directory | a farm path ending in `/`, from the farm root or below the linking dok | `/doks/topics/x/`, `x/` (a dok's sibling directory, from `doks/topics/x.md`) |
| below the linking dok | relative, downward only | `notes/detail.md` (from `doks/topics/x.md`) |
| a yak's attachment | `<id>/<file>`, from anywhere (a file of an attached directory: `<id>/<dir>/<path>`; the directory itself: `<id>/<dir>/`; all of the yak's attachments: `<id>/`); inside an attachment, a bare sibling `<file>` | `yaks-1a2b/log.txt`, `yaks-1a2b/proj/src/main.rs`, `shot.png` |
| the code repository | `code:` and a path from the repo root; a path ending in `/` is a directory of it | `code:src/foo.rs#L12-L40`, `code:docs/` |
| a code commit | `commit:` and 7 to 40 hex digits; or the host's commit URL | `commit:3f2a9c1`, `https://github.com/o/r/commit/3f2a9c1...` |
| another farm | a neighbour (declared in `config.yaml`): a yak by its id, or `<name>:` and a link in that farm's own forms | `[x](potemkin-30c8)`, `potemkin:/doks/x.md#setup`, `potemkin:code:src/a.rs@3f2a9c1:12`, `potemkin:commit:5b68be59` |
| a URL | as is | `https://...` |

- `@<rev>` (7 to 40 hex digits) pins a path to a commit: a farm path to a farm-branch commit, a `code:` path to a code commit (`code:src/foo.rs@3f2a9c1#L12`, `/doks/x.md@91be0d2#setup`). A file stored in Git LFS reads as its content at that commit (through `git lfs smudge`), not the pointer; with git-lfs missing or the object unfetchable the link says so.
- `#L12` or `#L12-L40` names lines; any other `#anchor` a heading, by GitHub's slug rule (lowercase, spaces to `-`, punctuation dropped; a repeated heading gets `-1`, `-2`). The editor and compiler shorthand means the same lines on any path: `code:src/foo.rs:12`, `:12-40`, `:L12-L40`, after an `@<rev>` too (`code:src/foo.rs@3f2a9c1:12`); with a `#` fragment the fragment wins. yaks writes the `#L` form.
- **A note** (of a yak, or of a dok that has a note log) is named by its timestamp, which it keeps for life (removing another note never shifts it). Notes written in the same second (a shear note and its move) share one: the first is the plain timestamp, later ones take `-1`, `-2`. `yaks update --note` prints the new note's link (a yak's; a dok's is `/doks/x.md#<slug>`, which `peek`, `doctor`, `mv` and the TUI treat the same way) (`Updated yaks-1a2b: note yaks-1a2b#2026-11-04T22:13:03Z`; on a farm at schema 9 the path form, `/yaks/yaks/1a/yaks-1a2b.md#2026-11-04t221303z`, which GitHub follows), so copy it rather than building one; `peek` prints just that note and `doctor` reports a note link that leads nowhere. The TUI follows one to its yak, cursor on that note.
- **In a file attached to a yak**, a bare file name is another attachment of the same yak (`![crop](shot.png)` in `yaks-1a2b/evidence.md` is `yaks-1a2b/shot.png`), because that is where any other markdown viewer looks for it too; only a bare name counts (a link down into an attached directory names it from the yak: `<id>/<dir>/<path>`), and `<id>/<file>`, `/farm/path`, `code:` and URLs mean what they do anywhere. `doctor` checks the links inside markdown attachments, and `rename-attachment` and `promote` keep them right.
- A relative link never climbs with `../`: link from the farm root instead. In yaks the older code forms stay valid: `../src/foo.rs` and the pinned `../blob/<sha>/src/foo.rs`.
- `code:` links resolve in the code checkout: the git top-level of the directory yaks runs in, else the repository's main checkout. **A `code:` path ending in `/` names a directory of it** (`code:docs/`, yaks-93dd), as a farm path does: `peek` lists its top level, the TUI opens it as the directory tree, `url` gives the host's `tree/<branch>/docs` page (GitHub; `-/tree/` on GitLab, the `src/` page on Gitea/Forgejo), and `check` reports one that is gone (`code-gone`). Pinned (`code:docs/@3f2a9c1`) it is the tree of that commit, read with `git ls-tree`, and `url` gives `tree/<sha>/docs`; unpinned it is the working directory. A directory has no `#L` or heading anchor (one is dropped). Only a `..` segment is refused as climbing out; any other malformed `code:` or `commit:` link says what it takes.
- **Writers store links a host can follow** (yaks-ca59). `create` and `update` (description and notes, and `ask`/`answer`/`request`/`pickup`/`shorn --change` text), `dok new`, `update <dok>` and `dok row set`, and `session note`, the TUI's editors included, rewrite the links of the text they are given as they save it, code spans and fences untouched, never the rest of the farm. A bare yak id (`[x](yaks-1a2b)`, `[n](yaks-1a2b#2026-11-04T22:13:03Z)`) becomes `/<herd>/yaks/<s1>/<id>.md[#2026-11-04t221303z]` and an `<id>/<file>` attachment link the form that works from where it sits (the schema-9 migration's rule, one function: `links::canonical_dest`). A link pinned with `@<sha>`, which GitHub reads as part of the file name and 404s, becomes the host URL at that commit: `.../raw/<sha>/<path>` for an image (what an `<img>` loads), `.../blob/<sha>/<path>[#anchor]` for anything else. A pinned `code:` link likewise, on the code repository's host. That needs a recognised host remote (GitHub, GitLab, Gitea/Forgejo) and, for a farm path, a farm that is not private; with no remote, a local-path remote, an unknown host, a private farm, or a commit the checkout does not have, the link stays as written. Both forms stay readable forever.
- **Host URLs of the farm read back as pinned farm links**, the way the code repository's do: `.../blob/<sha>/<path>[#heading]` and `.../raw/<sha>/<path>` on the farm branch's remote read as `<path>@<sha>` (`peek`, `url`, the TUI, `doctor`). The farm and the code can share one repository (this one does): such a URL is the farm's when the commit is on the farm branch, the code's otherwise; a farm with a repository of its own needs no telling apart.
- **Host URLs of the code repository read as what they name.** Its commit page (`https://github.com/o/r/commit/<sha>`, and the GitLab and Gitea/Forgejo forms) is a `commit:` link, and a file pinned to a commit (`.../blob/<sha>/src/foo.rs#L12-L20`) is a pinned `code:` link, so `peek`, `url` and `doctor`'s cited-code check treat both like the short forms. A file at a branch stays a URL, and another repository's pages read as [links into another farm](#links) (the next item). A commit link names a code commit only, never a farm commit; a bare hash in prose is not a link.

- **Links into other farms** (yaks-1588). A farm lists its neighbours in `config.yaml`, committed so every machine rewrites alike:

  ```yaml
  neighbors:
    potemkin:
      url: https://github.com/fullstorydev/potemkin
      herds: [potemkin]   # optional: the herds it holds (default: the name)
      branch: yaks        # optional: its farm branch (default: yaks)
      host: github        # optional: github|gitlab|gitea|forgejo, for a custom domain
  ```

  (`neighbors: {potemkin: {url: ...}}` on one line reads too.) Writers store a short form as the neighbour's host URL with the link text unchanged, so GitHub and the TUI both show the short form: `[potemkin-30c8](potemkin-30c8)` (a yak of one of its herds; `#<note>` names a note) is `.../blob/yaks/potemkin/yaks/30/potemkin-30c8.md`, `potemkin:/doks/x.md[@sha][#heading]` the dok on its farm branch, `potemkin:code:<path>[@sha][:12-40 | #L12-L40]` (a path ending in `/` is a directory) the file at its pin or, unpinned, at `HEAD` (the host resolves that to the default branch), and `potemkin:commit:<sha>` its commit page. An image link gets the URL that serves its bytes. A name that is not a neighbour is left as written, a yak of this farm is always this farm's, and the bare id of a neighbour's herd in prose is a `yak-id` lint finding. **Reading needs no setting**: a host URL whose path has the farm layout (`<herd>/yaks/<s1>/<id>.md`, or `doks/`, `sources/`, `sessions/` on the branch `yaks`) or that is a commit, file or directory page of GitHub, GitLab or Gitea/Forgejo is recognised by its shape, so `peek` names it as the short form (`potemkin-30c8`, `potemkin:/doks/x.md`, `potemkin:code:src/a.rs:L12-L20`, `potemkin:commit:5b68be5`), the TUI's status bar shows that name under a collapsed link. **Following one reads the neighbour's own checkout when its repository is on this machine** (yaks-38ed): `peek` and the TUI find it among the machine's farms ([`yaks farms`](#farms)) by its `origin` URL, so a yak or dok is read in its farm worktree, a `code:` file or directory in its code checkout (the working tree for `HEAD`, `git show` at a commit or another branch) and a commit with `git show` there, with no setting. The TUI opens it in the pane like this farm's own (read-only: `E`, `M` and `O` refuse, `o` comes back, the header shows the short form). When the repository is not checked out here, or the file or yak is not in the copy, `peek` prints the name and URL with the reason, and Enter opens the page in the browser with the reason on the status line. `doctor` checks such a link when the repository is local (a missing yak or file is a `broken-link`) and stays quiet when it is not. A short form that no writer rewrote (a hand edit) is a `broken-link` that says what to write. Relations (`parent:`, `depends_on:`) stay farm-local. `yaks url potemkin-30c8` and `yaks url potemkin:/doks/x.md` print the host URL. A link inside a neighbour's document, written for that farm (`/doks/x.md`, a yak id of its own, `code:src/a.rs`), is followed in the TUI as a link of that farm, with its peek and pictures read from the neighbour too; `yaks peek` of the document itself is unchanged. The setting is read for writing, `url`, `peek`, lint and `doctor`; `doctor` reports an entry it cannot use or a herd two neighbours (or this farm) claim as `bad-neighbor`.

`peek <link> [--context N]` prints only what a link names: the lines (numbered; `--context` widens them), the section under a heading (up to the next heading of the same or a higher level), or with no anchor a dok's frontmatter and first paragraph (the first 20 lines of anything else). A pinned link reads the file as it was at that commit; a `commit:` link prints the commit's hash, author, date, message and changed files (`+added -deleted`). A directory link (`<id>/<dir>/`, `/doks/x/`, `code:docs/`) prints the directory's top level, one entry a line (`name/` for a directory), leaving out `.git` and symlinks as the TUI's directory view does. **A link through an archive** (`<id>/code.zip/src/main.rs#L12`) prints the member's lines like any file, and `<id>/code.zip/` or `<id>/code.zip/src/` lists the archive's top level or that directory; `doctor` checks that the member exists (an archive is read-only and nothing is ever extracted or unpacked into the farm). Formats are `.zip`, `.tar`, `.tar.gz` and `.tgz`; `.7z`, `.bz2`, `.xz` and a bare `.gz` are plain files, as is an archive over 50 MiB or one that does not open. A member with an absolute or `..` path, a `.git` component or a symlink is skipped (never listed, never readable), an archive indexes its first 10 000 members, and a member read is capped. `url` refuses a member (a host shows the archive, not its files); link the archive file instead. Exits non-zero, saying why, for a missing file, directory, heading or line.

`url <target> [--pin]` prints the web URL of what a link, a yak id, an attachment (`<id>/<file>`) or a file path names, on the host of the repository it lives in: a farm file on the farm branch's remote (`branch.<farm branch>.remote`, else `origin`), a `code:` file on the code repository's, which differ when `yaks.farm` shares another repo's farm. `<target>` is a link as written (`/doks/x.md#setup`, `code:src/foo.rs@3f2a9c1#L12-L20`) or a path to a file in the farm or the code checkout. Without `--pin` the URL names the branch, so it stays good; with `--pin` it names the commit (HEAD of the farm or the code checkout), a permalink. A `code:` link already pinned with `@<sha>` always names that commit, a `commit:<sha>` link the host's commit page, and `#L12-L20` becomes the host's line fragment (`?plain=1` first on a GitHub `.md` file). The URL is only worth giving once the remote has what it names: when the commit or the file is not on the remote as last fetched, `url` falls back to the branch where it can and says so on stderr. It refuses, saying why, with no remote, with a local-path remote, with a private farm (`yaks.private`) and with a host it does not know. GitHub, GitLab and Gitea/Forgejo are supported (Bitbucket and Azure DevOps are not); a custom domain declares its kind with `git config yaks.host github|gitlab|gitea|forgejo`. Read-only.

`/sources/YYYY/MM/<id>` names a source and reads as its file, `sources/YYYY/MM/<id>.md`, everywhere (`peek`, `doctor`, the TUI viewer); `/sources/YYYY/MM/<id>/<file>` is a file beside it (its original, or a file of its tree).

`render <svg> [-o <png>] [--scale N]` rasterizes an SVG to a PNG with the fonts built into yaks, the same rasterizer and fonts as the TUI's image viewer, so the PNG is what `yaks tui` shows on any machine (no browser, no system fonts). `<svg>` is a file path, else a farm path (`/doks/x.svg`) or an attachment (`yaks-1a2b/frame.svg`). The PNG goes to `<stem>.png` in the current directory unless `-o` names a file (`-o -`: stdout); the path is printed. `--scale` is pixels per SVG pixel (default 2). Characters the fonts lack draw as a visible box; the fonts cover Latin, box drawing, blocks, braille, arrows, common symbols and about 250 common emoji (not CJK, flags or Powerline glyphs).

`refs <dok path> [--incoming] [--json]` lists the links a dok holds (marking any that lead nowhere), or with `--incoming` every yak and document that links to it, a yak with its status, closing note and the release that shipped it ([`refs`](#refs)).

`mv <from> <to> [--dry-run]` moves a dok (given a yak id, `mv <id> <new-id>` renames the yak, as `rename` did) and rewrites every link to it (see [moving things](#moving-things-keeps-links-right)), in the farm-root form, keeping each link's `#anchor`; a pinned link (`@<rev>`) keeps naming the path at that commit; the moved dok's own relative links are rewritten to keep their targets. The destination follows `dok new`'s naming rule. The dok's attachment directory (its sibling `doks/x/`, see [`attach`](#attach)) moves with it, and links into it follow (the dok's own `x/shot.png` becomes `<new-name>/shot.png`, a link from elsewhere `/doks/new/<new-name>/shot.png`); `mv` refuses when that directory also holds doks, which would move without their links fixed.

### Moving things keeps links right

`mv` (a dok, or a yak's id: `rename` is its old spelling), `rename-herd`, `attachment promote` and `attachment rename` share one rewrite engine (`src/relocate.rs`). Whatever moves (a yak's id, an attachment, a dok or a directory of the farm), every reference to it is rewritten in every yak (title, description, notes and frontmatter), every markdown attachment, every dok, session note and source:

- **Body links in every form**: the short `[x](yaks-1a2b)`, the stored path `/yaks/yaks/1a/yaks-1a2b.md` (or the unsharded one written before schema 11), a `#note` link, `<id>/<file>`, an attachment by its farm path, a bare sibling inside an attachment, `/farm/paths` and a dok's relative paths. Each keeps its `#anchor` and is written in the canonical form a markdown host follows (an attachment keeps the form it was written in, unless that would not resolve from where it sits). A pinned link (`@<rev>`) names the path as it was at that commit and is never changed. A link whose text is an attachment's file stem (what `attach` writes) follows a renamed file, gaining or losing the image `!`.
- **Link-typed frontmatter**: a yak's `parent` and `depends_on`, and in any document `parent`, `depends_on`, `sources`, `part_of`, `superseded_by` and every field its schema types `link`.
- **For a yak's id, bare mentions** of it in prose, outside link destinations. A bare path in prose (`see yaks-1a2b/shot.png`) is not a link and is left alone.

`--dry-run` (`mv`, `rename-herd`) lists the documents that would change.

`doctor` reports `broken-link`: a farm path or attachment that does not exist (a `/sources/YYYY/MM/<id>` or `/sessions/...` path without a file extension included, and the wrong `/doks/sources/<id>` spelling, which is not a path), or a `../` link outside the legacy code forms. Placeholder links in prose (`[x](path)`, `[x](<id>/<file>)`) are not checked.

### `attach`

`attach <id-or-doc-path> <path>...`

Copy local files (several attach in one write, one farm commit) under `<herd>/yaks/<s1>/<id>/` (beside the yak's file) and link each in the yak's body as `![name](<id>/<file>)` for an image (png, jpg, jpeg, gif, webp, svg) or `[name](<id>/<file>)` for any other file (what GitHub and every CommonMark viewer expect; a space or parenthesis in the file name is percent-encoded, `my%20shot.png`) — artifact evidence (screenshots, TUI frames) a human or yakherd can view.

`--caption <text>` writes the image's markdown title, `![name](<id>/<file> "text")`, which `yaks tui` shows as a caption under the picture (one file, with its link: not with `--no-link`).

`--name <name>` stores a single file under a different filename (sanitized; the source's extension is kept if omitted). `--note`/`--as` record an attributed note.

`--no-link` stores the files and leaves the yak's body alone. Use it for a **document and the images it embeds**: attach them all together with `--no-link`, then link only the document from the yak (`[evidence](<id>/evidence.md)`). Its `![crop](crop.png)` links resolve to the sibling attachments (see [Links](#links)), so the yak shows one link, not one per image. A file the yak itself shows (a screenshot, a log) is attached plainly.

**A dok or a session note** takes attachments too: give its farm path instead of a yak id (`yaks attach doks/topics/x.md shot.png`, `yaks attach sessions/2026/11/me-1.md shot.png`). The files go in the sibling directory named like the document without `.md` (`doks/topics/x/`, as a yak's `<id>.md` has `<id>/`), and the link appended to the body goes down into it, `![shot](x/shot.png)`, so it resolves in any markdown viewer and survives `yaks mv`. `--caption`, `--no-link` and `--name` work as for a yak; `--note` does not (attach, then `yaks update <path> --note` to note the dok), and a `.md` file is refused (under `doks/` or `sessions/` it would read as another document: make it a dok and link it). `doctor` reports a dead link into the directory (`broken-link`), and `weight` and `lfs` count and route it with the rest of the farm. Attach the farm's own artifacts (a screenshot it made, a diagram) this way; outside material is a [source](#source).

**A directory** attaches with its layout, under its own name: `yaks attach <id> proj/` stores `proj/src/main.rs` as `<herd>/yaks/<s1>/<id>/proj/src/main.rs`, in one write and one commit, and appends one link naming the directory, `[proj/](<id>/proj/)` (`--no-link` leaves the body alone). Attach a directory rather than an archive (`.tgz`, `.zip`): the files stay readable, greppable and diffable in the farm (an archive is browsable and linkable read-only, see [Links](#links), but its files are not searchable). It is walked as a directory [source](#source) is, with the same skip list (`.git`, `.DS_Store`, `node_modules`, `target`, `__pycache__`, `.venv`, `venv`, `dist`, `build`; other dot files are kept; a symlink, to a file or a directory, is never followed or copied) and limits (200 files, 5 MiB); over a limit, or with nothing left after the skips, it refuses and writes nothing. After the `attached ...` line it prints what the walk left out, as `source add` does (`skipped 3: proj/.git/, proj/link, proj/target/`, at most five named). `--name` stores it under another directory name; `--caption` is refused with a directory. On a dok or session note the same holds, and a `.md` file anywhere in the directory is refused (it would read as another document).

The non-scriptable, look-at-it form of evidence: an **external file** (committed with the farm by `yaks commit`), never inlined.

### `attachment`

`attachment list <owner> [<file>] [-r] [--json]` · `attachment rename <owner> <old> <new>` · `attachment promote <owner> <file> [--dok <path>] [--as A]`

One group for every kind with attachments. The owner is a yak id or the farm path of a dok, session note or release dok ([any address](#show)); its attachments are in `<herd>/yaks/<s1>/<id>/`, or the document's sibling directory (`doks/x/` beside `doks/x.md`). A source has none (its sibling directory holds its original): refused. The old spellings still work: `attachment <owner> [<file>]` (list), `rename-attachment <id> <old> <new>` and `promote <id>/<file>` (unrelated to `session promote`).

- `list`: with no `<file>`, the absolute path of each attachment: a file, or an attached directory as one entry with a trailing `/` (a directory with no file below it is not listed; an archive, `.zip` or `.tar*`, is one file). Beside a document, a `.md` file is a document of its own, never listed, and a sub-directory holding only such documents is not an attachment. `--recursive` (`-r`) lists every file below the attached directories instead, as the directory view counts them (`Attachments: N files` in the TUI; an archive stays one file, its members are not listed), with `--json` names from the attachment directory (`hoa/Board/x.pdf`). `<file>` may name a directory (`hoa/`), and with `-r` lists the files below it. Exit 1 when there are none, or no such one. `--json` gives `[{kind: "attachment", path, name, owner, file}]` (`path` from the farm root, `file` the absolute one; a directory's `name` and `path` end in `/`; before the [JSON contract](#json-contract) `path` was the absolute one). Read-only.
- `rename`: rename `<old>` (e.g. an ugly `paste-….png`) and rewrite every link to it across the farm (the `![name]` / `[name]` text follows the new stem, and the link form follows the new extension). `<new>` is sanitized and keeps `<old>`'s extension if it omits one; refuses to overwrite an existing attachment, and a `.md` name beside a document (it would read as another document). Every link to it is rewritten, in yaks, markdown attachments, doks, session notes and sources (see [moving things](#moving-things-keeps-links-right)), each keeping the form it used: a bare sibling stays bare, `<id>/<file>` stays qualified, a farm path stays a farm path. Prints where the file is now, from the farm root, and how many documents changed.
- `promote`: turn the attachment into a source (resource `<owner>/<file>`, described as promoted from it); `--dok doks/<path>.md` turns a yak's markdown attachment into a dok instead (refused for a document's attachment, which is never markdown). The attachment is removed and every link to it now points at the new place ([`source`](#source) has the details).

## Coordinate

Asking and answering, handing work to agents, briefing and landing their work.

| Command | What it does |
|---|---|
| `sheds [--all]` | Who is working on what: one row per actor (the stamp on notes and moves), read from the farm alone: what it is `shaving`, `asking`, and wrote `recent`ly, `active`/`stale`/`idle`, and how fresh the farm is (`--json` for scripts). Read-only. [Details](#sheds) |
| `context [--limit N] [--json]` | Orient a session: the farm and its sync state, who you are, the yaks you hold, the inbox, what is ready and what is overdue, what to read. One read-only digest. [Details](#context) |
| `tick` | The scheduling round you kick off by hand: `regrow-due`, then one report of what needs you ([below](#due-dates-and-recurring-yaks)) |
| `ask <id> --note '<question>'` | Block a yak on a human: sets the `needs` field, dropping it out of `next`. Also `--note -` (stdin) / `--note-file PATH`. [Details](#ask) |
| `answer <id> --note '<reply>'` | Answer a question (human-reserved): records the reply and sets `needs: agent`; `--done` clears `needs` instead. [Details](#answer) |
| `request <id> [--kind tidy\|summarize] [--note '<what to do>']` | Hand a yak to an agent with no prior question: sets `needs: agent` and records a `requested: needs agent` note (a `--kind` writes its canned instruction). Refuses a yak awaiting a human (answer it instead). [Details](#request) |
| `pickup <id> [--note '<text>' \| --drop-request]` | An agent takes on a yak awaiting it (answered or requested): clears `needs: agent` and records a `picked up` note (`--as`); `--drop-request` removes a done request's note instead. Fails on a yak that is not `needs: agent`. [Details](#pickup) |
| `wait [--for human\|agent] [--timeout DUR] [--new] [--json]` | Block until the inbox has something for that audience, then print it as `inbox` does (exit 0); a timeout exits 2 with nothing on stdout. [Details](#wait) |
| `whoami [--set <name>]` | Show the actor this checkout's writes are stamped with, and why; `--set` stores one for this checkout (`git config yaks.actor`), which outlasts fresh shells. Warns on a name another thread uses. [Details](#whoami) |
| `brief <id> --as <name> [--yaks-dir <path>]` | Print the worker brief for one yak, read-only: the part a worker needs that the yak, the config and the farm determine. `--yaks-dir` names the farm. [Details](#brief) |
| `land <sha> [--dry-run] [--force-discard] [--yak <id>]...` / `land --continue` / `land --abort` | Land a Delta worker's commit by SHA on the current branch of the code checkout (squash, else cherry-pick), and note the landed sha on the yaks it names. Needs no farm; never pushes. `--dry-run` changes nothing; `--force-discard` drops unexplained working-tree changes; `--yak` names a yak explicitly. A cherry-pick that stops on conflicts is finished with `--continue` (which records the landing) or given up with `--abort`. [Details](#land) |

### `sheds`

`sheds [--json] [--all]`

Who is working on what, read from the farm alone. A **shed** is a worker in the farm: one row per **actor**, the `[actor]` stamp on notes and moves (the actor on a note's italic line, or `▸ <ts> [actor]` in a farm below schema 9; set it with `YAKS_ACTOR` or `--as`). Nothing here looks at git checkouts, Delta or the machine, so a synced farm reads the same on every machine. Notes with no actor belong to no row.

Per actor, a header `<actor>  <liveness> · <last write>`, then, when the actor has one, `branch <b> @ <short sha> (<ago>)` (yaks-4728): where its code is, from the actor's latest `checkpoint` note naming a branch, on ANY yak (so one worker branch spanning several yaks shows once). It is read from the note alone, never fetched; `yaks commits <id> --fetch` is how to look at the branch. Then its yaks:

- `shaving  <id>  <title>`: **working on**. The yak is `shaving` now and this actor holds the claim: the claimant of the latest move into `shaving` is the actor named by that move's `for:` metadata when it has one, else the actor of the most recent note since that move (move included). So a coordinator that moves a yak into `shaving` for a worker, and the worker's notes after it, put the yak under the worker. A yak is under exactly one actor's `shaving`. `asking you` ends the line when it also waits on a human.
- `asking   <id>  <status>  <title>  <ago>`: the actor's other yaks with `needs: human`.
- `recent   <id>  <status>  <title>  <ago>`: every other yak it wrote, newest first, with its status now (five, then `(+N more; --json lists them all)`).
- Liveness: `active` (last write within 2 hours), `stale` (it holds a `shaving` claim but has not written for longer), else `idle`.

Order: an actor with an open ask first, then active, stale, idle, then the most recent writer. Idle actors with no claim and no ask are only counted (`(3 idle actors; --all lists them)`); `--all` lists them. A first line gives the farm's freshness, `farm: up to date with origin/yaks` or `farm: 2 ahead, 0 behind origin/yaks (as of the last fetch)`: the farm branch against its upstream from the refs as of the last fetch (never fetches; the same state `yaks status` reports), then `· origin/yaks changed 37m ago` (the upstream tip's commit time: the last time ANY machine published farm changes) and `· fetched just now` (this farm worktree's last fetch). Together they tell "nobody wrote" from "nobody synced": workers on a cloud runner that look quiet while `origin/yaks changed` is old may just be waiting for their coordinator's next `yaks sync`. JSON adds `upstream_changed` and `fetched` to `farm`. The line is left out for a farm with no upstream.

`--json`: `{farm, sheds}`. `farm` is `{branch, upstream, ahead, behind}` or `null`. `sheds` lists EVERY actor in the same order, idle ones too: `{name, liveness, last_write, checkpoint: {branch, commit, at} or null, working: [ids], asking: [ids], touched: [{id, title, status, needs, last, working}]}` (`touched` is every yak it wrote, newest first). Read-only.

### `ask`

`ask <id> --note '<question>'`

Block a yak on a human: sets the `needs` field, dropping it out of `next`. On a yak that is already `needs: agent` it flips back to `human` and says so. Also `--note -` (stdin) / `--note-file PATH`.

### `answer`

`answer <id> --note '<reply>'`

Answer a question (human-reserved): records the reply and sets `needs: agent`, so the answer stays findable (in `inbox`, and in `next` when the yak is hairy) until an agent picks it up. `--done` clears `needs` instead, for an answer that needs no follow-up.

A second answer on a `needs: agent` yak keeps the state and appends the note; on a yak with no `needs` it only records the note. Also `--note -` / `--note-file PATH`.

### `request`

`request <id> [--kind tidy|summarize] [--note '<what to do>']`

Hand a yak to an agent when no question came first: a human (or a yakherd) asks for work on it, such as tidying the body or summarizing the notes. Sets `needs: agent` and records the request under a `requested: needs agent` first line, so the yak shows in `inbox --for agent` marked `requested` (and in `next`, when hairy, as `✓ requested (needs:agent)`) until an agent runs `pickup`.

A second request on a `needs: agent` yak keeps the state and appends the note. On a yak awaiting a human it fails and writes nothing: that yak needs an `answer`. Also `--note -` / `--note-file PATH`, and `--as`.

`--kind` records a canned chore whose whole instruction is written into the note, so the agent needs no skill to know what to do. The note is the kind's instruction (its first line names the kind), then `--note` (if any) after a blank line. Give `--kind`, `--note`, or both.

- `tidy` (`Tidy request: ...`): reshape the description and every note so they render as CommonMark and scan easily (blank lines between blocks, lists for run-on facts, missing code formatting added: fences with a language for commands, code and pasted output, backticks for inline commands, paths, flags and symbols, a link for what the [lint](#lint-on-write) finds bare; and an inline enumeration or a paragraph of several points split into a lead-in and a list); only the connecting words that needs change, never facts, names, note headers or frontmatter; edit the file at `yaks path <id>` directly; then `pickup --drop-request`, which removes the request note, so the yak shows only the tidied body.
- `summarize` (`Summarize request: ...`): append one summary note (current state, decisions made, what is left), change nothing else, then `pickup --drop-request`.

To queue a kind on many yaks at once, use [`bulk --request`](#bulk).

### `pickup`

`pickup <id> [--note '<text>' | --drop-request]`

An agent takes on a yak awaiting it, answered or requested: clears `needs: agent` and records a `picked up` note attributed to the actor (`--as`).

`--drop-request` is the clean finish of a done request (what both canned kinds end with): it clears `needs: agent` and removes the latest `requested` note instead of adding a `picked up` one, so the yak shows only the result, and git keeps the record. It refuses a yak awaiting an agent because of an answer: an answer is never deleted.

The command that clears `needs: agent` (so does `shave` or `shorn` on such a yak: starting or finishing the work is taking it, and it writes the same `picked up` note); on a yak that is not `needs: agent` it fails, naming the state. A `needs` change is not a status move (no `moved:` entry).

### `wait`

`wait [--for human|agent] [filters] [--timeout DUR] [--new] [--json] [--interval DUR]`

Block until the inbox for that audience (both sections when `--for` is omitted), narrowed by the usual filter flags, is non-empty; then print exactly what `inbox` prints for the same flags and exit 0. An agent runs `yaks wait --for agent --timeout 10m` as a background task to be woken when a question is answered; a human-side tool can `wait --for human` the same way.

- `--timeout DUR` gives up after `30s`, `10m`, `2h` (the duration form `log --since` takes; `0s` checks once). On timeout nothing goes to stdout, one line goes to stderr, and the exit code is 2. Without it, `wait` waits forever.
- `--new` ignores yaks already in the inbox when the wait starts. A row is a yak plus its `needs` value, so a yak answered during the wait (human to agent) counts as new, and so does one that is picked up and later comes back.
- `--json` prints the hit as `inbox --json` does.
- `--interval DUR` (default `2s`) is how often it re-reads the farm. It polls the files and takes no lock; there is no daemon or watcher.

### `context`

`context [--limit <N>] [--json]`

One read-only digest that orients a session in a farm, in place of the opening round of `whoami`, `status`, `inbox` and `next` that the `yaks` skill used to prescribe. A screenful (about 25 lines and 2 KB on a farm with hundreds of yaks):

```text
yaks 0.0.52 (JSON contract 7)
farm   ~/.local/share/yaks/farms/yaks-539d3edb · branch yaks · herd yaks
sync   3 ahead, 0 behind origin/yaks (as of the last fetch) · nothing uncommitted
you    pi:d76260b2 (from harness environment, derived: nobody chose it)
shaving  nothing of yours · 8 held by others (`yaks sheds`)
inbox  0 awaiting a human, 7 awaiting an agent
  agent  yaks-0686 p3 task Tidy the doks (requested, due 2026-12-22)
  … 6 more: `yaks inbox --for agent`
next   137 ready (p1 1 · p2 26 · p3 94 · p4 16)
  yaks-4021 p1 bug Stop emitting delta (and presumably other) thread ids …
  … 136 more: `yaks next`
overdue  4 (3 listed above)
read   /doks/lessons.md: how to work in this project, learned from earlier sessions (`yaks peek /doks/lessons.md`)
```

- **It never fetches, syncs or writes.** The sync line is where the farm branch stood at the last fetch; `yaks sync` is its own command.
- **`you`** is `yaks whoami`'s answer: the actor and where it came from, and, in a harness, whether nobody chose the name. A warning `whoami` prints on stderr (a name another worker's notes already carry) is a line here and a field in the JSON.
- **`shaving`** lists the yaks this actor holds (the shed `yaks sheds` shows for its name) and counts the others' (`sheds` lists those).
- **`inbox`** splits `yaks inbox` into the yaks awaiting a human and those awaiting an agent, as `tick` does, with how each awaiting an agent got there (`answered`, `requested`).
- **`next`** is `yaks next` without the yaks already in the inbox, most urgent first (priority, then id), with how many there are at each priority. **`overdue`** is `tick`'s, most overdue first, and the text does not list a yak twice.
- **`read`** points at what to read before starting: `doks/lessons.md` when the farm has one.
- `--limit` sets how many yaks each section lists (default 5, `0` for counts only); a count is always the whole farm's. `--json` is the [contract shape](#json-contract): a yak row is a summary (no notes, no body), so a host can keep the whole digest in a prompt.

### `whoami`

`whoami [--set <name>]`

Prints the actor this checkout's writes are stamped with and where it came from
(`--as`, `$YAKS_ACTOR`, `git config yaks.actor`, the harness environment or git
`user.name`; see [Attribution](#attribution)), plus `thread: <id>` inside a
harness thread (`$YAKS_THREAD`, else Delta's `$DELTA_CURRENT_THREAD_ID`). Needs
no farm.

`--set <name>` stores the name as this checkout's `git config yaks.actor`: the
repository's own config for a primary checkout or a Delta clone, the worktree's
config (enabling `extensions.worktreeConfig`) for a linked `git worktree`, so it
never leaks into the other checkouts. Every later command, in any shell, then
uses it. It notes when `$YAKS_ACTOR` still overrides it.

Names must not overlap: pick one nobody else in the farm uses (`door-2`,
`herd-interact`, not `herd`). When a farm is found, `whoami` warns if another
thread's moves are recorded under the same name (`thread:` metadata). `brief
--as <name>` warns whenever the farm already has notes under that name.

### `brief`

`brief <id> --as <name> [--yaks-dir <path>]`

Print the worker brief for one yak, read-only: the part a worker needs that the yak, the config and the farm determine.

It names the yak and that it is already `shaving`; a first step that has the worker confirm its own checkout (`git rev-parse --show-toplevel`) and name itself with `yaks whoami --set <name>`; the `YAKS_ACTOR=<name>` prefix for every command (plus `YAKS_DIR` from `--yaks-dir`, or for a farm that is not a farm branch); this binary's absolute path; the evidence (the yak's own `verify:`, else the config default for its tags and herd); the forbidden moves; how to finish (`yaks shorn`, ONE commit of the worker's own files, never `.yaks/`; message `<id>: ...`, or, after `yaks private`, no yak id or the word yaks); how to ask and what to do once the ask is answered (`inbox --for agent`, then `pickup`); the `Decision:` note rule; multi-line notes on stdin; and the final-message format.

An unclaimed yak still prints, with a warning on stderr, as does a name the farm already has notes under (brief a fresh one); an unknown id fails with nothing on stdout; `--as` must be a shell-safe name.

What a yak cannot know (spawn title, how work lands, the model, scope by symbol) stays with the coordinator, who adds it around this text.

### `land`

`land <sha> [--dry-run] [--force-discard] [--yak <id>]...`, `land --continue [--yak <id>]...`, `land --abort`

Land a Delta worker's commit by SHA on the current branch of the code checkout you are in (needs no farm; never pushes; git 2.38+, 2.40+ for the already-landed check).

Delta's applied state (a pending `MERGE_HEAD`, the worker's files in the working tree) is not trusted: it is reported (`worker commit:`, `pending state:`, a shallow-repository note when ancestry answers are lower bounds), then cleared.

When the worker's base is an ancestor of HEAD it computes the merged tree with `git merge-tree --write-tree` and lands it as ONE single-parent squash commit (the worker's message and author date + a `Squashed-from: <full sha>` trailer), then checks HEAD's tree equals the computed one; when the base was rewritten or the merge would conflict it says so (naming the `CONFLICT`s) and `git cherry-pick`s instead.

**A cherry-pick that stops on conflicts** (exit 5) leaves the files conflicted for you and saves what it needs (the worker's full sha, the `--yak` ids and the HEAD it started from) in `yaks-land.json` in the checkout's git dir, never the farm. Resolve the files and `git add` them, then `yaks land --continue`: it runs `git cherry-pick --continue` without an editor (still conflicted: it says so, changes nothing and can be re-run), then ends like a clean landing, recording the `kind: landed` note on the yaks the commit message names plus the first run's `--yak`s (and any `--yak` given to `--continue`). A pick you already finished with `git cherry-pick --continue` is recognised (HEAD moved on) and only recorded. `yaks land --abort` runs `git cherry-pick --abort` and forgets the saved state; a cherry-pick `yaks land` did not start is left alone. While a stopped landing waits, `yaks land <sha>` refuses (exit 8) instead of clearing your resolution as it would Delta's applied state. `--continue` and `--abort` take no sha and exclude `--dry-run` and `--force-discard`.

Refuses, changing nothing: working-tree changes the commit does not explain (exit 3; `--force-discard` drops them; an untracked file that differs from the worker's is always exit 4); a SHA that is already an ancestor of HEAD but whose change is missing or unconfirmable in HEAD's tree (exit 6, the evil merge: it names the first commit that lacks the change); a commit that touches yak files (`<herd>/yaks/<s1>/<id>.md`, under `.yaks/` or at the top) when HEAD tracks no farm (a worker staged yak files; exit 7).

A SHA already in HEAD with its change present, or a worker landed before (the merged tree equals HEAD's), says `landed:` and adds no commit.

**Records the landing on the yak.** After a landing that made a commit, `land` opens the farm of the checkout (if one resolves) and appends a note to every yak id the landed commit's message names (the same scanner as `yaks scan-ids`, against the farm's real ids) and to each `--yak <id>` (repeatable; a private farm keeps ids out of messages, so name the yak explicitly). The note carries metadata `kind: landed`, `commit: <full landed sha>`, `source: <full worker sha>` and `branch: <branch HEAD is on>`, with the body `landed: [<short sha>](<link>) <subject>`, where the link is the code repo's host commit URL (`https://github.com/o/r/commit/<full sha>`, so it is a link on GitHub too, and yaks reads it back as the commit) when the repo has a recognised host, else `commit:<full sha>`; stamped with the usual actor, under the farm lock. Only the landed sha is durable (a worker's sha dies on squash or rebase), which is why both are kept. An id the farm does not have is warned about and skipped; landing is never undone by a recording problem. A SHA that was already in HEAD records itself (`commit` is that sha, no `source`); landing the same commit twice records once, and a run that adds no commit records nothing. `yaks commits <id>` reads these notes back first.

`--dry-run` reports every step and changes nothing; it says which yaks it would record on.

After recording on a yak that is shorn and has no `kind: change` note at all,
`land` warns (the landing stands and the exit status is unchanged): `warning:
<id> is shorn with no change line; add one: yaks update <id> --note "<line>"
--meta kind=change (or --no-change on shear)`. The worker's context is still
around at this point, so it is the cheap time to ask for the line;
[`release changes --check`](#release) is the backstop. The dry run warns too.

Ends with `landed: <oneline>` and `doctor: <last line of yaks doctor>` when a farm resolves.

## Farm

The farm itself: setup, sync and commits, integrity checks, the index, releases and migrations.

| Command | What it does |
|---|---|
| `stats` | Counts by status, type, priority. |
| `commits <id> [--fetch] [--json]` | Git commits linked to a yak — shas recorded in its notes (`yaks land` writes them), the branches they record (`--fetch` fetches first), those naming its id in the code repository (all branches), then the yak file's own history on the farm. [Details](#commits) |
| `release changes [<range>] [--json] [--check]` | What a release's commit range names: shorn yaks by change line and section, shorn yaks with none (gaps), open yaks the commits name, commits naming no yak. `--check` exits 1 on a gap. [Details](#release) |
| `release changelog [-o <file>] [--release <version>]` | Print (or write) a Keep a Changelog file for the checked-out branch from the farm's release doks, farm links as web URLs; `--release` prints one release's section. [Details](#release) |
| `release dok <version> [<range>] [--dry-run]` | Write the release dok `doks/releases/<version>.md` with a generated block of its changes (kind `release`); a rerun rewrites only the block. [Details](#release) |
| `rollup` | Group yaks by the external issue they roll up to (`--keys` lists the external keys). |
| `scan-ids [file]` | Scan text/stdin for real yak-ids; prints `line:col  id`, exits non-zero if any found — a leak check for a private farm's commits (pre-commit / PR hook). |
| `conflicts [--json]` | List farm documents holding a merge conflict to settle: conflict markers in prose, or a dok's `merge_conflicts:`. [Details](#merge-driver) |
| `undo <commit>... \| --by <actor> [--since <when>]` | Revert farm commits as one new commit. [Details](#undo) |
| `rename-herd <old> <new>` | Rename a whole herd: migrate every id from one prefix to another (e.g. `yaksrs` → `yaks`), with the herd's doks (`<old>/doks/` → `<new>/doks/`). (`rename-prefix` still works as an alias.) [Details](#moving-things-keeps-links-right) |
| `merge <path> [--dry-run]` | Merge another farm's yaks (all statuses + attachments, byte for byte) into this one, preserving ids and status. Non-destructive; refuses on id collisions. [Details](#merge) |
| `merge-driver <base> <ours> <theirs> <path>` | **Internal** (hidden from `--help`): git's merge driver for farm documents. Merges the three versions of a yak or dok into `<ours>` with fields merged by rule, never conflict markers in frontmatter. Needs no farm. [Details](#merge-driver) |
| `migrate [--dry-run]` | Bring a farm on an older schema up to this yaks' (schema 4 to 7 → 8), under the farm lock. `--dry-run` writes nothing. Idempotent; never commits. [Details](#migrate) |
| `index status\|rebuild\|clear` | The derived search index, a per-user cache outside the farm: where it is and what it holds, delete and rebuild it, or delete it. Nothing needs it. [Details](#index) |
| `weight [--json]` | What the farm costs a clone of this repository: commits, farm-only bytes, the tree by kind, the largest blobs. [Details](#weight) |
| `lfs` | Store the farm's binary originals in Git LFS from now on. [Details](#weight) |
| `private [--off]` | Mark this repository's farm private so it never leaves the machine: sets `git config yaks.private true` and installs a `pre-push` hook that refuses pushes of the farm branch. `--off` undoes it. [Details](#private) |
| `init [--farm <checkout>]` | Start this repo's farm branch, or share another repo's (`--farm`), and install the skills. Idempotent. [Details](#init) |
| `farms [<dir>...] [--json]` | List this machine's farms, or the farms of the directories you name, one row each with its herds and inbox counts. Read-only; needs no farm. [Details](#farms) |
| `skills install` | Install all four bundled agent skills to `--dir <path>`, `--user` or the project's `./.agents/skills`. Edited copies are left alone unless `--force`. [Details](#skills) |
| `skills status` | Per-skill verdict (`current`, `stale`, `adoptable`, `held`, `modified`, `unmanaged`, `source`, `retired`) from the provenance stamp. `--user` / `--dir` inspect another directory. See [skills.md](skills.md). [Details](#skills) |
| `doctor` | Read-only integrity check: invalid status, duplicate id, misplaced file, dangling parent/deps, malformed tags, `needs:` that disagrees with the latest kinded ask/answer/request/pickup note, a shorn or dead yak over unfinished children. Exits non-zero on any issue. `--strict` also flags shorn yaks with no note or whose `verify:` did not last PASS. [Details](#doctor) |
| `check [--json]` | Read-only upkeep check on doks and sources: doks past their `stale_after`, sources no dok or yak cites, dok kinds that differ only by plural or hyphens, doks citing `code:` paths that have moved on, plus `doctor`'s broken links, schema mismatches, merge conflicts and dok problems. Exits 1 on any finding. [Details](#check) |
| `preflight [<id>...] [--all] [--push-main]` | Read-only landing check: shorn yaks' `verify:` last PASSed, farm integrity, no merge conflict in the farm. `--push-main` checks the `local` remote. [Details](#preflight) |
| `api [--json]` | Print the yaks version and the [JSON contract](#json-contract) number a harness checks at start (`--json`: `{version, contract}`). Needs no farm. |
| `status [--check] [--json]` | What the farm has changed that git does not have yet, one line per yak, in yak terms. Read-only. `--check` exits 1 when the farm is dirty; `--json`. [Details](#status) |
| `sync [--no-commit] [--no-pull] [--no-push] [-m <msg>]` | Commit, pull (rebasing with the yak merge driver; after an id-clash rename, merging) and push the farm branch. A private farm is never pushed. [Details](#sync) |
| `commit [-m <msg>] [--dry-run]` | Commit the farm on its branch, from any checkout. `-m` overrides the generated message. Never pushes. [Details](#commit) |
| `tui [--open <link>] [--view <name>] [--headless] [--embed] [--size WxH]` | Open the interactive terminal UI (see [tui.md](tui.md)). `--open <link>` (alias `--yak`) opens on one thing with no list and no tab row: a yak, a note of one (`<id>#<timestamp>`), a dok or anything else `peek` reads ([the single-yak view](tui.md#opening-on-one-thing)); an unknown yak or path is an error before the terminal is taken. `--view <name>` starts on that view instead of the first tab (`inbox`, `shaving`, `due`, `sheds`, `all`, or one you saved: the names `yaks view` lists), so a link can lead to a list. `--headless` is driven by actions on stdin and prints text snapshots; `--embed` prints one JSON object per line with styled rows, for another program to paint ([Embedding the TUI](tui.md#embedding-the-tui)). |

### `farms`

`farms [<dir>...] [--json]`

One row per farm: its name, its herds, how many yaks wait on a human and on an agent (what [`inbox`](#inbox) counts, whatever the status), the code checkout it serves (`-` when the repository has none here: Delta's managed bare repository, or a checkout since deleted) and the farm path (what `yaks path` prints there). The checkout is what to give `yaks -C <checkout>` to work in that farm. Rows are sorted by name, then path.

```
yaks  yaks  0 human, 7 agent  /Users/me/src/yaks  /Users/me/.local/share/yaks/farms/yaks-539d3edb
```

With no directory, it lists every farm checked out under the farms base (`$XDG_DATA_HOME/yaks/farms`, else `~/.local/share/yaks/farms`): every farm ever used on this machine. A directory there whose repository has been deleted (a throwaway test repository's farm worktree) or that holds no farm is skipped without a word.

With directories, each is resolved the way `yaks -C <dir> path` does, so a directory inside a repository names that repository's farm; `$YAKS_DIR` does not apply. A farm several directories share is listed once, and a directory in no repository, or in one with no farm, adds none (a name that is not a directory at all draws a warning on stderr). A harness that knows the working directories of its open terminals asks "which farms am I working in" this way.

The name is the repository's, from its `origin` URL, else its checkout's directory name. A farm this yaks cannot read (a schema newer than it supports, or one that needs `yaks migrate`) keeps its row, with `inbox unreadable`.

`--json` is an array of `{name, farm, checkout, origin, herds, inbox: {awaiting_human, awaiting_agent}, error}`: every key is always there, `null` for what a farm lacks, and `inbox` is `null` with the reason in `error` for a farm that cannot be read ([JSON contract](#json-contract), contract 5). Read-only: it writes nothing and creates no farm worktree. On a machine with 190 farm directories (15 of them live) it takes about half a second.

Inside yaks, the listing is a library (`src/farms.rs`): `Farms::on_machine` and `Farms::of_dirs` build it, and `by_repo_url` (any spelling of a repository's URL: `https://github.com/o/r`, `.../r.git`, `git@github.com:o/r.git`) and `by_herd` look a farm up in it, as pure reads that return every match.

### `merge`

`merge <path> [--dry-run]`

Merge another farm's yaks (all statuses + attachments, copied byte for byte; a source on the old layout is refused, see `init`) into this one, preserving ids and status, and declaring any incoming herd in this farm's `herds:` config so it shows up in the pickers.

Non-destructive (source left intact); refuses on id collisions — reconcile the source's herd with `rename-herd` first.

### `merge-driver`

`merge-driver <base> <ours> <theirs> <path>`

**Internal** (hidden from `--help`): git's merge driver for farm documents, run as `yaks merge-driver %O %A %B %P` (registered by `.gitattributes` `**/*.md merge=yaks` + `git config merge.yaks.driver`). The rule: **fields merge by rule and never get conflict markers; prose may keep them** for a person or agent to resolve.

- **A yak** (a file under `<herd>/yaks/`): note entries unioned (deduped, ordered by timestamp), an `updated:` left from before schema 11 the later, `tags`/`depends_on`/`prs` and any other list merged (base + additions − removals), every other field taken from the side that changed it (a side that only requoted a value, or rewrote a list in the other style, did not change it). A field both sides changed differently keeps `<ours>` and is recorded in one `merge-driver` note (`merge conflict: status was X here, Y on the other side; kept X`). Two files **added on both sides** (an empty base) with different `created:` stamps are two yaks that drew the same id on two machines, not one yak: the driver refuses (exit 1, `two different yaks were added under this id`), leaving a conflict for git to report instead of one merged file. `yaks sync` renames one of them first (see [`sync`](#sync)); this is the net under a plain `git pull`.
- **A dok or any other markdown file:** frontmatter merged by the same field rule; a field both sides set differently keeps `<ours>` and adds `{field, theirs}` to a `merge_conflicts:` list in the frontmatter. Remove the entry once settled. A dok and a release dok have a note log, so the body merges as a yak's does: the text before the notes as prose, the notes unioned by timestamp (deduped, ordered; a note one side dropped stays dropped), so two notes appended on two machines never conflict.
- **Prose** (a yak's description, a dok body, a file without frontmatter) merges line by line with `git merge-file`. Edits to different lines both land; where both sides changed the same lines, both versions stay in the text between `<<<<<<< here`, `=======` and `>>>>>>> other side`, and the merge still succeeds (a yak also gets a `merge-driver` note saying so). During `yaks sync`, which rebases, git's "ours" is the remote's version: `here` and a kept field are then what was already pushed, and `other side` is your own commit being replayed.

`yaks conflicts` lists every farm markdown file holding conflict markers (outside code fences) or a `merge_conflicts:` list, with the marker lines, and exits 1 when there is any; `--json` gives `[{path, marker_lines, fields}]`. `doctor` reports the same as `merge-conflict`. Edit the file to settle it.

Exits 0 on a merge (conflicts included), 1 and leaves `<ours>` untouched when it cannot merge (a file in a `yaks/` directory that is not a yak, binary content; git then reports a conflict for the path), 2 on an I/O error. Needs no farm.

### `index`

`index status [--json]` · `index rebuild` · `index clear`

The index behind `search`, `find`, `list --search`, `refs --incoming` and `--sort modified`: one tantivy index per farm in the per-user cache (`$XDG_CACHE_HOME/yaks/index/<farm>-<hash>/`, `~/Library/Caches/yaks/index/` on macOS, `~/.cache/yaks/index/` elsewhere), never in the farm and never committed. It holds each markdown file's words (the same tokens the matcher uses), its links, its frontmatter values and its [modified time](#modified-time).

- **It only narrows.** A command asks the index which files *can* match, reads those and evaluates its own query on them, so what it prints is what a scan prints. A file the index does not hold is never skipped. A test runs each command both ways and compares the output.
- **Nothing to set up.** The first command that uses it builds it (about a second for 10,000 yaks) and every later one brings it up to date by checking each file's size and mtime. A cache directory that cannot be created or written, a locked or damaged index, or `YAKS_NO_INDEX=1` (for one command) makes the command scan the farm as before.
- **The TUI uses it too.** Its All list is ordered by the same modified time (every kind mixed, newest first) and its `/` narrows through the index as you type. It builds and refreshes it on a background thread, so the first frame never waits for it; until it answers, or when it cannot be used, the TUI lists as it did before ([TUI: All](tui.md)).
- `index status` shows the path, `documents`, `size`, the schema `version` and the farm `commit` the modified times are read up to (`--json`: `{path, exists, enabled, documents, bytes, version, commit}`). It reads what is on disk and updates nothing.
- `index rebuild` deletes the index and builds it again now; `index clear` only deletes it (the next command builds it again). Both are safe at any time.

### `migrate`

`migrate [--dry-run]`

Bring a farm on an older schema up to this yaks' (schema 4 to 10 → 11), under the farm lock, writing `schema` last.

First the **`herd-directories`** layout step: every yak file (`<id>.md` at the farm root whose `id:` is its name) and its attachment dir (`<id>/`) moves to `<herd>/yaks/` (plain renames: git sees 100% renames and `git log --follow` keeps working; bodies are untouched, since attachment links are relative to the yak file); other root files stay; refuses, moving nothing, if a destination exists or a herd is named like a reserved directory (`docs`, `doks`, `sources`, `schemas`, `sessions`).

Schema 8 renamed the wiki to **doks** (yaks-cc40), with two more steps. The **`doks-directories`** layout step moves `wiki/` to `doks/` and each herd's `<herd>/wiki/` to `<herd>/doks/` (plain renames, so `git log --follow` keeps working); it refuses, moving nothing, if `doks/` already exists. **`wiki-links-in-doks`** rewrites farm-root `/wiki/...` links to `/doks/...`, keeping any `@rev` and `#anchor`, in doks, schemas and sessions, and `type: Page Type` in a schema to `Dok Type`; the **`wiki-links-become-doks-links`** fixup does the same for the links in yak files. Sources are never rewritten (a source is a snapshot), and a link pinned to a commit from before the migration still reads the dok at its old `wiki/` path. `code:` links and relative links are untouched.

Then the named fixups over every yak file: **`labels-become-tags`** (schema 7) renames the top-level `labels:` frontmatter key to `tags:`, value untouched; **`comment-header-blank-line`** puts a blank line after every comment's `▸ <ts> [actor]` header (so the header is a paragraph of its own in any CommonMark viewer) and **`attachment-links`** relinks non-image attachments as `[stem](<id>/<file>)` instead of `![stem](<id>/<file>)` (images keep the `!`); **`attachment-link-encoding`** (schema 7) percent-encodes an attachment link whose file name holds a space (`](<id>/my%20shot.png)`), which markdown does not read as a link otherwise. Apart from that one key, only the body shape changes: other frontmatter, `updated:` and attachments are untouched.

`--dry-run` lists, per fixup, the counts and the yaks it would touch and writes nothing.

Idempotent: a current farm says `nothing to migrate`.

Every OTHER command refuses an older farm, naming `yaks migrate` (`yaks sheds` is no exception). A farm branch's worktree whose upstream (as last fetched) is already on the newer schema is only behind, because another machine migrated it: the refusal then says so and names `yaks sync` instead of `yaks migrate`. Otherwise it reminds you to run `yaks sync` before migrating, so a farm is never migrated twice.

`yaks sync` (with `migrate`, the one command that opens a farm behind this yaks' schema) only catches such a farm up: it fetches and, when the upstream is already on a newer schema, fast-forwards to it (`caught up: fast-forwarded N commit(s) ...`). It never commits, rebases or pushes in the old shape. It refuses, touching nothing, when the farm has uncommitted changes or commits of its own on the old schema (they cannot be replayed onto the migrated shape: ask a human), and when the upstream is on the same schema (the farm needs `yaks migrate`).

**Schema 9** (yaks-1151) makes the farm readable on GitHub and similar hosts, in one step run last, on a farm that is a farm branch: **`farm-at-branch-root`** moves everything from `.yaks/` to the root of the branch with `git mv` (every path a 100% rename, so `git log --follow` and `git blame` reach back through it), rewrites the `.gitattributes` merge-driver and LFS rules to the root form, writes a landing `README.md`, and leaves a stub `.yaks/schema` holding `9` so an older yaks says "upgrade" and not "restore `.yaks/`" (delete it once every machine is upgraded). Then the content: **links** become paths a host follows (a yak as `/<herd>/yaks/<id>.md`, a note as `/<herd>/yaks/<id>.md#<slug>`, `/doks/sessions/…` as `/sessions/…`, a source as its slugged directory); **sources** are renamed `<date>-<sha8>-<slug>/`; **notes** go to the `#### <timestamp>` heading plus an italic `actor · key: value` line (see [Notes](#note-metadata)), except in a yak whose note headers are not timestamps (hand-written ones such as `▸ 2026-08-12 E2E VERIFIED`), which keep their shape and are listed in the report. `--dry-run` prints the same numbers the real run produces (one plan feeds both) and lists what would stop it.

**Schema 10** (yaks-e83f) makes each source one file, at the farm's final root, after the schema-9 step: `sources/<name>/source.md` becomes `sources/<name>.md`, its frontmatter carried over (a directory's `files:` list becomes `file_count:`) and its body the old `extracted.md` (or, for a directory source, a link to its tree; for a source with no text, a note naming its original). Anything a person wrote in the old record's body, past the lines yaks wrote, is kept under a `## Notes kept with the source` heading. In the directory, `source.md` and `extracted.md` go, a markdown or plain-text original identical to the text goes (it is the body now), and a directory source's tree moves up out of `files/`; a directory left empty is removed. Every reference in yaks, their markdown attachments, doks, schemas and session notes follows: `sources/<name>/source.md` and `…/extracted.md` become `sources/<name>.md` (anchor kept), `…/extracted.md#<heading>` of a directory source names that file of the tree, and `…/files/<path>` becomes `sources/<name>/<path>`. A link to a kept original (`sources/<name>/shot.png`), a reference pinned to a commit (`@<sha>`) and anything in a code span are left as written. On a farm branch the rewrite is committed. The report counts sources made one file, trees moved, duplicate copies removed, and reference edits.

**Schema 11** (yaks-48b6) is the one-document-model format change, run after the earlier stages, as up to three commits of its own on a farm branch, each with a `Mechanical: migrate` trailer so no file's modified time moves (a mechanical rename carries the old path's time over): **`shards`** moves every yak file and attachment directory to its sharded path, `<herd>/yaks/<s1>/<id>.md` (pure `git` renames, every one a 100% rename); **`yak links`** writes every link to a yak or a yak's attachment at its new path, and turns every bare mention of a real yak id in prose into a link, `[yaks-1a2b](/yaks/yaks/1a/yaks-1a2b.md)` (in yak bodies and notes, markdown attachments, doks, schemas and session notes; never in a source, a code span or fence, a heading, link text, a note's metadata line, a path or URL, or frontmatter); then **`sources as links`** (`sources:`, `part_of:` and `superseded_by:` entries naming `sources/<id>.md` become `/sources/<id>.md`), **`updated: retired`** (every yak loses its `updated:` line: when it last changed is the git modified time) and **`canonical frontmatter`** (every yak's and dok's frontmatter written once by the one writer: one quoting rule, a yak's built-in keys in their order; an entry it cannot read back the same, or one with a comment, is left as written), with the `schema` marker, in the last commit. A step with nothing to do makes no commit, and the TUI no longer links a bare id: a mention is a link, as on GitHub.

**Schema 12** (yaks-adb5) files each source by month, as session notes are: `sources/<date>-<sha8>-<slug>.md` and the directory beside it move to `sources/YYYY/MM/`, the year and month of the date the name leads with (an archived source under `.archive/sources/` likewise). File names do not change, so ids stay the same. Up to three more commits on a farm branch, each with a `Mechanical: migrate` trailer: **`sources by month`** is the move (pure `git` renames, every one a 100% rename); **`source links`** rewrites every link to a source and every `sources:`, `part_of:` and `superseded_by:` entry to its dated path, in yaks, their markdown attachments, doks, schemas, session notes and the sources' own frontmatter (never a source's body, code, prose, or a pinned `@rev` link, which names the path as it was then and still resolves through git); the third writes the `schema` marker. An entry of `sources/` with no leading `YYYY-MM-DD-` date is left where it is and listed (`left in place:`). The flat path is read by `migrate` only: after it, `sources/<id>.md` names nothing.

It **refuses** on a farm branch, before any write, with uncommitted changes (`yaks commit` them first, so the migration is commits of its own), a merge or cherry-pick in progress, or when the branch is behind its upstream (`yaks sync` first: a commit that arrives later under `.yaks/` is not seen at the root; `yaks check` reports it as `stray-layout`). It makes **two commits** itself, the move and then the rewrite; a farm outside git, or one already at the root, gets the rewrite in place and prints the commit to make. An interrupted run is safe to repeat. Before schema 9 it never commits: it prints the `yaks commit` to run.

**Versions.** A farm on a newer schema than the binary is refused by every command, naming the upgrade (`npm i -g @j15r/yaks@latest`), and every write is refused too, so a long-running `yaks tui` that pulls a migrated farm goes read-only rather than writing the old shape into it. `min_version: 0.0.31` in `config.yaml` makes an older yaks print `warning: this farm asks for yaks 0.0.31 or newer ...` on every command (not with `--json`) and in the TUI, but still run.

Once synced, a migration locks out every older yaks, so the bundled skills tell agents never to run it: a human does, in this order. Set `min_version:` to the new release and sync; upgrade every machine; `yaks migrate --dry-run`, `yaks migrate`, commit and sync, once; restart every running `yaks tui`.

### `weight`

`weight [--json]` measures what the farm costs: a plain `git clone` of a code repository fetches every branch, so each code clone pays for the farm branch's whole history (every attachment, source and per-change commit). It prints the farm branch's commit count, the bytes a clone fetches for it (objects no other branch has), the current tree by kind (yaks, attachments, doks, sources, other), the ten largest blobs only the farm branch holds, and whether LFS is on. Read-only.

`lfs` stores the farm's binary originals in Git LFS: images, PDFs, office documents, audio, video and archives in the farm (any case of the extension). It installs LFS's hooks for this repository (`git lfs install --local`), writes the rules into the farm branch's `.gitattributes` (other lines kept), and commits them together with the binaries already in the tree, converted to pointers; that commit holds only those paths. Older history keeps the plain bytes. Afterwards a clone fetches small pointers, and the bytes come down only where the farm is checked out. Markdown, sources' files included, stays plain text, so search, diffs and merges work without the originals. Needs `git-lfs` installed and a remote that accepts LFS (GitHub does). Idempotent.

When a farm grows heavy with sources (many PDFs, several herds, or one farm shared by several repos), keep it in a repository of its own: `yaks init --farm <checkout>` points this repository at it, and code clones never see it.

### `private`

`private [--off]`

Mark this repository's farm private so it never leaves the machine: sets `git config yaks.private true` and installs a `pre-push` hook (in the hooks dir git uses; `core.hooksPath` honored, shared by every worktree) that refuses any push of the farm branch (`yaks` or `yaks.branch`), including `git push --all`, while pushing `main` etc. still works. `yaks sync` reads the same flag and never pushes a private farm (it still commits and pulls).

A `pre-push` hook that is not yaks's (no `# yaks-private-guard` marker) is left untouched and the command prints the check to fold into it.

`--off` unsets the flag and removes yaks's own hook only. Needs no farm, touches no remote.

### `init`

```sh
yaks init                                  # this repo's farm on the `yaks` branch + the skills
yaks init --herd api --type feature        # ...with the new farm's defaults
yaks init --branch yaks/team-a             # ...on another branch name (saved as yaks.branch)
yaks init --no-skills                      # ...without installing the skills
yaks init --farm ~/src/api --herd web      # share api's farm; new yaks here go in herd `web`
```

- **Own farm.** Creates the orphan branch and its worktree at the farm home.
  If the branch exists (locally or on `origin`) it only adds the worktree. Run
  inside a worktree you made with `git worktree add --orphan -b yaks <dir>`, it
  fills that in. Nothing is committed or pushed: `yaks sync` publishes,
  `yaks private` keeps it local.
- **`--farm <checkout>`.** Sets `git config yaks.farm` (and `yaks.herd` from
  `--herd`, declaring that herd in the farm's config). The other repo must
  already have a farm. Nothing is written in this repo's tree, and it gets no
  farm branch of its own.
- **Skills**: all of them, into the git top-level's `.agents/skills/` as
  ordinary project files, through the same install as `yaks skills install`.
  `--no-skills` leaves them out.
- **Idempotent.** One line per step, done or already-done; a re-run ends
  `Nothing to change`. A setting that contradicts what is there (another
  `--herd`, another `--farm`) is an error naming it; init never rewrites.
- **Refused**, changing nothing: outside a git repo; a Delta or `--shared` clone
  when a worktree would have to be created (run it in the main checkout); a
  `--branch` that is the code branch you are on; `--farm` naming this same repo
  or one with no farm; plain `init` in a repo whose `yaks.farm` is set.

The farm layout: `config.yaml`, `schema`, and one file per yak at
`<herd>/yaks/<s1>/<id>.md` with a `status:` field (`docs/` and `<herd>/docs/` are
reserved, and so are the farm-root `doks`, `sources`, `schemas` and `sessions`
directories: none of those is a valid herd name). A farm on the old layout (schema 3,
status directories) is refused by every command, naming
`npx -y @j15r/yaks@0.0.16 migrate`.

### `skills`

`skills install`

Install the bundled agent skills (`yaks`, `yaks-tracker`, `yaks-coordinating`, `yaks-working`, `yaks-research`, `yaks-scheduling`, `yaks-upkeep`, `yaks-tick`, `yaks-session`, `yaks-reference`): always the whole set. Target: `--dir <path>` if given; else `--user` → `~/.agents/skills`; else `./.agents/skills` in the git top-level of the cwd when inside a git repo, and `~/.agents/skills` outside one.

Prints the destination it chose.

Untouched installed copies of the retired `yaks-coordinating-team`, `-private`, `-worktrees` and `-delta` are removed (an edited one is kept and reported). `skills status` lists any left as `retired`.

A skill is installed as a unit; an outdated untouched copy is upgraded, an edited one (including an edited script) is left alone unless `--force`.

Refuses to write onto yaks' own `.agents/skills/` source (even via a symlink, even with `--force`), naming `--user`/`--dir` as the way out.

`skills status`

Per-skill verdict — `current` / `stale` / `adoptable` / `held` / `modified` / `unmanaged` / `source` / `retired` — from the provenance stamp (other files of a skill are compared by content).

Same default directory as `install`; `--user` / `--dir` to inspect another. Every bundled skill is listed, absent ones included.

When something is stale it ends with the command to run (`yaks skills install`, with the same `--user` / `--dir`).

An ordinary command prints that advice itself as one stderr `note:` line, once per yaks version per checkout, for a stale project-local install (never with `--json`, nor for `skills`/`init`; `YAKS_SKILLS_AUTOSYNC=0` silences it); `doctor` repeats it in its skills advisory. See [skills.md](skills.md).

### `doctor`

`doctor`

Read-only integrity check: a link into a neighbour farm whose repository is checked out on this machine that names a yak or file its copy lacks (`broken-link`; a neighbour not checked out here, and a commit, are never reported), a `neighbors:` entry that cannot be used, or a herd claimed twice (`bad-neighbor`, [Links](#links)), a `timezone:` in `config.yaml` that is not an IANA zone name (`bad-timezone`; the machine's zone is used meanwhile), a `status:` value that is not hairy/shaving/shorn/dead (`invalid-status`), one `id:` in the frontmatter of two yak files (`duplicate-id`), a yak file away from its `<herd>/yaks/<s1>/<id>.md` (in another herd's directory, under another name, or loose at the farm root; not loaded from there: `misplaced-file`), dangling parent/deps, malformed tags (a legacy tag containing a comma or space, e.g. `ui,docs`, on a yak, dok, session note or source — any tag edit on that yak re-splits it), and `needs-drift`: the latest `ask`, `answer`, `request` or `pickup` note *with* `kind` [metadata](#note-metadata) leaves a state that `needs:` disagrees with (`ask` leaves its `needs` key, default `human`; `answer`, its `needs` key, default `agent`; `request`, `agent`; `pickup`, none). A yak with no such note is never flagged. Two commands change `needs:` without writing a note, so the check allows what they leave: after an `ask` note, `agent` or no `needs` (an `answer` with no `--note`); after an `answer` note, no `needs` (`answer --done` with no note, or `pickup --drop-request`, which removes the request note). And `unfinished-children`: a shorn or dead yak with hairy or shaving children, which the moves refuse ([Families stay consistent](#families-stay-consistent)) but an older farm or a hand edit can still hold; finish the children, regrow (or revive) the parent, or graduate them. And `dok-problem`: a dok with no frontmatter, no `type:` or `title:`, a name that is not lowercase-kebab, or a field value in YAML yaks does not read; the issue's `ids` holds the dok's path. And `broken-link` ([Links](#links)), `schema-mismatch` ([typed doks](#dok): a dok, session note, source or yak against its schema, or a field with behaviour its kind lacks), and `merge-conflict` ([merge driver](#merge-driver)).

Exits non-zero on any issue (CI-usable).

`--strict` also flags shorn yaks with no recorded note, and shorn yaks whose `verify:` command did not last PASS (evidence-before-shear).

### `check`

`check [--json]`

Hearth's nightly check minus what needs a model: what a person or an agent should look at in the farm's doks and sources. Read-only, never edits; exits 0 when clean and 1 when there is any finding. Each finding is `{kind, message, ids}` (`--json` gives the array; the text report groups by kind). Ten kinds:

- `stale`: a dok past its `stale_after`, the dok's own else its `schemas/<type>.md`'s. The value is an ISO 8601 duration (`P1Y`, `P6M`, `P2W`, `P30D`, or a run of them in that order) or a date (`2026-12-01`: stale once that day has passed). A duration counts from the dok's `verified:` date, else from the dok file's last commit on the farm branch; a dok with neither is skipped, and so is a value that is neither a duration nor a date. `doks/x.md was verified 2026-01-02; its type asks for a re-check by 2026-07-02`. To clear it, check the facts again and set `verified:` (`yaks dok set <path> --set verified=<date>`).
- `uncited`: a source (`sources/YYYY/MM/<id>.md`) that no dok or yak cites. A citation is a link or mention of `sources/YYYY/MM/<id>.md` or `sources/YYYY/MM/<id>/` anywhere in a yak or dok, frontmatter `sources:` included; the source's own files do not count. A source and the sources saved with `--part-of` it count as one: cite any, and none is listed. A source whose file has `superseded_by:` or `uncited:` (any text) counts as cited: that is how to keep one on purpose, and [`source mark`](#source) sets it. Sources are written once, so this is a list to look at, not something to delete.
- `similar-kinds`: dok kinds, among the `type:` values in use and the names of `schemas/*.md`, that differ only by case, hyphens or a plural (`project`, `projects`, `work-project`). Pick one and `dok set` the others.
- `no-description`: a dok with no `description:` in its frontmatter (absent, empty or not plain text), one finding per dok path. The description is the dok's index line, one sentence on when to read it, and [`dok list`](#dok) shows it under the title. Session notes and schemas are not doks and are not checked; a file with no frontmatter at all is a `dok-problem`, not listed twice. To clear it, `yaks dok set <path> --set 'description=When to read this.'`.
- `code-moved`: a dok that cites `code:<path>` (a file, or a directory, `code:<dir>/`; an inline link in its body, or a `code:` entry of its frontmatter `sources:` or `code:` list) where the code repo has commits to that path since the dok was written. Only unpinned links count: a pinned link (`code:path@<sha>`) names a commit, so it is a snapshot by intent and is never reported. For an unpinned link it is the commits since the dok's `verified:`, else since its last commit on the farm branch (a dok with neither is skipped). A `verified:` date covers its whole day (UTC). Any count above zero is reported, with the number: `doks/x.md cites code:src/a.rs: 3 commits to it since it was verified 2026-11-01`; there is no threshold. Commits that only touch the path in the farm branch are not counted. This is evidence, not a verdict: `check` never decides the dok is wrong. To clear it, read the dok against the code, fix what drifted, then `yaks dok set <path> --set verified=<date>`. The report ends with that hint.
- `stale-release`: a release dok (`type: release`) whose generated block differs from what [`release dok`](#release) would write now, over the `range:` it records: `release dok doks/releases/v0.0.41.md is out of date with its yaks: run `yaks release dok v0.0.41``. A change line corrected since, or a yak that now has one, is the usual cause. Like the code kinds it needs the code checkout; without one it is skipped with its own `note:` (`N release doks not checked against their yaks`), not a finding.
- `archived-link`: a live document (a yak, dok, session note or markdown attachment) links to something under `.archive/` (`doks/x.md:L4: (/.archive/doks/old.md) is archived`). [`archive`](#archive) removes such links when it archives; this catches one written later. Remove the link, or `unarchive` the target.
- `stray-layout`: a file under `.yaks/` in a farm that moved to the branch root at schema 9, left by a writer who had not synced before the migration (`.yaks/hearth/yaks/hearth-ffff.md should be at hearth/yaks/hearth-ffff.md`). No other command sees it; `git mv` it to the same path without `.yaks/`. The stub (`.yaks/README.md`, `.yaks/schema`) is not reported.
- `code-gone`: an unpinned `code:<path>` whose file is not in the code checkout (`doks/x.md cites code:src/a.rs, which is gone from the code repo`); for a `code:<dir>/` link, a directory that is not there (a file where the link says directory counts as gone), whatever `verified:` says. A pinned link names history and is not checked, so a file deleted since is not reported. Same fix: update or drop the link, then set `verified:`.
- **No code checkout:** the two code kinds need the code repo, found as `peek` finds it (the checkout you run from, else the farm's host checkout). With none reachable they are skipped and ONE `note: ...` line says so; a note is not a finding and leaves the exit code alone (with `--json` it goes to stderr, so stdout stays the array).
- `broken-link`, `schema-mismatch`, `merge-conflict` and `dok-problem`: the same issues, in the same words, as [`doctor`](#doctor) reports them; `check` does not check anything about yaks themselves.

After the findings, `check` may print information lines (`note: ...`): when a code checkout is missing, the checks that need one are skipped, and when yaks have [markdown lint](#lint-on-write) findings it says how many in how many yaks (`yaks list --lint` lists them). Notes are advice only and never change the exit code.

### `preflight`

`preflight [<id>...] [--all] [--push-main]`

Read-only landing-readiness check, run before landing work.

Checks: (1) the farm has no unresolved merge conflict; its other uncommitted
changes are normal and print one ``preflight: warning: farm has N uncommitted
change(s): run `yaks commit` `` line; (2) every shorn yak in scope whose
`verify:` (own, else the config default for its tags) last PASSed, as
`doctor --strict`; scope is the ids given, else the shorn yaks with
uncommitted farm changes, `--all` every shorn yak; (3) integrity: no invalid
`status:`, no `id:` in two yak files.

Prints one `preflight: FAIL <check>: …` line per failure and exits non-zero,
else `preflight: ok`. A farm that is not a farm branch (`YAKS_DIR`) skips
check 1 and checks every shorn yak.

`--push-main` adds (4), for the yakherd about to `git push local <branch>:main` (off by default: it depends on another checkout's state, not on the change, and a repo with no `local` remote is not a failure without it): `local` must be a path on this machine (an https/ssh URL is reported as not the human's checkout, never resolved), a non-bare git repository with `refs/heads/main`, and not checked out on `main` with uncommitted changes to tracked files (git refuses the push then). Otherwise it fails with `preflight: FAIL local-checkout: …`, naming the fallback: push `pr/<name>` to `local` and give the human `git fetch <path> pr/<name>`, or repoint `local`.

Read-only (`remote get-url`, `ls-remote`, `rev-parse`, `status`); never pushes.

`--json` emits `{ok, failures[{check, message, subjects}], skipped, warnings}`.

### `status`

`status [--check] [--json]`

What the farm has changed that git does not have yet, one line per yak, ordered by id, in yak terms: `created`, `moved hairy -> shaving` (the `status:` field of its `<id>.md` differs between HEAD and the working tree), `notes +2` (notes appended; the `moved:` entry a move writes is not counted), `edited` (a field, the description or an existing note changed), `removed`, `artifacts` (a new or changed file under `<herd>/yaks/<s1>/<id>/`, the yak's attachments); a yak with several kinds of change gets one line with all of them, and `config` is `config.yaml`.

A `*` in the first column marks a yak whose changes are all staged.

It uses the same classification as `commit` (the verbs cannot drift: `created`/`removed`/a move read the same, `notes` and `edited` are both `updated`), and ends with the message `commit` would use.

Code changed elsewhere in the repo is not listed, only counted in one line (`N other changed files outside the farm`), so you know `commit` leaves it alone.

A clean farm prints `farm clean: nothing to commit` and exits 0.

While a merge or cherry-pick is in progress it says `yaks commit` will refuse (git forbids the partial commit) and why.

Read-only: nothing is staged, committed or written.

`--check` exits 1 when the farm is dirty (same output, for scripts and hooks; otherwise the exit code is 0).

The last line says how that branch stands against its upstream, from the refs as of the last fetch (status never fetches or writes): `farm branch yaks: up to date with origin/yaks`, ``farm branch yaks: 2 ahead, 0 behind origin/yaks (as of the last fetch); `yaks sync` publishes`` (`reconciles` when it is also behind), or ``farm branch yaks: not published (no upstream); `yaks sync` publishes it``. `--check` is unaffected (dirty means uncommitted changes only).

`--json`: `{clean, untracked, merge_in_progress, yaks: [{id, changes, staged}], other: [{path, staged}], outside_farm, message, sync}`, where `sync` is `{branch, upstream, ahead, behind}` (`upstream` null when not published), or null for a `YAKS_DIR` farm.

### `sync`

`sync [--no-commit] [--no-pull] [--no-push] [-m <msg>]`

Sync the farm branch with its remote, in the farm worktree whatever the cwd: (1) registers the yak merge driver (`.gitattributes` rule `**/*.md merge=yaks`, committed on the farm branch, plus `merge.yaks.driver` in the repo config); (2) commits what is dirty, as `yaks commit` (hand edits included); (3) fetches the farm branch from its remote (`branch.<b>.remote`, else `origin`) and rebases onto it, holding the farm lock, so concurrent edits to one yak on two machines merge into a valid yak (notes unioned, a field both sides changed: this side kept and the other recorded in a `merge-driver` note); (4) pushes, creating the remote branch with the same name and setting the upstream on the first publish, and pulls once more and retries if the remote moved meanwhile.

**Id clashes.** Ids are random, so two machines that each create yaks between syncs can mint the same id for different yaks (about k²/65,536 for k each, with 4 hex digits). After fetching and before bringing the remote in, `sync` compares the yak files each side added since their merge base: the same path with a different `created:` is two yaks. The local one is renamed to a fresh id with the rewrite engine (every local reference follows, as `yaks rename`), in a commit of its own (`yaks: renamed <old> to <new> ...`), and the sync prints `renamed <old> to <new>: origin/yaks holds a different yak under that id`. The remote's yak keeps the id. That round brings the remote in with a merge commit rather than a rebase (a rebase would replay the commit that created the yak under its old id), and keeps merging until that commit is pushed. Anything pointing at the old id from outside the farm (a PR title, a chat message) is not rewritten.

Each step can be skipped: `--no-commit` (a dirty farm then skips the pull too, leaving its edits local), `--no-pull`, `--no-push`.

A private farm (`yaks private`) commits and pulls but is never pushed.

**A farm another machine migrated.** On a farm behind this yaks' schema, `sync` only catches up: it fetches, and when the upstream is already on the newer schema it fast-forwards to it and stops (`caught up: fast-forwarded N commit(s) from origin/yaks, which another machine migrated to schema 12`). It refuses, touching nothing, when the farm has uncommitted changes or commits of its own on the old schema, and when nobody has migrated the upstream yet (see [`migrate`](#migrate)).

A rebase that stops on a conflict the driver cannot settle (a non-yak file such as `config.yaml`) is aborted, leaving the branch exactly as it was, and the files are named. Refuses a `YAKS_DIR` farm that is not a farm branch.

The CLI never syncs by itself (only `yaks tui` does, every `sync_interval` in `config.yaml`: seconds or `30s`/`5m`, default `5m`, `0`/`off` to disable, `YAKS_NO_AUTOSYNC=1` to skip it for a run): run it at session start, after landings and before a machine switch. The TUI's syncs run `git` with no terminal, so a login the remote asks for fails there with the error; this command, run in a shell, asks. Ends with the `yaks status` sync line.

### `undo`

`undo <commit>...` · `undo --by <actor> [--since <when>] [--yes]`

Revert farm commits as one new commit (nothing is rewritten), merged through the yak merge driver so every yak stays valid. Name the commits (as `git log` shows them in the farm worktree), or select every commit whose `Yaks-Actor` is `--by <actor>`, optionally `--since 2h` (or `1d`, an ISO date). With a selection it only lists the commits; `--yes` reverts them. Refuses while the farm has uncommitted changes, and when a later change touched the same lines (the revert is abandoned and nothing changes).

### `commit`

`commit [-m <msg>] [--dry-run] [--as <actor>]`

Commit the farm's uncommitted changes (yak files, attachments, doks, config) on its branch, in the farm worktree, from any cwd: hand edits, mostly, since every yaks write commits itself ([above](#every-change-commits)). Stages the farm and runs `git commit --only -- .yaks`.

**On a farm branch it stages only paths yaks owns**: `doks/`, `sources/`, `schemas/`, `sessions/`, `.archive/`, `config.yaml`, `schema`, `README.md`, `.gitignore`, `.gitattributes`, and each herd's `yaks/` and `doks/`. A new file anywhere else (a `hearth.env` of API keys dropped at the root, say) is left untracked and out of the commit, so `sync` cannot push it; the command names it (`left N new file(s) out that are not yaks paths`). A file git already tracks still commits wherever it is. A farm kept inside a code repository stages everything under its root, as before.

The message is generated from the changed files, one verb per yak (`created`, `shaving`/`shorn`/`dead`/`regrown` for a move, `updated`, `removed`, `artifacts for`), then `doks <paths>` for doks, sources and schemas, then `farm config`, e.g. `yaks: created yaks-8c08; shaving yaks-c968`; `-m` overrides it. `--dry-run` lists the files and message without staging or committing.

`--as <actor>` stamps the commit as that actor's: a `Yaks-Actor: <actor>` trailer (and, on a machine with no git identity, that name as the committer), so the commit shows up in `yaks session touched --by <actor>` and `yaks undo --by <actor>` and in the actor's generated `## Saved`. Without `--as` nothing changes: a plain `yaks commit` stays unstamped, because the checkout's `whoami` name may be a person's and the commit would claim their edits for whoever ran it. The stamp covers everything the commit holds, so use it for edits that are yours. An empty `--as` is an error.

A normal `git commit`, so the repo's hooks run (and may fail it: the farm changes are then left staged and the hook's output is in the error); git's and the hooks' output is captured, so a successful commit prints only yaks' own summary (and never garbles the TUI); it never pushes. A clean farm prints `nothing to commit` and exits 0. It holds the farm lock while it reads and stages, so a write that commits itself at that moment cannot make it fail with git's own "nothing to commit"; if nothing is left to commit once staged, it says `nothing to commit` too (yaks-879e).

While a merge or cherry-pick is in progress in the farm worktree it refuses, stages nothing and says why. A `YAKS_DIR` farm outside git is an error.

### `commits`

`commits <id> [--fetch] [--json]`

Four sections, in this order (the second only when a note records a branch):

1. **Recorded** lists every commit the yak's notes name, once each: a note's `commit:` key (`yaks land` and `update --commit` write them, see below), and a commit linked in a note's text (`commit:<sha>`, or the code repository's host commit URL; kind `link`). The TUI's `Code:` rows read the same list. Each shows the note's `kind`, the short sha, `on <branch>` when it has one, the subject as the code repository has it (`(not in this repository)` when the commit is not there: a clone that lacks it, a rewritten history), and the note's timestamp and actor. A recorded sha is the only link that works on a private farm, whose commits never name a yak.
2. **Branch `<remote>/<branch>`** (yaks-4728), one per branch the yak's notes record with a `branch:` key (a `checkpoint` note: `--meta kind=checkpoint --meta branch=<b> --commit`; `landed` notes do not count, their branch is where the work landed). Never name a branch under the farm branch's name (`yaks/...` beside a farm branch `yaks`): git cannot hold both refs, so it cannot be pushed, and `update` warns when a `branch=` value does. Optional `remote:` (default `origin`) and `base:` (the newest one wins; default the remote's default branch, `origin/HEAD`, else a local `main`). It lists `git log --oneline <base>..<remote>/<branch>` from the code repository, newest first, and marks each recorded checkpoint commit with `← checkpoint`. A checkpoint sha that is not reachable from the branch gets a line saying so (`checkpoint abc1234 (…) is NOT on origin/<b>: the branch was rewritten, or the commit was never pushed`); one already in the base says it landed or merged.

   **Fetching is explicit.** Without `--fetch` nothing touches the network: it reads the remote-tracking ref already there and says `as of the last fetch of <remote>` (or that the branch has never been fetched here). `--fetch` first runs `git fetch <remote> +refs/heads/<branch>:refs/remotes/<remote>/<branch>` for each branch, with prompts off. A fetch that fails (no such remote branch, offline) prints `fetch failed: <git's message>` under that branch and goes on to the next, falling back to whatever tracking ref exists; the command still exits 0 when the yak exists.
3. **Commits naming `<id>`** greps commit messages in the *code repository*: the git top-level of the directory yaks was started from (so `-C <path>` picks it), across every local branch, remote branch and tag except the farm branch, newest first. A branch farm lives on its own branch, so searching the farm's worktree would find only `yaks: ...` farm commits and never the code; when yaks is started outside any code checkout (not in git, or in the farm's own worktree) the section says so instead of listing farm commits.
4. **Farm history** is the yak file's own edit history on the farm (`git log --follow`), labelled as such: it shows when the yak changed, not what code did.

`--json` prints the same as `{id, code_repo, recorded, fetch, branches, named, farm_history}`: `branches` entries are `{branch, remote, tracking, base, fetched, fetch_error, error, commits: [{sha, short, subject, checkpoint}], checkpoints: [{commit, ts, actor, state}]}` with `state` one of `on_branch`, `in_base`, `not_on_branch` (`error` says why there is no log: no tracking ref, no base); `recorded` entries carry `kind`, `commit`, `source`, `branch`, `ts`, `actor` and `found` (`{sha, short, subject}` or `null`); `named` and `farm_history` are lists of `{sha, short, subject}`.

### `release`

`release changes [<range>] [--json] [--check]`

What a release contains, computed from git and the farm each time and never
stored. It runs in the code repository (the git top-level of the directory yaks
was started from, `-C` respected), over the checked-out history.

**The range** is `A..B`, or one tag `T` (the release before `T`, up to `T`), or,
by default, the latest release tag reachable from `HEAD` up to `HEAD`. Release
tags match `v*` unless `git config yaks.releaseTags <glob>` says otherwise
(read through the host repository like other `yaks.*` settings). The release
before `T` is the nearest release tag reachable from `T`'s first parent; with
none, the range starts at the beginning of history.

**Membership.** A yak is in the range when a non-merge commit there names it:
the message holds the yak's full id (a yak that exists in the farm, any herd
prefix; one `git log` over the range, scanned once), or one of the yak's notes
records the commit as a `commit:` field (what `yaks land` and `update --commit`
write; shas compared by prefix). Nothing is written to the farm.

**The report** groups what the range turns up:

- shorn yaks with a change line, by section in Keep a Changelog's order (added,
  changed, deprecated, removed, fixed, security), each with its line and the
  commits that name it. A yak whose ancestor also has a line in the range is
  listed under that ancestor;
- shorn yaks recorded with [`--no-change`](#the-change-line): counted, ids
  listed;
- **gaps**: shorn yaks with no change note. A child whose nearest ancestor in
  the range has a change line is listed under it as covered, not a gap;
- yaks still hairy, shaving or dead that commits name, with their status:
  partial or reverted work, not entries;
- commits naming no yak (short sha and subject), except version bumps (a subject
  starting `Bump version`).

`--json` returns the resolved `range` (`from` is null at the start of history),
the commit count, every yak (`id`, `title`, `type`, `status`, `parent`, `group`
as `change`, `no_change`, `covered`, `gap` or `unfinished`, `change`, `section`,
`covered_by`, and its `commits` as `sha`, `short`, `subject`), the `gaps` ids,
and `commits_without_yak`.

`--check` prints the report, then exits 1 when there is a gap, ending with a
line that says so (with `--json` the line goes to stderr, so stdout stays one
document). Run it before the version bump; see `RELEASING.md`.

`release dok <version> [<range>] [--dry-run]`

Write the release's dok, `doks/releases/<version>.md` (`doks/releases/v0.0.41.md`),
from the same report. It is kind `release`, with the fields `version`, `tag`
(when the tag exists), `date` (the tag's day, else today in the farm's zone) and
`range` (the resolved `A..B`); `schemas/release.md` (`version` required, `tag`,
`date`, `range`, `yanked`) is written the first time. A dok name may hold dots
inside, so a version names a file.

**The range** is `<range>` when given (`A..B`, or a tag as for `release
changes`); else, when `<version>` is an existing release tag, that tag's range
(the release before it, up to it); else, for a release about to be cut, the
latest release tag up to `HEAD`.

**The body** of a new dok is a `# <title>` heading, a placeholder comment for
the headlines (what matters, a screenshot, what an upgrade needs; pin an image
with `@<sha>` so the release keeps the picture it shipped with), then the
**block** between `<!-- yaks:changes -->` and `<!-- /yaks:changes -->`:

- one `## Added` / `## Changed` / `## Deprecated` / `## Removed` / `## Fixed` /
  `## Security` heading per section that has entries, in that order;
- each entry is its change line and a link to its yak's file,
  `- Adds X. ([yaks-1234](/yaks/yaks/12/yaks-1234.md))`, with the yaks covered by
  it (or with a line of their own, nested under it) as sub-bullets by title;
- `## Not described`: shorn yaks with no change line, by title and marked
  `(no change line)`. Open and dead yaks, `--no-change` yaks and commits naming
  no yak are not in the block: `release changes` shows them.

**A rerun rewrites only the block**, and the derived fields `range`, `tag` and
`date` (the date only once the version is tagged); the prose, the title and every
other field (`yanked`, a hand-added one) stay as edited. A dok with no block
markers is refused rather than overwritten. Nothing is written, and no commit
made, when the dok would not change; otherwise it is one farm commit under the
farm lock. `--dry-run` prints the dok it would write.

Correcting a change line (`yaks update <id> --note ... --meta kind=change`) and
rerunning updates the release. [`yaks check`](#check) lists a release dok whose
block differs from what this command would write now (`stale-release`).

`release changelog [-o <file>] [--release <version>]`

Print a [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) file for the
checked-out branch, projected from the farm's release doks and never stored
there. It runs in the code repository, read-only on the farm. `-o CHANGELOG.md`
writes the file (relative to where yaks was started) instead of printing it;
commit it with the version bump (`RELEASING.md`).

**Which releases.** The release tags `HEAD` reaches (`git tag --merged HEAD`,
the `v*` glob or `yaks.releaseTags`), newest *version* first (`v:refname`
order, not tag date, which a late tag or a backport would break). An
`## [Unreleased]` section for the latest tag up to `HEAD` leads when that range
has commits; when instead a release dok exists for a version that is not tagged
yet and its `range:` ends at `HEAD` (`yaks release dok v0.0.42` before the
tag), that release leads as `## [v0.0.42] - <date>`, the dok's `date:` (so the file committed with the version bump, before the tag exists, is already right; `Unreleased` when the dok has no date).

**Each release.** `## [<version>] - <date>` (the tag's day; ` [YANKED]` when the
dok has `yanked: true`), then the release dok's body: the headlines and the
changes block, without the `# title`, the `<!-- yaks:changes -->` markers or the
headlines placeholder, and every heading one level down (`## Added` becomes
`### Added`). A tag with no release dok gets the entries a dok block would hold,
computed now, or `No change lines recorded.` when there are none, so every
release appears.

**Links.** Every link into the farm (`/yaks/yaks/<s1>/<id>.md`, `/doks/...`,
`/sources/...`, attachments) becomes the web URL `yaks url` gives it, at the
farm branch (`https://github.com/o/r/blob/yaks/yaks/yaks/12/yaks-1234.md`); they
are living records, so they are not pinned. A link that has no URL (no remote,
an unrecognised host, a private farm, a farm branch the remote lacks) is
written as its text, and stderr says so once. An image pinned with `@<sha>`
becomes the host's raw file URL at that commit (GitHub
`https://github.com/<owner>/<repo>/raw/<sha>/<path>`, GitLab `-/raw/`, Gitea
`raw/commit/`), which serves Git LFS content where `raw.githubusercontent.com`
serves only the pointer.

`--release <version>` prints just that release's section with no header (also
`Unreleased`): the body of its GitHub Release. It names a tag `HEAD` reaches or
the leading unreleased version.

A tag with no release dok is generated from its commit range, about a second
and a half each, so a first run over a long history with few doks takes a
while.
