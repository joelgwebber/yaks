# TUI guide

`yaks tui` opens an interactive terminal UI over the same farm the CLI operates
on. Every mutation writes the same farm files, so the TUI and CLI are
interchangeable.

## Layout

- **List pane** — the yaks in the active *view*, as a tree or flat list.
  Views are tabs across the top (`Tab`/`[`/`]` to switch). Built-in views
  include the default tree, **All** (every yak, dead ones too, every dok,
  source and session note, newest change first; no row cap; it replaced
  Recent, and a saved view list that named Recent keeps its place as All),
  **Inbox** (yaks with a `needs` value, grouped: awaiting a human, then answered or
  requested and awaiting an agent), **Due** (every open yak with a `due:`, soonest first, so
  the overdue ones lead, with the shorn recurring yaks that will regrow mixed in
  by date, dimmed, each saying `regrows 2026-12-08`; unpinned, from the view
  picker, `` ` ``) and
  **Pinned** (what you pinned with `*`: yaks, then doks, then other files, directories and commits, see [Pinned](#pinned)); you can save the current filter as a named view. The
  **Doks** tab is a tree of the farm's doks, sources and session notes by
  directory (see [Doks tab](#doks-tab)), and the **Sheds** tab groups the yaks
  by the workers (actors) who touched them, each worker's yaks a tree (see
  [Sheds tab](#sheds-tab)).

  Each view is a scope (which documents), an arrangement (flat, a tree, or
  grouped under header rows) and a sort, independently. The status views are
  trees: shaving, then hairy, then shorn, then by priority (p1 first) and
  created; **Shorn** puts the newest change first. In a tree a family is placed
  by its best member, so under "newest first" the family with the latest change
  leads, and siblings follow the same order. Ties always fall back to the id
  (or a document's path); a file with no time yet (uncommitted, not indexed)
  counts as the newest. A saved view keeps its scope, arrangement and sort; `yaks view save` ([CLI](cli.md#named-views)) writes the same file, so a view saved there is a tab here (`--pin`) or in the picker.
- **Detail pane** — the selected yak, or the document open in it. Every
  subject shares one shell: a header row its kind supplies, fixed at the top
  (a yak's status, id, type, priority and title; a document's path and kind;
  a directory's, a commit's, an image's or a shed's name), then the body
  scrolling under it. A dok's frontmatter and a yak's unmodeled fields are
  drawn by the same field rows. In a document's field rows the link-typed
  fields (`sources:`, `part_of:`, `superseded_by:`, and a schema's `link`
  fields) draw one row per entry as the **title** of what it names, a link
  `Tab` reaches and `Enter` follows (the stored path shows in the status line
  and the peek pane, and stays what the file holds); an entry that names
  nothing keeps its raw text, red and crossed out, and is not a link. For a yak: fields, parent/deps/children, source and
  pull requests (`PRs:`, one row per URL; set with `yaks update --pr`), the
  yak's code (`Code:`, see [Commits](#commits)), a `Needs:` line when blocked, and the body + timestamped notes. Task-id
  references and URLs in the body, the `Source:` URL and the `PRs:` URLs are
  followable links. It (and every
  right-side overlay) takes ~⅔ of the width, clamped to 48–120 columns; the
  list gets the rest. When that would leave the list under 48 columns (a
  terminal narrower than ~140), the
  pane covers the whole main area and its divider is tipped with `◂` — the
  list is behind it; `h`/`Esc` returns to it.
- **Narrow panes.** A list narrower than 72 columns (a pane beside something else, or the list of
  a split terminal under about 190 columns) gives its width to the title: a yak's row drops the type
  (`p2 🪒 title`) and the key column is capped to a fifth of the width (a third, for a list of
  documents, whose file names are what name them) and goes below 46 columns, with a tree's indent
  moving onto the title. The tab row shrinks the tabs farthest from the active one to their icon
  until the row fits, so every tab stays one key or click away and the active one keeps its name
  and count. Wide lists are as before. (`yaks tui --view <name>` and `--open <link>` start where a
  narrow pane wants to be.)

  ![yaks TUI at 50 columns](assets/tui-narrow.svg)

- **Filter drawer** (`f`) — toggle status / type / priority chips, a tag and
  search box, a parent scope, and `ready` / `tangled` / `inbox` predicates. On a
  multi-herd farm it also grows a `herd` chip row to scope the list to one or
  more herds. The drawer composes into any view.
- **Farm chip** — on the tab row's right edge, what the farm has that git does
  not, and where the farm branch stands against its upstream (the one
  `yaks status` prints, read from local git: it never fetches, and nothing is
  ever committed unless you press `W`; it is synced by `U` or by the interval
  sync below). In this order: `⏰ 2 overdue` (red: open yaks past their `due:`,
  counted over the whole farm so it reads the same on every tab; open the
  **Due** view to see them), then the dim git segments:
  `● 3 uncommitted` (yaks and other farm files git lacks), `not published`
  (the farm branch has no upstream), `↑2` (commits to push), and `↓1` (commits
  to pull: the one warning colour). Nothing is shown when the farm is clean and
  up to date and nothing is overdue. When the full text does not fit beside the
  tabs it shortens to `⏰2`, `●3` and `unpub`, and is hidden if even that does
  not fit. It is re-read whenever the farm is (re)loaded: at
  startup, after every TUI change, and when files in the farm change (the TUI
  commits each of its writes in the background, about a second after the write,
  so after a change the chip is read once that commit has landed, and `q` waits
  for the last one rather than cutting it off); it
  does not notice a commit or push made elsewhere until then (the interval sync
  below is what brings it up to date). The family label
  and notifications sit just left of it. A notification lasts until the next key
  or mouse event; a search kept with `Enter` shows no notification (its chip is
  its own indicator), only clearing it does (`search cleared`).
- **Query chip** — while a `/` search is kept, the tab row shows it beside the
  tabs, in cyan and apart from the facets' `filter:` chip:
  `/"widget" · 14 in All`, where 14 is what the All view holds that matches
  (`/"widget" · narrowed · 14 in All` while `z` narrows the list to them).
  Clicking the `14 in All` widens the search, as `s` does ([Search &
  filter](#keys), below).
- **Filter chip** — while the drawer's facets differ from the view's own,
  the tab row shows them in yellow, `filter: tui · p1|p2 · under yaks-cdcb`:
  every facet in force (search, type, priority, tags, ready, tangled, inbox,
  parent, herd, path, `--where` predicates, source, due, run-on), so it never
  reads `(all)` while rows are filtered.
- **Recurring yaks** — on load and on each sync tick (`sync_interval`, also
  when there is no remote to sync) the TUI runs `yaks regrow-due`: a shorn yak
  with `every:` whose next occurrence has arrived is hairy again, with a
  `regrew …` notice (`(awaiting agent)` or `(awaiting human)` for a yak with
  `wake:`, which then also shows in the Inbox), and the list reloads. `YAKS_NO_AUTOSYNC` stops the ticks;
  the load-time pass still runs.
- **Interval sync** — every `sync_interval` (`config.yaml`; seconds or
  `30s` / `5m` / `2h`; default `5m`; `0` or `off` turns it off) the TUI runs the
  same sync as `U` on a background thread, so the UI never waits for the
  network, then reloads, and upstream changes appear with no key pressed. A
  tick is skipped when the farm has no remote, a sync is still running, an
  overlay or editor is open, or a `W`/`U` is queued (it is tried again one
  interval later). A private farm only pulls, never pushes. A failure shows once
  as `auto-sync failed: …` in the notification area, not on every tick; a
  success is silent. Neither it nor `U` can ask you for anything: their `git`
  runs with no terminal, so a credential it lacks (no helper, no key in the
  agent, an unknown host) is that error (`could not read Username …`) and not a
  prompt drawn over the frame. Run `yaks sync` in a shell to answer one. `YAKS_NO_AUTOSYNC=1` turns it off for a run (tests,
  headless). A value that does not parse keeps the default. It is farm-wide,
  not per herd, and only the TUI does it: the CLI still syncs only when asked.
  If a sync (interval or `U`) pulls a farm on a newer schema (another machine
  ran `yaks migrate`), the notification says `read-only: …` with the upgrade
  command, and every edit is refused until yaks is upgraded and the TUI
  restarted. A farm `min_version:` newer than this yaks shows as a
  notification at startup.
- **Status bar** — the active farm, view, and cursor context.

## Signals

- A **`⏳` badge** on a row marks a yak awaiting a human (`needs: human`); the
  detail `Needs:` line renders in a warning accent. A **`✅` badge** marks a
  yak awaiting an agent (`needs: agent`), answered or requested: it blocks
  nothing, so the detail `Needs:` line is plain (`agent (answered, awaiting
  pickup)` or `agent (requested, …)`) and the row is never shown as awaiting a human.
- A hairy or shaving yak with a `due:` shows the date at the right of its row,
  dim, and **red once it is overdue**; the detail view shows `Due:` (in the
  warning accent when overdue), `Every:`, `Wakes:` and `Regrown:` rows. A shorn yak is
  never overdue. In the **Due** view a shorn yak with `every:` is listed too, at
  the date `regrow-due` will reopen it (`regrows 2026-12-08` where the date
  goes): dimmed like a tree's context rows, so the tab's count stays the open
  dated yaks. A shorn yak without `every:` is not due. See [Due dates and
  recurring yaks](cli.md#due-dates-and-recurring-yaks).
- The dependency-blocked marker (`*`) and the multi-select marker (`●`) are
  distinct axes and can co-occur.
- The tab row's right edge shows the active **family scope** for tree views
  (`family: remaining`; a leading `~` means it is the view's own default).
  Cycle it with `F`: lone → remaining → all → lone, where the default is
  shown and stored as `~remaining` (no override), not as a state of its
  own. Every tree takes it: the status views (default remaining), the Sheds
  (default lone) and the Doks, where nothing is ever finished, so `F` offers
  lone and all only (default all).
- In a **multi-herd farm** (one farm holding several id prefixes / herds),
  each row's id prefix is tinted by herd so herds are easy to scan, the create
  form's header shows which herd a new yak will join, and the detail pane gains a
  `Herd` field (between `Type` and `Priority`) that `H` moves the yak between.
  On a single-herd farm none of this chrome appears.

## Keys

**Movement** — `j`/`k` or `↓`/`↑` move; `d`/`u` (or `Ctrl-D`/`Ctrl-U`)
half-page; `PgDn`/`PgUp` full-page; `g`/`G` (or `Home`/`End`) top/bottom. The
Doks tab's rows move the same way (they are rows of the same list, a tree by
directory). `h` and `l`
(and `←`/`→`) never move between the list and the pane: in the list they walk
the tree, in the pane they only scroll a wide block. **`Enter` goes in and
`Esc` comes out.**

### Key families and rules

One setting picks the keys for the whole TUI, the list and panes as well as the
editors: the **key family**, `vim` (the default) or `standard`. It is personal,
so it lives in the per-user config (see [Customising keys](#customising-keys)),
not the farm's:

```yaml
keys: standard
```

| | `vim` | `standard` |
|---|---|---|
| move | `j` `k` `h` `l`, `d` `u`, `g` `G`, `Ctrl-N` `Ctrl-P` (blocks) and the keys below | arrows, `PgUp`/`PgDn`, `Home`/`End`, `Ctrl-D`/`Ctrl-U`; `h` `j` `k` `l` `d` `u` `g` `G` and `Ctrl-N`/`Ctrl-P` are off |
| find | `/`, `n`/`N`, `z` (narrow), `s` (widen) | `/` or `Ctrl-F`, `n`/`N`, `z`, `s` |
| editors | edtui's vim mode (`Esc` for Normal, `:w`) | edtui's emacs-style keys |

Both families: `F3` / `Shift-F3` next / previous match; `Ctrl-↓` / `Ctrl-↑` next /
previous content block (beside `Ctrl-N` / `Ctrl-P` in vim); `Ctrl-D`/`Ctrl-U`
half-page; `{` / `}` previous / next view; `F1` the keys of whatever is
focused; the arrows, `Enter`, `Esc`, `Tab`, and every Shift key. Only the
user's `keys` family counts, else vim: a farm's `config.yaml` has no say, and
the old `vim_mode:` line (an alias for `keys: standard` until yaks-1b7b) is read
in neither file. The tables below list the vim keys, with the keys both
families share beside them.

The pickers, the filter drawer and the form's chip rows follow the family too
(`j`/`k`/`h`/`l` on a chip row are vim's).

The rules every key follows (and the tests that keep them):

1. **Case is a tier.** Lowercase looks and moves (navigate, open, find, copy);
   `Shift` changes an existing yak (state, fields, structure, comments, a dok);
   `Ctrl` is the app and the farm, and the editors' own keys. Creating (`c`/`C`),
   answering (`a`), marking (`m`, `*`) add or mark rather than change, and `r`
   renames an attachment behind its own prompt: those stay lowercase. A test
   over the key table fails if any other command that writes sits on a lowercase key.
2. **Two families, chosen once.** A command has a key in each: a test fails if a
   command loses its key in `standard` mode.
3. **Enter goes in, `Esc` comes out.** `Esc` peels one layer (selection, then
   the search, then the pane).
4. **Discoverable by construction.** Every key is in the table, so in `?`, the
   bottom hint and these docs.

**The `?` popup** — `?` (or `F1`) lists the keys of what has the focus, in
groups: *Move*, *Open and follow*, *Find*, *Change the yak*, *View and filter*,
*Farm*, *App*. Press a key it lists and that command runs and the popup closes
(`Esc` only closes it); `?` again opens the full reference; any other key
closes it. `F1` works in every editor, form, picker query, the drawer and the
find boxes too, where it lists **that editor's keys for the active family**
(edtui owns them, so the popup is a hand-written table): a key it lists closes
the popup and goes on to the editor, and `F1` again just closes it. In a vim
editor's Normal mode `?` does the same (in Insert, and in standard mode, it is
a character).

**List pane**

| Key | Action |
|---|---|
| `Tab` / `S-Tab`, `[` / `]`, `}` / `{` | Next / previous view (`}` / `{` work in the detail pane and the viewers too, and follow what the pane shows: they go to the next / previous view that lists that yak, shed or dok, with the cursor on it and the pane unchanged. A view without it is skipped and drawn dim in the tab strip while the pane is open; if no other view lists it, a notification says so and nothing moves. It is one history jump) |
| `Enter` | Show detail pane |
| `h` / `←` | Collapse the row if it is an expanded parent (a yak, a shed, a directory), else go to its parent row (nothing on a root or in a flat view) |
| `l` / `→` | Expand the row if it is a collapsed parent, else go to its first child (nothing on a leaf or in a flat view) |
| `n` / `N` | Next / previous row matching the search (`/`); with none set, the last in-pane search becomes it |
| `z` | Narrow the list to the search's matches, and back to every row with them highlighted (All starts narrowed); the chip reads `· narrowed` |
| `s` | **Widen** the search to everything: jump to All with the query kept and the rows arranged as a tree, so each match shows the chain of its parents (dimmed) with the doks and sources it matched among the yaks. It is one history jump (`o` goes back) and works in the detail pane too (the pane stays on its yak). With no query it opens `/` first and widens on `Enter`. The tree is for this location only: `Tab` to All shows it flat, as saved. Its family scope starts at `lone`; `F` widens it |
| `F` | Cycle **family scope** — how much of each tree shows: lone → remaining → all (the status views default to remaining, `~remaining`; the Sheds to lone; the Doks offer lone and all) |
| `Space` | Collapse / expand subtree |
| `m` | Mark / unmark row (multi-select) |
| `S` (with marks) | Bulk state transition over the marked set (shearing asks for one optional comment for the set, a plain note on each) |
| `` ` `` / `V` | View picker / save filter as a view |
| `*` | Pin / unpin what the pane shows (any file, image, directory or commit), else the yak or the document row under the cursor, else a Pinned place row (see [Pinned](#pinned)); a pinned subject shows 📌 at the right end of its pane header and its list row |
| `W` | Commit the farm (`yaks commit`; also in the detail pane). The result is the notification: `committed <sha> <message>`, `nothing to commit`, or the error |
| `U` | Sync the farm (`yaks sync`: commit, pull, push; also in the detail pane). Shows `syncing…` while it runs (it touches the network, so the TUI waits; the interval sync does the same in the background), then the sync report's last line, or the error (a login git would ask for is an error here, never a prompt: run `yaks sync` in a shell) |

**Detail pane** — `Esc` back to the list (it peels a selection, then the search, first; in the
[single-yak view](#opening-on-one-thing) it leaves, and `e` brings the list back);
`h`/`←` and `l`/`→` scroll the code block or table under the cursor left / right
(nothing elsewhere, and never out of the pane); `j`/`k` scroll; `Tab`/`]` and `S-Tab`/`[`
cycle links, every link a stop (several on one row each get one, the targeted one
highlighted; a link in a code block or table wider than the pane scrolls that
block sideways just far enough to show it), `Enter` follows the targeted link, `p` shows / hides the [peek
pane](#following-links-and-peek) under the lines; `/` and `n`/`N` put the line
cursor on the match and scroll only as far as it takes to show it with three
rows of context (a third of the page on a short one), nothing if it is in view
already; `B` find references (also in the list pane, on a Doks row and in the text viewer): a picker
over what points *at* the subject, each row tagged with how. On a yak: the yaks that point at
it — its children, the yaks that depend on it, those whose title, description or a note
mentions its id (`[child]`, `[depends]`, `[title]`, `[body:L3]`, `[note:<ts> [actor]]`) — and
the doks and session notes that link it (`[L16]`, or `[note:<ts>]` when the link names one
of its notes). On a dok, a source or a session note (a Doks row, or the viewer showing it):
the yaks and documents that link it, tagged with the line (`[L16]`). Type to filter, `Enter`
goes to one like `#` does: a yak in its pane, a document in the viewer (it is `yaks refs <id
or path> --incoming`); `i`/`o` history forward/back (see *History* below; `o`/`i` work in every
pane and in the list); `J`/`K` next/prev task; `}`/`{` next/prev view that lists what the pane shows;
`Ctrl-N`/`Ctrl-P` (or `Ctrl-↓`/`Ctrl-↑`) next/prev content block (next scrolls the whole block into view, or puts its header at the top if it is taller than the pane; prev goes to the header of the block the cursor is in, or of the one before when already on it); `v` + `Shift-↑↓` visual-select lines, `y` copy;
`/` (`Ctrl-F` in standard), `n`/`N` (`F3`/`Shift-F3`) find (see *The search register* below: `/` sets the one
search register, `Enter` keeps the cursor on the current match, `Esc` restores
the register and the scroll and cursor from before; `n`/`N` step from the
cursor, not from the last match (the first match below it, the last above it;
from the current match while the cursor is still on it), and typing in `/`
starts at the cursor too, like vim's `incsearch`; the status bar shows
`match 2/5 "text"` while it is set).

**Edit**

| Key | Action |
|---|---|
| `c` / `C` | New root / child yak |
| `E` | Edit what the cursor is on: a body row (the description or a comment) turns that block into an editor **in place**; a header row (`Title:`, `Type:`, `Priority:`, `Tags:`, `Source:`, `Herd:`) opens the form on that field (`Status:` opens the state picker) |
| `P` / `Y` / `T` / `S` | Priority / type / tags / state. State moves keep families consistent like the CLI's ([Families stay consistent](cli.md#families-stay-consistent)): shaving also shaves hairy ancestors, and a move that would leave open work under a shorn or dead yak is refused |
| `S` → `n` | Shear: a one-line prompt for the yak's **change line**, pre-filled with its title for you to edit (the cursor is after it). `Enter` shears and writes the text as a `kind: change` note, like `yaks shorn --change` (the section comes from the yak's type; see [`shorn`](cli.md#the-change-line)); the title is never saved unless you press `Enter` on it. An empty line shears with no note; `Ctrl-C` (or `Esc` in emacs mode, a double-`Esc` in vim) cancels and leaves the yak as it was. With marks, a line cannot describe a set, so the prompt starts empty and asks for an optional comment, recorded as a plain note on every yak that moves. |
| `D` / `R` | Add dependency / reparent |
| `H` | Move to another herd (multi-herd farms) |
| `M` | Add a comment (note): an empty editor under a `▸ you · now` header after the last comment, in place |
| `a` | Hand the yak to an agent (`needs: agent`): on a yak awaiting a human, answer; otherwise request agent work (like `yaks request`; on a yak already awaiting an agent the request is appended). Opens the same multi-line editor as `M`, headed `Answer <id>` / `Request <id>`; `Ctrl-S` answers or requests with the text as the note (an empty one does so with no note), cancel changes nothing |
| `Z` | Snooze: a one-line prompt for the new `due:` (`+1d`, `+1w`, a date; Enter alone is `+1d`) that moves it and leaves a `kind: snooze` note, like `yaks snooze`. With rows marked (`m`) it snoozes them all (a shorn or dead one is skipped and counted); a date that does not read keeps the prompt with what you typed |
| `Q` | Ask a question (`needs: human`, out of `next` until answered; on a yak awaiting an agent it flips back to a human). The same editor, headed `Ask <id>` |
| `A` / `O` | Attach artifact / take a link out. An empty path pastes the clipboard PNG, then prompts for its name (empty keeps `paste-<timestamp>.png`). Opening (`Enter` on the link; `O` is the [take-out menu](#code-files-and-taking-things-out)) finds the file in this farm. A text attachment (UTF-8, up to 1 MiB, not an image) opens **in the pane**: a `.md`/`.markdown` file rendered as a yak body is, anything else verbatim and wrapped. It navigates like the detail pane, by the same code: `j`/`k`, `d`/`u`, `g`/`G` move a line cursor, `Tab`/`[`/`]` cycle links and `Enter` follows one (the status bar shows a URL's destination; a footnote or `#section` jumps within the file and `o`/`i` go back/forward; a yak id opens that yak in the detail pane; a farm dok or source opens in the viewer at its anchor, `o` coming back (see [Following links](#following-links-and-peek)); an attachment, URL or source file opens as from the detail pane; a pane under the dok peeks the link under the cursor, `p` hides it), `/` finds (the same search register as the yak detail) with `n`/`N` cycling and wrapping, `v`/Shift-↑↓ select and `y`/`Enter` copy (a `.md` file copies its source markdown; `y` with nothing selected copies the file's `<id>/<file>`), `h`/`l` scroll a code block or table sideways (they never close it), `Esc` clears a selection, then the search, then closes. `E` edits it in place (the multi-line editor: `Ctrl-S` writes the file back under the farm lock and returns to the viewer, re-rendered; cancel returns unchanged, asking first if you typed anything; a file changed on disk meanwhile is not overwritten until a second `Ctrl-S`), `O` takes it out ([below](#code-files-and-taking-things-out)). An image (png, jpg, gif, webp up to 32 MiB; svg up to 4 MiB) opens **in the pane** too: drawn with the terminal's own graphics protocol (kitty, sixel, iTerm2) when it speaks one, else as half-block cells; shrunk to fit at first, never enlarged, then zoomed and panned by key (see *Zooming and panning an image* below); `O` takes it out, `Esc` closes. An svg is rasterized first (see *Svg attachments* below); a corrupt or undecodable image and binary files open with the OS opener |
| `r` | (detail) Rename the attachment whose link (📎 or 🖼) the cursor is on (`Tab` to it); the file moves and every link is rewritten. The extension is kept if you omit it |
| `X` | Slaughter (delete, with confirm); on a yak with hairy or shaving descendants the confirm offers to take them too, naming how many go (shorn ones stay shorn) |
| `:w` / `:q` / `:wq` | Save / cancel / save+close (editor Normal mode) |
| `Enter` | (editor Insert mode, multi-line editors) Continue a markdown list or quote: `- `, `* `, `+ `, `1. ` / `1) ` (renumbered), `- [ ] ` (a `- [x] ` item continues as `- [ ] `) and `> ` start the next line with the same indent and marker; in the middle of a line the second half gets the marker; on an item with an empty body it removes the marker instead, ending the list. It is edtui's line break, so undo is unchanged. Single-line fields are unaffected |

**Editing in place** — `E` on a body row, or `M`, edits one content block
without leaving the detail pane. The block's rendered rows are replaced by an
editor showing its raw markdown, under its own header (accented, with an
`editing · Ctrl-S save · Ctrl-C cancel` hint) and beside a bar down the left;
everything above and below stays rendered and scrolls as usual. The editor's
cursor starts on the source line behind the row the line cursor was on. It is as
tall as the block's source lines plus one spare row, grows as you type, and is
capped so about four rows of context stay on screen (the editor scrolls inside
beyond that); the pane scrolls only as far as needed to show all of it. Every
key goes to the editor (vim or emacs-style, per the key family; `Tab` completes a yak
reference or a dok link (see below), `:w` / `:q` work in vim Normal mode; `F1` lists the editor's keys). `Ctrl-S` saves just that block
(the other blocks are rewritten in their canonical form, so they keep their
text), `Ctrl-C` or a rapid `Esc Esc` cancels (asking first when you changed
something), and an empty new comment is not saved. After a save the block
re-renders in place and the line cursor stays on the same source line (on the
new comment's header after `M`). A save never drops what another process wrote
while the editor was open: notes or moves appended meanwhile are kept below
your edit, and if the yak changed any other way nothing is saved, the pane
reloads, and the editor reopens with your text (`changed on disk; not saved:
review and Ctrl-S again`).

**Drafts** — what you type into the create form (`c`/`C`), the edit form (`E`)
or a new comment (`M`) is not lost when you dismiss it. Dismissing one that has
changes (`Ctrl-C`, a rapid `Esc Esc`, or `:q`) asks `Unsaved changes: k keep
draft (Enter) · d discard · Esc back to editing`:

- `k` (or `Enter`, the default) saves a **draft**, closes the form and says
  `draft saved`.
- `d` discards the changes, deletes any draft of that form and closes it.
- `Esc` returns to the editor with everything as you left it.
- `:q!` discards with no prompt, and deletes the draft.

The other editors that ask before they close (an in-place block edit, an
attachment edit, ask/answer/request) have no draft, so they keep the plain
`Discard changes? (y/N)`. If the TUI exits with a changed form or comment still open (it
failed), the draft is saved too.

A draft is one JSON file per form and yak, under the farm's per-user config
dir next to `views.json` (`$XDG_CONFIG_HOME/yaks/<farm>/drafts/`, by default
`~/.config/yaks/...`), never in the farm: it is yours, not the farm's. The
keys are `edit:<id>`, `comment:<id>` and `create:<parent id or root>`, so a
create under yak X offers X's draft, and a create at the root the root's. A
newer draft replaces the older one.

Opening the same form again **restores** the draft without asking: the fields
come back as typed, the header shows `draft (saved 2h ago) · Ctrl-R original`
(a comment's header says `draft · saved 2h ago`) and the status line says
`restored draft — Ctrl-R for original`. `Ctrl-R` throws the draft away and
reopens the form from the yak as it is now. If the yak changed since the draft
began (its file's text changed), the badge turns yellow, `draft (…, yak changed
since)`: the draft's text is still restored, and saving it overwrites those
changes, so look before you press `Ctrl-S`.

A draft is deleted when its form is saved (a save that is refused, say a
description that changed on disk, leaves what you typed as a draft), when you
discard, and when you press `Ctrl-R`. At startup the TUI also deletes drafts
older than 30 days and those of a yak that is gone or dead. Drafts are written
when you dismiss or quit, not as you type, so a killed terminal still loses the
text typed since the form opened.

A comment's [metadata](cli.md#note-metadata) shows in its header after `actor · when`, `kind` first and the other keys as `key value` (`▸ tex-1 · 2h ago · checkpoint · commit 47076b0`); its `key: value` lines are not part of the editable text, and saving the comment keeps them.

`a` opens this editor too, as a new note headed `Ask <id> · you · now` or
`Answer <id> · you · now`, with a `Ctrl-S ask (needs: human)` or `Ctrl-S answer
(needs: agent)` hint: saving sets `needs` (via the same path as `yaks ask` /
`yaks answer`) and records the text as the note, rather than appending a plain
comment.

![E on a comment row: that comment becomes an editor in the detail pane](assets/tui-edit-inplace.svg)

![M: an empty editor under a provisional header after the last comment](assets/tui-edit-inplace-new.svg)

**Image attachments** — `Enter` on an image link opens it in the pane
instead of the OS viewer. At startup the TUI asks the terminal which graphics
protocol it speaks (kitty, sixel or iTerm2, via `ratatui-image`) and its cell
size; a terminal that does not answer gets half-block cells, which is also what
headless frames and the SVG docshots show.

![Enter on an image attachment: shown in the pane](assets/tui-image-viewer.svg)

**Zooming and panning an image** — the picture starts shrunk to fit the pane
(`fit`; never enlarged). `+` (or `=`) zooms in and `-` out through a ladder of
factors (5% … 3200%), from whatever size is on screen, about the middle of the
window; `0` is actual size (`100%`: one image pixel per pixel of the terminal's
cell grid, which for half-block cells is one column by half a row); `w` fits the
width (enlarging a narrow image; a taller one then pans down); `f` fits the pane
again. Once the picture is larger than the pane, `h`/`j`/`k`/`l` and the arrows
pan it a quarter of the pane at a time, stopping at its edges (they do nothing
while it fits). `h` and `←` pan; they do not close the viewer, `Esc` does. The
bottom line names the zoom (`zoom fit`, `zoom fit width`, `zoom 200%`) and the
keys, with the pan keys listed only when there is something to pan. The window
is cropped and scaled from the decoded pixels on each change, so the graphics
protocols (kitty, sixel, iTerm2) and half-block cells zoom the same way.

**Image size** — an author sizes a markdown image with a trailing token in its
alt text: `![shot =50%](p.png)`, `![shot =300x200](p.png)`, `![shot =x120](p.png)`
(`![=50%](p.png)` for no alt). It is the one form that stays valid CommonMark
and reads as plain alt text on GitHub. The token is the alt's *last* word: `=`
then `W`, `xH` or `WxH`; `W` is digits with an optional `%` (of the pane's
content width) or `px`, `H` is digits with an optional `px` (no `%`); bare
digits are pixels; zero or anything else is not a size and stays in the alt.
The token never displays: `🖼 shot` shows without it. Pixels become cells with
the terminal's cell size, so the same image can take different cell counts per
terminal. Sizing rule (`imagesize::cells`): with **no size** an image is shown
at its natural size, shrunk to the pane width and a row cap, never enlarged (as
GitHub does); with a **width** (or a **height**) it takes that size, clamped to
the pane width, the other side following the aspect ratio, and no row cap; with
**both** it fits inside the `WxH` box, aspect kept. The viewer above still
fits the whole pane; the size applies to the inline image below.

**Inline images** — an image in a body (`![shot](<id>/shot.png)` in a
description, a comment, a dok or any markdown file the viewer shows) is drawn in
the pane, under the text it is written in, which keeps its `🖼 shot` link row
(followable: `Enter` opens the viewer). That is wherever GitHub draws one except
a table: a **paragraph** (alone or among text), a **list item** and a **quote**,
nested to any depth. The picture, its caption and the rows it reserves start at
the container's gutter, the column its text hangs at (past `• `, `1. `, a
nested list's indent), and a quote's `▎` bar runs down beside them. The text is
not split around the picture: it goes under the last row of the text the image
is in (a wrapped list item's last row; the paragraph's), and a paragraph with
several images draws them one after another, in order. A **table cell** stays
the link row: a grid row cannot hold a picture, and the table scrolls sideways
as a block. The layout reserves the
image's rows from its file header alone, so a yak never waits on its pictures;
the image is decoded when it first scrolls into view and kept (a handful at a
time). With no size an image shows at its natural size, shrunk to the pane width
(less the gutter) and two thirds of the pane's height; an explicit size (see
above) may be taller. An image partly scrolled out of view is **clipped** at the
pane edge on every protocol (kitty and half-block skip rows, sixel drops bands,
iTerm2 draws row slices); one fully out of view is not decoded. The line cursor
treats an image as one row, its link row: one `j` crosses the whole picture, as
in edit mode, and a click on the picture selects that row (a second click opens
the viewer). An svg is drawn like any other image (its size comes from
rasterizing it, once per content, see *Svg attachments*).

What an image names is read as a link is (the one resolver, `locate::Place`), so
whatever a link can name, an image can show: a yak's attachment
(`![x](<id>/shot.png)`, or a bare `shot.png` beside an attachment document), a
farm file (`/sources/YYYY/MM/<id>/shot.png`, or a path relative to the dok), and a farm
file **pinned to a commit** (`/doks/x/shot.png@<sha>`), which is read at that
commit through git (a Git LFS file as its content, not its pointer), so a
pinned image is the picture as it was, however the working copy has changed
since. The decoded picture is kept by file, commit and size, so a pinned and an
unpinned image of one path are two pictures. A **pinned document**
(`/doks/x.md@<sha>`) draws its own images at its commit too, unless an image
pins another. A remote (`http://`) image, which is not kept in the farm and so
can break later, a missing or undecodable file, and an image in a code file
stays the link row. Set `inline_images: false` in `config.yaml` to keep every
image a link row (for a terminal whose image protocol misbehaves).

**Image captions** — an image's markdown **title**, `![shot](<id>/shot.png "The
login page, on mobile")`, is its caption: shown as a dim italic line under the
picture, wrapped to the pane, and in a paragraph of several images under its own.
It is standard markdown (other viewers show it as a tooltip), so the alt text
stays short and keeps its `=50%` size token. A caption shows whether or not the
picture is drawn: when the image is a remote, missing or undecodable one, or
`inline_images` is off, it sits under the `🖼 shot` link row. Like the picture, it
sits in the container's gutter, and an image in a table cell stays the link row,
with no caption. `yaks attach <id> shot.png --caption
"..."` writes it. Prefer it to a lead-in such as `Context: ![..](..)`.

![A captioned image drawn in the pane, and a remote image's caption under its link row](assets/tui-image-caption.svg)

![An image in a paragraph, drawn in the pane at 60% width](assets/tui-image-inline.svg)

![The same image clipped at the bottom edge of the pane](assets/tui-image-inline-clipped.svg)

**Svg attachments** — an `.svg` attachment (up to 4 MiB) is rasterized by
[toque](https://github.com/joelgwebber/toque)'s `png` feature (`resvg`) with
fonts embedded in the binary, never the system's, so a toque frame looks the
same on every machine and shows its text and color emoji even where no
monospace font is installed. The PNG is cached by the svg's content under
`$XDG_CACHE_HOME/yaks/svg/` (default `~/.cache/yaks/svg/`); it is rebuildable, a
read-only cache only costs a re-render (a few ms), and it is never in the farm.
The embedded fonts are DejaVu Sans Mono (regular, bold, oblique, bold oblique)
subset to Latin, punctuation, arrows, math, box drawing, blocks, geometric
shapes, symbols, dingbats and braille, plus about 250 common color emoji; a
character outside them (CJK, flags, Powerline glyphs) draws as a box, so a
missing glyph is visible. `yaks render` writes the same rasterization to a PNG.
A malformed svg opens with the OS opener.

**Pasting** — the TUI enables bracketed paste, so a terminal paste (`Cmd-V` /
`Ctrl-Shift-V`) lands in the focused text field as one literal insert: fast,
never interpreted as vim Normal-mode commands, newlines flattened to spaces in
single-line fields. A paste with no text field focused is ignored.

**Search & filter** — `/` searches every view: the **query** is global, not
part of a view's filter. It stays when you switch tabs (it never puts the `*`
on one), every tab's count is its matches, and it is what a saved view's own
search (the drawer's search row) must also match. A list **highlights** the
matching rows (the title black on yellow, the pane's match colours) and keeps
every other row, so the whole view is still there with the pane open; as you
type, the cursor goes to the next match. **All narrows** instead: it lists only
the matches, since the whole farm would bury them. `z` switches the list
between the two (the chip then reads `/"widget" · narrowed`); each view
switch starts in that view's own mode, and the mode is part of a location, so
`o`/`i` bring it back. It is the
[query](cli.md#queries) `yaks search` and `yaks find` run, as you type: whole
words, case and accents ignored (`cafe` finds `café`), the last word a prefix
(`rend` finds `renderer`, `ender` does not), `"a phrase"` across line breaks,
`-word` to exclude, and `field:` scopes (`tag:tui`, `status:shaving`,
`kind:dok`, `title:crash`, any frontmatter key). It looks at a yak's id, title,
tags, frontmatter and body (notes included); a document's path, title, kind,
tags, frontmatter and body (a source's file holds its provenance and its text);
a shed's name, or one of its yaks (narrowed, a tree keeps the ancestors of a
match, dimmed). In a list, `n`/`N` step to the next / previous matching row;
with the pane open on a yak and no in-pane search, they show each matching yak
in turn, by the same rule that takes an in-pane `n` past a yak's last match to
the next matching row. With no query set, `n`/`N` make the last in-pane search
the query. `Esc` on a list clears the query first; the next `Esc`
reverts the facets to the view. `s` (or a click on the chip's `N in All`)
widens the search: All, narrowed, the query kept, as a tree with each match under its
dimmed parents, one jump that `o` undoes (the saved All view stays flat, so
`Tab` back to All shows it flat). `V` saves the facets (the drawer's search row),
not the query. `#` go to anything (list or detail pane, the viewers and the
directory and commit views: one picker over every yak, dok, source and session
note, every file attached to a yak or a dok (`attach`), every directory of
attachments (`dir`: a yak's, a dok's sibling, the folders inside them) and every
shed (`shed`, by actor name), each row showing its kind — type an id like
`yaks-a1`, a path like `doks/design/` or `yaks-a1/shot.png`, an actor like
`walk-1`, or title words (whole words, the last a prefix; `tag:` and
`status:` scopes work; an id or path prefix ranks first, then title matches;
equal matches go yaks first, then the most recently modified once the index has
answered: an attachment or directory is as recent as its owner, a shed as its
last write), then `Enter` opens the pick like following a
link to it: a yak's detail, a document or attachment in the viewer, a directory
in the directory view, a shed in the Sheds tab with its pane open, the list
staying where it is (a shed switches to the tab), and records the jump so `o`
comes back; the ranking is made once per keystroke); `f` filter drawer; `Esc` clear the query, then
revert the filter to the active view.

**The search register** — `/` in a yak's detail pane or in a dok or attachment
open in the viewer does not touch the list's query (so searching inside a yak
can't filter it out of the list): it edits one **search register**, like vim's
`@/`. Every text subject highlights the register's matches the moment it opens
(the current match green), `n`/`N` step through them, and the status bar shows
`match 2/5 "text"` (`match 0/5` before `n` has landed on one). `J`/`K`, following
a link, `o`/`i` and opening a dok keep the register and reset only which match
is current. In a yak's detail `n` past the last match goes on to the next row
whose yak matches the register (the list query's rule), landing on its first
match, and `N` before the first goes back to the previous such yak's last match;
at the last matching yak it stays and says so. In a viewer `n`/`N` wrap. The
find box opens seeded with the register; `Enter` keeps it, `Esc` restores the
register from before, an empty box clears it, and `Esc` in the pane (after a
selection) clears it too.

**Doks tab** — its rows are documents and their directories, not yaks: the
movement keys above work, and a document row has its own keys (the yak keys do
nothing there):

| Key | Action |
|---|---|
| `Enter` | Open the dok or source in the viewer (it navigates like the detail pane); on a directory row, open the directory view |
| `Space`, `h` / `l` | Collapse / expand a directory row (`h` on a document goes to its directory) |
| `F` | Family scope: lone (a match and its directories) or all (a matching directory's whole subtree, the default) |
| `J` / `K` | (viewer) Open the next / previous document row's dok in place (past the directory rows), as `J`/`K` step yaks |
| `/` | Search every view (a dok's body and a source's text too); `Esc` clears it |
| `E` | Edit the dok in place (also `E` in its viewer): frontmatter and body in one editor, `Ctrl-S` saves |
| `M` | (viewer) Add a note to the dok, when its kind has a note log (a dok, a release dok): an empty editor under a `Note on <path> · <you>` header, `Ctrl-S` appends it as `yaks update <path> --note` does. Elsewhere it says the kind has no log |
| `c` | New dok: type its path, then write its body (`C` does nothing here) |
| `*` | Pin / unpin the dok, source or session note (also `*` in its viewer) |
| `y` | Copy the path, a directory's too (also `y` in its viewer with nothing selected, as a yak's pane copies its id; `v` then `y` copies lines) |
| `Ctrl-R` | Reread the doks now |

**Sheds tab** — the list's keys; a yak row takes every yak key, a shed row
these:

| Key | Action |
|---|---|
| `j` / `k`, `g` / `G`, `d` / `u` | Move over the rows (a shed, then its yaks) |
| `Enter` | Show the shed: where its code is, and how many yaks it is shaving, asking and wrote recently (on a yak row: the yak, as anywhere) |
| `l` / `→` | Expand the shed's yaks, else go to the first |
| `Space` | Collapse / expand the shed's yaks (an idle shed starts collapsed) |
| `/` | Search every view (a shed by name or by a yak of it); `Esc` clears it |
| `y` | Copy the shed's name (also in its pane) |
| `h` / `←` | Collapse the shed's yaks (on a yak row: go to its shed) |
| `Ctrl-R` | Rescan now (also in the shed's pane) |
| `J` / `K` | (pane) Next / previous row, shed or yak |

**General** — `y` copy yak id; `q` / `Ctrl-C` quit (everywhere, with a dok or an
image open too); `?` the keys of the current context in a compact popup (a key
and the name of the command it runs), and a second `?` the full reference below
it. Any other key closes the popup without running. See [Customising
keys](#customising-keys) to rebind them.

**Mouse** — the wheel scrolls the pane under the pointer, three rows a notch:
the list, the detail or an open dok scrolls its view and the cursor stays
where it is until it would leave the screen (then it is carried along at the
edge); with a yak's detail open, the wheel over the list steps tasks like
`J`/`K` instead. A horizontal wheel (a trackpad swipe sideways, a tilt wheel)
scrolls the code block or table under the pointer sideways, putting the line
cursor on that row, in the detail and in an open dok. Left-click a row to select it (click it again to
open the detail; with the detail open, a click shows that row's yak and keeps it open), click a detail line, or a line of an open dok, to put the cursor there (click it
again to follow its link; in a directory or commit view the click moves the
cursor to the row and a second click opens it, as `Enter` does), and click a tab
to switch view. In the create/edit form (`E`,
`c`) a click on a row focuses it, as Tab-ing there does, and a click on a chip
(type, priority, wakes, herd) selects it; once a text row or the description is
focused, a click in it puts the text cursor there (the click that focuses a row
only focuses it). In the in-place editor of a description or comment, a click
puts the text cursor at that spot and a drag selects (the editor's visual
mode); the full-file dok editor (`E` on a dok) takes the same clicks. Every other
overlay (picker, drawer, help) ignores the mouse. Mouse back/forward buttons aren't
supported — the terminal library (crossterm) drops those buttons — so use `o`/`i`.
Capturing the mouse turns off the terminal's own click-drag text selection; hold
**Shift** while dragging (**Option/⌥** in some macOS terminals, e.g. iTerm2) to
select text natively.

**List pane** — the tree of a view (here the *Shaving* tab), one [row](#rows)
per yak or document. The `*` gutter marks a dependency-blocked yak; the `⏳`
marks one awaiting a human.

![yaks TUI list pane](assets/tui-list.svg)

#### Rows

Every list (each view, the Doks tree, Pinned, the `#` picker) draws the
same five columns, the ones `yaks list` prints:

- **key**: a yak's id; a document's display key: in a tree its file name,
  flat its path minus its kind's root (`design/navigation`, a herd dok
  `yaks/tui-layout`), a source without its `YYYY-MM-DD-<hash>-` prefix. A key
  too wide is cut in the middle with `…` (`verna-…overy`). The key column is
  as wide as the view's widest key, at most 24 cells, measured over the whole
  view, collapsed rows too, so it never moves while you scroll or fold.
- **meta**: a yak's priority, type and status emoji; a document's kind
  (cyan, a source's magenta, a session note's green).
- **title**, cut at the end to fit.
- **tags** (`#a #b`) and **badges** at the right edge, in one order: the
  view's context (a yak's part of its shed in Sheds), `⏳` awaiting a human,
  `✅` answered for an agent, the due day (red once overdue) or `regrows DATE` for a shorn recurring yak in Due, `📌` pinned;
  a collapsed row ends in its `▶ N` count.

**Detail pane** — the selected yak. `Needs:` renders in a warning accent above
the fields; `Blocks:`/`Parent:` list linked yaks; the body carries the
description and timestamped, attributed notes (here a `[wtA]` → `[joel]`
human-in-the-loop exchange). `Created:` and `Modified:` (the yak file's git modified time, from the index; `-` until it has answered) read relative to now for
recent times (`just now`, `5m ago`, `3h ago`, `yesterday 14:05 -04:00`,
`Tuesday 09:30 -04:00`) and as an absolute date past a week
(`Aug 27, 2026 12:15 -04:00`), in your local timezone, which is always labelled.

![yaks TUI detail pane](assets/tui-detail.svg)

The pane's header row names the yak (status, id, type, priority and title) and
stays at the top however far you scroll (`j`/`k`/`d`/`u`/`G`), so a long body
never leaves you wondering which yak you're reading; a document open in the pane
has the same header row, with its path and kind. The `Status:` field carries the
same status icon.

![yaks TUI detail pane scrolled, its header still on top](assets/tui-detail-pinned.svg)

**Markdown styles** — one palette (`src/tui/palette.rs`) styles markdown in the
detail pane and the editor, using only the 16 ANSI colours so it follows your
terminal theme on dark and light backgrounds. Body headings are magenta
underlined (H1), blue bold (H2) and bold italic (H3), deliberately unlike the
pane's own cyan-bold labels (`Children:`, `Depends on:`). In the editor
the markers (`#`, `>`, `**`, `*`, `~~`, backticks, link `[` `]` and the `(url)`)
are dimmed on the cursor's line and hidden on every other line, so the rest of
the text reads like the rendered pane; link text is blue underlined. Hidden
markers still occupy their cells (the terminal's "conceal" attribute draws them
blank), so nothing shifts when the cursor moves between lines. Fence lines stay
dim rather than hidden.
The swatch below shows every style on a dark and a light terminal.

![yaks markdown palette on a dark and a light terminal](assets/tui-md-palette.svg)

**Highlight bands** — the subtle background behind the selected row, the detail
line cursor and a visual selection is not a fixed grey: at startup the TUI asks
the terminal for its background and foreground colours (OSC 10/11) and blends
the background a little toward the foreground, so the band is subtle on any theme,
dark or light. The active tab and the editor's block cursor are plain reverse
video, which every theme resolves itself. If the terminal does not answer (some
tmux and ssh setups), `COLORFGBG` is read, else the bands are the dark greys.
Without `COLORTERM=truecolor` the blend is rounded to the nearest 256-colour
index. Set `YAKS_THEME=dark` or `YAKS_THEME=light` to override detection. The
colours are read once, so a terminal that switches theme mid-session needs a
restart of `yaks tui`.

![selection bands on a dark and a light terminal](assets/tui-surfaces.svg)

**Code syntax colours** — a fenced block whose info string names a known
language (`rust`/`rs`, `sh`/`bash`/`shell`/`console`, `json`, `toml`,
`yaml`/`yml`, `python`/`py`, `js`/`ts`/`jsx`/`tsx`, `java`) is coloured token by
token, in the detail pane and in the editor alike: keywords magenta, strings
yellow, numbers cyan, comments dark grey italic, types and the keys of
json/toml/yaml blue, and anything else in the code block's green. Block comments
and multi-line strings carry across lines. It is a small lexer, not a parser,
so an odd construct costs a colour, never the layout. Any other language (or
none) stays one flat green. Colours are the 16 ANSI ones (`syntax_*` in
`src/tui/palette.rs`, lexers in `src/tui/syntax.rs`).

![fenced rust, sh and json blocks coloured in the detail pane](assets/tui-md-syntax.svg)

![the same blocks in the editor, cursor on the first line](assets/tui-md-syntax-edit.svg)

**Rendered markdown** — the detail pane renders a body as CommonMark
(GitHub-flavoured): markers are hidden, a single newline joins lines into one
paragraph that re-wraps to the pane width (a blank line starts a new one),
wrapped list items hang under their bullet, quotes keep their `▎` bar around
nested headings, lists and code, code blocks and tables are never wrapped (a fenced block's
language shows as a dim label row above it; see below for scrolling), and
`[text](url)` shows just its text (still followable with `Tab`/`Enter`; while
the line cursor is on such a link the status bar shows its destination, dim and
truncated, in place of the key hints; a URL naming a page of another repository
shows as its short form, `potemkin-30c8` or `potemkin:commit:5b68be5`, and Enter
opens it in the pane when that repository is checked out on this machine, else in
the browser; see below). A link to a yak attachment
(`<id>/<file>`) is marked `📎` and an image `🖼`; `Enter` opens a text
attachment in the pane's viewer (below) and an image externally. A link to a **repo source file** is `code:` and a path from the repo root
(`[code](code:src/foo.rs)`; the older `[code](../src/foo.rs)`, from when a yak
file sat directly in `.yaks/`, still works in yaks); `#L12` or `#L12-L40` adds
lines (GitHub's own fragment), and `@<sha>` before it (`code:src/foo.rs@3f2a9c1#L12`,
or the older `../blob/<sha>/src/foo.rs#L12`) pins it to a commit (`<sha>` is 7 to 40 hex
digits). A path ending in `/` is a **repo directory** (`code:docs/`, `code:docs/@3f2a9c1`; no lines
or heading). It shows as plain link text; the status bar shows `src/foo.rs:L12-L40`
(`@<sha7>` when pinned). `Enter` opens it in the read-only
[code viewer](#code-files-and-taking-things-out) at its lines, and `O` takes it out
(an editor, the system, a path, a host link). A link
to a **farm document** (a dok from the farm root, `[x](/doks/topics/x.md#setup)`;
in a dok, a relative `notes.md` below it; a source's `/sources/YYYY/MM/<id>.md`;
a session note's `/sessions/YYYY/MM/<note>.md`;
`@<sha>` pins it) opens in the text viewer at its `#heading` or `#L12` row (see
[Following links](#following-links-and-peek)); with the line cursor on one, the
detail pane shows its peek in a pane under the lines. Every link is read by the farm's one link
grammar (the one `yaks peek` and `yaks doctor` use), described in
[cli.md](cli.md#links). Task lists show `☐`/`☑` and GitHub alerts (`> [!NOTE]`, `TIP`,
`IMPORTANT`, `WARNING`, `CAUTION`) a coloured bar with a title row. A footnote
reference shows as a dim `[n]` (numbered in order of first use) that `Enter`
follows to its definition; definitions collect at the end of their block
(description or comment) under a short dim rule, and `o` returns to the
reference. An HTML comment (`<!-- ... -->`, on a line of its own or inline, one
line or several) is hidden, as on GitHub; any other HTML shows as literal text,
and a comment inside a code span or fence is code and stays. The description and each comment render separately, each comment under a
`▸ author · when` header. Yanking rendered rows (`v` … `y`) copies their source
markdown, not the displayed text. The editor still shows the raw source.

**Wide code blocks and tables** scroll sideways, one block at a time. With the
line cursor on a row of a code block or table, `l`/`→` scroll that block right
and `h`/`←` scroll it back (8 columns a press), clamped so the widest row ends
at the pane's right edge. The rest of the pane does not move: the language
label, the quote bar or list marker around a nested block, and every other
block stay put. A dim `‹` / `›` in a row's first / last column marks text
hidden on that side. `h`/`←` at offset 0, on any other row, and `Esc` anywhere
all keep their meaning, back to the list. The offset lasts only while the cursor
is on the block: moving off it (or to another yak) drops it. Yank still copies
the full source lines.

![a code block scrolled sideways: ‹ marks the hidden left edge, the table below does not move](assets/tui-md-render-scrolled.svg)

![yaks rendering a markdown torture test](assets/tui-md-render.svg)

![the same, scrolled to its code block, table and a comment](assets/tui-md-render-2.svg)

**Inbox** — every yak carrying a `needs` value, across statuses, in two
groups, each under a dim header row: `⏳ Awaiting a human`, then `✅ Awaiting
an agent` (answered or requested), newest change first within each. The
headers are not counted in the tab, and yak keys do nothing on one. It is unpinned (no tab); reach it from the view picker (`` ` ``) or the drawer
`inbox` chip.

![yaks TUI inbox view](assets/tui-inbox.svg)

**All** — a flat list of everything the farm holds: every yak (dead ones
included) and every dok, source and session note, mixed, newest change first. The
time is the one `yaks list --sort modified` orders by (the last commit that changed
the file on purpose, from the derived [index](cli.md#index)), so a dok edited
yesterday sits between the yaks changed that day. It is built or refreshed on a
background thread, so a cold build never holds the first frame; until it
arrives, and for good when the index cannot be used (an unwritable cache,
`YAKS_NO_INDEX=1`), All lists the yaks by id, then the documents, with
no message. A file the index has not seen yet sorts first. It is unpinned too
(reach it from `` ` ``), and its count is the number in the query chip.
Narrowing a yak facet in the drawer (a type, priority, status or readiness)
drops the documents, which have none.

**`/` and the index.** As you type, the query asks the same index which files
can match its text, and only those are read and tested, as `yaks search` does:
the index narrows, the evaluator decides, so the rows are what a scan would
show. While a refresh runs (after every reload of the farm) nothing is
narrowed, so an edit made since the last refresh is never hidden.

**Filter drawer** (`f`) — status / type / priority chips plus tag, search,
parent, and `ready`/`tangled`/`inbox` predicates, and — on a multi-herd farm —
a `herd` chip row to scope to one or more herds. It composes into any view.
On a list that is not a tree (All, Inbox, Due, a sorted view) the status chips are the scope
of the list: switch `shorn` off and no shorn yak remains; with none lit, the
list holds every status but dead. Flat views and trees share one scope rule,
the CLI's (`yaks list`): the status chips, the `parent` row (only the
descendants of that yak, as `--parent-of`) and the content facets. Each tab's
count is the number of rows that view lists, built the same way: the active
tab under the drawer's live facets, the others under their own. A change to
any facet, a herd or `inbox` chip included, puts the `*` on the tab, and `Esc`
reverts it.

![yaks TUI filter drawer](assets/tui-drawer.svg)

Tag fields (the `T` editor, the create/edit form's `tags`, the drawer's
tag filter) take tags separated by commas and/or spaces — `ui, docs`,
`ui docs`, and `ui,docs` all mean `[ui, docs]`; a tag can contain neither.
`Tab` on a partial tag completes it from the farm's tags (see
"Completing a tag" under Following links and peek).

**One tag style.** A tag is shown as `#tag`, tags joined by a space
(`#cli #tui`), in the same dim magenta (`palette::tag`) on every surface: the
right edge of a yak's list row, the detail pane's `Tags:` row, the Doks tab's
tags column and the `tags:` field row of an open dok, session note or source.
(Before yaks-362d the yak surfaces read `[a, b]` and `Tags: a, b` while the
Doks tab read `#a #b`: yaks-bd59.) The typed form stays `a, b` or `a b`.

**Edit form** (`E`) — the shared create/edit form: the header fields, then a
`description` editor, the same shape as creating. The header fields are `title`, `type`, `priority`, `tags`, `source` (the external-issue
URL; empty = none, so clearing it removes `source:`), and the schedule:
`due` (a date, an RFC 3339 datetime, or `+2d` / `+1w` from today, stored as a
date; "today" and the days the TUI shows are the farm's `timezone:` from
`config.yaml`, else the machine's zone), `every` (an ISO 8601 duration such as `P1W`, which makes the yak recur)
and `wakes` (a chip row: `none`, `agent` or `human`, who a regrown recurring yak
goes to: see [Due dates and recurring yaks](cli.md#due-dates-and-recurring-yaks)).
A blank `due` or `every`, or `wakes` on `none`, clears that field; a value that
does not read keeps the form open and says why, so nothing typed is lost; and a
field left as it was is never rewritten. The `description` editor (reached with
`Tab` / `Ctrl-N` like any row) is seeded with the yak's description, never its
comments, so a yak with an empty description can be given one here; saving
writes the header fields and the description together and leaves the comments
byte for byte as they were. A description you did not change is not rewritten,
and one saved after the yak changed on disk (other than comments appended
meanwhile) writes nothing and puts your text on the clipboard. Comments, and the
description block when the cursor is on it, are still edited in place in the
detail pane (see above). `E` from the list
opens the form with focus on `title`; `E` on a header line of the detail pane jumps to
that row (`Source:` to `source`, `Due:` to `due`, and so on). Creating (`c`/`C`) uses the same
form. Single-line rows scroll
horizontally to keep the cursor in view rather than wrapping — a nudge to keep
titles terse. On a multi-herd farm it grows a `herd` chip row (seeded to the
yak's current herd) after `wakes`, so changing it and saving moves the yak to
that herd (an id-prefix rename). `H` does the same move as a one-key picker.

![yaks TUI edit form with the herd chip row](assets/tui-edit-herd.svg)

### Customising keys

The keys above are the defaults. To rebind a command, add a `keys:` map to the
**per-user** config, `$XDG_CONFIG_HOME/yaks/config.yaml` (`~/.config/yaks/
config.yaml` when that is unset). It is never the farm's `config.yaml`. Each
entry names a command and gives its keys:

```yaml
keys:
  view.next: ["Ctrl-L", "]"]
  farm.sync: Ctrl-U
  app.help:
    - F2
  family: standard
```

- **The key family** is chosen in the same file: `keys: standard` (or `keys:
  vim`) as a scalar, or `family: standard` inside the map as above (it is not a
  command's name, so it cannot clash with one). The old `vim_mode:` line is not
  read. See [Key families and rules](#key-families-and-rules).
- **Command names** are the ones `?` prints beside each key (`view.next`,
  `farm.sync`, `yak.new`, ...). An override *replaces* that command's keys in
  every context it is bound in (the list, the detail pane, the viewers), so
  `view.next` above no longer answers to `Tab`. (`view.next` and `view.prev`
  are also bound in the pane and the viewers, to `}` and `{`: pick a key that
  is free there too, or the override is reported and dropped.) A key you give a
  command is yours: the family does not switch it off.
- **Changed with the key family:** `pane.back` is gone: `h`/`←` in the pane are
  `pane.scroll_left` and `Esc` is `pane.peel`; `l`/`→` in the list are `tree.right`
  and only `Enter` is `pane.open`. A `keys:` override of `pane.back` is reported
  as an unknown command at startup and left out.
- **Renamed in 0.0.32:** `wiki.new` and `wiki.edit` are now `dok.new` and `dok.edit`.
  There is no alias, so a `keys:` override of the old names is reported as an
  unknown command at startup and left out: rename it.
- **Keys** are written as `?` writes them: `j`, `G`, `Space`, `Enter`, `Esc`,
  `Tab`, `S-Tab`, `↑ ↓ ← →` (or `Up Down Left Right`), `PgUp`, `PgDn`,
  `Home`, `End`, `Backspace`, `Delete`, `F1` (`F(1)` also reads), and `Ctrl-N` /
  `Alt-F` / `Shift-↓` with a modifier. Quote punctuation that YAML or the list would swallow
  (`"]"`, `","`, `"#"`).
- **What cannot be used** is left out and reported once, in a notification
  at startup (the first two reasons, then a count): an unknown command, a key
  that does not parse, an empty list, or an override that would give two
  commands one key in a context (the override is dropped, the default stays).
  The rest of the file still applies.
- `?` and the bottom hint show the effective keys. The editors' own keys (vim
  and emacs modes), the pickers and the other modal prompts are not commands
  and cannot be rebound (`F1` in an editor lists them for the active family);
  the image viewer's bottom hint line is fixed text (the text, directory and
  commit views' come from the table, so they follow the overrides).
- The file is read once, when the TUI starts, by a small reader of the YAML
  subset above (only whole-line `#` comments).

## History

One history of locations serves the list, the detail pane, the viewers and
every tab. `o` goes back and `i` forward, in any pane and in the list.

- **A location** is the view, its live filter and query, the cursor row (found
  again by what it is, a yak id or a dok path, not by its place), the list's
  scroll, the focus, and the pane's subject with its line and scroll.
- **Jumps push; movement doesn't.** A jump is following any link (a yak, a
  dok, a footnote, a `#section`), opening a row in the pane (`l`/`Enter` on
  a yak, shed or dok row, so backing out of a detail lands on the list it was
  opened from, cursor on its row), a view switch (`Tab`, `[`/`]`, the picker,
  a click on a tab) and `#`. Moving the cursor or a line, `J`/`K`, closing the
  pane, `Esc` and committing a search or the drawer are not jumps and push
  nothing; opening the same row again does not add a second stop. A new
  jump drops what was forward; the history keeps the last 100 locations and
  is not kept between sessions.
- **Following a link to a yak leaves the list where it is.** If the current
  list has the yak the cursor moves to it (collapsed ancestors expand);
  otherwise the pane shows it from outside the list (another state, a facet
  or the narrowed query hides it; a dead yak; any yak from the Doks or Sheds view) and
  its header says `not in this list`. Moving the cursor, `J`/`K`, `Esc`, `h`
  and switching view show the list's own row again.
- **A note link** (`yaks-1a2b#2026-11-04T22:13:03Z`, as `yaks update --note`
  prints it) is a link to a yak that also puts the detail cursor on that
  note's header row, scrolled into view, as a `#heading` lands on its heading
  in the viewer. A note the yak no longer has opens the yak at the top and the
  notification says `no note <timestamp>`. `o` comes back, as for any yak link.
- **`o`/`i` restore** the view (a view deleted meanwhile falls back to the
  subject's status view, else the first), the filter and query, the cursor
  row, the list's scroll and the pane. A row that left the list or a yak that
  was slaughtered leaves the cursor at its old index and the notification says
  `moved` or `gone` after its name; a dok is read again from disk and its
  cursor clamped. Each notification names the view and the subject:
  `← All · yaks-1234`.

## Code files and taking things out

**`Enter` on a `code:` link** (`[x](code:src/links.rs#L100-L120)`, or the older
`../src/...` forms) opens the file in the same read-only viewer a dok opens in,
`o` coming back. Each row has its line number in a gutter that stays put when a
long line scrolls sideways (`h`/`l`); the lines the link names carry a bold
yellow gutter and the cursor lands on the first, at the top of the page. The
text is coloured by the file's extension with the highlighter the markdown code
blocks use (Rust, shell, JSON, TOML, YAML, Python, JS/TS, Java); a file with no
known extension is plain, with no colour. A markdown file of the checkout
(`code:README.md`) renders as markdown instead, as a dok does, still read-only.
A pinned link (`code:src/links.rs@3f2a9c1#L100`) is read with `git show`, the
file as it was at that commit, whatever the working tree holds. `E` refuses
(the file is the checkout's, not the farm's); `y` copies the selected lines (or
the path). The editor shorthand `code:src/links.rs:100` (or `:100-120`) means
the same as `#L100`.

**`Enter` on a `code:` directory link** (`[docs](code:docs/)`) opens the
[directory view](#browsing-a-directory) on that repo directory, `o` coming back:
the same tree as a farm directory (dirs first, `l`/`h` fold, `Enter` opens a
file as a followed `code:` file, `O` takes it out, `y` copies its path from the
repo root). Unpinned it lists the working directory; pinned
(`code:docs/@3f2a9c1`) it lists the tree of that commit, whatever the working
tree holds, and its files open pinned. The pane's header and the history name
it by its `code:` link, so a star on it is that link.

**A line-range link opens narrowed.** Any link that names a range of lines,
`#L100-L120` or `:100-120`, on a code file, a dok, an attachment or a file
inside an archive, opens the viewer showing only those lines; the header says
`lines 100–120 · w whole file`. `w` widens to the whole file, the cursor
staying on the same line, and `w` again goes back to the range. Find, yank,
links, peek and `O` work in the narrowed view as in the whole file. A single
line (`#L100`) opens the whole file on that line. `o`/`i` bring a narrowed view
back narrowed.

**A place has one name on screen.** The pane's header and the `viewing` line
name what is open the way a link to it is written, never by where the farm keeps
it: `<id>/run.log` for an attachment, `<id>/code.zip/src/lib.rs` for a file in
an archive, `<id>/` and `<id>/proj/` for attachment directories, `doks/x.md` for
a dok (a pinned file adds `@<sha>`; a range is the header's own `lines` chip).
The take-out menu's title uses the same name.

![A log attachment opened from a #L10-L16 link: only those lines, the header saying lines 10–16 · w whole file](assets/tui-line-range.svg)

When a pinned commit is not in this checkout (an agent on another machine
dropped it, or never pushed it) the viewer shows one line, `commit abc1234 is
not in this checkout; fetch it or open on the host`, instead of a blank pane. A
file the commit lacks, a file that is gone, a binary or a file over 1 MiB each
get their own one line too.

**`O` takes it out**, on every surface that has a file or link under the
cursor: the text viewer (the cursor's line, or the selected lines), a link on a
yak pane's line (with no link, the yak itself), a Doks row, a yak row, the image
viewer, the selected file of a [directory view](#browsing-a-directory), a
[commit](#commits) (a menu of just `p` and `g`). It opens a small menu over the foot of the screen; none of its keys
changes a yak. `Enter` on a pane link still follows it.

| Key | |
|---|---|
| `e` | Open in `$VISUAL`/`$EDITOR` at the line (the TUI suspends while it runs, so a full-screen editor works) |
| `o` | Open with the system (`open`, `xdg-open`); never an archive file (`.tgz`, `.zip`, ...), which says to use `p`. On a member of an archive: a read-only temp copy of it |
| `p` | Copy the absolute path (a member of an archive: the archive's path plus the member's, `<archive>/src/main.rs`; `e` and `o` extract a read-only temp copy under `yaks-archive/` and say so). A pinned `code:path@sha` file gives the working-tree path when the file is unchanged since the pin, else a read-only copy of `git show <sha>:<path>` under the temp directory (`yaks-src/<sha>/…`), which the message says |
| `r` | Copy the farm- or repo-relative path (a member of an archive: the path through it, `<id>/code.zip/src/main.rs`) |
| `g` | Copy the host link (a member of an archive has none: a host cannot link into one, so link the archive file), `https://github.com/<owner>/<repo>/blob/<branch or sha>/<path>#L12-L20`: GitHub, GitLab and Gitea/Forgejo, the same link `yaks url` prints. A pin links its commit |

`Esc` or `q` closes the menu; any other key leaves it up. The menu is modal, so
its keys are listed in the `?` overlay's *Take out* section, not in the table
(they cannot be rebound; the key that opens it is `take.out`, which can).

Nothing here errors out of the TUI. `g` with no remote, or a domain yaks does
not recognise, says so in one line and names `git config yaks.host
github|gitlab|gitea` (which declares the kind of a custom domain). When the
referenced commit is not in this checkout, `p`, `e` and `o` give the same
missing-commit message as the viewer; `g` still works, since a link needs
nothing local, and adds that the remote has not got the commit either when the
last fetch did not see it there.

## Commits

A commit of the code repository is a link, and **`Enter` on one opens the
commit view** in the right pane, beside the text, image and directory views.
It shows what `git show --stat` would, from the code checkout: the subject, the
author and date, the full hash, the message, then the changed files with their
`+added -deleted` counts (a binary file's are `-`). `Enter` on a file unfolds
its diff inline, under its row; `Enter` on a diff line opens the file there.

It opens from:

- **a `commit:<sha>` link** (`[the fix](commit:3f2a9c1)`, 7 to 40 hex digits)
  in a yak, a dok or a note;
- **the code repository's own host commit URL** (`https://github.com/o/r/commit/<sha>`;
  GitLab and Gitea forms too), written as a plain link or a bare URL. `Enter`
  reads it back as the commit it names, and a file URL pinned to a commit opens
  the code viewer at that commit;
- **a link into a neighbour farm's repository** (`neighbors:` in `config.yaml`;
  its host URL or `potemkin-30c8`, `potemkin:code:src/a.rs`, `potemkin:commit:5b68be5`
  written as links): when that repository is checked out on this machine (found
  by its `origin` URL among the machine's farms, listed the first time such a
  link is followed or a completion reaches into a neighbour, and kept for the
  session), `Enter` opens its yak, dok, code file at the lines named,
  directory or commit in the pane, in the same viewers as this farm's own,
  headed by the short form. It is read-only (`E`, `M` and the `O` take-out menu
  say so, and the bottom hint does not offer them there), `o` comes back, a
  directory's rows and a commit's files open in that repository. A link
  written for that farm inside its document (`/doks/x.md`, a dok-relative
  path, one of its own yak ids, `code:src/a.rs`, `commit:<sha>`) means what it
  means there: it opens in that neighbour, never as a file of this farm, and
  the peek pane under the page and the page's pictures read from the
  neighbour's checkout too. A link to a URL or into a third farm is followed
  as anywhere. A repository that is not checked out here, or a file or yak
  its copy lacks, goes to the system opener and the status line says why. Any
  other repository's URL goes to the system opener;
- **a note's `commit:` and `source:` fields**: the header of a note that carries
  one (`yaks land` writes both) shows the hash as a short link,
  `coord · 31m ago · landed · commit b0a6d57 · source 37529dc · branch main`,
  and the link keeps the full hash. They are links like any other: `Tab` to
  one, the peek pane under the yak shows the commit's head, `Enter` opens it;
- **the `Code:` rows** of a yak's detail pane, below its fields: every commit
  its notes name (`landed 7687ed7 · 2h ago`, newest first; a note's `commit:`
  field or a `commit:<sha>` link in its text), then each checkpoint branch
  (`branch origin/wip/x`). Derived from the notes on every read, never stored;
  `yaks commits <id>` is the same list with the code repository's view of it.

| Key | |
|---|---|
| `j`/`k`, `↓`/`↑`, `d`/`u`, `PgDn`/`PgUp`, `g`/`G`, `Home`/`End` | Move the cursor (it rests on the first thing `Enter` can open) |
| `Enter` | On a file: **unfold its diff** under its row, or fold it back (as `Enter` folds a directory in the directory view). On a diff line: open the file in the code viewer **as it was at that commit**, at that line (a deleted line: where it was), whatever the working tree holds; `o` comes back here with the cursor and the open diffs as they were, `i` goes forward. On `Landed as`: open that commit |
| `Space` | Unfold or fold the diff, as `Enter` on a file does, but from a diff line too (its file's). A diff shows hunk headers cyan, added lines green, deleted red, three lines of context, against the first parent for a merge, read from git when first unfolded. `l`/`→` unfold, `h`/`←` fold and put the cursor back on the file |
| `y` | Copy the full hash |
| `O` | Take the commit out: `g` copies the host commit URL (the same one `yaks url commit:<sha>` prints), `p` copies the full hash. A commit is no file, so the menu has no `e`, `o` or `r` |
| `Esc` | Close the view, back to where it was opened from |

![A commit link on a note header, the peek pane showing the commit's head](assets/tui-commit-header.svg)

![The commit view: subject, author, date, message, and the files with their counts](assets/tui-commit-view.svg)

![A file's diff unfolded inline in the commit view](assets/tui-commit-diff.svg)

**A squashed worker commit says where it landed.** `yaks land` squashes a
worker's commits, and its `landed` note records the worker's hash as `source:`
and the commit it landed as `commit:`. The view of a hash that is the `source:`
of a landed note has a `Landed as 342c099` row, link-styled and under the
cursor: `Enter` opens the landed commit, `o` comes back. Only landed notes are
read for this, and only in yaks that mention the hash.

![A worker commit's view, the Landed as row under the cursor](assets/tui-commit-landed.svg)

**A commit this checkout lacks** (an agent on another machine never pushed it,
or it was dropped) is not an error. The view says `commit abc1234 is not in this
checkout; fetch it or open on the host`, then gives the host commit URL (or why
there is none: no remote, a domain yaks does not recognise) and
`yaks commits <yak> --fetch`, which fetches the branch its note recorded. `O`
still works: `g` needs nothing local.

![A commit missing from this checkout: the reason, the host link, and the fetch command](assets/tui-commit-missing.svg)

With no code checkout to look in, `Enter` says so in the status bar and nothing
opens. Nothing here writes to the farm or the repository.

## Browsing a directory

Some things in a farm are a *set* of files: a yak's attachment directory
(`<herd>/yaks/<s1>/<id>/`, with whatever `yaks attach <dir>` stored in it), a dok's or
a source's sibling directory (`doks/x.md` + `doks/x/`), a directory source's
tree. The **directory view** lists one as a tree in the right pane, directories
first, then files, each sorted by name, with a size beside each file. It is
part of the pane like the text and image viewers, so the list stays drawn at its
left, and everything in it is read-only.

It opens from:

- **a link to a directory**, any link whose path ends in `/`: `[proj/](<id>/proj/)`
  in a yak, `[sketches](x/sketches/)` in `doks/x.md` (or `/doks/x/sketches/` from
  anywhere), `/sources/YYYY/MM/<id>/` (the tree or original beside a source); the status
  bar shows the destination and the peek pane lists the directory's top level,
  as `yaks peek` does;
- **the `Attachments: 3 files` row** of a yak's detail pane (when its attachment
  directory holds files) and of a dok in the viewer; **`Files:`** on a source.
  `Tab` to it and `Enter`. A directory attached with `yaks attach <dir>` keeps
  its layout, so a nested tree shows as one.

| Key | |
|---|---|
| `j`/`k`, `↓`/`↑`, `d`/`u`, `PgDn`/`PgUp`, `g`/`G`, `Home`/`End` | Move the cursor |
| `Enter` | Open the file in the text or image viewer, the way a followed link opens it, so `o` comes back to this tree with the same folds open and `i` goes forward; on a directory, fold or unfold it |
| `Space` | Fold or unfold the directory |
| `l`/`→` · `h`/`←` | Unfold the directory, else go to its first entry · fold it, else go to the directory that holds the row |
| `y` | Copy the row's farm path (a directory's too) |
| `O` | Take the file out (the menu below); a directory has none: `y` copies its path |
| `Esc` | Close the view, back to where it was opened from |

![A yak's detail pane, its cursor on the Attachments row, the peek pane listing the directory](assets/tui-dir-row.svg)

![The directory view on a nested attachment directory: folds open, sizes, an archive marked](assets/tui-dir-view.svg)

Dot files are listed (directory sources and attached directories keep them);
`.git` and symlinks are not, and a link into the directory cannot climb out of
the farm (`..` and `.git` components are refused). The view lists at most 2000
rows, and counts at most 999 files in its header.

**Archives read as read-only directories** (yaks-93ee). A `.zip`, `.tar`, `.tar.gz`
or `.tgz` in the tree has a fold marker like a directory and unfolds with
`Enter`, `l` or `Space`; its size column keeps `archive · <size>`. Its members
list as directories and files and open in the text or image viewer like any
file (`o` comes back to the tree with its folds), read-only: `E` says so, and
nothing is ever extracted into the farm. A link through the archive,
`<id>/code.zip/src/main.rs#L12` or `<id>/code.zip/`, opens the member or the
archive's tree the same way (see [links](cli.md#links)). A member with an
absolute or `..` path, a `.git` component or a symlink is not listed; an
archive over 50 MiB, or one that does not open, is a plain file. The
take-out menu (`O`, above) on a member gives `p` the archive's
path plus the member's and `r` the path through it, extracts a read-only temp
copy for `e` and `o`, and answers `g` that a host cannot link into an archive.

![A zip attachment listed as a directory in the directory view: archive marked, its src/ folder unfolded, the cursor on a member](assets/tui-archive-tree.svg)

![The member opened from the zip: the viewer's header shows the path through the archive](assets/tui-archive-member.svg)

**Any other archive is never opened from the TUI.** `Enter` on a `.7z`, `.gz`,
`.bz2` or `.xz` (or a `.tgz` that is not really one; in the tree, or following a
link to one) says `<name>: an archive; O → p copies its path` and does nothing
else: handing one to the system's opener runs its archive utility, which unpacks
it into the farm. The take-out menu's `o` on one says the same; `p`, `r` and `e`
still work. Attaching a directory with `yaks attach` is still the way to keep a
set of files that stay greppable.

## Following links and peek

The text viewer (an attachment, or a dok from the [Doks tab](#doks-tab))
follows links the way a browser does. The viewer, like the image viewer, is
part of the right pane, not a modal overlay: the list stays drawn on its left
(dimmed, as the list is while the detail has focus), and the farm keys work
with a dok open. `U` syncs and `W` commits (the dok stays open), `?` opens
the help over it (closing the help returns to the dok), and `#` opens the
yak picker (choosing a yak closes the dok and shows it). `Esc` or `h`
close the dok and return to where it was opened from, the list or the yak's
detail; switching view (`Tab`, a tab click), `J`/`K` and a click on a list
row also close it (the click selects the row). `q` quits, as everywhere, and
`v` is visual select here (the view picker is `` ` `` on a list row).

- **A yak is linked, never guessed.** A markdown link to a yak (`[x](yaks-1a2b)`,
  `/yaks/yaks/1a/yaks-1a2b.md`, a `#note`) is a link; a bare id in prose is plain
  text, as on GitHub (schema 11 turned every existing mention into a link, and
  completion inserts one). A bare URL is still a link.
- **`Enter` on a farm document** opens it in the viewer: a dok (frontmatter
  above the body), a source (its provenance above its text), or any other text file of
  the farm; an image opens in the image viewer. A `#heading` lands the cursor on
  that heading, at the top of the dok; `#L12` on line 12 of the file, and a
  range `#L12-L40` opens [narrowed](#code-files-and-taking-things-out) to those
  lines (`w` widens). A
  pinned link (`/doks/x.md@3f2a9c1`) shows the file as it was at that farm
  commit, `@3f2a9c1` in the header; `E` refuses (a past version is read-only).
  A link to a file the farm lacks says `not in this farm` and stays put.
- **`#section`** (an anchor in the same dok) moves the cursor to that heading.
- **History**: `o` goes back over in-page jumps (footnotes, `#section`), then
  documents, to where the first dok was opened from; `i` goes forward. A
  document you come back to is re-read from disk, so an edit made meanwhile
  shows. It is the one history of the TUI (see *History* below); `Esc` closes
  the viewer and forgets nothing.
- **Peek**: while the line cursor is on a link it can read (a farm document, an
  in-page anchor, an attachment, a source, a `code:` file, a `commit:` link), a pane at the bottom
  shows `yaks peek` of it: the section a `#heading` names, the lines of a
  `#L12-L40`, or a document's fields and first paragraph, cut to fit. It is the
  same pane under a dok in the viewer and under a yak's lines in the detail
  pane (while that has focus; the status bar shows the link's destination).
  The pane is there whenever the dok or yak has such a link, so the page doesn't
  jump as the cursor moves. `p` hides it (and shows it again), in either; it
  is one setting for the session, and `p:peek` is in the bottom hint of both.

![The viewer on a dok, its cursor on a link, the peek pane showing the linked section](assets/tui-doks-peek.svg)

![A yak's detail pane, its cursor on a link to a dok section, the same peek pane under the lines](assets/tui-yak-peek.svg)

- **Completing a link**: in any multi-line editor, `Tab` right after a link
  form's own prefix opens a picker over what that form names, seeded with what
  you typed after the prefix, and the hint line says `Tab → complete link`
  (`F1` in an editor lists the same prefixes, one row each):
  - `<herd>-` (the prefix of **every** herd of the farm, not only the default
    one): the yaks, with the documents, sources and session notes in the same
    picker as `#` shows them (never its attachments, directories or sheds).
  - `/`: a farm path, typed as far as you like (`/doks/…`, `/<herd>/doks/…`,
    `/sources/…`, `/sessions/…`; a bare `/` only right after `](`): the same
    picker.
  - `code:`: the files and directories of the code checkout, from `git
    ls-files` (read once when the picker opens), the top of the tree first. A
    pick is `[src/a.rs](code:src/a.rs)`, a directory `[src/](code:src/)`.
  - `commit:`: the code repo's 300 latest commits (short hash, date, subject),
    the commits the yak being written on already records first. A pick is
    `[3f2a9c1](commit:<full hash>)`.
  - `<id>/` (a yak's id, then a slash): that yak's attachments. A pick is
    `[name](<id>/name)`, the name percent-encoded where a destination needs it.
  - `<name>:` (a neighbour farm of `config.yaml`'s `neighbors:`): its link
    forms, `/`, `code:` and `commit:`, as one short list whose pick completes
    the typed prefix. Then `Tab` after `<name>:/` offers that farm's doks,
    sources and session notes (a pick is `[Title](<name>:/doks/x.md)`), after
    `<name>:code:` the files and directories of its code checkout and after
    `<name>:commit:` its latest commits, read as the same forms of this farm
    are. A pick is the short form (`[src/a.rs](<name>:code:src/a.rs)`,
    `[3f2a9c1](<name>:commit:<full hash>)`); the writer stores the neighbour's
    host URL as it does for any typed short form.
  - `<neighbour herd>-` (the prefix of a herd a neighbour holds): that farm's
    yaks of the herd, open ones first, newest first. A pick is
    `[potemkin-30c8](potemkin-30c8)`. This farm's own herds win over a
    neighbour that claims one.
  - `](dest#`: a `#` right after a link's destination. For a farm document
    (`/doks/x.md`) the rows are its headings, for a yak (`yaks-1a2b`, or its
    `/<herd>/yaks/…md` file) its notes, newest first; a pick inserts the
    anchor alone, the heading's slug or the note's timestamp slug that `yaks
    update --note` links. A `#` anywhere else (prose, `code:` paths, a heading)
    is just text.

  Everything of a neighbour is read from its checkout on this machine, found
  by its repository URL among the farms here (`yaks farms`), listed once per
  session (the same listing following a neighbour's link uses: a farm cloned
  after the TUI started is found by the next session). With no checkout (or,
  for `code:` and `commit:`, a farm without a code checkout) `Tab` says so on
  the status line and the editor stays as it was.

  `Enter` replaces the typed token (the prefix and what followed) with a
  markdown link to the pick, as the forms above show; a yak is
  `[yaks-1a2b](/yaks/yaks/1a/yaks-1a2b.md)`, a document `[Title](/doks/design/x.md)`
  (the file name when it has no title). When the token sits right after `](`,
  as in `[text](code:src/ma`, only the destination is inserted. `Ctrl-C` (or
  `Esc` out of Normal mode) leaves the text as typed. When the form has
  nothing to offer (no code checkout, a yak with no attachments) `Tab` says so
  on the status line and the editor stays as it was. Relative links are not
  completed. Add-dependency (`D`) and reparent (`R`) use the yak picker showing
  yaks only.
- **Completing a tag**: in any tags field (the create/edit form's `Tags`, the
  `T` editor, and the filter drawer's tags row), `Tab` on a partial tag (the
  text since the last comma or space) opens the same picker, seeded with it,
  and the hint line says `Tab → complete tag`. Rows are the farm's known tags
  first (`schemas/tags.md`, each with its description), then every
  other tag in use, most used first (with its yak count). `Enter` replaces just
  the partial tag and leaves the cursor after a `, `, so the next `Tab` moves
  to the next field (in the drawer, to the next row) instead of reopening the
  picker; in the drawer the pick also re-runs the live filter. `Ctrl-C` leaves
  the text as typed. With nothing typed since a comma or space, or in an empty
  field, `Tab` moves on as before (in the `T` editor, which has no next field,
  it does nothing). A `<prefix>-…` token in these fields is a tag, not a yak ref.

## Doks tab

The **📖 Doks** tab lists the farm's documents that are not yaks: every dok
under `doks/` and each herd's `<herd>/doks/`, then every saved source under
`sources/`, then every session note under `sessions/` (the same files `yaks
dok list`, `yaks source list` and `yaks session list` read).

- **A tree by directory** (yaks-0fa8): each directory is a row of its own
  (`doks/`, `design/`, in blue), and under it its directories and documents,
  doks first, then the sources, then the session notes (oldest first), each
  by path. A document row is the [one row](#rows) every list draws: its file
  name (a source's without its `YYYY-MM-DD-<hash>-` prefix), the kind (`note`,
  `topic`, `howto`, `summary` or a typed kind; `source` for a source,
  `session` for a session note), the title, the tags (`#tag`, a source's
  too). The view opens on the first document.
- **Directories fold**: `Space` (or `h` / `l`) collapses a directory row into
  a `▶ N` count, remembered like a yak's; `Enter` on it opens the
  [directory view](#browsing-a-directory) in the pane.
- **Search** keeps the matching documents and the directories above them.
  The family scope (`F`) is lone or all: all (the default) also keeps a
  directory's whole subtree when the search names the directory itself.
  Archived documents (`.archive/`) are never listed.
- **The tab count** is the number of documents the list shows (doks, sources
  and session notes, not the directories) under the query and the drawer's
  search.
- **`*` pins the dok, source or session note** (also with it open in the
  viewer): a 📌 ends the row and shows in the viewer's header, and the
  **Pinned** view lists it (see [Pinned](#pinned)).
- **`Enter` opens the dok** in the text viewer, next to the list (a jump:
  `o` closes it again, back on its row). Its
  frontmatter shows as field rows (`type:`, `title:`, `tags:`, ...) above the
  rendered markdown body. A field the viewer can't flatten to one line (a list
  of maps) shows its YAML as written. A **source** opens the same way: its
  provenance as field rows, then its text, and a `Files:` row when an original
  or a directory tree sits beside it. A **session note**
  opens like a dok: its frontmatter (who, when, the verdict counts,
  `promoted:`) as field rows, then its sections, with the images beside it
  drawn inline. The viewer moves like
  the detail pane: the line cursor, `Tab` among links, `/` find (the search
  register, see *The search register* above), `v`/`y`
  select and copy; `Enter` follows a link (another dok opens in its place,
  `o` comes back: see [Following links](#following-links-and-peek)); `Esc`
  closes it. A dok (and a release dok) has a **note log** like a yak's: its
  body shows as the description, then each note under a `▸ actor · when ·
  kind` header row, and a note link (`#2026-09-09t113000z`) lands on that
  note's header. `M` adds a note (an editor under a provisional header;
  `Ctrl-S` appends it), so a design dok can hold its own review thread. A
  session note and a source have no log and show their body as it is.

  ![A dok with two notes in the viewer, each under its header row](assets/tui-doks-notes.svg)

- **`E` edits the dok in place**, from the list or its viewer: the multi-line
  editor opens on the whole file, the frontmatter as YAML between its `---`
  lines and the body below, so every field (a typed kind's, a `sources:` list)
  edits as written. `Ctrl-S` saves it and returns to the viewer, re-rendered;
  on a farm branch the save is one commit (a quick re-save joins it). The dok
  must keep its `---` block; if the file changed on disk while you typed,
  nothing is written until a second `Ctrl-S`. A source is a snapshot and a
  pinned version a past one: `E` refuses both.
- **`c` creates a dok**: type its path (`doks/topics/x.md`, or a herd's
  `<herd>/doks/...`; `.md` is added; parts are lowercase-kebab, a dot allowed inside a name), and the dok
  is written as `yaks dok new` would (kind `note`, a title from the file name,
  a schema's defaults), then opened in the editor for its body. A bad or taken
  path keeps the prompt open with the reason.

![Editing a dok in place: its frontmatter and body in the editor](assets/tui-doks-edit.svg)

- **`/` searches** the list with the global query, the same one every tab
  applies (its chip is on the tab row; `Esc` clears it). It matches a row's
  title, path, kind and tags and the text behind it: a dok's frontmatter and
  body, a source's file.
- **Refresh**: the list is reread whenever the farm is (at startup, after a TUI
  change, and when files under the farm change), and on `Ctrl-R`.

![yaks TUI Doks tab](assets/tui-doks.svg)

![yaks TUI Doks tab with a dok open](assets/tui-doks-dok.svg)

## Pinned

`*` pins **whatever the pane shows**: a text file (a dok, a source, an
attachment, a file inside an attached directory, a code file), an image, a
directory (in the directory view) or a commit (in the commit view). With nothing
open in the pane it pins the yak under the cursor, or the document row (a dok,
a source or a session note) on the Doks tab; on a Pinned row it unpins it.
A pin is a **link destination**, the name the history and the links use
(`yaks-1a2b`, `/doks/x.md`, `t0/proj/src/a.rs`, `t0/proj/`, `code:src/a.rs@<sha>`,
`commit:<sha>`), kept per user in `working_set.json` (a yak is its bare id). A
file written by an older yaks (`doks/x.md`) is read as the same pin, so it
needs no migration.

The **Pinned** view lists yaks first, then documents, then every other place,
each in the order you pinned them. A yak and a document keep their own rows. Any
other pin is the same [row](#rows): the file's name as its key, an icon for its
kind as its meta (📎 an attachment, 🖼 an image, 📁 a directory, 📄 a file, 🔀 a
commit), then dim where it lives (the yak's id and title for an attachment, the directory for a farm file,
`code:<dir>` for a code file, `commit:` for a commit). `Enter` opens it as a
followed link does (a jump: `o` comes back), `*` unpins it, `O` takes it out
(its file's menu), and `/` finds a pin by name (highlighted; `z` narrows). A pin that no longer
resolves (a deleted file, a gone yak or dok) is skipped; a commit or code file
is not looked up when the list is drawn (that is a git call per row), so opening
one that is gone says so.

## Sheds tab

The **🛖 Sheds** tab is `yaks sheds` on screen: the yaks grouped by the
**actors** who touched them, the workers in the farm (the `[actor]` stamp on notes and moves),
live, so you can see what each worker is doing without opening a terminal. It
is read from the farm alone (no git checkouts, no Delta), so it shows the same
on every machine once the farm is synced. The text is the CLI's own (the same
functions produce it).

- **One root per shed**, attention first: sheds with an open ask (`⏳`), active
  ones (wrote within 2 hours), stale ones (hold a shaving yak but went quiet),
  then idle ones, dimmed; within each, the most recent writer first. Each row
  shows the actor, its liveness, when it last wrote, and the yaks it is
  shaving (else the last yak it wrote). Unlike `yaks sheds`, the tab lists idle
  actors too. A footer line says how fresh the farm is
  (`farm: up to date with origin/yaks`, or how far ahead/behind as of the last
  fetch, then when the upstream last changed and when this farm last fetched:
  `· origin/yaks changed 37m ago · fetched just now`), and is left out when
  the farm has no upstream.
- **Its yaks are a tree under it**: every yak the shed wrote, as an ordinary
  yak row, indented clear of the shed names, each under its parent yak (an
  ancestor it did not write is dimmed context), shaving first, then newest
  change first. Whether it holds the claim (`shaving`), waits on a human
  (`asking`) or is `recent` is dimmed at the right edge of the row when the
  title leaves room. A yak the farm no longer has is not listed.
- **Family scope** (`F`): lone, the default, lists only the yaks the shed
  wrote; remaining also brings their open descendants along, dimmed; all
  every descendant. **A shed with no yak left** under the scope and the
  filter (the drawer's status chips, a search) **is hidden**. Because they are yak rows, every yak key
  works on them, `U`, `W` and `J`/`K` included, and `l` / `Enter` shows the yak
  in the pane with the tree still beside it.
- **Collapse**: `Space` folds a shed's yaks into a `▶ N` count on its row;
  the state is remembered like a yak's. An idle shed (no claim, no open ask)
  starts folded, so old workers stay one line each; `Space` opens it, and that
  is remembered too (a busy shed is keyed `shed:<name>` when folded, an idle
  one `shed-open:<name>` when opened).
- **Search**: `/` keeps the yaks that match and the sheds that have one, or
  whose name matches (then with no yaks below it unless some match). The
  drawer's facets narrow the yaks the same way, every status included by
  default.
- **The tab count** is the number of sheds that want a look now (active, stale,
  or asking) among the rows the query and the drawer keep.
- **The shed's pane** (`l` on a shed row) starts with where the shed's code is,
  when its latest `checkpoint` note names a branch (`branch work/walk-1 @
  47076b0 (9m ago)`, read from the note, never fetched; `yaks commits <id>
  --fetch` lists the branch's commits). Then it counts the shed's yaks by part
  (`Yaks: 1 shaving · 1 recent`); the yaks themselves are the rows under the
  shed in the list, not repeated in the pane. Step to a yak with `J` to see it
  in the same pane; answer an ask with `a` on it, as for any other yak.
- **Refresh**: the scan reads the farm in the background, when the tab opens,
  every 10 seconds while it is shown, and on `Ctrl-R` (it never fetches). The tab
  row's right edge says `scanning…` or `scanned 4s ago`. The UI never waits on
  it.
- `y` copies the shed's name (the `YAKS_ACTOR` to pass to a worker's commands).

![yaks TUI Sheds tab](assets/tui-sheds.svg)

![yaks TUI Sheds tab with a shed's detail](assets/tui-sheds-detail.svg)

![yaks TUI Sheds tab with one of its yaks open](assets/tui-sheds-yak.svg)

# Opening on one thing

`yaks tui --open <link>` (`--yak` is the same flag) starts with the pane filling the screen: no tab
row, no list. It is for the request that is about one yak (answer an ask, read what an agent just
did, look at a yak someone linked), and for a host that puts the TUI beside or over something else,
where a list would only be in the way.

```sh
yaks tui --open yaks-c701                        # a yak
yaks tui --open 'yaks-c701#2026-12-28t211902z'   # one of its notes: the pane lands on it
yaks tui --open '/doks/design/x.md#risks'        # a dok, at a heading
yaks tui --open 'code:src/main.rs#L10-L14'       # lines of a file of the code repository
yaks -C <checkout> tui --open <id>               # a yak of another farm
```

`<link>` is anything `yaks peek` reads: a yak or a note of one, a farm path, an attachment,
`commit:<sha>`, a code file or a range of one. What the pane cannot show (a URL, a place in another
repository) and what is not there is an error on stderr, exit 1, before the terminal is taken.

It is the ordinary TUI with the list out of sight, so the pane's keys work as they do beside a
list: follow a link (`Enter`), `o` and `i`, `#` to go to any yak, the editors, `a` to answer. What
differs:

| Key | In the single-yak view |
|---|---|
| `Esc`, `q` | Leave. `Esc` peels a selection and the search first, and closes a document you followed from the yak back to the yak, as always; on the yak itself, or on a document it was opened on, it leaves. |
| `e` | **Expand**: bring the tabs and the list back around the subject, as if you had opened it from the list (the cursor is on the yak when the view lists it; `Esc` is then the full TUI's, back to the list). In the other panes `e` says it is already the full TUI. |
| `J` `K` `{` `}` `s` `f` | What is about the list (next and previous yak, the views, widen, the filter drawer) says so and does nothing; `e` first. `B` (what points at the yak), `#` (go to any yak) and `/` (find in the pane) work, and stay in the view. |

The pane owns its yak, so it stays on it when the yak changes: shear it, or let an agent shear it
while you look, and it leaves the default list without the pane moving to another yak. `o` goes
back through what you followed from the subject and stops there.

`--view <name>` is the same idea for a list: `yaks tui --view inbox` starts on the Inbox tab, `--view shaving` on Shaving. It takes a view's name or key in any case, with or without its icon (`inbox`, `Hairy`, `status:hairy`, a view you saved), the names `yaks view` lists; an unknown one is an error that lists them, before the terminal is taken. With `--open` it is the list `e` brings back around the subject.

It combines with `--headless` and `--embed`, so a host can paint the single-yak view: `yaks tui
--embed --open yaks-c701 --size 60x24`.

![yaks TUI single-yak view at 62 columns](assets/tui-solo.svg)

After `e`, the same yak with the tabs and the list around it:

![yaks TUI after e: the list beside the yak](assets/tui-solo-expanded.svg)

# Embedding the TUI

`yaks tui --embed` runs the TUI for another program to paint: the same actions on stdin as
`--headless` (`key j`, `key C-x`, `type ...`, `click col row`, `scroll ...`, `resize w h`, `quit`;
toque's README lists them), and on stdout one JSON object per line, in toque's embed stream
(`toque.embed.v1`):

```text
{"type":"hello","protocol":"toque.embed.v1","width":110,"height":24,"formats":["ansi-lines"]}
{"type":"frame","seq":0,"width":110,"height":24,"cursor":null,"state":"focus=list · view=…","lines":["\u001b[0;2m 📖 Doks (216) …", …]}
{"type":"event","name":"open","detail":"https://example.com"}
{"type":"event","name":"exit","detail":""}
```

- `hello` comes once and names the protocol and what it sends (`formats`); a host that does not
  speak it should stop.
- A `frame` follows every action. `lines` is one string per row, SGR escapes and text, at most
  `width` cells wide (trailing unstyled blanks are dropped: pad). `state` is the line the text
  snapshot's header shows. `cursor` is `null`: the TUI draws its own cursors.
- An `open` event is what the TUI does in place of launching a browser or viewer: a link or file
  it was asked to open goes to the host, which is at the machine the person is at. `exit` ends the
  stream. A bad action is an `error` object, never a text line.
- Writes made from an embedded TUI commit as `--headless` ones do, one after another, not on the
  background worker the full-screen TUI uses.

The [Pi extension](pi.md) paints it in an overlay (`/yaks --in overlay`). It is not a standard: it is the
narrowest thing a host needs from a ratatui app, with the structure other hosts' protocols share
(a handshake, a frame per action, out-of-band events).

# Screenshots

These are generated headlessly: the [`toque`](https://github.com/joelgwebber/toque) crate
drives the TUI into an in-memory ratatui buffer and renders it to a self-contained
color SVG (`toque::render_to_svg`). They are deterministic and regenerate with the
UI (no live-terminal capture), via:

```sh
cargo test -p yaks docshots -- --ignored   # writes docs/assets/*.svg
```

For one frame of a live state (evidence for a yak, say), end a headless script with `svg <path>`
(or `png <path>`): `printf 'key j\nsvg target/x.svg\nquit\n' | yaks tui --headless`.
A script can use the mouse too, at 0-based cells (`col row`): `click`,
`dclick`, `drag c1 r1 c2 r2` and `scroll up|down|left|right col row [n]` reach
the same handler a terminal's mouse does, so a mouse change gets a real frame
(toque's README lists the actions).

`docshots_session` (same command, it matches the filter) also scripts a real protocol
session (`key Tab`, `key j`, `key l`) and writes `docs/assets/session.txt` (the text
transcript) plus `session-N.svg` for each frame. [toque](https://github.com/joelgwebber/toque)'s
README embeds copies of those frames (as `docs/assets/yaks-session-N.svg`) — refresh them
there when the TUI's look changes.

## Rasterizing an SVG to view it

`yaks render <svg>` writes a PNG with the fonts built into yaks, the same
rasterizer as the TUI's image viewer (see *Svg attachments* above): one command,
no browser, and the same pixels on every machine. It is the lever for an agent
whose file tools only read image files: `yaks render docs/assets/tui-list.svg -o
target/svgcmp/list.png` (2x by default; `--scale`), or an attachment by its link
(`yaks render yaks-1a2b/frame.svg`). A character the fonts lack (CJK, Powerline)
draws as a box.

For a pixel-faithful look at what a browser shows with the system's fonts
(GitHub's rendering of the docs), use a real **browser engine**: headless Chrome
writes a PNG; keep it in a gitignored dir such as `target/`:

```sh
mkdir -p target/svgcmp
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  --headless=new --disable-gpu --force-device-scale-factor=2 \
  --screenshot=target/svgcmp/out.png \
  --window-size=<W>,<H> docs/assets/tui-list.svg
```

`<W>`/`<H>` are the SVG's `width`/`height` (the first line of the file). A higher
`--force-device-scale-factor` yields a crisper image / more pixels to hand an LLM.
To pixel-diff two renders: `magick compare -metric AE a.png b.png /dev/null`.
