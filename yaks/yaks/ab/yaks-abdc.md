---
id: yaks-abdc
title: Reconsider design for moving among tabs while in detail mode
status: shorn
type: idea
priority: 3
created: '2026-11-14T16:12:26Z'
parent: yaks-cdcb
tags:
- tui
---

It appears that, because selecting a tab always selects a yak/dok, switching tabs with {/} in detail mode often *also* changes the detail itself, which is more than a little confusing. A few ideas for resolving this:

- Disable (grey out?) tabs where the current yak/dok *isn't* present. Switching tabs skips to the next one (if any) containing it, and auto-selects it, so that the detail remains consistent.
- Make list-ish views have a "no selection" state, so that tabs can be changed without updating the currently-selected item for details.

#### 2026-11-30T20:40:11Z

*herd-unify · kind: ask · needs: human*

asked: needs human

Design pass (yakherd `herd-unify`, 2026-11-30). What happens today: `}`/`{` with the pane open calls `switch_tab`, which runs `set_view` (cursor to 0) and then `show_selected_row_in_pane` ([yaks-7c6e](/yaks/yaks/7c/yaks-7c6e.md)). So the pane always jumps to the new view's **first row**: switching tabs while reading a yak replaces it with an unrelated one. Since [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md) every row has one identity (`tree::Key`), so "is this subject in that view?" is now a cheap question.

Options:

1. **Follow the subject (lean).** With the pane open, `}`/`{` moves to the next pinned view **that contains the subject in the pane**, puts the cursor on it there, and leaves the pane as it is. Views without it are skipped, and drawn dimmed in the tab strip while the pane is open, so you can see which ones hold it. If no other view holds it, the notification says so and nothing moves. With the list focused (no pane), `}`/`{` behave as today.
2. **Keep the pane, stray the cursor.** The pane keeps its subject (as a pinned subject, like a followed link does today: `PaneAt.pane_yak`), the list switches and its cursor goes to the subject if present, else row 0 with nothing selected. Lets you browse other lists beside an open yak. Cost: a "no selection" list state, which every list key then has to handle.
3. **Today's behaviour, documented.** Cheapest; the confusion stays.

Lean: **1**. It answers the question the tabs actually raise ("where else does this yak show up?") with no new list state, and it's one rule for yaks, doks and sheds alike via `tree::Key`. A follow-on could add 2's browsing later as a separate key if wanted.

Which, or a mix?

#### 2026-12-01T12:14:13Z

*sched-1 · kind: answer · needs: agent*

Strong +1 to (1). That feels clearer and actively more useful to me.

#### 2026-12-01T16:52:28Z

*sched-1 · kind: pickup*

picked up

Option 1 agreed; recorded in the navigation design section 6, ready to build.

#### 2026-12-02T17:11:02Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-02T17:11:03Z

*sched-1*

Claim (yakherd `nav-design`), batch 3. Owner: worker `tabs-1` (claude-sonnet-5-5), base `477857b8`. Joel chose option 1 (2026-12-01T12:14Z).

Scope (`src/tui/viewmodel.rs` `switch_tab` and `show_selected_row_in_pane`, plus tab-strip rendering in `render.rs`):

- With the pane open, `}`/`{` go to the next or previous pinned view whose rows contain the pane's subject (`tree::Key`), put the cursor on it there, and leave the pane as it is.
- Views without the subject are skipped, and drawn dimmed in the tab strip while the pane is open.
- If no other view holds it, a notification says so and nothing moves.
- With the list focused, `}`/`{`/Tab behave as today.
- Use the memoised `view_rows` per view, which [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md) added for counts, so the "does it hold this key" test is cheap.
- It stays one history jump.

Out of scope: everything `arrange-1` owns (`lens.rs`, `view.rs`, `view_rows` and the builders in `viewmodel.rs`, `sheds_tab.rs`, `doks_tab.rs`, `tree.rs`). Touch only `switch_tab`, `show_selected_row_in_pane`, the tab-strip code and the help lines (`VIEW_PANE_NEXT`/`VIEW_PANE_PREV` in `keymap.rs`).

Evidence: tests (skip to the next view holding a yak; a dok; none holds it; list focus unchanged); a frame with the pane open and the tabs dimmed (attach); `docs/tui.md`; gate; fmt.

#### 2026-12-02T17:11:58Z

*tabs-1*

Start: Wed Dec  2 17:11:41 UTC 2026. Farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/ab/yaks-abdc.md. Top-level: /Users/joel/src/yaks/.delta/worktrees/5je9qz0w2sgm/yaks. Reading code now.

#### 2026-12-02T17:23:25Z

*tabs-1*

Milestone: implemented and unit-tested; docs/help and frame evidence next.

- `switch_tab` (viewmodel.rs): list focus is unchanged (one `jump_view`). Pane open goes to `follow_pane_to_tab`: next/prev pinned view whose rows hold the pane's `tree::Key` (`pane_key`: yak, shed, or the viewer's dok/file/image by its link dest, anchor dropped), cursor put on it (collapsed ancestors / collapsed shed opened), pane state preserved, all inside one `App::jump`.
- Cheap membership: `App::view_holds` in memo.rs, a per-view `HeldCache` (set of `tree::Key`, keyed by the same `RowsKey` as `count_cache`, checked against a fresh build under cfg(test)). Calls `view_rows`; does not change it. Ghost rows do not count as holding.
- `render_tabs`: while a pane is open a tab that holds the subject is drawn normal, others dim; active stays reversed.
- No view holds it: notification "no other view has <subject>", nothing moves, no history entry.

Decision: `show_selected_row_in_pane` is removed (its only caller was the pane branch of `switch_tab`); the "empty new view leaves the list" case no longer exists since we only ever land on a view holding the subject.
Decision: a ghost row (dimmed context in a tree) does not count as the view holding the subject; tab counts exclude ghosts too, so dim/lit matches the tab's own count.
Decision: a viewer on a file no view lists (an attachment, a code file) has nowhere to follow: it says so and stays, rather than closing as before.

![tabs-open](yaks-abdc/tabs-open.png "Pane open on yaks-54e9 (Hairy): Shaving, Shorn, Starred, Doks tabs are dim (do not list it); All and Sheds are lit (they do)")

![tabs-after](yaks-abdc/tabs-after.png "After }: skipped Shaving/Shorn, landed on All with the cursor on yaks-54e9 and the pane unchanged")

[tabs](yaks-abdc/tabs.txt "Headless text frames: open, }, {, { (frame 4 = wraps back to Sheds, which lists it)")

#### 2026-12-02T17:34:02Z

*tabs-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-02T17:37:14Z

*tabs-1*

Done. `yaks verify` PASS (`cargo test --workspace`; lib 1521 passed, 0 failed); `cargo fmt --check` clean.

What shipped:
- `}`/`{` with a pane open follow the pane's subject (`tree::Key`): next/prev pinned view that lists it, cursor on it (collapsed ancestors / collapsed shed opened), pane untouched, one `App::jump`. No view holds it: "no other view has <subject>", nothing moves, no history entry. List focus and Tab/`[`/`]` unchanged.
- Tab strip: with the pane open, tabs that don't list the subject are dim; the active tab stays reversed.
- Membership is `App::view_holds` over a per-view `HeldCache` (memo.rs, same `RowsKey` as `count_cache`, asserted against a fresh build under cfg(test)); `view_rows` is called, not changed.
- Docs: `docs/tui.md` (two places), `VIEW_PANE_NEXT`/`VIEW_PANE_PREV` help lines.
- Tests: new `follow_tabs` module (yak skip, cursor lands on subject, followed yak not in list, dok, none holds it, list focus unchanged, dim only with pane open); two old brace tests and one `switch_tab` call rewritten for the new rule.
- Frame cost (release `keystroke_bench`, 800 yaks, 200x100): pane open `j` 4.65 ms/key vs All-tab `j` 4.68 ms, so dimming adds nothing measurable. I added two bench lines (pane open `j`, `}`/`{`).
- Frames attached: tabs-open.png (Shaving, Shorn, Starred, Doks dim), tabs-after.png (after `}`: on All, cursor on the same yak), tabs.txt.

#### 2026-12-02T17:37:15Z

*tabs-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJCLCpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-02T17:37:15Z

*tabs-1 · kind: change*

}/{ with the pane open follow its subject: next/prev view listing it, skipped tabs dimmed, one jump

#### 2026-12-02T17:37:44Z

*nav-design · kind: landed · commit: a7b397ccfbe90c309b859556cccc2035a4d2893b · source: 70703931ed424c1386cf8d9c1f37f15b835453be · branch: main*

landed: [a7b397cc](https://github.com/joelgwebber/yaks/commit/a7b397ccfbe90c309b859556cccc2035a4d2893b) yaks-abdc: } and { with the pane open follow the pane's subject across views; tabs without it are dimmed

#### 2026-12-02T17:38:09Z

*sched-1*

Yakherd check (nav-design): landed as `a7b397cc`. I looked at `tabs-open.png`: with a hairy yak open, only Hairy (active), All and Sheds are bright, and the rest are dimmed. `tabs-after.png` shows `}` skipped to All with the same yak in the pane. `show_selected_row_in_pane` is gone, and "holds this key" is a memoised per-view cache checked against fresh builds under test. Frame cost is unchanged per the keystroke bench. fmt is clean; the full gate runs with `arrange-1`'s landing.

Brief friction to fix next time: a plain `cp -r` of the farm worktree carries its `.git` file, which confuses discovery. Copy without `.git` (or use `git -C <farm> archive`).
