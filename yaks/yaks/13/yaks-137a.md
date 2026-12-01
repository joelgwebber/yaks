---
id: yaks-137a
title: Release v0.0.11
status: shorn
type: chore
priority: 3
created: '2026-09-24T02:30:23Z'
updated: '2026-11-22T00:10:33Z'
verify: cargo test --workspace
---

Cut v0.0.11 to ship the 2026-09-23 UI lightning round. Highlights since v0.0.10: list scrolling moves only as far as needed ([yaks-9009](/yaks/yaks/90/yaks-9009.md)); # go-to-yak picker ([yaks-63f3](/yaks/yaks/63/yaks-63f3.md)); detail pane clamped in width, covering the list on narrow terminals ([yaks-9e59](/yaks/yaks/9e/yaks-9e59.md)); o/i restore detail position ([yaks-28b4](/yaks/yaks/28/yaks-28b4.md)); single-line inputs scroll horizontally + Source field in the form ([yaks-4da6](/yaks/yaks/4d/yaks-4da6.md), [yaks-b0b4](/yaks/yaks/b0/yaks-b0b4.md)); ask/answer spacing + wrapped detail colouring fixes ([yaks-027a](/yaks/yaks/02/yaks-027a.md), [yaks-2d17](/yaks/yaks/2d/yaks-2d17.md)); instant paste via bracketed paste ([yaks-f2aa](/yaks/yaks/f2/yaks-f2aa.md)); slaughter --family + TUI family confirm ([yaks-05da](/yaks/yaks/05/yaks-05da.md)); label normalization + doctor malformed-label check ([yaks-7cb3](/yaks/yaks/7c/yaks-7cb3.md)); rename attachments from the CLI and TUI ([yaks-fe19](/yaks/yaks/fe/yaks-fe19.md), [yaks-a09b](/yaks/yaks/a0/yaks-a09b.md)); mouse support ([yaks-97a2](/yaks/yaks/97/yaks-97a2.md)). Behavior changes: plain CLI slaughter refuses a parent with live descendants; update --source "" clears the source; doctor flags comma/space labels.

#### 2026-09-24T02:30:35Z

*Joel Webber*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-22T00:10:33Z

*herd-files · kind: change · section: none*

No user-facing change (a release: version bump and tag; the release dok carries its contents).
