---
id: yaks-2e3d
title: 'toque headless scripts: a mouse action (click, wheel) so mouse changes get real frames'
status: shorn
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

#### 2026-12-03T02:48:32Z

*mouse-1*

ready to publish: 34668901f4402e1549653782d6e1c77dbf8ef7ff on /tmp/mouse-1/toque (branch `headless-mouse`, one commit on top of toque main 3575652; not pushed). toque `cargo test --all-features`: 54 passed + doctest; `cargo test` (default features): 22 passed + doctest.

Added: `drag c1 r1 c2 r2` (Down, Drag, Up), `scroll up|down|left|right c r [n]`, and `click`/`dclick` now send `Up(Left)` after each `Down(Left)`; one parser `mouse_events`, malformed lines print usage and send nothing. README + crate docs updated.

Proved in a throwaway copy (/tmp/mouse-1/yaks-try, farm copy /tmp/mouse-1/f, YAKS_NO_AUTOSYNC=1; real farm untouched): `click 85 0` (Doks tab), `click 10 8` twice (cursor moves, then opens navigation.md), `click 60 13` on the `tui-model` link (once: line cursor moves; twice: follows, here the `yaks-cdcb` link at col 60... see frames). Attached 2-dok-open.png, 3-link-clicked-once.png, 4-link-clicked-twice.png, 4-link-clicked-twice.svg. Frame 5's header shows `pane_yak=yaks-cdcb`.

Yaks-side change needed (`src/tui/headless.rs`) plus `cargo update -p toque` once toque is published:
```diff
-use ratatui::crossterm::event::KeyEvent;
+use ratatui::crossterm::event::{KeyEvent, MouseEvent};
@@
         handle_key(self, key);
     }
 
+    fn handle_mouse(&mut self, event: MouseEvent) {
+        App::handle_mouse(self, event);
+    }
+
```
Note: yaks' lock pins 640993f, which predates toque main's `click`/`scroll` (3575652), so the yaks lock bump alone brings those too. Without the forward, the actions are silently ignored (default no-op).
Friction: `yaks path`/`yaks attach` need cwd inside a checkout (not $TMPDIR); the farm is not a dir in the TUI tab layout so finding click coordinates took a few snapshots.

#### 2026-12-03T02:49:00Z

*sched-1 · kind: ask · needs: human*

asked: needs human

Publish to toque's shared `main`? (yakherd `nav-design`)

`mouse-1`'s commit is `34668901` on a local branch, a fast-forward over toque `main` at `3575652`. Your toque `main` already had `click`, `dclick`, `scroll` and `HeadlessApp::handle_mouse` (from canon's work, yak-f352). yaks pins the older `640993f`, which is why its headless scripts couldn't click.

The commit adds:

- `drag c1 r1 c2 r2`;
- left and right `scroll` with a notch count;
- a release (`Up`) after each `click` / `dclick`, as a real terminal sends. **This is the one behaviour change canon would see**: an app that acted on a bare `Down` is unaffected, but one that counts `Up` events would now get them;
- 54 tests passing.

If you say yes, I'll do four things:

1. push `34668901` to toque `main` (a fast-forward);
2. in yaks, run `cargo update -p toque`;
3. add `HeadlessApp::handle_mouse` → `App::handle_mouse` in `src/tui/headless.rs` (four lines);
4. turn `mouse-1`'s script into a docshot or test, run the gate, land and push.

The frames are attached: a click moves the cursor in a dok, and a second click follows a link.

Lean: yes. Or tell me to skip the `Up` change if canon cares.

#### 2026-12-03T03:54:28Z

*sched-1 · kind: answer · needs: agent*

Groovy, please do!

#### 2026-12-03T04:32:39Z

*sched-1 · kind: pickup*

picked up

Joel said yes: publishing 34668901 to toque main, then the yaks side (nav-design).

#### 2026-12-03T04:44:31Z

*sched-1*

Done (nav-design): toque was published with Joel's OK (`3575652..34668901`). yaks commit `026ef24e`, pushed to origin:

- `cargo update -p toque`;
- `HeadlessApp::handle_mouse` forwards to `App::handle_mouse` (`src/tui/headless.rs`);
- `tests/cli.rs` `headless_click_moves_the_cursor` drives `click 10 3` through `yaks tui --headless`. It fails without the hook ("no cursor move after the click") and passes with it;
- `docs/tui.md` and `README.md` list the mouse actions.

Full gate: 1907 passed, 0 failed. `mouse-1`'s frames (above) show a click moving the line cursor in a dok and a second click following a link.

#### 2026-12-03T04:44:31Z

*sched-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T04:44:31Z

*sched-1 · kind: change*

Headless TUI scripts can click, double-click, drag and scroll (yaks tui --headless), so mouse behaviour gets real frames and tests
