---
id: yaks-73ca
title: 'Docs: one concept page for finding and arranging (lens, views, search, rows), with surface details nested'
status: hairy
type: task
priority: 3
created: '2026-12-03T00:38:56Z'
parent: yaks-8697
tags:
- docs
---

From the [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md) navigation arc (nav-design, 2026-12-03). Every change there updated `docs/tui.md`, `docs/cli.md`, `README.md` and the skills in the same commit, as `AGENTS.md` asks, but the result reads like a changelog: each feature appended where its old text was.

One concept page, "Finding and arranging", written from the [navigation design](/doks/design/navigation.md) as the model. Then each surface's affordances nested under it (this is the restructure [yaks-8697](/yaks/yaks/86/yaks-8697.md) proposes, starting with the area that just changed most). It should cover:

- **The lens:** scope, arrangement (flat, tree, grouped), sort, and family scope. One paragraph and a table of the built-in views as lenses (design §3).
- **Search and opening:** `/` (the query), `s` (widen), `#` (jump), and highlight versus narrow once [yaks-32d1](/yaks/yaks/32/yaks-32d1.md) lands.
- **Rows:** the five columns, display keys, and badges, the same in the CLI and the TUI.
- **The CLI twins** in one table: `--sort`, `--tree`, `--family`, `--group`, `--kind`, `--due`; later `--view` ([yaks-c2db](/yaks/yaks/c2/yaks-c2db.md)).
- **Doc screenshots:** the frames from the arc's yaks are good candidates for docshots scenes: the widened tree, the Doks tree, Sheds grouped with `F`, Due with regrows, and the shared rows in All.

Also fold `docs/tui.md`'s view list (the long "Layout" bullet, which repeats each view's rules) into that table.
