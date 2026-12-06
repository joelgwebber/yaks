---
id: yaks-c961
title: TUI saves its session state, and a bare yaks tui restores it
status: hairy
type: feature
priority: 2
created: '2026-12-06T03:13:33Z'
parent: yaks-9551
tags:
- tui
---

Reopening `yaks tui` always starts in the first tab (All) with an empty history, so every restart means navigating back to where you were. All is also the slowest tab to build on a large farm, so the first frame is janky. Save the session state and restore it.

**Decision (Joel, 2026-12-05):** a bare `yaks tui` restores the most recent session for its farm by default, in any terminal; Rex is not needed. Rex resume ([OSC 7577 child](/yaks/yaks/95/yaks-9551.md)) builds on this.

## What to save

- The full navigation history: `History`'s two stacks and the current `Location` ([history.rs](code:src/tui/history.rs)), which the module says "are not persisted". A `Location` already holds the view, its filter and query, the cursor row by key, scroll, focus and the pane's subject and position.
- The other normally-ephemeral state: the active tab, the open dok and its cursor, whether peek is shown, and anything else a design pass finds that a user would expect back.
- Already saved elsewhere, leave as is: collapsed rows and family overrides ([cache.rs](code:src/tui/cache.rs)), views, drafts.

## Rules

- Per user, per farm, outside the farm (beside the UI cache or in the state dir): never committed.
- Restore through the same clamping `App::restore` does (a gone view falls back, `<id> gone`, a dok re-read from disk).
- Written on quit and on SIGHUP and SIGTERM (a closed tab or a Rex server restart), not only on a clean exit.
- Two TUIs on one farm: the last to save wins for a bare `yaks tui`. Per-instance state is the resume child's concern; design the file so it can hold that later.
- A way to start fresh (a flag such as `--fresh`, or deleting the file), in `--help` and `docs/tui.md`.

## Drafts

Drafts are flushed only on a clean exit today ([drafts.rs](code:src/tui/drafts.rs)). Flushing them on SIGHUP/SIGTERM too is fine here if it falls out naturally; Joel expects to revisit the draft design more broadly, so don't redesign it in this yak.
