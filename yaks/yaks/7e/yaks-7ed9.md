---
id: yaks-7ed9
title: Archive member and directory headers show the farm path (yak/yaks/yak-1a2b/code.zip/...) where an attachment shows yak-1a2b/file
status: shorn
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

#### 2026-12-01T20:24:00Z

*name-1*

Progress 2026-12-01: implemented; full gate running.

Decision: the one name is `links::label` (it already named places for the `viewing` line and the take-out title), taught to read a farm path through the yak layout (`farm_display`, built on `store::yak_path_parts`): a yak's files read `<id>/...`, its directory `<id>/`. `App::doc_name(view)` = `label(doc_link(view))` without the range anchor; every pane header (text, image, dir, commit) and the `viewing`/`browsing` notifications take it. Deleted: the per-viewer naming (`v.target` + hand-built `@sha` pin in `render_attachment`, `format!("{}/", v.rel)` in `render_dir`, `commit:{short}` in `render_commit`; the pin in take-out).

Decision: the range is not in the name; the header already has a `lines a–b` chip.

Docshots refreshed: archive-member, archive-tree, dir-archive, dir-view, image-viewer (the other six the generator rewrote only differed by an unrelated Doks count, reverted). Before/after of the archive member header attached (svg and png).

#### 2026-12-01T20:41:48Z

*name-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-01T20:49:57Z

*name-1*

Summary: `yaks verify` PASS (cargo test --workspace, exit 0; 54 test-result lines ok in my own run too); `cargo fmt --check` clean. Tests: `tui::tests::display_names` (attachment incl. range, archive member, attachment directories incl. one inside an archive, dok, plus `links::label` over raw farm paths). Docs: `docs/tui.md` gains "A place has one name on screen". Docshots re-rendered (5 changed). Not covered: list rows (yaks-60ad), Starred rows.

#### 2026-12-01T20:50:02Z

*name-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIvujZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T20:50:02Z

*name-1 · kind: change*

Pane headers, the viewing line and the take-out title name a place by its link form (<id>/code.zip/src/lib.rs, <id>/, doks/x.md), never the farm path

#### 2026-12-01T20:50:54Z

*nav-design · kind: landed · commit: d1a1f6b8677385318aa5cfbffe74cbe77fc02774 · source: b075d8122357b2457df995bb40d4904d98d2d44a · branch: main*

landed: [d1a1f6b8](https://github.com/joelgwebber/yaks/commit/d1a1f6b8677385318aa5cfbffe74cbe77fc02774) yaks-7ed9: name a place by its link form in pane headers, the viewing line and the take-out title

#### 2026-12-01T20:51:56Z

*sched-1*

Yakherd check (nav-design): landed as `d1a1f6b8`. I looked at the after frame: the header and the viewing line both read `yak-1a2b/code.zip/src/lib.rs`. `links::label` is now the one name (through `farm_display`), and the per-viewer naming code is deleted. The 5 `display_names` tests pass and fmt is clean. Docshot drift (unrelated scenes rewritten over a Doks count) is noted in the worker's friction; [yaks-3ac6](/yaks/yaks/3a/yaks-3ac6.md)'s count change is probably the cause, and the next docshots refresh should take it.
