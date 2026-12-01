---
id: yaks-fbb0
title: 'TUI phase 2: a command table for keys; help and hint generated from it'
status: shorn
type: task
priority: 2
created: '2026-11-03T03:46:31Z'
updated: '2026-11-03T04:10:23Z'
parent: yaks-947a
tags:
- tui
---

Phase 2 of [the design](/doks/design/tui-model.md#5-keys) (part of [yaks-0ac1](/yaks/yaks/0a/yaks-0ac1.md)): every key binding moves into one command table (named commands, a context, default keys, a help line), dispatched in layers, with the `?` overlay and the bottom hint generated from it. A refactor: no key changes meaning.

#### 2026-11-03T03:47:41Z

*herd-tui*

kind: move
from: hairy
to: shaving
thread: ksQQAxHGlH5JRk2_BHzLBG1rrJLOAC-kJZIBxBCA0aLJyrhJPreUvVwLftHG
---

moved: hairy -> shaving

#### 2026-11-03T03:48:20Z

*herd-tui*

Claim (yakherd herd-tui): worker `keys-1` (Sonnet 5.5), from main at `9a8c7b4`.

**Task.** A pure refactor: every key binding of the non-modal surfaces moves into one command table, and the `?` overlay and bottom hint are generated from it. No key changes meaning.

**The table: a new `src/tui/keymap.rs`.**

- `enum Cmd`: one variant per action, each with a stable dotted name (`Cmd::name()`), such as `move.down`, `view.next`, `nav.back`, `yak.state`, `doc.edit` and `farm.sync`. Keep an `ALL` list for tests.
- `enum Ctx`: today's surfaces as they are (`List`, `Detail`, `Viewer`, `Image`, `Wiki`, `Sheds`, `ShedDetail`). Later phases collapse them; do not anticipate that.
- `Binding { ctx, keys, cmd, help, hint }`: keys match a `KeyCode` plus modifiers. A static table, and `lookup(ctx, &KeyEvent) -> Option<Cmd>`.
- `App::run_cmd(cmd, key)`: one match from `Cmd` to the existing `App` methods. An arm body that is more than a call becomes a small method.

**Dispatch.** These handlers become "work out the ctx, look up, run":

- `handle_key_inner` (list and detail arms), in `src/tui/handlers.rs`;
- `handle_sheds_key` and `handle_shed_detail_key`, in `src/tui/sheds_tab.rs`;
- `handle_wiki_key`, in `src/tui/wiki_tab.rs`;
- the non-find part of `handle_attachment_key` (the `find_box` path stays as it is), in `src/tui/handlers.rs`;
- `handle_image_key`, in `src/tui/imageview.rs`.

Modifier arms (Shift-↑↓, Ctrl-N/P, Ctrl-C) are bindings with modifiers. Conditional arms stay one command each, keeping their condition in the body: Esc peeling, `h` (scroll or back), Enter (yank or follow), `S` (bulk or single), `y` (yank or copy).

**Help.**

- `help_hint()` is generated from per-binding hint labels. Its output must be byte-identical to today in every context, because it appears in nearly every snapshot. The dynamic filter hint may stay a special case.
- `help_content()` is generated from the table: a section per context, each binding's key label and help line, plus the explanatory rows that are not bindings (text file, farm links, peek, image, mouse) as a static extras list in the same module. The help overlay's snapshot and the help test in `tests.rs` may change; no other snapshot may.

**Out of scope.**

- Modal overlays: everything else `handle_overlay_key` dispatches (editors, pickers, the drawer, create, help, cmdline, fuzzy, search and find boxes).
- `src/tui/mouse.rs`.
- The outer `handle_key` wrapper and the search-commit toast: worker `notify-1` owns those ([yaks-cc16](/yaks/yaks/cc/yaks-cc16.md)).
- Any change to what a key does.
- Anything else: `yaks ask yaks-fbb0`.

**Evidence.**

- `cargo test --workspace` passes, and `git diff --stat -- src/tui/snapshots/` shows only help-overlay snapshots changed.
- New tests in `keymap.rs`:
  - no two bindings in one ctx share a key;
  - every `Cmd` in `ALL` is bound at least once;
  - every binding with help text appears in `help_content()`;
  - each ctx's generated hint equals today's literal, copied into the test as a fixture.
- Attach the new `?` overlay as a headless frame (`yaks tui --headless`, press `?`).
- Add `keymap.rs` to the `Layout` list in `AGENTS.md`.

**Judge.** herd-tui at landing.

#### 2026-11-03T03:52:27Z

*keys-1*

Start: Tue Nov  3 03:52:26 UTC 2026. Farm path: /home/user/.local/share/yaks/farms/yaks-b0f8dcf9/.yaks/yaks/yaks/yaks-fbb0.md. Checkout: /home/user/yaks-3.

[help-overlay-frame](yaks-fbb0/help-overlay-frame.txt)

#### 2026-11-03T04:03:05Z

*keys-1*

Milestone: the table, dispatch and generated help/hint are in; `cargo test --workspace` passed on the first full run except the two help-overlay snapshots (accepted; `git diff --stat -- src/tui/snapshots/` lists only those two). The hint fixtures pass unchanged, so the hint is byte-identical in all five contexts.

Decision: `Cmd` is one intent, not one handler. `move.down`, `pane.back`, `pane.enter`, `pane.open`, `row.copy`, `list.refresh`, `item.next`, `view.revert`, `yak.state` and `yak.edit` are one command bound in several contexts, and the arm picks the target from the ctx. Rejected: one variant per surface and key (about 150 variants, and it loses the design's "movement keys move whatever has focus").

Decision: `run_cmd(ctx, cmd)` instead of the spec's `run_cmd(cmd, key)`. Every arm that read the key (o/i, Shift-Up/Down, Ctrl-N/P, the pairs) became its own command, so `key` is never read; the ctx is needed for the ctx-picked targets. Callers already hold the ctx from `lookup`.

Decision: the text viewer and the image viewer run their commands in their own methods (`run_viewer_cmd` in handlers.rs next to the `AttachView` code it borrows, `run_image_cmd` in imageview.rs), reusing the shared `Cmd` names. Rejected: one giant `run_cmd` match, because the viewer arms borrow `v.nav` and the rendered rows together. The viewer's find box path in `handle_attachment_key` is untouched.

Decision: matching is by key code and the modifiers a binding names (all must be held); extra modifiers are ignored and a binding that names modifiers is tried first. That is what the old `match k.code` did (Ctrl-j still moves, upper-case letters arrive with Shift, Ctrl-C beats `c`). Rejected: exact modifier match, which would change what keys do.

Decision: `ShedDetail` repeats the sheds' shared keys (q, Tab, v, #, ?) with no help line, rather than layering ShedDetail over Sheds. A layered lookup would let `l`/Right fall through to "show the shed" in the detail, which is a no-op today.

Decision: `S` is one `yak.state` in the list and the detail (bulk only in the list when rows are marked), and `E` one `yak.edit` (at-cursor edit in the detail). Behaviour as before.

Decision: the hint is a per-binding `Hint` (`None`, `Text`, `Filter`); `Filter` is the drawer binding's slot, filled by `help_hint` with the active-filter variant. Hint order is table order, so within a ctx the hinted bindings sit in hint order.

Decision: `help_content` now has a section per ctx (every helped binding on its own line: more rows than before, the overlay scrolls) and static `EXTRAS` for rows that are not bindings (editor keys, files and links, farm chip, mouse). The old hand-written "Movement" and "Edit" sections are gone; the Detail section lists its own mirrors of the list's edit keys.

Decision: the old unreachable-from-table viewer note "(in viewer)" row is dropped; the Viewer section generates it.

#### 2026-11-03T04:03:12Z

*keys-1*

kind: verify
result: fail
---

verify: `cargo test --workspace` -> FAIL (exit 101)

#### 2026-11-03T04:04:31Z

*keys-1*

kind: verify
result: fail
---

verify: `cargo test --workspace` -> FAIL (exit 101)

#### 2026-11-03T04:05:05Z

*keys-1*

kind: verify
result: pass
---

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-03T04:05:18Z

*keys-1*

Summary: pure refactor, `src/tui/keymap.rs` (new) holds `Cmd` (73 dotted-name commands, `ALL`/`name` generated by a macro), `Ctx` (List, Detail, Viewer, Image, Wiki, Sheds, ShedDetail), the static `BINDINGS`, `lookup`, `App::run_cmd`, and the generated `help_hint`/`help_content` plus the static `EXTRAS`. `handle_key_inner` is now "overlay? else surface_ctx, lookup, run_cmd"; `handle_sheds_key`, `handle_shed_detail_key`, `handle_wiki_key` and `handle_image_key` are gone; `handle_attachment_key` keeps only the find-box path and the viewer's commands are `run_viewer_cmd`. Small methods extracted for the arms that were more than a call (`open_detail_pane`, `revert_list_view`, `detail_back`, `detail_peel`, `detail_enter`, `yank_selection_or_copy_id`, `rescan_sheds`, `open_shed`, `reread_wiki`, `revert_wiki_view`).

Evidence:

- Gate `env -u YAKS_DIR -u YAKS_ACTOR yaks verify yaks-fbb0` (fresh TMPDIR): PASS, 865 unit tests + the integration suites.
- The two FAIL notes above are mine and are environment, not the change: the first two runs inherited `YAKS_DIR`/`YAKS_ACTOR` (22 preflight/brief tests discover the real farm) and a reused TMPDIR (`farm_works_from_a_git_worktree...`). Same tree, scrubbed env: PASS.
- `git diff --stat -- src/tui/snapshots/` lists only `help_overlay.snap` and `memo__help_overlay_shows_the_farm_keys.snap`; every other snapshot, including all the bottom-hint lines, is unchanged.
- New tests in keymap.rs: no duplicate key per ctx; every `Cmd` bound and uniquely named; every helped binding is a row in `help_content()`; each ctx's hint equals the old literal (both filter variants); lookup priority (Ctrl-C vs `c`, Shift on upper-case, Shift-Down per ctx, Ctrl-N).
- Headless: `yaks tui --headless` on a scratch farm, `key ?` frame attached (`help-overlay-frame.txt`); l / Esc / Tab walk through list, detail, Wiki and Sheds showed the old hint lines.

Docs: AGENTS.md (Layout adds keymap.rs; the "TUI key" bullet now points at `BINDINGS`/`EXTRAS`), `.agents/skills/land/SKILL.md` (stale `render.rs` pointer). No key changed, so docs/tui.md, README and the other skills are untouched.

Merge note for the yakherd: phase 1 touched `handle_key`, the search toast and `handle_mouse`; my diff to handlers.rs is in `handle_attachment_key`, `handle_key_inner` (tail of the file), `handle_overlay_key` (Image arm), plus two small methods next to `open_help`.

#### 2026-11-03T04:05:18Z

*keys-1*

kind: move
from: shaving
to: shorn
thread: ksQQAxHGlH5JRk2_BHzLBG1rrJLOAD9wu5IBxBCtY3f3KUhDW5IL-PWT3Nbm
---

moved: shaving -> shorn

#### 2026-11-03T04:05:47Z

*herd-tui*

kind: landed
commit: 642be42e60ada6b08c94c1de53cb59c24f92a88b
source: 14245b9f4fa3470f9f4c54c3e4a5c4b9553e9012
branch: main
---

landed: 642be42e [yaks-fbb0](/yaks/yaks/fb/yaks-fbb0.md): TUI command table (keymap.rs) for the non-modal keys; help and hint generated from it

#### 2026-11-03T04:10:23Z

*herd-tui*

Landed by herd-tui: worker commit `14245b9f` as `642be42e` (squash onto phase 1, clean merge).

Checks I ran myself:

- Gate on `642be42e` (`env -u YAKS_DIR -u YAKS_ACTOR cargo test`, fresh `TMPDIR`): 30 suites ok.
- Headless with my own build on a scratch farm: list `j`/`l`/`h`, `S` opens the picker, `?` opens help, Wiki `Enter` opens the viewer and `q` closes it, `q` quits. Sheds `l` behaves as before (no sheds in a scratch farm, same as the 0.0.30 binary).
- Read `keymap.rs`: one table, context-aware commands, generated help and hint; viewer and image keep their own runners for borrow reasons (fine until phase 4 folds them into the pane).