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

#### 2026-12-01T19:59:08Z

*sched-1*

Claim (yakherd `nav-design`), batch 2. Owner: worker `name-1` (claude-sonnet-5-5), base `d56ab979`.

Scope: one display name for a place, used by every pane header and the 'viewing' line. It is the link form (`<id>/run.log`, `<id>/code.zip/src/lib.rs`, `<id>/`, `doks/x.md`), never the farm path `yak/yaks/<s1>/<id>/...`. One function produces it from a place or link destination (look first for an existing one in `links.rs` or `locate.rs`); the headers in `follow.rs`, `dirview.rs`, `commitview.rs`, the archive viewer and `render::pane_header` callers use it. Refresh the docshots it changes (`cargo test -p yaks docshots -- --ignored`).

Out of scope: list rows ([yaks-60ad](/yaks/yaks/60/yaks-60ad.md), later); `fuzzy.rs` (`pick-2`); `viewmodel.rs`, `view.rs` and `tree.rs` (`lens-1`).

Evidence: a test per place kind (attachment, archive member, attachment directory, dok); before/after frames of an archive member header (attach); docshots re-rendered; gate; fmt.

![before-archive-member](yaks-7ed9/before-archive-member.svg "Before: archive member header and 'viewing' line show the farm path")

![after-archive-member](yaks-7ed9/after-archive-member.svg "After: both read yak-1a2b/code.zip/src/lib.rs")

![before-archive-member](yaks-7ed9/before-archive-member.png "Before (png)")

![after-archive-member](yaks-7ed9/after-archive-member.png "After (png)")
