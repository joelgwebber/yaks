---
id: yaks-ca1b
title: 'toque: an embeddable stream (styled frames, explicit framing, cursor, events) so a yaks view can live in another process'
status: shorn
type: feature
priority: 3
created: '2026-12-27T18:15:23Z'
tags:
- toque
- tui
---

Today `yaks tui --headless` (toque) prints a text frame after each action, with no colour; the SVG and PNG encoders already walk the styled `Buffer`. To embed a yaks view in another process (a Pi overlay, a Zellij plugin, a Rex block), the missing piece is a **styled, stable stream**, not a new protocol. Findings and a working probe: [Embedding TUIs across processes](/doks/research/embedding-tuis-across-processes.md#proof-of-concept-the-yaks-tui-in-a-pi-overlay).

In toque ([the crate](https://github.com/joelgwebber/toque); fix it there, then `cargo update -p toque`):

- **A styled frame encoder** over the same `Buffer`: ANSI lines (what Pi's `render()` and Zellij's `render` take) and/or a cell list with a style table (what a Rex or Neovim-style host wants).
- **An `--embed` stream**: explicit frame boundaries and a version, instead of the text header meant for people.
- **Cursor position and focus** in each frame; `click`, `scroll` and `resize` already exist as actions.
- **Out-of-band events from the app to the host**: quit, open a URL, "I need a real terminal" (an external editor), a title, a status (the program-status idea of [yaks-ffa3](/yaks/yaks/ff/yaks-ffa3.md) as a message). In yaks: a view that does not assume it owns the terminal.

Done when `yaks tui --embed` emits styled frames a host can paint and takes the existing actions on stdin, with a test over the stream, and `docs/tui.md` and `--help` say so.

#### 2026-12-28T02:08:45Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-28T02:29:10Z

*pi-yaks*

Done, in two repositories, **uncommitted in both**.

## toque (`~/src/toque`)

- `format: Format::Embed` in `DriverOpts` (`Format::Text` stays the default) makes a `Session` speak the embed stream: `hello` (`toque.embed.v1`, the sizes and `formats: ["ansi-lines"]`), a `frame` after every action with styled rows as SGR strings, `event` objects, and `error` objects in place of `! …` lines. `Session::start` and `finish` add the handshake and an `exit` event; `HeadlessApp::host_events` lets an app send its own (`open`, `bell`, `title`); `svg` and `png` actions answer with a `saved` event.
- `src/embed.rs` has the encoder: one SGR per style run, wide glyphs counted once, trailing unstyled blanks dropped, JSON escaped by hand (no new runtime dependency; `serde_json` is a dev dependency of the tests). The README has a section on it; it says in so many words that this is not a standard.
- **My first edit was on a stale checkout**: `~/src/toque` was seven commits behind `origin/main` (mouse actions, `svg` and `png` actions, the `theme`, `keys` and `image` features that yaks pins). I stashed, fast-forwarded and re-applied, resolving two conflicts. Worth knowing before committing it.
- 63 tests with all features, clippy clean.

## yaks

- `yaks tui --embed` (implies `--headless`): the TUI as that stream. `App::set_embedded` turns `os_open` into an `open` event for the host. `docs/tui.md` ("Embedding the TUI"), `docs/cli.md` and the `--help` say so.
- Tests: a unit test of the event and of a styled stream, and `embed_stream_from_the_binary` in `tests/cli.rs` (hello, three frames, an error, `exit`). The whole suite: 62 test binaries, 2,061 tests, 0 failed; `cargo fmt --check` and the git-boundary clippy lint clean.

**To land:** commit and push toque first, then `cargo update -p toque` in yaks so `Cargo.lock` points at it (the yaks tree builds today only against the local checkout, through a per-command `--config patch`; no manifest was changed).

Against the real farm: first frame in 596 ms, then 18, 3 and 224 ms for `j`, `Tab` and `Enter`. The Pi side is [yaks-c82a](/yaks/yaks/c8/yaks-c82a.md).

#### 2026-12-28T02:29:10Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-28T02:29:10Z

*pi-yaks · kind: change*

`yaks tui --embed` drives the TUI for another program to paint: the same actions on stdin, and on stdout one JSON object per line with styled rows (`toque.embed.v1`).

#### 2026-12-28T16:42:40Z

*pi-yaks · commit: 2c8393a4a19a27fef42a7674afc2ee750f2f1abe*

Landed on main: toque [61ff601](https://github.com/joelgwebber/toque/commit/61ff601) first, then yaks [2c8393a4](commit:2c8393a4) with `Cargo.lock` moved to it. The gate ran as CI runs it (`--locked`, no patch): 62 test binaries, 2,061 tests, 0 failed.
