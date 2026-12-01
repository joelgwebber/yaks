---
id: yaks-7ed9
title: Archive member and directory headers show the farm path (yak/yaks/yak-1a2b/code.zip/...) where an attachment shows yak-1a2b/file
status: shaving
type: bug
priority: 3
created: '2026-11-22T17:20:00Z'
parent: yaks-cdcb
tags:
- tui
---

Seen in the docshots refreshed by [yaks-daa4](/yaks/yaks/da/yaks-daa4.md) (docs/assets/tui-archive-member.svg, tui-archive-tree.svg vs tui-line-range.svg): the viewer header and the 'viewing' line name an archive member as `yak/yaks/yak-1a2b/code.zip/src/lib.rs` and the directory view as `yak/yaks/yak-1a2b/`, while an attachment reads `yak-1a2b/run.log`. The link form is `<id>/code.zip/src/lib.rs`; headers should use it too (one naming rule for places).

#### 2026-12-01T16:51:39Z

*sched-1*

Moved under [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md) by the [navigation design](/doks/design/navigation.md) pass (nav-design, 2026-12-01).

#### 2026-12-01T19:59:05Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
