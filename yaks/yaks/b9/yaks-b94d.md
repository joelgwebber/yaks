---
id: yaks-b94d
title: 'Make the core a crate other developers can use: narrow the TUI''s interface, then split the package'
status: hairy
type: task
priority: 3
created: '2026-12-08T13:25:31Z'
tags:
- architecture
---

Make the core usable by other developers, for any purpose (another UI, a
service, a script), without pulling in the TUI. First narrow the interface
the TUI uses, then split the package into crates. Not urgent.

## Where it starts

The architecture family yaks-4df8 layered the code in one crate: no module
edge points up, and the rules are kept by `tests/architecture.rs`. The
crate split (yaks-6b85) was decided no-go *for then*, because a crate edge
would have frozen the TUI's leaks into public API. See
[the design](/doks/design/architecture-boundaries.md) and the yaks-6b85 notes.

Measured at 4d9b7a71: the TUI names 158 distinct core items. Roughly:

- ~60 are the real API: `Task`, `Status`, `Fields`, `Kind`, `Dok`,
  `Address`, `FilterSpec`, the `lens` types, `View`, `Farm` and its
  outcomes, sheds, query results, the index, `SyncState`.
- ~25 are presentation shared with the CLI (`columns`, `tags_display`,
  `weight::human`, `lens::tree`). Some of that is terminal-specific.
- ~70 are leaks, the TUI doing core work itself: the note format (`store::
  parse_notes`, `append_note`, `format_note`, `with_description`, ...),
  farm paths (`yak_rel_dir`, `artifact_dir`, `herd_of`, `locate::farm_file`),
  link parsing and resolution (`links::*`, `locate::{Space, stored_text}`),
  attachment and archive browsing (`attachments`, `entries`), and small
  internals (`actor::resolve`, `layout::classify`, `doks::text_hash`, ...).

## Work

1. Define the surface a client needs, with the TUI as the first client:
   note edits as `Farm` methods, a path and link resolver on the handle, one
   read API for attachments, directories and archives, and the presentation
   helpers split into what is UI-neutral and what is terminal-only.
2. Move the leaks behind it, slice by slice, each green on its own, and add
   a ratchet rule that limits which core modules `src/tui/` may name. The
   allowlist shrinks as the leaks go.
3. Split the package: a core library crate (everything below the
   frontends) and the `yaks` binary (CLI + TUI). Keep `cargo install --path
   .`, the release workflow, the npm packages and the version lockstep as
   they are (the root package stays the binary; the member takes
   `version.workspace = true`). Plan for: the `pub` surface, a
   `test-support` feature for helpers the TUI tests share, `skills.rs`
   staying in the binary (its `include_str!` paths), and the docs that say
   `cargo test -p yaks ...` (AGENTS.md, the land skill, docs/cli.md,
   RELEASING.md). Measure build and test times before and after on an
   idle machine.
4. Decide whether the TUI should also be its own crate, so the binary is a
   thin shell over core + frontends.

Done when a small program outside the TUI can open a farm, read and write
yaks and doks through the core crate's public API alone, and the core crate
does not depend on ratatui, edtui, toque or the image stack.

#### 2026-12-08T13:25:58Z

*sched-1*

Background: yaks-9b82 (thin UI over composable core ops, shorn) and yaks-e741 (the Farm facade the CLI and TUI share, shorn) started this direction; this yak carries it to a reusable crate. Joel, 2026-12-08: wanted eventually, much less urgent than the optimizations (yaks-169f).
