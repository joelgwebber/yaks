---
id: yaks-ade2
title: Release 0.0.20
status: shorn
type: task
priority: 2
created: '2026-10-17T19:44:47Z'
updated: '2026-11-22T00:10:37Z'
tags:
- release
---

Cut 0.0.20: the readable-markdown arc ([yaks-e9de](/yaks/yaks/e9/yaks-e9de.md)), schema 5 + `yaks migrate` ([yaks-a870](/yaks/yaks/a8/yaks-a870.md)), cross-shed attachments ([yaks-31e2](/yaks/yaks/31/yaks-31e2.md)), the [yaks-48d6](/yaks/yaks/48/yaks-48d6.md) perf fix.

#### 2026-10-17T19:44:47Z

*delta-lead*

moved: hairy -> shaving

#### 2026-10-17T19:45:47Z

*delta-lead*

Version 0.0.20 (Cargo.toml, Cargo.lock, npm/yaks/package.json). The headline since v0.0.19:

- **Schema 5 + `yaks migrate`** ([yaks-a870](/yaks/yaks/a8/yaks-a870.md)): comment headers get a blank line, non-image attachments link as `[x](…)`. Every command but `migrate` refuses a schema-4 farm. This repo's farm is migrated.
- **Readable markdown in the TUI** ([yaks-e9de](/yaks/yaks/e9/yaks-e9de.md) family): CommonMark rendering via pulldown-cmark (hidden markers, reflow, hanging indents, quotes holding nested blocks, tables, task lists, alerts, footnotes), syntax-coloured code with per-block horizontal scroll, source links to repo files (`#L` ranges, pinned commits) opened in `$EDITOR`, 📎/🖼 attachments, link destination in the status bar, one shared palette, comment headers with relative local dates.
- **Editing**: description and comments edit in place in the detail pane (`E` on a body row, `M` for a new comment); the `E` form keeps header fields only; editor markers dim/hide off the cursor line; lists and quotes auto-continue on Enter (edtui fork); no more black editor background.
- **Sheds**: attachments open from whichever shed has them; `yaks attachment <id> [<file>]` ([yaks-31e2](/yaks/yaks/31/yaks-31e2.md)).
- **Perf**: no per-row view rebuild ([yaks-48d6](/yaks/yaks/48/yaks-48d6.md)), memoized rows and detail lines ([yaks-bc30](/yaks/yaks/bc/yaks-bc30.md)).

Gate: full `cargo test --release` (18 suites green), `node npm/yaks/test-mapping.mjs` ok, `yaks doctor` clean, `yaks migrate --dry-run` nothing to migrate.

#### 2026-10-17T19:55:43Z

*delta-lead*

Released 0.0.20. Tag run 39063900243 green: tests, five target builds, publish of all six packages (CI log lists `+ @j15r/yaks*@0.0.20` for all six). All six on the registry by 19:55Z; with a clean npm cache `npx -y @j15r/yaks@0.0.20 --version` prints `yaks 0.0.20`.

#### 2026-10-17T19:55:57Z

*delta-lead*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-10-17T19:55:57Z

*delta-lead*

moved: shaving -> shorn

#### 2026-11-22T00:10:37Z

*herd-files · kind: change · section: none*

No user-facing change (a release: version bump and tag; the release dok carries its contents).
