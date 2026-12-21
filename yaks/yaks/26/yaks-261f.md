---
id: yaks-261f
title: 'A dok''s Attachments: count and directory view leave out its own .md documents, as attachment list does'
status: hairy
type: bug
priority: 3
created: '2026-12-21T18:40:33Z'
tags:
- tui
- links
---

Left over from [yaks-63b4](/yaks/yaks/63/yaks-63b4.md): `yaks attachment list` now lists through `crate::entries`, as the TUI does, but beside a dok or session note it skips `.md` files at every depth (they are documents of their own), while the TUI's `Attachments: N files` row and directory view (`dirview::count_files`, `entries::count_files`) count and show them. For a yak the two agree (a unit test checks it); for a document `attachment list -r` can list fewer files than the TUI counts.

Make it one rule: `attachments::attachment_files_of` (or a count beside it) is what the TUI's row counts for a document; decide whether the directory view still shows the `.md` documents (they are browsable there, just not attachments).

Also from the same worker: the `#` link picker (`src/tui/linkpick.rs`) offers attachment files only; consider offering attached directories too.
