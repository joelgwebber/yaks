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

1. **Session start:** check yaks is current ("Keeping yaks current", above). Name yourself once, if you are an agent: `yaks whoami --set <name>` stores it for this checkout, so every later command uses it even in a fresh shell (`export YAKS_ACTOR` does not survive harnesses whose terminal calls are separate shells). Choose a name nobody else in the farm uses, specific to you (`door-2`, `herd-interact`, not `herd`): others will read your trail by it. Without one, your notes carry a name derived from the harness, or the human's git name. Then `yaks sync` (unless a yakherd coordinates); then, if the farm has `/doks/lessons.md`, read it: how to work in this project, learned from earlier sessions; then `yaks inbox --for agent` (answers and requests nobody has acted on: handle these first); then `yaks next`.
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

**Taking it on.** For either kind, `yaks pickup <id> --note "what I'll do"` is the only thing that clears `needs: agent`; then do the work and note the result. An inbox row you leave stays there for the next agent.

**Waiting.** `yaks wait --for agent --timeout 10m` blocks until something is awaiting an agent, then prints it like `inbox` (exit 0; exit 2 on timeout). If your harness can run a command in the background, run it there after an `ask` to be woken by the answer; otherwise return and check `yaks inbox` next session. `--new` ignores rows already there when it started.

## Notes and descriptions

Bodies are GitHub-flavoured CommonMark. The TUI renders each note as its own document, and a human reads it there, so write for a reader scanning a pane, not a log file.

**Shape.**

- **A blank line between every block.** A single newline is only a space: lines with no blank line between them join into one paragraph. Separate each paragraph, list, heading, code fence and table from its neighbours by a blank line. Don't hard-wrap prose.
- **Short blocks.** A paragraph makes one point in a few sentences. Parallel facts (results, files, per-case numbers, next steps, options) are a list, one item each, never enumerated inline (`(1) ... (2) ...`, or `X (option D), or Y (option A)` strung across clauses). A long body with distinct parts gets `##` headings.
- Fence commands, code and pasted output, with a language (```` ```sh ````). Put ids, paths, flags and symbols in backticks.
- A yak you refer to is a link, `[yak-0af1](yak-0af1)`: a bare id is plain text (see Links below).
- Also rendered: tables, task lists (`- [ ]`), footnotes, strikethrough and alerts (`> [!NOTE]`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`). HTML comments (`<!-- ... -->`) are hidden, as on GitHub. Not rendered: other inline HTML (shows as literal text), math, emoji shortcodes; mermaid shows as a code block.
- Keep a `Decision:` note (the choice and the alternatives rejected) separate from progress notes.

**Metadata.** A note can carry `key: value` fields, which the TUI shows in its header and `yaks show --json` lists under `meta`. The commands stamp their own (`kind: move`, `ask`, `answer`, `request`, `pickup`, `verify`; `yaks shorn --change` writes `kind: change`, the yak's change line, latest wins, with `section:` only if chosen; `yaks land` writes `kind: landed`); add yours with `--meta key=value` on `yaks update`, which needs a note: `yaks update <id> --note "..." --meta kind=checkpoint --meta branch=<branch> --commit` (`--commit [<rev>]` writes `commit:` as the full sha of HEAD or `<rev>` in the code checkout; it refuses a rev that does not resolve or a commit the remote lacks, naming the push, and only warns when there is no remote; put it after the id, not before). Reserved keys: `kind`, `for`, `commit`, `branch`, `remote`, `thread`. In the file a note is a `#### <timestamp>` heading and an italic `*actor · key: value*` line under it (a farm below schema 9 still has `---` / `▸ <ts> [actor]` and `key: value` lines closed by `---`); never write that by hand. A dok and a release dok have the same note log (`yaks update <dok path> --note "..."`, listed under `notes` by `show <path> --json`, `--description` keeps it, links `/doks/x.md#<slug>` resolve); a session note and a source do not.

Not this (one run-on paragraph, because single newlines join):

```text
G1 landed (d84aa65). Splits families into tokens; fullstory joins 161.
NO FIXTURE yet: the hand-built one didn't reproduce the chain.
Next: G3's question, so it belongs with yak-7af5.
```

This:

```markdown
G1 landed (d84aa65): families are now split into their tokens.

- fullstory: 161 joins
- no fixture yet: the hand-built one didn't reproduce the chain

Next: G3's question, which belongs with yak-7af5.
```

**Links.**

- Another yak: its **full id** (`yak-0af1`, never the bare `0af1`). Write it as a link, `[x](yak-0af1)`: yaks stores it as the path GitHub can follow, `/<herd>/yaks/0a/yak-0af1.md` (`0a`, a shard: the id's first two digits), whenever it saves your text (`create`, `update`, `dok new`/`set`, `session note`). A bare `yak-0af1` in prose is plain text, in the TUI as on GitHub: nothing links it for you. The TUI follows the link and `yaks refs <id> [--incoming]` lists the references, in either form (`--incoming` includes the doks and session notes that link it). Moving or renaming anything (`yaks rename`, `rename-herd`, `mv`, `promote`, `rename-attachment`) rewrites every link to it across the farm, frontmatter included: never fix links by hand after one.
- One note of a yak: `[the answer](yak-0af1#2026-11-04T22:13:03Z)`, the note's timestamp as the anchor (`-1`, `-2` for later notes of the same second). `yaks update --note` prints the new note's link: copy it rather than building one. On a schema-9 farm it is a path a markdown host follows (`/<herd>/yaks/<s1>/<id>.md#2026-11-04t221303z`, the heading's slug); either form resolves in yaks.
- Repo code: `code:` and a path from the repo root, with GitHub's line fragment: `[fn parse](code:src/foo.rs#L12-L40)`; `@<sha>` before the fragment pins it to a commit (`code:src/foo.rs@3f2a9c1#L12`). The editor shorthand `code:src/foo.rs:12-40` reads the same. Link the lines that matter: a range opens narrowed to them in the TUI and `peek` prints just them. The older `../src/foo.rs` and `../blob/<sha>/src/foo.rs` still work in yaks.
- A code commit: `commit:<sha>`, or paste the host's commit URL (`https://github.com/o/r/commit/<sha>`), which yaks reads as the same commit; a pinned host file URL reads as a pinned `code:` link. `yaks peek commit:<sha>` shows the commit. A bare hash in prose is not a link.
- A dok: from the farm root, `[link grammar](/doks/design/link-grammar.md#heading)`; a relative link only goes down (`notes/detail.md`), never `../`. `@<sha>` pins a dok too; on a farm with a GitHub, GitLab or Gitea remote (not a private one) yaks stores a pinned farm link as the host's URL at that commit (`blob/<sha>/...`, `raw/<sha>/...` for an image, so an `<img>` loads), because a host reads `@<sha>` as part of the file name. yaks reads those URLs back as the pinned link, and an old `@<sha>` stays valid. Write whichever you like.
- A directory: end the path in `/`: a dok's sibling directory (`[sketches](/doks/topics/x/)`), an attached directory (`<id>/proj/`), all of a yak's attachments (`<id>/`). The TUI opens it as a tree; `yaks peek` lists it.
- `yaks peek <link>` prints just what a link names (the lines, the section, or a dok's frontmatter and first paragraph): read that rather than a whole file. `yaks doctor` reports links that lead nowhere (a `/sources/YYYY/MM/<id>` link is that source's file, `sources/YYYY/MM/<id>.md`; `sources/` and `sessions/` sit beside `doks/`, so `/doks/sources/...` is wrong).
- `yaks url <link|id|path> [--pin]` prints the GitHub, GitLab or Gitea/Forgejo URL of a yak, dok, attachment or `code:` file (for a PR, a message, a reader without yaks): the branch, or with `--pin` the commit. Stderr says when the remote does not have it yet. A custom git domain needs `git config yaks.host github|gitlab|gitea`.
- Attachments: `yaks attach` writes the link (`[name](<id>/<file>)`, `![name](...)` for an image). Attach images and long output rather than pasting them. A dok or session note has attachments too, in the directory named after it beside it (`doks/x.md` + `doks/x/`, as a yak has `<id>.md` + `<id>/`): `yaks attach doks/x.md shot.png` stores it there and links `x/shot.png`, and `yaks mv` moves the directory with the dok. `yaks attachment list|rename|promote <id-or-path> ...` works on any of them (a source has none). Attach what the farm made itself (a screenshot, a diagram); outside material is a source (`yaks source add`). Attach a directory rather than an archive: `yaks attach <id> proj/` keeps its layout under `<id>/proj/` and links it once (same skips and limits as a directory source: 200 files, 5 MiB; a symlink is never followed, and what was skipped is printed); prefer a directory to a `.tgz` or `.zip`, whose files are not greppable in the farm, though an archive you do have is readable in place: link through it (`[main](<id>/code.zip/src/main.rs#L12)`, `<id>/code.zip/` for its top; `.zip`, `.tar`, `.tar.gz`, `.tgz`; `yaks peek` and `doctor` read it, a host does not follow it) and the TUI browses it read-only. Any other archive kind is never opened (it would unpack into the farm). In the TUI a link to a directory (`[proj/](<id>/proj/)`), or the `Attachments:` row of a yak or dok, opens it as a browsable tree.
- A markdown document you attach that embeds images (an evidence write-up with screenshots): attach it and its images together with `--no-link` (`yaks attach <id> doc.md a.png b.png --no-link`), then link only the document in a note (`[evidence](<id>/doc.md)`). Inside an attachment, a bare file name (`![a](a.png)`) is a sibling attachment of the same yak, so keep the document's own links bare and don't put each image on the yak.
- Caption an image with the markdown title, `![alt](<id>/shot.png "What it shows")`, or `yaks attach <id> shot.png --caption "What it shows"`: the TUI shows it under the picture (and under the link row when it is not drawn). Use it instead of a `Context: ![..](..)` lead-in; keep alt short. Keep images local (attach them): a remote image is never drawn and can break later.
- Size an image with a trailing alt-text token: `![shot =50%](<id>/shot.png)`, `=300x200` or `=x120` (px, or `%` of width).
- **A yak from your conversation with the human:** when your harness renders links to local files (Zed, Delta, most IDE chats), link the yak's file by its absolute path, as printed by `yaks path yak-0af1` (`[yak-0af1](/home/me/.local/share/yaks/farms/.../yak-0af1.md)`), so they can open it in one click. A yak's file never moves, so the link stays good. (Hard rule 3 still keeps ids out of PRs and trackers.)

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

Every command has `--help`, which lists all its flags; `yaks --help` groups the commands (Yaks, Find, Documents and links, Coordinate, Farm); this is the map. Global flags, accepted by every command before or after it: `-C <path>` (run as if in `<path>`, like `git -C`), `--as <actor>` (attributes every write the command makes; else `$YAKS_ACTOR`, else the checkout's `yaks whoami --set` name, else a Delta thread name, else the git user), `--json` (machine output; a command with no JSON form refuses it; every document prints as one shape per kind, `kind` `path` `title` `tags` `fields` first, and `yaks api --json` gives the contract number to check). A body is always `--description` / `--description-file` (`-` reads stdin; `--body` is the old name); a writer that previews by default (`bulk`, `undo`) applies with `--yes`.

**Yaks**

| Command | What it does |
|---|---|
| `create "title"` | New hairy yak: `--type --priority --parent --herd --tags --depends-on --source --key <url> --pr --verify --due --every --wake --description`, `--set key=value` (any other field, written with the create); `--key` returns the yak that already has that `source:` (any state) instead of creating a second |
| `update <id>...` | Fields, `--description`/`--description-file` (replaces the description only; the notes stay), `--add-tag`/`--remove-tag`, `--note` (with `--meta key=value`), `--verify`, `--source`, `--pr`/`--remove-pr`, `--set key=value`/`--unset key` (any other field). On a dok's path: `--set`/`--unset`, `--title`, `--type`, tags, `--description` (the text before its notes), `--old`/`--new`, `--note` (with `--meta`, `--commit`: a dok has a note log too), `--if-hash` |
| `shave` / `shorn` / `regrow` / `slaughter` / `revive` | State moves; several ids at once; each appends an attributed `moved:` entry. `slaughter --family` takes open descendants too |
| `tick` | Kick off a scheduling round by hand: `regrow-due`, then one report of what is overdue, due soon, awaiting a human or an agent, stale, plus a `check` count (`--dry-run`, `--within 3d`, `--json`). Never syncs or notifies |
| `snooze <id> --to <when>` | Put an open yak's `due:` off, with a note (see Due dates) |
| `verify <id>` | Run the yak's `verify:` (else the config default) and record PASS/FAIL |
| `dep` / `reparent` | Add/remove a dependency; move under `--parent <id>` or `--unparent` |
| `bulk` | One field edit or reparent over a filtered set; dry-run unless `--yes`; refuses without a filter |

**Find**

| Command | What it does |
|---|---|
| `list` / `next` / `tangled` / `search` | Query (shared filters, below); `next` = hairy with deps met, `tangled` = blocked on deps; `list`/`search` take `--sort modified|created|priority|due|title|key` (ties by id; `search` defaults to `rank`), `--tree [--family lone|remaining|all]` and `--group <field>`, and their `--json` rows a `modified` time; `list --view <name>` starts from a saved view |
| `view list` / `show` / `save` / `rm` | Named views, the TUI's tabs: `view save <name> <list's filter, --sort, --tree/--group, --family flags> [--pin]` (a tab; same name replaces), `view show <name>` prints one as flags, built-ins are read-only (`rm` refuses them); `--json` on `list`/`show`. Saved per user, outside the farm |
| `find <pattern>` | Full-text search over yak bodies and notes, doks, sources' text and sessions (`--path <prefix>`, `--kind yaks\|doks\|sources\|sessions`, `--regex`, `-i`, `--json`); `path:line: text` per match, exit 1 when none. `search` takes the same query and lists matching documents, best first, rather than lines |
| `show <id-or-path>` | A yak's full details, parent and children; given a farm path (`doks/x.md`, `sessions/...`, `sources/YYYY/MM/<id>`), the document and its `hash:` |
| `inbox` | Yaks awaiting a human or an agent (above); `--for human\|agent` |
| `log` | Notes and moves over a filtered set, oldest first; `--since 2h`, `--by <actor>` |
| `refs <id-or-path>` | What it points at; `--incoming` for the yaks, doks and session notes that point at it. On a dok, each yak that links it comes with its status, closing note and the release that shipped it: what came of the idea |

**Documents and links**

| Command | What it does |
|---|---|
| `path [<id-or-path>...]` | Absolute file path of yaks or documents (by id, farm path or filters); no arguments: the farm in use |
| `attach <id> <file-or-dir>...` | Store and link evidence; a directory keeps its layout, prefer it to an archive (`--caption`: the image's caption; `--no-link`: store only, for the parts of a document that links them itself); a dok's or session note's path works too |
| `attachment list` / `rename` / `promote` | A yak's, dok's or session note's attachments: list their paths, rename one (links follow), make one a source (`--dok <path>`: a yak's markdown attachment becomes a dok) |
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

`list`, `next`, `tangled`, `search`, `path`, `log`, `inbox`, `rollup` and `bulk` share filters: `--status`, `--type`, `--priority`, `--tag`, `--herd` (each repeatable, OR within a flag; equality ignoring case and accents), `--path <prefix>` (farm path under a prefix, by whole segments: `doks/topics`, a herd), `--search Q`, `--where key=[op]value`, `--source <url>` (the yak for that external issue or PR), `--ready`, `--tangled` (both imply hairy, so `list --ready` is `next`; a `--status` that excludes hairy leaves nothing, and `next`, `tangled` and `inbox` honour `--status` rather than overwriting it), `--needs`, `--run-on` (a body whose lines join into one paragraph), `--parent-of <id>` (its descendants); AND across flags. `--all` includes dead yaks.

- **A query** (`--search`, `yaks search`, `yaks find`, the TUI `/`, which highlights matching rows, `z` narrows to them and `s` widens to All as a tree): words ANDed, whole words (`earch` does not find `search`), case and accents ignored, `"a phrase"` (across line breaks), `-word`, `field:value` (`title:crash`, `source:123`, any frontmatter key; `tag:` `status:` `type:` `kind:` `herd:` test equality). Frontmatter is searched too. `yaks search` includes dead yaks and ranks an id prefix first.
- **`--where key=[op]value`** tests any frontmatter key: `=x` equals, `=~x` contains, `=<x` `=>=x` compare (dates as `YYYY-MM-DD`), `=!x` not equal (missing matches), `=` missing or empty. Fields are flat: a dotted key is an error.
- **Arranging:** `list`/`search --tree` nests a yak under its parent and a document under its directory (non-matching ancestors and family rows end `(context)`); `--family lone|remaining|all` says how much family below a match comes along (only yaks finish, so on documents remaining is all); `--group <field>` heads each value of a field (`tags`, `type`, `needs`, `actor`, any key), a row under every value it has. `--json` adds `depth`/`parent`/`group`.
- **Any kind:** `list --kind dok|session|source` and `search --kind ...` take the same filters; `bulk --kind dok` edits doks; `session list --since <date>` is a reflection round's notes.

```sh
yaks list --type bug --priority 1
yaks next --tag auth
yaks bulk --parent-of yak-c3d4 --add-tag spike --yes
yaks list --where 'due=<2026-12-01' --where tags=!wip
yaks list --kind dok --type topic --search 'vector -draft'
yaks list --tree --family remaining --tag tui
yaks view save tui-plan --tag tui --tree --pin   # a view, here and as a TUI tab
yaks list --view tui-plan --family lone
yaks list --group tags --status shaving
```

**Large farms.** Don't summarize yak files through `ls <farm>/... | xargs`: past a few thousand paths `xargs` splits the list and a total like `xargs wc -l | tail -1` is silently wrong, and an absolute glob fails with "argument list too long". List with `yaks list --json` or `yaks path <filters>` (one path per line); to total, feed one stream to one counter (`yaks path --status shorn | xargs cat | wc -l`, never `xargs wc` or `find -exec wc {} +`, which print a total per batch).

## Task format

Each yak is one file, `<herd>/yaks/<s1>/<id>.md` (`<s1>`: the id's first two hex digits; a longer id gets one more level per two more digits), at the same path for life (a state move edits `status:` in place). When it last changed is git's business: there is no `updated:` field (`--json` and `--sort modified` give the time).

```markdown
---
id: yak-a1b2              # flat {prefix}-{hex}, 4 digits until a herd outgrows them; never encodes hierarchy
title: Fix the login crash
status: shaving           # hairy | shaving | shorn | dead
type: bug
priority: 2
created: "2026-02-16T10:00:00Z"
parent: yak-c3d4          # optional; the only source of hierarchy
depends_on: [yak-e5f6]
tags: [auth]
source: https://jira.example.com/browse/PROJ-123   # optional external issue
prs:                      # optional: the yak's open pull requests
- https://github.com/org/repo/pull/42
---

Details go here.
```

Other fields are allowed (`due:`, `every:`, `commit:`, ...): set them with `yaks create ... --set key=value` (as it is made) or `yaks update <id> --set key=value` rather than by hand; they round-trip untouched and appear under `extra` in `show --json`.

### Due dates and recurring yaks

`yaks create`/`update --due 2026-11-15` sets a deadline (a date, an RFC 3339
datetime, or `+2d` / `+1w` from today on the farm's `timezone:` calendar); `yaks snooze <id> --to +1w` puts an open
yak off and notes it; a hairy or shaving yak past it shows `overdue` in `list`/`next`, and
`yaks list --due [--before DATE]` lists the dated yaks soonest first, with the shorn recurring ones at the date they regrow (`regrows DATE`; `--json` has `regrows`). `--every
P1W` (an ISO 8601 duration: `P1D`, `P2W`, `P1M`, `P1Y`; no words) makes a yak
recur: shear it as usual, and `yaks regrow-due` reopens it (back to hairy, `due:`
moved to the next deadline, a `kind: regrow` note, `regrown:` stamped) once the
next occurrence has arrived, one regrow however many were missed. Nothing runs
by itself: the person runs `yaks tick` (which calls `regrow-due`, then reports
what is overdue, due soon, awaiting someone or stale), and the TUI also reopens
due yaks while it is open. The yak stays one yak, so each round's shear note and
links accumulate in it. Don't hand-edit `regrown:`. `--wake agent|human` says who a
regrow goes to: `needs:` is set to it, with a request or ask note, so the yak
lands in `yaks inbox` and its description is the instruction (an earlier
round's uncleared one is kept, not stacked). The **yaks-scheduling** skill is
the whole procedure: running a round, creating a recurring yak, and the rules for
a skill that mirrors an outside queue into yaks.

Don't parse ids for hierarchy (old dotted ids like `yak-a1b2.1` are opaque). `config.yaml` sets the default `herd`, `default_type`, `default_priority` and a `verify:` map (tag → command, plus `default`); a `herds:` map overrides those per herd, one level deep; `min_version:` makes an older yaks warn that it should upgrade. A farm on an older schema is refused by every command but `yaks migrate`, and one on a newer schema by every command.
