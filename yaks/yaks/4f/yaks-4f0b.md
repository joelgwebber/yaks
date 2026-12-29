---
id: yaks-4f0b
title: '`yaks tui` sometimes ignores a keypress sent in its first seconds (seen with `q`, under tmux)'
status: shorn
type: bug
priority: 3
created: '2026-12-26T20:07:43Z'
tags:
- tui
---

Found while trying the Pi extension ([yaks-b836](/yaks/yaks/b8/yaks-b836.md)): `/yaks-tui` hands the terminal to `yaks tui`, and the first `q` I sent did nothing. It reproduces with no Pi in the loop.

## Repro (tmux, 2026-12-26, yaks 0.0.50)

```sh
tmux new-session -d -s ctl -x 150 -y 36 -c <a farm checkout> 'yaks tui; echo YAKS-EXITED; sleep 20'
sleep N; tmux send-keys -t ctl q; sleep 2
tmux capture-pane -p -t ctl | grep -c YAKS-EXITED     # 1 = it quit
```

One `q`, N seconds after launch, on this farm (about 700 yaks):

| N | quit? |
|---|---|
| 3 | no |
| 4 | yes |
| 5 | no |
| 6 | no |
| 7 | yes |
| 8 | yes |

In a 3-yak scratch farm, N=3: no. A second `q` always quits. So it is neither a fixed startup delay nor only a big-farm effect. The first frame was already on screen when the key was sent.

## Not known

- Whether it happens in a real terminal: tmux `send-keys` may deliver the byte differently from a keyboard.
- Whether it is only `q`: no other key was tried.
- Suspects: input drained at startup (replies to a terminal or image-protocol query), or events dropped while the first load or reload runs. A write from another process while the TUI is open (an external `yaks shave`) was followed by another ignored `q`.

## Done when

A single key sent after the first frame is handled, in tmux and in a real terminal, or the cause is named and this yak says why it stays.

#### 2026-12-27T18:17:33Z

*pi-yaks*

Another data point, with Pi in the loop: in an async handoff to `yaks tui` from a Pi hotkey, the first `q` about 9 s after it started was ignored and the second quit it. See [the research dok](/doks/research/embedding-tuis-across-processes.md#not-checked). Still only seen through tmux `send-keys`.

#### 2026-12-28T16:42:56Z

*pi-yaks*

A data point that narrows it, from the embed work: in `yaks tui --embed` (no terminal: stdin lines and a stream) a key was **never** dropped across every run, and in the embedded Pi view `q` closed it on the first try. The drops were all in the real full-screen TUI under tmux (3 s to 9 s after launch, with and without Pi). So the suspect is the terminal side of startup (replies to terminal queries, or input drained while the first load runs), not the key handler. Still only seen through tmux `send-keys`.

#### 2026-12-28T23:20:58Z

*pi-yaks*

**Root cause found (2026-12-28), no tmux needed.** `ratatui-image` 11.1.0 runs its capability query (`Picker::from_query_stdio`) in a spawned thread that does a *blocking* `io::stdin().read(...)` (picker.rs `query_stdio_capabilities`). The caller waits `QueryStdioOptions::timeout` (2 s) on a channel and, when the terminal has not answered, returns `NoStdinResponse` and carries on, but the thread stays blocked in `read()` on the same stdin. The next byte the person types is read by that thread, not by our event loop; the thread then tries `tx.send(Busy)`, finds the receiver gone, and exits. So exactly one chunk is lost, and the second key always works: this bug's whole signature.

Reproduced in a bare pty that answers no queries (a python `pty` harness; `yaks tui --open yaks-c701`, `q` at various times, release-independent):
- `q` at 1.0 s (during the colour query's wait): buffered, handled at the first frame. Not lost.
- `q` at 2.7 s (during the image query's wait): lost, and a later single `q` is lost too.
- one `q` at 6.5 s or 8.0 s (long after the first frame): ignored. `q` at 6.0 s then 7.0 s: the first ignored, the second quits (exit at 7.02 s).

Same harness, the startup timeline against a terminal that answers nothing: queries are written at 0.23 s (crossterm's keyboard-enhancement probe and DA1), 2.24 s (the colour queries `OSC 10/11`, `terminal-colorsaurus`, 1 s timeout... plus), 3.24 s (ratatui-image's kitty-graphics, DA1, cell size `CSI 16 t`), and the first frame is at **5.3 s**: three timeouts in a row before anything is drawn. Under tmux some of these are answered, which is why the original table (N=3 no, 4 yes, 5 no...) looked random: it depends on which query went unanswered.

`terminal-colorsaurus` does not leave a thread behind (it polls its own tty fd); the lost key is the image query's.

**Options** (not done: it changes startup in every terminal, so it wants Joel's say):
1. *Probe first.* Before the image query, write `CSI 5 n` (a status report, which terminals answer) and `poll(2)` stdin for the reply with the library's own 2 s. No reply: skip the query and use the half-block fallback the query would have ended in anyway, with no thread left behind; a reply: run the full query, which then finishes (its loop ends on the status reply). Same worst-case wait, no lost key; a dead terminal's startup stops paying the second 2 s. About 25 lines in `src/tui/runtime.rs`; test with the pty harness (a `q` at 2.7 s and at 6.5 s must quit).
2. *Fix `ratatui-image`:* `poll` with the remaining deadline before each `read`, so the thread exits at the timeout. Right fix, upstream, but `[patch]` or a vendored copy until it releases.
3. *Do our own query* with crossterm's reader (needs the parser, which is not public).
4. *Skip the query unless the environment names a terminal that answers* (kitty, WezTerm, iTerm2, ghostty...): fastest start, but loses images in terminals we do not list.
My lean is 1, then offer 2 upstream.

#### 2026-12-28T23:21:17Z

*pi-yaks*

Correction to the timeline above (my phrasing was loose). What the pty harness observed against a terminal that answers nothing: queries written at 0.23 s, 2.24 s and 3.24 s, first frame at 5.3 s, so the waits are about 2.0 s (crossterm's keyboard-enhancement probe, made in setup), 1.0 s (the colour queries) and 2.0 s (the image query, whose thread is the one that leaves the lost key behind).

#### 2026-12-29T18:46:51Z

*pi-yaks*

Fixed (the probe, option 1, with the route correction below). Details in the commit.

What the first attempt taught, for whoever touches this next: (1) the pipe-on-fd-0 gate fails, because the library takes termios from fd 0 (so its query fails at once) and crossterm's event reader, made by the keyboard-enhancement probe in `setup()`, has already registered fd 0. (2) In tmux the status report is answered by tmux itself, so a bare probe would have passed and the library's passthrough-wrapped query would still have stranded its thread. The probe is wrapped when the library's own tmux detection says it will be (`Picker::halfblocks().tmux_detected()`, which also sets `allow-passthrough on`).

Measured in tmux (your config: TERM=tmux-256color, allow-passthrough off at the start): installed binary 0 of 8 single `q` quit, fixed 8 of 8, first frame at 2.8 s in both. tmux answers DSR, DA1 and `CSI 16 t` itself and nothing else.

Left: the proper fix is in ratatui-image (poll with the deadline); offer it upstream. Also noted: with a terminal that answers nothing, `yaks tui` shows its first frame after 5.3 s (2 s crossterm's keyboard-enhancement probe, 1 s the colour query, 2 s the image query). The last is now the probe's wait; the other two are unchanged.

#### 2026-12-29T18:46:52Z

*pi-yaks · kind: move · from: hairy · to: shorn*

moved: hairy -> shorn

#### 2026-12-29T18:46:52Z

*pi-yaks · kind: change*

The first key you press after `yaks tui` starts is no longer ignored: in tmux, and in any terminal that does not answer the image query, the first `q` used to do nothing and the second quit.
