---
id: yaks-c4a8
title: 'Sort keys and titles naturally: v0.0.9 before v0.0.10'
status: shorn
type: bug
priority: 3
created: '2026-12-02T21:15:31Z'
parent: yaks-fe9e
tags:
- tui
- cli
---

Found checking [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md)'s Doks tree: release doks list `v0.0.1, v0.0.10, v0.0.11 … v0.0.2`, because the key and title comparators compare plain text. One `lens::natural` comparator (digit runs compare as numbers) behind `SortKey::Key`, `SortKey::Title` and the final tiebreak.

#### 2026-12-02T21:15:32Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-03T00:40:13Z

*sched-1*

Joel tested on his machine (2026-12-03): approved. On the shared rows and the due date on shorn yaks: 'OMG, this looks so much better!' On widening: 'works beautifully'. The CLI output, Pinned, Due regrows and natural sort: LGTM.

#### 2026-12-03T02:37:41Z

*sched-1*

Done (nav-design): `lens::natural` drives `SortKey::Key`, `SortKey::Title` and the final tiebreak. Test: `keys_and_titles_sort_numbers_as_numbers`. Commit `21318005`, pushed in `ca51198b`. Joel tested it: 'Beautiful.'

#### 2026-12-03T02:37:49Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T02:37:49Z

*sched-1 · kind: change*

Keys and titles sort naturally in every view and in list --sort key/title: v0.0.9 comes before v0.0.10
