---
id: yaks-baaa
title: 'Docs: settle the navigation vocabulary (view vs tab, three meanings of pinned, family scope, context rows)'
status: hairy
type: task
priority: 3
created: '2026-12-03T00:38:56Z'
parent: yaks-8697
tags:
- docs
- tui
---

Found while landing [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md)'s batches: the terms drifted, and some still sit side by side in the docs and help.

- **"view" vs "tab".** Pinned views are tabs, and the unpinned ones (Inbox, Due) come from the view picker. Say "view" for the thing and "tab" for its place in the strip, consistently.
- **"pinned".** It now means three things, by Joel's choice: a pinned view (has a tab), the Pinned working set (📌), and a commit-pinned link (`@sha`). The docs should say once, in a glossary line, that they are distinct. Code identifiers still say `star` (`Cmd::YakStar`, `working_set`, `Scope::Starred`), and the `?` popup shows `yak.star` as the command name. Rename the user-visible command name.
- **"family" vs "family scope"** (`F`), and "lone / remaining / all". Defined once.
- **`(context)` rows** in CLI trees vs "dimmed ancestors" in the TUI: one name.

Deliverable: a short glossary section in the restructured docs, plus the `yak.star` → `yak.pin` command rename. Keep `Cmd` variants unless the rename is free; saved `keys:` overrides name commands, so keep `yak.star` as an alias.
