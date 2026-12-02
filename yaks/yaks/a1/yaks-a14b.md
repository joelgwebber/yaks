---
id: yaks-a14b
title: Change "starred" to "pinned"
status: shaving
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
