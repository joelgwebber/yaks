---
id: yaks-2e3d
title: 'toque headless scripts: a mouse action (click, wheel) so mouse changes get real frames'
status: shaving
type: feature
priority: 3
created: '2026-12-01T19:15:23Z'
parent: yaks-cdcb
tags:
- tui
- toque
---

From click-1 on [yaks-4d40](/yaks/yaks/4d/yaks-4d40.md): `yaks tui --headless` scripts cannot click or scroll the wheel, so the frame for a mouse fix had to come from a throwaway test that drives `App::handle_mouse`. Add `click <x> <y>` and `wheel <x> <y> <delta>` (or similar) to toque's script protocol, then `cargo update -p toque`.

#### 2026-12-03T02:40:48Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-03T02:40:49Z

*sched-1*

Claim (yakherd `nav-design`). Owner: worker `mouse-1` (claude-sonnet-5-5). The change is in toque (`github.com/joelgwebber/toque`, `main`, pinned at `640993fb` in yaks' `Cargo.lock`), which canon also uses.

Scope:

- In a fresh clone outside every yaks checkout, on a local branch: add mouse actions to toque's headless script protocol. `click <col> <row>` (left button down and up), `drag <c1> <r1> <c2> <r2>` if cheap, and `wheel <col> <row> <up|down> [n]`. They are delivered as crossterm `MouseEvent`s through the same path keys take into `HeadlessApp`.
- Tests in toque; its README / script docs.
- Do NOT push. The yakherd asks Joel before publishing, because toque's `main` is shared.
- Show it in yaks with a throwaway `[patch]` in a copy of the yaks checkout (never the real `Cargo.toml`): a headless script that clicks a dok row and a link, rendered to a frame (attach), replacing [yaks-4d40](/yaks/yaks/4d/yaks-4d40.md)'s test-only evidence.

Leave the yak shaving with "ready to publish: <sha> on <path>".

#### 2026-12-03T02:41:11Z

*mouse-1*

Started 2026-12-03 02:41 UTC (`date -u`). farm path: see `yaks path yaks-2e3d` (shown below). My top-level: /Users/joel/src/yaks/.delta/worktrees/4ys01z14tq9v/yaks. toque clone: /tmp/mouse-1/toque, branch `headless-mouse`. Yaks try-copy will be /tmp/mouse-1/yaks-try.

#### 2026-12-03T02:42:52Z

*mouse-1*

Progress: toque `origin/main` (3575652, "mouse actions and a hit map") ALREADY has `click`, `dclick`, `scroll up|down` and `HeadlessApp::handle_mouse` (default no-op); yaks' lock pins 640993f, before it. So the yaks-side gap is a lock bump plus a `handle_mouse` forward in `src/tui/headless.rs`. I built on top of 3575652: commit 3466890 on /tmp/mouse-1/toque branch `headless-mouse` adds `drag`, `scroll left|right`, `scroll ... [n]`, and `click`/`dclick` now also send `Up(Left)`. toque tests pass (54 + doc).
Decision: coordinates 0-based (col, row), matching what 3575652 documents and crossterm's `MouseEvent`.
Decision: kept the existing `scroll up|down <c> <r>` spelling (not `wheel`): already on toque main; the count is a trailing [n]; left/right added because yaks handles ScrollLeft/Right.
Decision: `click` now sends Down then Up (a terminal does); canon's handler ignoring Up is unaffected, one that acts on release now works. Flagging for the yakherd since canon shares toque.

![2-dok-open](yaks-2e3d/2-dok-open.png)

![3-link-clicked-once](yaks-2e3d/3-link-clicked-once.png)

![4-link-clicked-twice](yaks-2e3d/4-link-clicked-twice.png)

![4-link-clicked-twice](yaks-2e3d/4-link-clicked-twice.svg)
