---
id: yaks-66af
title: 'Field rows: draw sources:, part_of: and superseded_by: entries as titled links, not raw dated paths'
status: shaving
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
