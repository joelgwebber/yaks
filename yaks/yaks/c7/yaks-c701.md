---
id: yaks-c701
title: 'yaks tui --yak <id>: open on one yak''s detail, expandable into the full TUI'
status: shorn
type: feature
priority: 2
created: '2026-12-06T03:35:43Z'
tags:
- tui
---

Many requests are about one yak: answering an ask, reviewing what an agent just did, looking at a yak someone linked. Today that means opening the full TUI (which starts in a list, slow on a big farm) and finding the yak. Add a focused start: `yaks tui --yak <id>` opens with that yak's detail filling the screen.

Agreed with Joel on 2026-12-05 while discussing Rex command-palette actions ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md)), but it needs no Rex: an agent can tell the user to run it, and other harnesses can link to it.

## Behaviour

- Opens straight on the yak's detail, full-screen: no list, no tab row, so the first frame is cheap even on a large farm.
- The normal detail keys work: follow links, answer (`a`), edit, add a note.
- One key expands into the full TUI at that yak (the list around it, the tabs), as if you had navigated there; `o` goes back from anything you follow. `Esc` or `q` from the single-yak view quits.
- A yak that doesn't exist is a clear error before the terminal is taken over.
- Respect `-C`, so a script can open a yak of any farm: `yaks -C <checkout> tui --yak <id>`.

## Questions for the design pass

- `--yak` for a dok too (`--open <id-or-path>`)? Lean: take any farm path, since the detail pane already shows doks.
- How it interacts with the saved session ([yaks-c961](/yaks/yaks/c9/yaks-c961.md)): a `--yak` start shouldn't restore the last session, and should it save one? Lean: don't restore; save only once expanded to the full TUI.
- The expand key: pick it by the key rules in `docs/tui.md` ("Key families and rules").

## Evidence

A toque frame of the single-yak view and one after expanding, attached; `--help`, `docs/tui.md` and the skills updated.

#### 2026-12-26T19:48:32Z

*pi-yaks*

Found while filing [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md): `yaks tui --yak <id>` is already advertised, though the flag does not exist (`yaks tui --yak x` is refused as an unexpected argument, 0.0.50). The text is in the `inbox` command's help (the `--farm` paragraph in `src/main.rs`) and in `docs/cli.md`, both from the cross-farm inbox change. Fix the wording until this lands, or land this first.

A second user: the Pi extension's `/yaks-tui <id>` ([yaks-b836](/yaks/yaks/b8/yaks-b836.md)) wants the same deep link.

#### 2026-12-26T22:21:41Z

*pi-yaks*

A use for the focused mode from the Pi extension ([yaks-f43a](/yaks/yaks/f4/yaks-f43a.md)): a light overlay in Pi lists yaks (shaving, awaiting you, overdue); `Enter` on one should land on exactly this view, full-screen, with `q` back to Pi. That makes the single-yak start the natural "expand" target of every lightweight UI (an overlay in a harness, a palette action in Rex), and it argues for keeping its first frame cheap. The extension already asks `yaks tui --help` for `--yak` before passing it, so it starts using this the day it lands.

#### 2026-12-28T21:19:02Z

*pi-yaks*

This is the keystone of the Pi placement work (design dok, "Placement: where the yaks UI shows in Pi"). `yaks tui --help` today has no launch argument at all (only --headless, --size, --diff, --embed), so each of these waits on it: a multiplexer pane beside Pi (yaks-28d3: `rex split --ratio 40 -- yaks tui --yak <id>`), a Pi overlay (`yaks tui --embed --yak <id>`), and the in-conversation yak links.

From the narrow-width run (target/pi-research/sidebar/, attached to yaks-eb76): the single-yak start should also work at 40 to 60 columns, since that is where it will often live. Enter on a yak already shows the detail over the whole area at 60 columns, and reads well.

#### 2026-12-28T22:53:41Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-28T23:20:57Z

*pi-yaks*

Built and committed locally (not pushed: code lands on Joel's say). `yaks tui --open <link>` (`--yak` is the same flag, so the extension's `/yaks-tui <id>` and the text already in `inbox --help` and docs/cli.md now describe something that exists).

**Shape.** The pane fills the screen: no tab row, no list, no divider column. `<link>` is anything `yaks peek` reads, because `peek`'s parser and `App::open_place` already existed: a yak, a note of one (`<id>#<timestamp>`, the pane lands on it), a dok at a heading, `commit:<sha>`, `code:path#L10-L14`. A URL, another repository's place and anything not there are refused in words before the terminal is taken (exit 1, nothing on stdout; a mistyped yak id says "no such yak"). `peek` and `tui` share one parser now (`cli_link` in main.rs).

**Keys** (design questions answered): `Esc` and `q` leave (`Esc` still peels a selection and the search first, and closes a document followed from the yak back to the yak). `e` expands: the tabs and the list come back around the subject, the cursor on the yak when the view lists it. `e` is free in every pane context, lowercase because it only looks (case rule), same key in both families, listed by `?` and in the bottom hint (`Esc:quit  e:expand`). The commands about the list (`J K { } s f`) say so and do nothing. `B`, `#` and `/` work and stay in the view. `o` goes back through what was followed and stops at the subject. A dok as the subject has nothing under it, so `Esc` there leaves. Answers to the two other design questions: `--open` takes any farm path (docs too); the saved session of yaks-c961 does not exist yet, so nothing reads or writes it; when it lands, this view should not restore or save one.

**Found by tests, not by reading:** the first cut let the pane borrow its yak from the list's cursor row, so shearing the yak (or an agent doing it while you look) left the Hairy list and the pane showed "(no task)" or slid to another yak. In this view the pane now owns its yak (`show_yak_at`); `e` hands it back to the cursor when the list has it. Also `back_to_list()` is called by state resets inside `o`, so it cannot be where "leave" lives: it is on the key path (`detail_peel`) only.

**Not delivered, and the docs do not claim it:** the spec hoped for a cheap first frame on a big farm. Measured on a release build, 1,265 rows: `--headless` 216 ms bare, 205 ms with `--open` (9 runs each; the debug build's 0.75 s against 0.32 s was a debug artifact). The ~200 ms is reading the farm, which both do, and `open_place` builds the rows anyway. A faster start would need a lazy farm load: a different, larger change. Not measured: a farm of tens of thousands of yaks, where building the rows may matter.

**Evidence** (attached): text frames from the real binary (60x24 first frame, after `e` at 150 columns, `B` references picker), the docshots SVGs (docs/assets/tui-solo.svg, tui-solo-expanded.svg: OCR-free, read as text), and the 62-column real-tty run below. I cannot view images, so every check was on text.
- Real tty in tmux (62x28): first frame, `e` (tab row appears, pane covers the list with the chevron), `Esc` (list, cursor on the yak), `q` (exit 0).
- Real Pi 1.12.0 (isolated agent dir, the checkout's extension, this binary): `/yaks-tui yaks-c701` opens the single-yak view, `Esc` returns to Pi with the footer, a bare `/yaks-tui` still opens the full TUI. No extension change was needed: it probes `tui --help` for `--yak`.
- 14 new tests (12 in src/tui/solo.rs: layout, leaving, expand, history, refusals, dok, shear, an outside change, the hint; 2 against the real binary in tests/cli.rs). 11 mutations of the code, each caught by a test (two were not at first: a redundant guard, now deleted, and an assertion that looked after Esc had already cleared the evidence).
- Gate: fmt, the clippy boundary lint, `cargo test --workspace --locked` = 62 binaries, 2,085 tests.

**Not verified:** Rex or any terminal but tmux and a bare pty; the mouse in this layout (the hit map is built from what is drawn, which is why the tab row cannot be clicked, but I did not click); `--embed --open` under Pi's overlay (it combines in the code, not tried in Pi).

**Known, pre-existing, and it bites this view harder:** the first key after startup is ignored (yaks-4f0b), so a quick `q` or `Esc` on open does nothing. Root cause found, see that yak.

[solo-60x24](yaks-c701/solo-60x24.txt)

[solo-expanded-150x14](yaks-c701/solo-expanded-150x14.txt)

[solo-backrefs-100x14](yaks-c701/solo-backrefs-100x14.txt)

![tui-solo](yaks-c701/tui-solo.svg)

![tui-solo-expanded](yaks-c701/tui-solo-expanded.svg)

#### 2026-12-29T18:46:52Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T18:46:52Z

*pi-yaks · kind: change*

`yaks tui --open <link>` (also `--yak`) opens the TUI on one yak, note, dok, commit or code range with no list and no tab row: `Esc`/`q` leave, `e` brings the tabs and list back. Pi's `/yaks-tui <id>` uses it.
