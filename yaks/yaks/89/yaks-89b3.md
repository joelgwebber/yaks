---
id: yaks-89b3
title: 'Pi extension: a simpler core: split or full-terminal by default, one command, one settings key, one lookup'
status: shorn
type: feature
priority: 2
created: '2026-12-30T16:09:17Z'
parent: yaks-f43a
tags:
- agent
- pi
---

A simpler core for the Pi extension: a few affordances that behave the same in tmux, Rex and a bare terminal, with the experiments kept but off the main path. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md). Written 2026-12-30 after v0.0.52, from Joel's first pass and what the work so far measured. **A proposal: nothing here is decided until Joel says.**

## Joel's first pass

1. The main affordances open the TUI **full-terminal**, or in a **split** of the user's own multiplexer (tmux, Rex, others) when there is one, so people keep their arrangement and navigation. The overlay stays as an experiment: available, not the default. The toque embed code stays on purpose, to explore other uses in Pi and in Rex blocks.
2. The default is configurable: full-terminal or split, and the split's direction.
3. `/yaks`, `/yaks-view` and `/yaks-tui` are redundant: one command with options.
4. Generalise the completion (mentioned yaks, views) into a lookup like the TUI's `#`, through the same code and a CLI affordance, consistent and fast.

## What was measured (so the proposal rests on facts)

- **Settings can live in Pi's own `settings.json`.** `pi.getSettings()` returns unknown keys: a `yaks` key in `~/.pi/agent/settings.json` and another in a project's `.pi/settings.json` come back **deep-merged** (the project's `direction: left` won, the user's `size: 30` survived), and Pi keeps the key when it rewrites the file. Project settings only apply to a trusted project. Today there are nine `YAKS_PI_*` environment variables (CONTEXT, KEY_VIEW, LINKS, OVERLAY, PANE_CMD, PANE_PERCENT, PLACEMENT, POLL_MS, WIDGET).
- **Every call to `yaks` through the npm launcher costs about 100 ms more** than the native binary (a `node` process): `api` 100 against 11 ms, `inbox` 250 against 128, `context` 379 against 283. The footer's refresh makes four calls (`list --status shaving`, `inbox`, `list --due`, and now the widget's `context`), so about a second of wall time per refresh, every minute and after each `yaks` command the agent runs. `yaks context --json --limit 0` already carries every number the footer shows (shaving = claims + `shaving_others`, awaiting you, for agents, overdue).
- **A lookup per keystroke cannot be a plain CLI call**: native `yaks` is 10 ms for a trivial command but 60 to 280 ms as soon as it loads the farm, and 100 ms more through the launcher. The TUI's `#` is fast because the farm is already in memory. So "fast" means a long-lived process or a cached corpus.
- **The `#` ranking is already on shared pieces** (`query::text`, `query::Rank`, `matcher::Field` in `src/tui/fuzzy.rs` `rank`), but wired to `App`'s rows; extracting a function over plain rows is a modest refactor, not a rewrite.
- **Rex can do what tmux does**: `rex split --label TEXT --json`, `rex block ls --json` (`block_id`, `label`, `window_id`, `placement`), `rex block close`. So "reuse our pane" can behave the same in both.
- **Edge cases found by looking** (checked where cheap): a target that does not exist opens a split that is gone in under 1.5 s, the error unseen (checked in tmux); the pane runs the first `yaks` on the *multiplexer's* PATH, not necessarily the one Pi probed for `--open`; Rex gets no `--cwd`; a tmux pane is reused but a Rex one is not; after compaction the digest message may fall out of the model's context (not checked).

## Proposal

1. **Names.** Placements `split | full | overlay` (accepting today's `pane` and `fullscreen`: 0.0.52 is a day old, so now is the cheapest time to rename). Default order `split, full`; overlay only when named (`--in overlay` or the order). Overlay fixed to the side layout; `center` and `YAKS_PI_OVERLAY` go.
2. **One command**: `/yaks [target] [--in split|full|overlay] [--dir right|left|below|above]`. `/yaks-view`, `/yaks-tui` and the `ctrl+shift+e` default go (one optional, configurable shortcut for `/yaks`, off by default).
3. **One settings key**, `yaks`, in Pi settings (user and project), the environment variables kept only as one-session overrides:
```json
{ "yaks": { "open": { "in": ["split", "full"], "split": { "direction": "right", "size": 40, "reuse": true, "command": null } },
            "footer": { "poll": 60 }, "digest": true, "widget": true, "links": true } }
```
4. **One pane per Pi session, replaced on reopen**, the same in tmux (respawn) and Rex (labelled block: find, close, split again).
5. **Edge cases fixed**: validate the target before opening (the same check `yaks tui --open` makes, shown as a Pi notice, not a vanished split); run the `yaks` Pi probed, by absolute path; `--cwd` for Rex; say when a split could not open.
6. **One read for the footer, the widget and the digest's numbers**: `yaks context --json --limit 0`, replacing four calls. Requires yaks 0.0.52 for the footer (it ships in the same package as the extension). Optionally run the native binary and skip the launcher's 100 ms per call.
7. **Lookup**: `yaks goto <query> --json [--kind ...] [--limit N]` ranks with the `#` picker's ranking (one implementation, extracted from `fuzzy.rs`) and returns rows with a ready-to-open `link`; then `yaks goto --serve` (NDJSON on stdio, the farm loaded once, as `--embed` already does) for per-keystroke speed. The conversation's own mentions stay extension-side and go first. Stage it: the one-shot first (debounced in Pi), `--serve` if it feels slow.
8. **Parked, not deleted**: the overlay and the toque embed view; link rewriting stays unless Joel says otherwise.

## Questions for Joel

1. Names: `split | full | overlay`, `--in`, `--dir`, and the command staying `/yaks`?
2. Settings in Pi's `settings.json` (per user and per project), with env vars as overrides: right home? Or yaks' own user config, so other hosts (Rex blocks) share it?
3. Is requiring yaks 0.0.52 for the footer acceptable?
4. Lookup: `yaks goto`, one-shot first and `--serve` only if needed?
5. Should a new split take focus (today it does) or leave it in Pi?
6. Reuse the pane by default?

#### 2026-12-30T16:28:28Z

*pi-yaks*

**Decided (Joel, 2026-12-30).** (1) Names as proposed: placements `split | full | overlay`, `--in`, `--dir`, one command `/yaks`. (2) General settings go in **yaks' own user config** (`~/.config/yaks/config.yaml`), anything not specifically Pi's; Pi-only ones (footer poll, digest, widget, links, the overlay) stay in Pi's `settings.json` under a `yaks` key. (3) No version compatibility: require the current yaks, force-update. (4) `yaks goto` as a one-shot first and make it fast (Rust startup is the point); a persistent `--serve` only if it really is needed, and then one protocol shared by every feature that needs one. (5) A new split takes focus. A "reasonable direction" option, as the default where possible. (6) Reuse the pane if the multiplexer gives us a stable handle.

**What the facts changed:**
- *The split logic moves to Rust:* with the settings in yaks' config, `yaks open` reads them, finds the multiplexer, validates the target, picks the direction, reuses the pane, and runs `current_exe` (so the pane runs the same binary, and skips the npm launcher). Pi, a shell, and later Rex blocks get identical behaviour. The extension keeps only what is Pi's: the full-terminal handoff and the overlay.
- *Direction `auto`:* Rex's own `auto` is `pane.split direction=auto`, a client (GUI) action that opens a plain shell and needs `-C <client>`; `rex split` has only right, left, above, below. So yaks decides `auto` itself from the shape of the terminal it runs in (`ioctl TIOCGWINSZ` on `/dev/tty` is the anchor pane's own size, on every multiplexer): wide enough, right; else below.
- *Reuse:* tmux pane ids (`%N`) are stable for the server's life, and a pane-scoped user option (`@yaks_open`) marks ours, so the multiplexer holds the state and yaks stays stateless. Rex: `rex split --label`, `rex block ls --json` (`block_id`, `label`, `window_id`), `rex block close`; the block id changes on each open but the label finds it. One yaks pane per window, then, not per Pi session.

#### 2026-12-30T16:28:38Z

*pi-yaks · kind: move · from: hairy · to: shaving · child: yaks-60d4*

moved: hairy -> shaving

#### 2026-12-30T17:32:23Z

*pi-yaks*

Done in code: yaks-60d4 (yaks open), yaks-7088 (the extension on it), yaks-95e2 (yaks goto) are shorn and pushed (99a5c441, fe6a6b8b, 98d685ad; the bug yaks-66a8 found on the way: 09d65b88). yaks-d219 (serve) measured and not needed; discovery's six git processes are yaks-2328. Left open here on purpose: the edge cases this yak listed that are not yet done — the pane runs the multiplexer's first `yaks` on PATH, not the one Pi probed (yaks open runs its own current_exe, so this is fixed for yaks open; checked in real tmux), a pane's edits are attributed to the person (no PI_SESSION_ID), and Rex reuse/`--cwd` is unverified on a live Rex. The state is in doks/design/pi-integration.md. This yak can be shorn once Joel has tried `yaks open yaks-c701` twice inside Rex.

#### 2026-12-31T01:20:30Z

*pi-yaks*

Joel tried `yaks open` twice in Rex: the reuse works, but the direction swapped on a reopen. Fixed in yaks-b2d6 (4f7bb186): the replace splits from the old block and closes it after, verified on an isolated Rex server (the new block takes the old one's slot at any --dir; the old build flipped horizontal to vertical). Remaining edge cases from this yak: a pane's edits are attributed to the person (by design: the pane has no PI_SESSION_ID); the first-open direction still uses `auto` from the pane's shape, which is right for a first open.

#### 2026-12-31T01:20:38Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-31T01:20:38Z

*pi-yaks · kind: change*

Pi extension simplified: yaks open (one placement home), one /yaks command, Pi settings key, one-read footer, yaks goto lookup; no serve mode needed
