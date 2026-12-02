---
id: yaks-abdc
title: Reconsider design for moving among tabs while in detail mode
status: shaving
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
