---
name: yaks
description: Yaks task tracking workflow. Use when the project tracks work with yaks (`yaks path` prints a farm, or a `yaks` git branch exists). Provides commands and guidance for managing tasks stored as markdown files with YAML frontmatter on their own git branch.
---

# Yaks — Task tracking workflow

This project tracks work with yaks: each task (a **yak**) is a markdown file with YAML frontmatter in a **farm** that lives on its own git branch (its root is the farm: `<herd>/yaks/<s1>/<id>.md`, `doks/`, `sources/`, `config.yaml`). Follow this workflow so task state stays accurate.

## Running yaks

A plain CLI, run from the shell (no slash commands, nothing to keep running): `yaks <cmd>` if it is on `PATH`, else `npx @j15r/yaks <cmd>`, else `./target/release/yaks <cmd>` in a checkout you built. Add `--json` to any query command for machine-readable output; `yaks create --json` also prints the new id and path.

**Keeping yaks current.** Run the latest release: compare `yaks --version` with `npm view @j15r/yaks version`, and when it is behind, or a command says to upgrade (`warning: this farm asks for yaks ...`, or `newer than this yaks supports`), upgrade with `npm i -g @j15r/yaks@latest` (or run every command as `npx -y @j15r/yaks@latest <cmd>` where a global install isn't possible), then carry on. A binary built from a yaks checkout is the exception: rebuild it instead.

**Never migrate a farm yourself.** When a command says the farm is on an older schema and to run `yaks migrate`, stop and ask a human (`yaks ask` on the yak you were on, or say so in chat): once a migrated farm is synced, every machine still on an older yaks is refused it, so a human picks the moment. Don't work around the refusal with an older binary either. If the refusal says the farm's upstream is already on the newer schema, the farm is only behind: run `yaks sync`, which fast-forwards it and nothing else; if it refuses (commits or edits of its own on the old schema), ask.

## Where the farm lives

The farm is an orphan branch (`yaks`) whose root is the farm, checked out once per machine under `~/.local/share/yaks/farms/`. Every checkout of the repo (yours, the human's, each agent clone, and any other copy of the repository with the same `origin` URL) reads and writes that one farm, so yak edits are live everywhere. `yaks path` prints it. Don't point `YAKS_DIR` at a `.yaks/` directory: the farm's root is the farm (a leftover `.yaks/` holds only a schema stub, and yaks refuses it as "not a farm root").

```sh
yaks path                  # which farm am I on?
yaks status                # what is uncommitted; is the branch ahead/behind?
yaks commit                # commit hand edits (every yaks write commits itself)
yaks commit --as <you>     # an agent's own hand edits: stamped with your Yaks-Actor
yaks undo --by <actor>     # list (then --yes: revert) an actor's farm commits
yaks sync                  # commit, pull (yak-aware merge), push
yaks conflicts             # documents a merge left for you to settle
```

- **Never stage the farm with your code.** Code commits never contain yaks.
- **Sync at session start, after landing work, and before switching machines.** Nothing syncs on its own, and nothing you write reaches another machine until you sync. On a machine nobody is sitting at (a cloud runner, a VM, a remote box: no human there reads this farm directly), also **sync after every note or state move** you make: that is the only way anyone else sees your progress, and a reset there deletes the farm worktree with every unsynced write. If a yakherd coordinates you, it syncs and you don't, unless your brief says otherwise. In `yaks tui`, `W` commits and `U` syncs.
- **Starting one:** `yaks init` (the branch, its worktree and these skills; idempotent). A clone of a repo with `origin/yaks` needs no setup.
- **Sharing another repo's farm:** `yaks init --farm <checkout> --herd <h>` sets `git config yaks.farm`/`yaks.herd`; this repo then uses that farm, and `yaks create` puts new yaks in herd `<h>`.
- **`YAKS_DIR=<dir>`** overrides discovery for one command.

**Checkout weight.** Every clone of the code repository fetches the farm branch too. `yaks weight` says what it costs; `yaks lfs` stores binary originals (images, PDFs, archives) in Git LFS from then on. A farm heavy with sources belongs in a repository of its own (`yaks init --farm <checkout>`).

**Id clashes.** Two machines can mint the same random id between syncs. `yaks sync` notices (the same yak file added on both sides with a different `created:`) and renames *your* yak to a fresh id, with every reference, in its own commit, and says `renamed <old> to <new>`: re-read the id if you had it in hand. The merge driver refuses to merge two such files on a plain `git pull`; run `yaks sync` instead.

**Private farms.** `yaks private` keeps the farm on this machine: a `pre-push` hook refuses any push of the farm branch, and `yaks sync` never pushes. `git config yaks.private` says whether it is set.

## Vocabulary

- **States** (adjectives): **hairy** (not started), **shaving** (in progress), **shorn** (done), and the hidden **dead**.
- **Verbs** (the commands): **shave** (hairy → shaving), **shear** / `yaks shorn` (shaving → shorn), **regrow** (shorn → hairy), **slaughter** (→ dead), **revive** (dead → hairy).
- **Farm**: one store, on its own branch. **Herd**: the yaks sharing one id prefix (a farm can hold several; `yaks create --herd <h>`). **Family**: a parent yak and its descendants. **Shed**: someone working in the farm (a human, a worker, a thread), known by the actor name on their notes; `yaks sheds` lists them, on any machine once the farm is synced.

## Hard rules

1. **Never write code without a shaving yak.** Even a one-line fix: `yaks shave <id>` first (create the yak if needed). A claim is how everyone else, on any machine, sees what you are working on; unclaimed work is invisible.
2. **Shear as soon as the work is done:** evidence and a summary note, then `yaks shorn <id> --change "<line>"`.
3. **Keep yak ids out of external surfaces:** PR titles and bodies and external trackers. Ids are fine in commit messages, unless the farm is private (`yaks private`): then keep ids, and the word "yaks", out of commits, code and comments, since their readers cannot see the farm. Use the external key instead (`yaks rollup --keys`; the **yaks-tracker** skill). `yaks scan-ids [FILE]` exits non-zero if text holds a real yak id; wire it into a hook.

## Workflow

1. **Session start:** check yaks is current ("Keeping yaks current", above). Name yourself once, if you are an agent: `yaks whoami --set <name>` stores it for this checkout, so every later command uses it even in a fresh shell (`export YAKS_ACTOR` does not survive harnesses whose terminal calls are separate shells). Choose a name nobody else in the farm uses, specific to you (`door-2`, `herd-interact`, not `herd`): others will read your trail by it. Without one, your notes carry a name derived from the harness, or the human's git name. Then `yaks sync` (unless a yakherd coordinates), then `yaks context`: one read-only digest of the farm and its sync state, who you are, the yaks you hold, what awaits a human or an agent (answers and requests nobody has acted on: handle these first), what is ready and overdue, and what to read (`/doks/lessons.md`, when the farm has one: how to work in this project, learned from earlier sessions). A harness may already have put it in front of you.
2. **Before code:** `yaks shave <id>` (it shaves hairy ancestors too). Re-read it with `yaks show <id>`; the latest note is the freshest signal.
3. **While working:** `yaks update <id> --note "..."`, one event per note, at each milestone and at least every 30 minutes of work: your latest note is how others tell a busy worker from a dead one.
4. **Code others can't see** (you are on another machine, or in a clone nobody reads): at each checkpoint, commit, push your work branch to `origin` (any branch name, your harness's own pattern is fine, but never `main` and never under `yaks/`: the farm branch `yaks` blocks that prefix, so such a branch cannot be pushed), note it (`--meta kind=checkpoint --meta branch=<branch> --commit`; `--commit` records HEAD in full and refuses one that is not pushed), then sync. In that order, so the farm never names a commit nobody can fetch.
5. **Stopping without finishing:** to resume later, a note saying where you stopped and what's next (the claim stays yours and reads `stale` in `yaks sheds` after 2 hours); to give it up, that note and then `yaks regrow <id>`, so nobody mistakes it for live work.
6. **Done:** gather evidence, add a short summary note (see "Evidence before you shear"), `yaks shorn <id> --change "<line>"` (the change line: one line saying what changed for a reader of the changelog, in behaviour not in code; link an image if there is one; `--section added|changed|deprecated|removed|fixed|security` when the type's default is wrong; `--no-change` for internal work, a refactor, a test, farm upkeep). Then the family: shear the parent if that was its last open child, and file any follow-up where "Families" says.
7. **Session end:** a session that did real work with the person leaves one session note (`yaks session note`; the **yaks-session** skill). A worker briefed by a yakherd writes none and reports its friction in its final message instead.

**You share the farm with a human.** They edit yaks in `yaks tui` while you work, so a yak may move, gain a note or appear without you. That is signal, not an error: don't revert, restage or report it; follow it if it redirects your work.

## Families

A parent is the sum of its children: open (hairy or shaving) while any child is, finished (shorn or dead) only when every child is. The commands keep it so: `shave` takes hairy ancestors along; `shorn` and `slaughter` refuse a yak with open children; `create --parent`, `reparent`, `regrow`, `revive` and `shave` refuse to open a yak under a finished one; `yaks doctor` flags a farm that breaks it anyway. When a command refuses, take the fix it names.

- **Closing a family.** One `yaks shorn <parent> <children...>` shears a whole family, in any order. A parent that is done except for some children: graduate each first, under the nearest open ancestor it fits (`yaks reparent <child> --parent <id>`) or to the top level (`--unparent`), with a note on it saying where it came from; then shear.
- **Follow-ups you find while working.** A child of your yak only if your yak isn't done without it, and then you finish it before you shear. Anything else goes under the nearest open ancestor it belongs to, or at the top level; name it in your summary note. If the parent's own description promises that work, the parent stays open until it is done.
- **Abandoning.** `yaks slaughter --family <id>` takes the open descendants with it; shorn ones stay shorn, since that work was done.

## The inbox: work waiting on someone

A yak's `needs` field says who acts next, and `yaks inbox` lists every yak that has one: **awaiting a human** (`needs: human`) or **awaiting an agent** (`needs: agent`, marked `answered` or `requested`).

**Asking a human.** For a decision only a human should make (an ambiguous requirement, a risky tradeoff, a missing credential), don't guess:

- `yaks ask <id> --note "the question"` sets `needs: human` and drops the yak out of `yaks next`. Then return control.
- The human runs `yaks answer <id> --note "..."` (or `a` in the TUI), which sets `needs: agent`. Never answer your own ask.
- `yaks inbox` marks a yak `replied` when the human answered with a plain note instead of `answer`.
- Also ask to *record* a real design fork (behavior a user sees, a data format, a dependency) even when you have a lean: state the lean in the question.
- **Design questions belong on yaks, not only in chat.** When a design pass raises questions for the human, ask each on the yak it concerns, with the options and your lean, and in chat link the asks rather than restating them. The question and its answer then stay with the yak for whoever picks it up later; record the outcome as a `Decision:` note when you pick it up. A yak holds one open ask at a time: put related questions in one numbered ask, or split the yak first.

**Requests.** A human (or a yakherd) hands you work with `yaks request <id> --note "..."` (`a` in the TUI on a yak that isn't awaiting them): a chore on that yak, such as tidying its markdown, summarizing its notes or checking something. Treat it as an instruction from the human, scoped to that yak, and do it now unless it needs a decision (then `ask`). A canned one (`--kind tidy|summarize`) arrives as a `Tidy request:` / `Summarize request:` note carrying its whole instruction: follow it literally. It ends with `yaks pickup <id> --drop-request`, which removes the request note so the yak shows only the result; use that for any request whose result speaks for itself.

**Taking it on.** For either kind, `yaks pickup <id> --note "what I'll do"` clears `needs: agent` with your note (`shave` and `shorn` on such a yak clear it too); then do the work and note the result. An inbox row you leave stays there for the next agent.

**Waiting.** `yaks wait --for agent --timeout 10m` blocks until something is awaiting an agent, then prints it like `inbox` (exit 0; exit 2 on timeout). If your harness can run a command in the background, run it there after an `ask` to be woken by the answer; otherwise return and check `yaks inbox` next session. `--new` ignores rows already there when it started.

## Notes and descriptions

Bodies are GitHub-flavoured CommonMark. The TUI renders each note as its own document, and a human reads it there, so write for a reader scanning a pane, not a log file.

**Shape.**

- **A blank line between every block.** A single newline is only a space: lines with no blank line between them join into one paragraph. Separate each paragraph, list, heading, code fence and table from its neighbours by a blank line. Don't hard-wrap prose.
- **Short blocks.** A paragraph makes one point in a few sentences. Parallel facts (results, files, per-case numbers, next steps, options) are a list, one item each, never enumerated inline (`(1) ... (2) ...`, or `X (option D), or Y (option A)` strung across clauses). A long body with distinct parts gets `##` headings.
- A command, code or output on lines of its own goes in a fence with a language (```` ```sh ````). Inside a sentence, what a reader would type (a command, a flag, a symbol, a path on one machine) goes in backticks; what yaks can find (a yak, a commit, a repo or farm path) is a link (see Links below), never backticks.
- Also rendered: tables, task lists (`- [ ]`), footnotes, strikethrough and alerts (`> [!NOTE]`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`). HTML comments (`<!-- ... -->`) are hidden, as on GitHub. Not rendered: other inline HTML (shows as literal text), math, emoji shortcodes; mermaid shows as a code block.
- Keep a `Decision:` note (the choice and the alternatives rejected) separate from progress notes.

**Metadata.** A note can carry `key: value` fields (`yaks update <id> --note "..." --meta kind=checkpoint --meta branch=<branch>`; `--meta` needs a note). The commands stamp their own (`kind: move`, `ask`, `answer`, `request`, `pickup`, `verify`, `change`, `landed`); reserved keys are `kind`, `for`, `commit`, `branch`, `remote`, `thread`. Never write the note format by hand. The details (`--commit`, a dok's note log, the file shape) are in the `yaks-reference` skill.

Not this (one run-on paragraph, because single newlines join, with a bare commit and a bare id nobody can follow):

```text
G1 landed (d84aa65). Splits families into tokens; fullstory joins 161.
NO FIXTURE yet: the hand-built one didn't reproduce the chain.
Next: G3's question, so it belongs with yak-7af5.
```

This:

```markdown
G1 landed ([d84aa65](commit:d84aa65)): families are now split into their tokens.

- fullstory: 161 joins
- no fixture yet: the hand-built one didn't reproduce the chain

Next: G3's question, which belongs with [yak-7af5](yak-7af5).
```

**Links.** One rule: anything yaks can find is a link, never a bare id, hash or path; anything a reader would type is in backticks. Write the short form below: when yaks saves your text it stores the form GitHub and other hosts follow, and when something moves (`mv`, `rename-herd`, `promote`, `rename-attachment`) it rewrites every link to it. Plain text is neither followed nor rewritten.

| You mention | Write |
|---|---|
| a yak (its full id, never `0af1`) | `[yak-0af1](yak-0af1)` |
| one note of a yak | `[the answer](yak-0af1#2026-11-04T22:13:03Z)`: `yaks update --note` prints the new note's link, `yaks show --json` lists older ones |
| a dok or session note, or a heading in one | `[title](/doks/design/x.md#heading)`: from the farm root, with the leading `/`, never `../`; the anchor is the heading's GitHub slug |
| a source | `[title](/sources/2026/12/2026-12-14-e5ba82d3)`: the date and hash are enough |
| a file of the code repo, or lines of it | `[docs/cli.md](code:docs/cli.md)`, `[fn parse](code:src/foo.rs#L12-L40)`; pinned `code:src/foo.rs@3f2a9c1#L12` |
| a directory of the code repo | `[docs/](code:docs/)` |
| a commit of the code repo | `[3f2a9c1](commit:3f2a9c1)` |
| a yak, dok, file or commit of a neighbour farm | `[potemkin-30c8](potemkin-30c8)` (its herd marks it as the neighbour's), `potemkin:/doks/x.md`, `potemkin:code:path`, `potemkin:commit:sha`; the neighbour must be named in `config.yaml`'s `neighbors:` (the `yaks-reference` skill) |
| an attachment | `yaks attach` writes the link |
| a command, flag, symbol or path on one machine | backticks, a whole command in one span: `` `signals check --capture FILE` `` |

In a chat with the human (not in the farm), link a yak by its absolute file path, `yaks path <id>`, so they can open it in one click, or give the command that opens it in the TUI on that yak alone: `yaks tui --open <id>` (`Esc` leaves, `e` brings the list back).

**yaks checks what you wrote.** Every command that stores text prints `warning: <id> <line>:<col>: ...` on stderr for each reference left bare (a yak id, a commit hash, a repo or farm path, a flag or `~/` path outside backticks), with the exact fix on the next line, and for an inline enumeration or run-on lines. Act on them before you move on:

- `yaks update <id> --fix-links` applies the fixes in place to the yak's latest note; `--all-notes` to its description and every note. Next time, put `--fix-links` on the writing command, which applies them before storing.
- An enumeration or run-on has no fix: open the file (`yaks path <id>`) and rewrite that note's text as a list or paragraphs, leaving its `####` heading and the italic line under it alone. `yaks list --lint` finds yaks that still have findings.

- `yaks peek <link>` prints just what a link names (the lines, the section, a directory's listing, or a dok's frontmatter and first paragraph): read that rather than a whole file. `yaks doctor` reports farm links that lead nowhere.
- Directories, `yaks url`, attachments and archives, image captions and sizes, and linking a yak from your chat with the human: the `yaks-reference` skill.

**Writing it.** Any note with a newline, a backtick or a `$` goes on stdin: `yaks update <id> --note - <<'EOF'` … `EOF` (quoted `'EOF'` keeps backticks and `$` literal). Never inside `$( )` or a double-quoted argument, where backticks run as commands. `--note-file` / `--description-file` read a file; the same `-` works for `create --description`, `ask --note` and `answer --note`.

## Evidence before you shear

Shear against evidence, not vibes: "it compiles" or a self-report is not enough.

- **A command proves it:** store it with `yaks update <id> --verify '<cmd>'` and run `yaks verify <id>`, which records PASS/FAIL as a note anyone can re-run. `yaks doctor --strict` flags a shorn yak whose `verify:` did not last pass.
- **A web UI change:** a screenshot of the changed state, attached. `sightmap browser`, when available, can find the component and capture just it.
- **A TUI change:** one rendered frame of the changed state, attached, beside any text frames: people review a picture, not a log. A toque-driven TUI writes one from its headless script with `svg target/x.svg` (or `png`); `yaks attach <id> target/x.svg`. `yaks render <svg> -o <png>` makes a PNG you can open (a file, or an attachment link). A dok that describes a UI embeds one too.
- **Code:** link the code that matters (`[fn parse](code:src/foo.rs#L12-L40)`); a short snippet only when it is the point.
- **Logs and long output:** the few lines that show the result, fenced; attach the rest.
- Update every surface that describes a user-facing change (in-app help, `--help`, docs) in the same change.
- **No way to verify it?** `yaks ask` whether to build one rather than shearing on faith.

Skip what makes no sense for the change; never skip it because it is effort.

**The summary note** is short: what changed and, unless that already says it all (a typo fix), the shape of the fix in a sentence or two; the evidence (linked or attached, per the list above), and any yaks spawned. Not a bare "done", and not a design doc: a long write-up goes in an attachment the note links to.

`yaks attach` stores the file beside the yak in `<herd>/yaks/<s1>/<id>/` and links it in the body (given a dok or session note path instead of an id, beside that document).

## Tags

Few and broad (`ui`, `docs`, `cli`): reuse an existing tag before inventing one (`yaks tags` prints the farm's one vocabulary, from `schemas/tags.md`, each tag with what it means and how many yaks, doks, session notes and sources carry it; `yaks stats` counts yaks), at most two or three per yak, one word each (`--tags ui,docs` is two tags). The same vocabulary and the same normalization apply to a dok's, a session note's and a source's `tags:` (`--set tags=a,b` writes two tags). A tag the farm does not list still works, but `create`/`update`/`bulk` and `dok new`/`dok set` warn on stderr and name the nearest known ones: take the hint. A tracker tag (`jira`, `github`) marks yaks that map to an external issue.

## Doks

A farm also holds **doks**: markdown documents that are not yaks, under `doks/` (farm-wide) or `<herd>/doks/` (one herd's), named by their path from the farm root (`doks/topics/vector-search.md`). Use a dok for working knowledge that should outlive the yak that found it: research findings, a decision record, a design note. Product docs that ship with the code stay in the code repo's `docs/`; findings scoped to one yak stay in its notes and attachments.

- Search before creating (`yaks dok list`, `yaks dok query --where tags=<tag>`); extend an existing dok rather than starting a second one.
- Create with `yaks dok new <path> --type topic --set 'tags=[a, b]' --description-file notes.md` (kinds: `note`, the default; `topic`; `howto`; `summary`). Lowercase-kebab paths; folders follow kinds, not subjects (`doks/topics/` for topics on anything, a typed kind in its own folder, subjects as tags). It stamps `created:`; a dok about one day also gets a `date:` field and a date-prefixed name (`doks/screenshots/2026-03-08-login.md`).
- Give every dok a `description:`: one sentence on when to read it. `yaks dok list` shows it as the index line, and `yaks check` flags a dok without one (`yaks update <path> --set 'description=...'`).
- Edit fields with `yaks update <path> --set key=value` (and `--title`, `--type`, `--add-tag`), or the body with your editor. When other sessions share the farm, edit through `yaks`: `yaks show <path>` prints the dok and its file's `hash:`; `yaks update <path> --if-hash <h> --old <text> --new <text>` replaces one passage that must match exactly once and is refused, writing nothing, if the dok changed since your read. It prints the new hash to chain the next edit. `yaks doctor` checks doks.
- Facts you would list, filter or sort (appliances, vendors, platforms compared) go in **typed doks**: `yaks dok types` shows the kinds and their fields; give a dok `type: <kind>` and the fields its `schemas/<kind>.md` lists, and add or extend the schema (`yaks dok define <kind> --field name=type`) when a new kind earns one. Warnings are advice, never refusals. `yaks tags` lists the farm's known tags: pick from it before inventing one. A field with behaviour only a yak has (`due:`, `every:`, `needs:`, `parent:`, `depends_on:`) does nothing on a dok, session note or source, and `doctor` says so; `stale_after:` and `verified:` are for doks, not yaks.
- Keeping the doks in shape: the `yaks-session` skill writes a session note; the `yaks-upkeep` skill reviews notes, reflects on them into `/doks/lessons.md` and tidies after `yaks check`; the `yaks-tick` skill runs a whole round (tick, then work what woke).
- Research yaks: the `yaks-research` skill says where each finding goes, and how to save, cite and split.
- Link the dok from the yak that produced it, so it stays in context. Move a dok with `yaks mv <from> <to>`, which rewrites every link to it. To take doks or sources out of the knowledge without deleting them, `yaks archive <path>...` moves them under `.archive/` in one commit: search, listings and `check` leave them out, `peek` still reads them by path, and links from live documents to them are removed (archive things that link to each other in one call so their links follow). Never link into `.archive/` from a live document; `yaks unarchive` brings an item back.
- Outside material you rely on (a paper, a downloaded web page, a screenshot, a small code directory) is a **source**: `yaks source add <file> --title "<what it is>" [--url <dok it came from>] [--text <your markdown conversion>]` snapshots it once as `sources/YYYY/MM/<id>.md` (provenance above, its text below, any original beside it in `sources/YYYY/MM/<id>/`), one source per thing (never a second source for a conversion; a document that changes under a stable `--url` is refreshed in place with `--refresh`; the `yaks-research` skill has the rule); cite `sources/YYYY/MM/<id>.md` in the dok's `sources:` list (one kept on purpose without a citation: `yaks source mark`). A finding first kept as a yak attachment moves with `yaks attachment promote <id> <file>` (a source) or `--dok doks/<path>.md` (a dok); links to it follow.

## Commands

Every command has `--help`, which lists all its flags; `yaks --help` groups the commands (Yaks, Find, Documents and links, Coordinate, Farm); this is the map. Global flags, accepted by every command before or after it: `-C <path>` (run as if in `<path>`, like `git -C`), `--as <actor>` (attributes every write the command makes; else `$YAKS_ACTOR`, else the checkout's `yaks whoami --set` name, else a name derived from the harness (a Delta thread, a Pi session), else the git user), `--json` (machine output; a command with no JSON form refuses it; every document prints as one shape per kind, `kind` `path` `title` `tags` `fields` first, and `yaks api --json` gives the contract number to check). A body is always `--description` / `--description-file` (`-` reads stdin; `--body` is the old name); a writer that previews by default (`bulk`, `undo`) applies with `--yes`.

**Yaks**

| Command | What it does |
|---|---|
| `create "title"` | New hairy yak: `--type --priority --parent --herd --tags --depends-on --source --key <url> --pr --verify --due --every --wake --description`, `--set key=value` (any other field, written with the create); `--key` returns the yak that already has that `source:` (any state) instead of creating a second |
| `update <id>...` | Fields, `--description`/`--description-file` (replaces the description only; the notes stay), `--add-tag`/`--remove-tag`, `--note` (with `--meta key=value`), `--verify`, `--source`, `--pr`/`--remove-pr`, `--set key=value`/`--unset key` (any other field). On a dok's path: `--set`/`--unset`, `--title`, `--type`, tags, `--description` (the text before its notes), `--old`/`--new`, `--note` (with `--meta`, `--commit`: a dok has a note log too), `--if-hash` |
| `shave` / `shorn` / `regrow` / `slaughter` / `revive` | State moves; several ids at once; each appends an attributed `moved:` entry. `slaughter --family` takes open descendants too |
| `tick` | Kick off a scheduling round by hand: `regrow-due`, then one report of what is overdue, due soon, awaiting a human or an agent, stale, plus a `check` count (`--dry-run`, `--within 3d`, `--json`). Never syncs or notifies |
| `snooze <id> --to <when>` | Put an open yak's `due:` off, with a note (due dates: `yaks-reference`) |
| `verify <id>` | Run the yak's `verify:` (else the config default) and record PASS/FAIL |
| `dep` / `reparent` | Add/remove a dependency; move under `--parent <id>` or `--unparent` |
| `bulk` | One field edit or reparent over a filtered set; dry-run unless `--yes`; refuses without a filter |

**Find**

| Command | What it does |
|---|---|
| `list` / `next` / `tangled` / `search` | Query (shared filters, below); `next` = hairy with deps met, `tangled` = blocked on deps; `list`/`search` take `--sort modified|created|priority|due|title|key` (ties by id; `search` defaults to `rank`), `--tree [--family lone|remaining|all]` and `--group <field>`, and their `--json` rows a `modified` time; `list --view <name>` starts from a saved view |
| `view list` / `show` / `save` / `rm` | Named views, the TUI's tabs: `view save <name> <list's filter, --sort, --tree/--group, --family flags> [--pin]` (a tab; same name replaces), `view show <name>` prints one as flags, built-ins are read-only (`rm` refuses them); `--json` on `list`/`show`. Saved per user, outside the farm |
| `find <pattern>` | Full-text search over yak bodies and notes, doks, sources' text and sessions (`--path <prefix>`, `--kind yaks\|doks\|sources\|sessions`, `--regex`, `-i`, `--json`); `path:line: text` per match, exit 1 when none. `search` takes the same query and lists matching documents, best first, rather than lines |
| `show <id-or-path>` | A yak's full details, parent and children; given a farm path (`doks/x.md`, `sessions/...`, `sources/YYYY/MM/<id>`; the `.md` may be left off), the document and its `hash:` |
| `inbox` | Yaks awaiting a human or an agent (above); `--for human\|agent` |
| `log` | Notes and moves over a filtered set, oldest first; `--since 2h`, `--by <actor>` |
| `refs <id-or-path>` | What it points at; `--incoming` for the yaks, doks and session notes that point at it. On a dok, each yak that links it comes with its status, closing note and the release that shipped it: what came of the idea |

**Documents and links**

| Command | What it does |
|---|---|
| `path [<id-or-path>...]` | Absolute file path of yaks or documents (by id, farm path or filters); no arguments: the farm in use |
| `attach <id> <file-or-dir>...` | Store and link evidence; a directory keeps its layout, prefer it to an archive (`--caption`: the image's caption; `--no-link`: store only, for the parts of a document that links them itself); a dok's or session note's path works too |
| `attachment list` / `rename` / `promote` | A yak's, dok's or session note's attachments: list their paths (a directory is one entry, `-r` lists the files below), rename one (links follow), make one a source (`--dok <path>`: a yak's markdown attachment becomes a dok) |
| `session note` / `touched` / `list` / `promote` | Session notes: one at the end of a working session (`--title`, `--description -`; `## Saved` is written from what you wrote), what you wrote since (`touched`), unreviewed ones (`list --unreviewed`), mark reviewed (`promote`): the **yaks-session** and **yaks-upkeep** skills |
| `dok list` / `new` / `query` / `types` / `define` | The farm's doks (`doks/**.md`, `<herd>/doks/**.md`): see "Doks" below; `define <kind> --field name=type[!]` writes or extends `schemas/<kind>.md` |
| `source add` / `list` / `mark` | Outside material as write-once sources; `mark <id> --uncited "<why>"` or `--superseded-by <id>` keeps one off `yaks check`'s uncited list (`--clear` undoes it) |
| `mv` / `rename-herd` | `mv <id> <new-id>` renames a yak (`rename` is the old spelling), `mv <dok> <new-path>` moves a dok; `rename-herd` a whole herd. Every reference is rewritten; `--dry-run` first |
| `archive` / `unarchive` | Take doks and sources out of search, listings and agent context into `.archive/`, still readable by path; bring them back (see Doks) |
| `peek <link>` / `url <link>` | Print just what a link names; its web URL on the repo's host (see Notes and descriptions) |

**Coordinate**

| Command | What it does |
|---|---|
| `ask` / `answer` / `request` / `pickup` / `wait` | The inbox (above); `wait --timeout 10m` blocks until it has something |
| `sheds` / `brief` / `land` | Who is working on what; a worker's brief; land a worker's commit: the **yaks-coordinating** skill |
| `context [--limit N]` | One read-only digest to start a session from: farm and sync, you, your claims, the inbox, `next`, overdue, what to read |
| `whoami [--set <name>]` | The name your writes are stamped with, and why; `--set` names this checkout once |

**Farm**

| Command | What it does |
|---|---|
| `api [--json]` | The yaks version and the `--json` contract number: a harness checks it once at start (shapes: `docs/cli.md`, "JSON contract") |
| `release changes` / `dok` / `changelog` | What a release contains, from its commits; its release dok; the changelog (the **yaks-coordinating** skill) |
| `commits <id>` | Commits recorded on the yak (`yaks land` writes them) and the branches its checkpoints name (`--fetch` fetches them), then those naming it in the code repo you run it from, then the yak file's farm history |
| `undo` | Revert farm commits: named, or `--by <actor> [--since 2h]` (lists; `--yes` reverts) |
| `status` / `commit` / `sync` | The farm's uncommitted changes; commit them; commit, pull and push it |
| `conflicts` | Files a merge left to settle: prose holding `<<<<<<< here` … `>>>>>>> other side` markers, or a dok's `merge_conflicts:` list. Fields always merge on their own; edit the text to one version (and drop the settled `merge_conflicts:` entry) |
| `weight` / `lfs` | What the farm costs a code clone; store binary originals in Git LFS |
| `index status` / `rebuild` / `clear` | The per-user search cache behind `search`, `find` and `refs --incoming`: never needed (a command scans without it, `YAKS_NO_INDEX=1`), safe to delete |
| `private [--off]` | Keep the farm on this machine |
| `init` / `migrate` / `merge` | Start a farm (or `--farm` to share one); upgrade an old schema (a human's call, never an agent's); consolidate another farm |
| `doctor [--strict]` / `preflight` | Farm integrity; pre-landing check |
| `check [--json]` | Upkeep of doks and sources: stale doks (`stale_after`), uncited sources, kinds that look alike, broken links; exits 1 on a finding |
| `stats` / `rollup [--keys]` | Counts; yaks grouped by external issue |
| `skills install` / `skills status` | Install or check these skills |
| `tui` | The interactive UI (`?` lists its keys) |


## Filtering

`list`, `next`, `tangled`, `search`, `path`, `log`, `inbox`, `rollup` and `bulk` share filters (`--status`, `--type`, `--priority`, `--tag`, `--herd`, `--search`, `--where key=[op]value`, `--parent-of`, ...), repeatable and ANDed across flags. The syntax, the query operators and examples are in the `yaks-reference` skill; `yaks list --help` has the flags.

## Task format and due dates

A yak is one markdown file with YAML frontmatter (`id`, `title`, `status`, `type`, `priority`, `parent`, `depends_on`, `tags`, ...); set fields with `yaks create ... --set key=value` or `yaks update <id> --set key=value`, never by hand. `--due` and `--every` make a yak overdue or recurring. The full format, the due-date and recurring-yak rules (`regrow-due`, `--wake`, snooze) are in the `yaks-reference` skill.
