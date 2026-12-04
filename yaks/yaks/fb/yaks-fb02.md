---
id: yaks-fb02
title: Navigating backrefs in the TUI + CLI
status: shaving
type: feature
priority: 3
created: '2026-12-04T14:51:16Z'
tags:
- tui
- cli
---

ISTR we have fast affordances for finding backrefs among yaks, doks, et al in our index, but I don't believe we've exposed this anywhere in the TUI. It would be super useful!

Maybe we already do in the CLI? If so, we should be able to leverage that; if not, we should ensure we solve these at the same time.

#### 2026-12-04T14:56:20Z

*herd-backrefs · kind: move · from: hairy · to: shaving · thread: ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJma45IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-04T14:58:21Z

*herd-backrefs*

Claim (herd-backrefs, coordinator). Worker: `tuirefs-1`.

Survey: the CLI already does this: `yaks refs <id> --incoming` (yaks, doks and session notes, through `Farm::backrefs`) and `yaks refs <dok> --incoming` (`Farm::links_to`), both narrowed by the index (`index::lookup::{mentions, links_to}`). The TUI has half of it: `B` (`Cmd::YakBackrefs`, `App::open_backrefs_picker` in `src/tui/handlers.rs`) opens a picker over the *yaks* that point at the selected yak, through `farm::backrefs_in` over `App.all`. It misses:

- the doks and session notes that link a yak (`TaskBackRefs.docs`), which the CLI lists;
- backrefs of a dok, source or session note: `B` is bound on yak rows and the yak pane only, not on Doc rows or in the text viewer.

Scope: `src/tui/handlers.rs` (`open_backrefs_picker`), `src/tui/fuzzy.rs` (`FuzzyPick.only`, `offers_docs`, `rank`, the row badge), `src/tui/keymap.rs` (bind `B` for Doc rows and `Ctx::Viewer`; rename the command if it is no longer yak-only), `src/tui/tests.rs` + snapshots, docs (`docs/tui.md`, `?` help via the binding), and a small shared helper in `src/farm.rs` or `src/index/lookup.rs` if the TUI needs one. Reuse `Farm::backrefs` / `Farm::links_to`; never a second implementation of which files refer to what.

Out of scope: CLI output of `refs` (yaks-bda5 owns `run_dok_refs`); peek-pane changes; going to a reference's exact line unless the existing `Goto` path already supports it cheaply.

Evidence: a toque frame of the `B` picker on a yak that lists a dok row and a session row, and one opened from a dok in the viewer, attached to this yak; a test for each that fails before. Gate `cargo test -p yaks`. Judge: the coordinator at landing.

#### 2026-12-04T14:59:03Z

*tuirefs-1*

Start: Fri Dec  4 14:59:03 UTC 2026
- yaks path yaks-fb02: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/fb/yaks-fb02.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/qw0a2f3h68qr/yaks
