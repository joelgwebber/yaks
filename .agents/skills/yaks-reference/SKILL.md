---
name: yaks-reference
description: "Use when you need exact yaks syntax the `yaks` skill leaves out: filters and `--where` queries, note metadata, the task-file format with due dates and recurring yaks, and the full link grammar (commits, directories, `yaks url`, attachments and archives, image captions and sizes)."
---

# Yaks reference

The `yaks` skill has the workflow and the rules every session needs. This is the lookup for the rest: load it when you need the exact syntax.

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

## Note metadata in full

A note can carry `key: value` fields, which the TUI shows in its header and `yaks show --json` lists under `meta`. The commands stamp their own (`kind: move`, `ask`, `answer`, `request`, `pickup`, `verify`; `yaks shorn --change` writes `kind: change`, the yak's change line, latest wins, with `section:` only if chosen; `yaks land` writes `kind: landed`); add yours with `--meta key=value` on `yaks update`, which needs a note: `yaks update <id> --note "..." --meta kind=checkpoint --meta branch=<branch> --commit` (`--commit [<rev>]` writes `commit:` as the full sha of HEAD or `<rev>` in the code checkout; it refuses a rev that does not resolve or a commit the remote lacks, naming the push, and only warns when there is no remote; put it after the id, not before). Reserved keys: `kind`, `for`, `commit`, `branch`, `remote`, `thread`. In the file a note is a `#### <timestamp>` heading and an italic `*actor · key: value*` line under it (a farm below schema 9 still has `---` / `▸ <ts> [actor]` and `key: value` lines closed by `---`); never write that by hand. A dok and a release dok have the same note log (`yaks update <dok path> --note "..."`, listed under `notes` by `show <path> --json`, `--description` keeps it, links `/doks/x.md#<slug>` resolve); a session note and a source do not.


## Links in full

The `yaks` skill's "Links" has the table of forms to write and the lint that checks them. The details:

- Yak links: `yaks refs <id> [--incoming]` lists the references in either form (`--incoming` includes the doks and session notes that link it). A yak link is stored as `/<herd>/yaks/<s1>/<id>.md` (`<s1>`: the id's first two digits). Never fix links by hand after a move: the move rewrote them, frontmatter included.
- Note anchors: the note's timestamp (`-1`, `-2` for later notes of the same second); stored as the heading's slug (`#2026-11-04t221303z`), and either form resolves.
- Code links: the editor shorthand `code:src/foo.rs:12-40` reads like `#L12-L40`; a range opens narrowed in the TUI and `peek` prints just it. The older `../src/foo.rs` and `../blob/<sha>/src/foo.rs` still work.
- Pins: `@<sha>` pins a dok or code link. On a farm with a GitHub, GitLab or Gitea remote (not a private one) yaks stores a pinned link as the host's URL at that commit (`blob/<sha>/...`, `raw/<sha>/...` for an image) and reads it back as the pin.
- Farm paths: a `/sources/YYYY/MM/<id>` link is that source's file; `sources/` and `sessions/` sit beside `doks/`, so `/doks/sources/...` is wrong.
- A code commit: `commit:<sha>`, or paste the host's commit URL (`https://github.com/o/r/commit/<sha>`), which yaks reads as the same commit; a pinned host file URL reads as a pinned `code:` link. `yaks peek commit:<sha>` shows the commit. A bare hash in prose is not a link.
- Another farm (a neighbour listed under `neighbors:` in `config.yaml`, each a `url`): `[x](potemkin-30c8)` for a yak of its herd, `potemkin:/doks/x.md`, `potemkin:code:src/a.rs@<sha>:12`, `potemkin:commit:<sha>`; stored as its host URL with your text kept, and read back by shape. `yaks url` takes the short forms; `peek` reads it from the neighbour's checkout when that repo is on this machine (else it names it, with the URL and why). Relations stay farm-local. Add a neighbour with a `neighbors:` entry in `config.yaml`: `neighbors: {potemkin: {url: https://github.com/fullstorydev/potemkin}}` (optional `herds:`, default the name; `branch:`, default `yaks`); `yaks doctor` checks it.
- A code directory: `code:docs/` (a trailing `/`, pinned `code:docs/@<sha>`); `yaks peek` lists it, `yaks url` gives its `tree/` page.
- A directory: end the path in `/`: a dok's sibling directory (`[sketches](/doks/topics/x/)`), an attached directory (`<id>/proj/`), all of a yak's attachments (`<id>/`). The TUI opens it as a tree; `yaks peek` lists it.
- `yaks url <link|id|path> [--pin]` prints the GitHub, GitLab or Gitea/Forgejo URL of a yak, dok, attachment or `code:` file or directory (for a PR, a message, a reader without yaks): the branch, or with `--pin` the commit. Stderr says when the remote does not have it yet. A custom git domain needs `git config yaks.host github|gitlab|gitea`.
- Attachments: `yaks attach` writes the link (`[name](<id>/<file>)`, `![name](...)` for an image). Attach images and long output rather than pasting them. A dok or session note has attachments too, in the directory named after it beside it (`doks/x.md` + `doks/x/`, as a yak has `<id>.md` + `<id>/`): `yaks attach doks/x.md shot.png` stores it there and links `x/shot.png`, and `yaks mv` moves the directory with the dok. `yaks attachment list|rename|promote <id-or-path> ...` works on any of them (a source has none). Attach what the farm made itself (a screenshot, a diagram); outside material is a source (`yaks source add`). Attach a directory rather than an archive: `yaks attach <id> proj/` keeps its layout under `<id>/proj/` and links it once (same skips and limits as a directory source: 200 files, 5 MiB; a symlink is never followed, and what was skipped is printed); prefer a directory to a `.tgz` or `.zip`, whose files are not greppable in the farm, though an archive you do have is readable in place: link through it (`[main](<id>/code.zip/src/main.rs#L12)`, `<id>/code.zip/` for its top; `.zip`, `.tar`, `.tar.gz`, `.tgz`; `yaks peek` and `doctor` read it, a host does not follow it) and the TUI browses it read-only. Any other archive kind is never opened (it would unpack into the farm). In the TUI a link to a directory (`[proj/](<id>/proj/)`), or the `Attachments:` row of a yak or dok, opens it as a browsable tree.
- A markdown document you attach that embeds images (an evidence write-up with screenshots): attach it and its images together with `--no-link` (`yaks attach <id> doc.md a.png b.png --no-link`), then link only the document in a note (`[evidence](<id>/doc.md)`). Inside an attachment, a bare file name (`![a](a.png)`) is a sibling attachment of the same yak, so keep the document's own links bare and don't put each image on the yak.
- Caption an image with the markdown title, `![alt](<id>/shot.png "What it shows")`, or `yaks attach <id> shot.png --caption "What it shows"`: the TUI shows it under the picture (and under the link row when it is not drawn). Use it instead of a `Context: ![..](..)` lead-in; keep alt short. Keep images local (attach them): a remote image is never drawn and can break later.
- Size an image with a trailing alt-text token: `![shot =50%](<id>/shot.png)`, `=300x200` or `=x120` (px, or `%` of width).
- **A yak from your conversation with the human:** when your harness renders links to local files (Zed, Delta, most IDE chats), link the yak's file by its absolute path, as printed by `yaks path yak-0af1` (`[yak-0af1](/home/me/.local/share/yaks/farms/.../yak-0af1.md)`), so they can open it in one click. A yak's file never moves, so the link stays good. (Hard rule 3 still keeps ids out of PRs and trackers.)
