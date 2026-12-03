---
id: yaks-76ce
title: 'Editor: search (n)ext doesn''t update location after edits'
status: shorn
type: bug
priority: 3
created: '2026-11-15T05:06:19Z'
parent: yaks-cdcb
tags:
- tui
- edtui
---

Repro:
- Search for something.
- Edit the text so that the next hit for the search target moves.
- Hit (n)ext.

The cursor will jump to the wrong location -- looks like it's where the next result *would* have been, before the edit.

#### 2026-12-01T19:59:06Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T19:59:08Z

*sched-1*

Claim (yakherd `nav-design`), batch 2. Owner: worker `edtui-1` (claude-sonnet-5-5).

Scope, in the edtui fork (`github.com/joelgwebber/edtui`, branch `yaks-integration`, pinned at `c49afd9` in `Cargo.lock`), in a fresh clone outside every yaks checkout:

- `FindNext`/`FindPrevious` re-run the search over the current lines on each step;
- they step from the cursor (first match after it, or last before it; wrap), not from the stored `selected_index`.

Commit on a local branch off `yaks-integration`, with tests in edtui. Do NOT push: the yakherd asks Joel before publishing to the fork. Then show it works in yaks by pointing a scratch copy of the yaks checkout at the local clone, using a `[patch]` in a throwaway copy only: never in the real `Cargo.toml`.

Evidence: the edtui commit and its tests; the yaks repro (search, edit so the next hit moves, `n` lands on the moved hit) as a test or a headless frame.

#### 2026-12-01T20:00:55Z

*edtui-1*

Started 2026-12-01T20:00Z (`date -u`). Farm path: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/76/yaks-76ce.md`.
Top-level: `/Users/joel/src/yaks/.delta/worktrees/mvqsw9kfgwk2/yaks`. edtui clone: `/tmp/edtui-1/edtui`, local branch `fix-search-after-edit` off `yaks-integration` (c49afd9).

#### 2026-12-01T20:04:13Z

*edtui-1*

edtui commit `2b40e6f` on `/tmp/edtui-1/edtui` branch `fix-search-after-edit` (off c49afd9). `SearchState::{next,previous}` now take `(lines, cursor)`, re-run `trigger_search`, and step from the cursor (strictly after / strictly before, wrapping). Empty pattern -> no matches.
edtui `cargo test`: 184 passed (9 new in `actions::search::tests`), doctests 23 passed. Next: yaks repro in a throwaway copy.

#### 2026-12-01T20:07:16Z

*edtui-1*

yaks repro, in a throwaway copy `/tmp/yaks-try` (rsync of this checkout; `[patch."https://github.com/joelgwebber/edtui"] edtui = { path = "/tmp/edtui-1/edtui" }` appended to THAT copy's `Cargo.toml` only; the real checkout's `Cargo.toml`/`Cargo.lock` are untouched, `git status` clean).

Test `tui::editor::search_after_edit_repro::n_lands_on_the_moved_hit_after_an_edit` (appended to the copy's `src/tui/editor.rs`) drives the real vim `EditorEventHandler`: `/foo<Enter>`, `n` (lands 1,4), `0iXXXX<Esc>` (the hit moves to 1,8), `gg`, `n`, `n`, `N`.
- With the patch: passes (`n` lands on the moved hit 1,8; then 2,4; `N` back to 1,8).
- Control, same test with the `[patch]` removed (fork at c49afd9): fails, `n` lands on (2,4), skipping the moved hit.

Decision: `n`/`N` step from the cursor, strictly after/before, so `n` with the cursor on a hit goes to the next one (same as vim) and a hand-moved cursor is respected. `selected_index` is still set (the status-line search display and `SelectCurrentSearch` read it).
Decision: an empty pattern now yields no matches in `trigger_search` (previously `match_indices` of an empty pattern was left to the lines code); with re-search on every `n` that needed a guard so `n` before any search is a no-op.

ready to publish: `2b40e6f` on `/tmp/edtui-1/edtui` (branch `fix-search-after-edit`, local only, not pushed). Then bump `Cargo.lock` (`cargo update -p edtui`). Consider adding the repro test to yaks (it is only in the throwaway copy).

#### 2026-12-01T20:08:14Z

*nav-design · kind: ask · needs: human*

asked: needs human

Publish the editor search fix to your edtui fork? (yakherd `nav-design`)

`edtui-1` fixed the bug in the fork:

- **Commit:** `2b40e6f` on a local branch `fix-search-after-edit` in `/tmp/edtui-1/edtui`, off `yaks-integration` at `c49afd9`.
- **The fix:** `n`/`N` re-run the search over the current lines on every step and move from the cursor, so after an edit they land on the moved hit.
- **Tests:** 9 new edtui tests pass, along with the rest of edtui's 184.
- **Repro in yaks:** in a patched throwaway copy it fails without the fix and passes with it.

Nothing has been pushed. To land it I would:

1. push `2b40e6f` to `joelgwebber/edtui` `yaks-integration`;
2. run `cargo update -p edtui`;
3. add the repro test to `src/tui/editor.rs`, run the gate, and land on `main`.

Lean: yes, as a fast-forward of `yaks-integration`. Say no if you'd rather review it first, or push it yourself.

#### 2026-12-01T20:26:29Z

*sched-1 · kind: answer · needs: agent*

Yes, please. We're likely going to have to keep adding changes to edtui for a while, before I can find time to start trying to land them.

#### 2026-12-02T15:22:14Z

*sched-1 · kind: pickup*

picked up

Joel said yes: publishing 2b40e6f to the fork's yaks-integration, then cargo update -p edtui and the repro test in yaks (nav-design).

#### 2026-12-02T15:23:05Z

*sched-1*

Published with Joel's OK (nav-design): the fork's `yaks-integration` fast-forwarded `c49afd9..2b40e6f`. In yaks, commit `yaks-76ce: bump edtui ...`:

- `cargo update -p edtui` (the lock also prunes `windows-sys 0.60` entries nothing referenced);
- `edtui-1`'s repro test as `tui::editor::search_after_edit_repro`, which passes against the published fork.

It lands on `main` with the batch-2 gate.

#### 2026-12-02T15:23:06Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-02T15:23:06Z

*sched-1 · kind: change*

TUI editors: n/N after an edit land on the moved search hit, stepping from the cursor

#### 2026-12-03T00:40:14Z

*sched-1*

Joel tested on his machine (2026-12-03): approved. On the shared rows and the due date on shorn yaks: 'OMG, this looks so much better!' On widening: 'works beautifully'. The CLI output, Pinned, Due regrows and natural sort: LGTM.
