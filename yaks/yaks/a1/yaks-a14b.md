---
id: yaks-a14b
title: Change "starred" to "pinned"
status: shorn
type: task
priority: 3
created: '2026-11-13T15:58:10Z'
parent: yaks-cdcb
tags:
- tui
---

Relates to [yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md). This reflects how I've found they're most used in practice.
Make sure to update the keyboard shortcuts appropriately as well.

#### 2026-12-01T16:51:38Z

*sched-1*

Moved under [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md) by the [navigation design](/doks/design/navigation.md) pass (nav-design, 2026-12-01).

#### 2026-12-02T17:10:37Z

*sched-1 · kind: ask · needs: human*

asked: needs human

One collision before renaming Starred to Pinned (yakherd `nav-design`). "Pinned" already means two things in the TUI and docs:

- **A pinned view** is one that has a tab. Inbox, Due and All-before-today are "unpinned (no tab); reach it from the view picker" (`View.pinned`, `docs/tui.md`).
- **A pinned link or document** is fixed to a commit (`/doks/x.png@<sha>`, "a pinned document", `yaks url --pin`). This is part of the link grammar in the skill.

Renaming Starred to Pinned would add a third meaning: "pin a yak to your working set", in a view that is itself a pinned view.

Options:

1. **Pinned, and rename the view one.** Views are "in the tab bar" or not, in the UI, help and docs (`View.pinned` keeps its name in code). Commit pins keep "pinned"; the `@sha` context tells them apart.
2. **Pinned, leave both.** The cheapest option, but three meanings stay.
3. **Keep Starred** and just add the marker in the pane header ([yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md)).

Lean: **1**. The tab-bar wording is plainer anyway. The rename and the 📌 marker go in batch 3 once you pick.

#### 2026-12-02T17:20:48Z

*sched-1 · kind: answer · needs: agent*

2 SGTM. I don't think it's all that confusing.

#### 2026-12-02T20:49:30Z

*sched-1 · kind: pickup*

picked up

Joel chose option 2: rename Starred to Pinned and leave the other two uses of 'pinned' as they are. Queued for the next batch with yaks-3a2a (nav-design).

#### 2026-12-02T21:17:13Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-02T21:17:16Z

*sched-1*

Claim (yakherd `nav-design`), batch 4. Owner: worker `pin-1` (claude-sonnet-5-5), base `21318005`. This covers [yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md) too; shear both.

Scope (Joel chose option 2: rename, leave the other two meanings of "pinned" alone):

- The Starred view becomes **Pinned** everywhere a person reads it: the view name and icon (📌), the `*` help lines (`YakStar` and friends: "Pin / unpin (Pinned view)"; keep `*` as the key, and keep `Cmd` names unless renaming is trivial), notifications, `docs/tui.md`, `README.md`, skills.
- The row badge becomes 📌. The badge glyph should be one constant; if it is not, make it one, because `rows-1` is reworking the row renderers in parallel and will use it.
- A saved views file naming the old view keeps working: the stored view key `working-set` stays, so nothing on disk changes.
- [yaks-3a2a](/yaks/yaks/3a/yaks-3a2a.md): the pane header (`render::pane_header` / `PaneHeader`) shows 📌 for a pinned subject, for yaks, doks and places alike.

Out of scope: list row layout ([yaks-60ad](/yaks/yaks/60/yaks-60ad.md), `rows-1`: touch only the badge constant in the row code); the view table in `view.rs` beyond the Pinned row's name and icon; widening ([yaks-728e](/yaks/yaks/72/yaks-728e.md), `widen-1`); Due ([yaks-bdfb](/yaks/yaks/bd/yaks-bdfb.md), `due-1`).

Evidence: a test that a pinned yak's pane header shows the marker; frames of the Pinned tab and of a pinned yak's pane (attach); a grep showing no user-facing "Starred"/"star" is left (code identifiers excepted); snapshots named; gate; fmt.

#### 2026-12-02T21:18:02Z

*pin-1*

Start (pin-1).

- date: Wed Dec  2 21:17:57 UTC 2026
- yak file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/a1/yaks-a14b.md`
- top-level: `/Users/joel/src/yaks/.delta/worktrees/py8t5n1z2epr/yaks`
- base commit: `213180052fcdd176ef44bcb7785d0c6300d0451e`

![pin-tab](yaks-a14b/pin-tab.png "Pinned tab (130x32): tab bar 📌 Pinned (1), one pinned yak, row ends in 📌")

![pin-pane](yaks-a14b/pin-pane.png "A pinned yak's pane: 📌 at the right end of the pane header, tab 📌 Pinned (1)")

![pin-pane](yaks-a14b/pin-pane.svg "SVG source of the pinned yak's pane frame")

#### 2026-12-02T21:26:05Z

*pin-1*

Progress (pin-1): code, docs and snapshots done; gate running.

- `render::PIN` (`\u{1f4cc}`) is the one pinned marker: tab icon text lives in `view.rs` (`📌 Pinned`), row badge (`render.rs` yak row, `doks_tab::entry_row`/`place_item`) and `pane_header` all use the constant.
- `*` help lines, notifications (`pinned x` / `unpinned x`), `docs/tui.md` (section renamed `## Pinned`) updated. README and the skills had no "star" text.
- Stored view key `working-set` and `working_set.json` unchanged; `Scope::Starred` stays as a code identifier (its stored string `"starred"` in saved views is untouched).
- Test: `a_pinned_yaks_pane_header_shows_the_marker`.
- Snapshots: `pinned_marker_and_tab_bar` (renamed from `starred_marker_and_tab_bar`), all tab-bar snapshots in `src/tui/snapshots/` (⭐ Starred -> 📌 Pinned), `tests/snapshots/cli__headless_session.snap`, `docs/assets/*.svg` and `session.txt` regenerated with docshots.

Decision: kept the `Cmd::YakStar` name, `toggle_star`, `is_starred`, `Scope::Starred`, `SortKey::Star` and `working_set` as code identifiers; renaming them is churn in files `rows-1`/`widen-1` are editing and changes no user-visible text. Rejected: a full identifier rename.

Decision: the stored `Scope` string `"starred"` stays, because renaming it would break saved custom views that use that scope. Rejected: renaming plus a read-alias.

Decision: one constant `render::PIN` in `render.rs`, used by the pane header, yak row, and Doks rows; rejected a separate constant per surface.

Decision: one existing test (`the_overdue_chip_counts_open_late_yaks_on_every_tab`) now uses width 117 instead of 118 for the "narrow" case, because "Pinned" is a letter shorter than "Starred"; it checks the same behaviour at the shifted threshold.

#### 2026-12-02T21:27:42Z

*pin-1 · kind: verify · result: fail*

verify: `cargo test --workspace` -> FAIL (exit 101)

#### 2026-12-02T21:48:01Z

*pin-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-02T21:56:29Z

*pin-1*

Summary (pin-1): the Starred view is now Pinned.

- `yaks verify yaks-a14b`: PASS (second run; the first failed only on `cli__headless_session.snap`, whose 72-column tab bar now fits one more character of `Pinned (`, snapshot updated).
- After the PASS I changed only three doc comments (`tui.rs`, `view.rs`) and one test comment (`tests.rs`), then re-ran `cargo build --release`, `cargo fmt --check` and the pinned tests.
- Test: `a_pinned_yaks_pane_header_shows_the_marker`. Frames attached (Pinned tab, pinned yak's pane).
- Snapshots changed: `pinned_marker_and_tab_bar` (renamed), every tab-bar `.snap` in `src/tui/snapshots/`, `tests/snapshots/cli__headless_session.snap`; `docs/assets/*.svg` and `session.txt` regenerated.

#### 2026-12-02T21:56:36Z

*pin-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJLjZpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-02T21:56:36Z

*pin-1 · kind: change*

The Starred view is now Pinned: 📌 tab icon and row badge, `*` help and notifications say pin/unpin; the stored view key and saved views files are unchanged

#### 2026-12-02T21:57:03Z

*nav-design · kind: landed · commit: 7b687fe43d8276695190789c121922b2962b6381 · source: d6f748d3478f104307179fa4634a67a4a9c77dc2 · branch: main*

landed: [7b687fe4](https://github.com/joelgwebber/yaks/commit/7b687fe43d8276695190789c121922b2962b6381) yaks-a14b: rename the Starred view to Pinned (📌), and show 📌 in the pane header of a pinned subject

#### 2026-12-02T21:57:40Z

*sched-1*

Yakherd check (nav-design): landed as `7b687fe4`. I looked at `pin-pane.png`: the tab reads `📌 Pinned (1)`, and the pinned yak's pane header ends in 📌. `render::PIN` is the one glyph, and the stored key `working-set` is unchanged. fmt is clean; the full gate runs with the rest of batch 4. Note: the worker edited comments after its gate PASS; the batch gate covers it.

#### 2026-12-03T00:40:12Z

*sched-1*

Joel tested on his machine (2026-12-03): approved. On the shared rows and the due date on shorn yaks: 'OMG, this looks so much better!' On widening: 'works beautifully'. The CLI output, Pinned, Due regrows and natural sort: LGTM.
