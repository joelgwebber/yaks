---
id: yaks-66af
title: 'Field rows: draw sources:, part_of: and superseded_by: entries as titled links, not raw dated paths'
status: shorn
type: feature
priority: 3
created: '2026-12-03T17:32:53Z'
parent: yaks-50df
tags:
- tui
- doks
verify: cargo test -p yaks
---

Joel, 2026-12-03: a dok's `sources:` list is the ugliest in the TUI, where each entry is a full dated path (`sources/2026/12/2026-12-01-5cb3a126-graphicle-readme-docs-commit-081e94e.md`) in the field rows. On GitHub it only overflows inside the frontmatter table's horizontal scroller. Back-burner; no migration needed.

## Tested (nav-design, 2026-12-03, a secret gist, since deleted)

GitHub renders frontmatter as a table of plain text: `[title](/path)`, `[[wiki]]` and maps all show as literal text, and only a bare absolute URL becomes a link. So the stored value stays as it is (the full farm path, which `check`, `peek` and agents read), and this is display only.

## Proposal

- In the TUI's field rows (`detail::field_rows`) and in `yaks show`, draw each `sources:`, `part_of:` and `superseded_by:` entry as the source's **title**, as a link the cursor can follow (Enter / a second click), with the path in the peek pane or status line.
- An entry that resolves to no source keeps its raw text, marked broken, as `doctor` reports it.
- The same for any schema field of type `link`.

Not in scope: a generated `## Sources` block in dok bodies for GitHub. Joel did not take it; re-propose it if GitHub readability becomes a priority.

#### 2026-12-22T00:53:05Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-22T00:53:06Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `fieldrows-1` (claude-sonnet-5-5), base `22c4d627`.

Scope: the proposal in the description, display only, no change to what is stored.

- In the TUI's field rows (`detail::field_rows` and wherever a dok's frontmatter rows are drawn in the viewer) each `sources:`, `part_of:` and `superseded_by:` entry, and any schema field of type `link`, draws as the target's title, a link the line cursor selects and Enter follows (through the existing link follower), with the path in the status line / peek pane as other links show theirs.
- An entry that resolves to nothing keeps its raw text, marked as broken in the style a broken link already has.
- `yaks show` (text output, not `--json`) prints the title with the path after it.
- Docs: `docs/tui.md` where field rows are described; `docs/cli.md` for `show` if it describes the rows.

Out of scope: stored values, a generated `## Sources` block, link completion, `src/markdown_lint.rs`, cross-farm work (worker `farms-1` adds `src/farms.rs` and `yaks farms` in `src/main.rs`/`src/help.rs`).

Evidence: tests for a resolving and a broken entry; a toque headless frame of a dok in the viewer with titled `sources:` rows and the cursor on one, before and after, attached as SVG and looked at as PNG. Gate `cargo test -p yaks`, fmt. Judge: the yakherd, by the frames.

#### 2026-12-22T00:53:26Z

*fieldrows-1*

Start: fieldrows-1.

- date: Tue Dec 22 00:53:23 UTC 2026
- yak file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/66/yaks-66af.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/fgt1zm9dzcf9/yaks`

![fieldrows-before](yaks-66af/fieldrows-before.svg)

![fieldrows-after](yaks-66af/fieldrows-after.svg)

![fieldrows-before](yaks-66af/fieldrows-before.png)

![fieldrows-after](yaks-66af/fieldrows-after.png)

#### 2026-12-22T00:59:45Z

*fieldrows-1*

Milestone: the TUI viewer draws a dok's link-typed fields as titled links.

- `links::titled` (display only) and `Farm::link_title`/`Farm::link_keys`; `detail::field_rows` takes an optional `FieldLinks`; `AttachView::rows` takes the farm.
- Frames attached: `fieldrows-before` and `fieldrows-after` (svg and png) of `doks/research/graphicle.md`; the after frame has the cursor on the second `sources:` entry, the peek pane showing the source and the status line its stored path.

Decision: one row per entry, label on the first, not a `, `-joined row. Rejected: the joined row, which wraps mid-title and cannot hold a cursor per entry.

Decision: a broken entry keeps its raw text, in a new `palette::broken_link` (red, crossed out), and is not a link. Rejected: a link to nowhere (Enter would only show an error). The TUI had no broken-link style yet.

#### 2026-12-22T01:01:54Z

*fieldrows-1*

Decision: `yaks show` is not changed. On a dok it prints the file text verbatim (the `--if-hash` edit round trip reads it), so titling there would corrupt that contract; on a yak the only link-typed fields are in `Other fields:`, which nothing writes today. Rejected: titling the dok text. Say if the yak's `Other fields:` rows should be titled too.

Decision: the yak detail pane's `Other fields:` rows stay raw (`field_rows(.., None)`); only a dok, source or session note viewer passes the link keys.

Follow-up (not done): `detail::field` pads the label to 13 columns, so a longer label (`description:`, `superseded_by:`) runs into its value; the linked rows pad past the label, the other rows are unchanged.

Docs: `docs/tui.md` (detail pane). Snapshot changed on purpose: `doks_tab_dok` (the `sources:` row now shows `pgvector README`). Tests: `link_fields_draw_as_titled_links_and_a_broken_one_keeps_its_text`, and `enter_opens_a_dok_with_its_frontmatter_above_the_body` now expects Tab to land on the `sources:` row first.

Gate `cargo test -p yaks` running; `cargo fmt --check` clean.

#### 2026-12-22T01:11:15Z

*fieldrows-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-22T01:11:46Z

*fieldrows-1*

Gate green: `cargo test -p yaks` exit 0 (no failures in `target/gate.log`), `cargo fmt --check` clean, `yaks verify yaks-66af` PASS. Evidence attached: the `fieldrows-before` and `fieldrows-after` frames (svg and png).

#### 2026-12-22T01:11:47Z

*fieldrows-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAMS95JIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-22T01:11:47Z

*fieldrows-1 · kind: change*

TUI: a dok's sources:, part_of:, superseded_by: and schema link fields draw as titled links, one row per entry, not raw paths; broken entries stay raw and red

#### 2026-12-22T01:12:11Z

*herd-links · kind: landed · commit: c91ccffc1920b7e9e33f30ce7453e7a280c031e9 · source: aec3f67e743b73cad50e6921c5e378e0eaf34e53 · branch: main*

landed: [c91ccffc](https://github.com/joelgwebber/yaks/commit/c91ccffc1920b7e9e33f30ce7453e7a280c031e9) yaks-66af: draw link-typed field rows (sources:, part_of:, superseded_by:) as titled links

#### 2026-12-22T01:12:49Z

*herd-links*

Landing check (yakherd `herd-links`), landed as `c91ccffc`: looked at the after frame (graphicle's five `sources:` as titled links, cursor on one, peek showing the source). Answer to the worker's question: leaving `yaks show` as it is, is right; it prints a dok verbatim for `--if-hash`, so a display rewrite belongs only in the TUI.
