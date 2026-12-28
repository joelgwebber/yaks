---
id: yaks-4f0b
title: '`yaks tui` sometimes ignores a keypress sent in its first seconds (seen with `q`, under tmux)'
status: hairy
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
