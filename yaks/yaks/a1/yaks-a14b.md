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
