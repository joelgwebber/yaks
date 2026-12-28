# yaks in Pi

The `@j15r/yaks` npm package carries an extension for the Pi coding agent. Pi
already runs the [yaks skills](skills.md) and the `yaks` CLI through its bash
tool; the extension puts the farm on Pi's own screen and gives you the yaks TUI
without leaving Pi.

It shows the farm in the footer, hands the agent a digest of the farm when a session
starts, opens the yaks TUI from Pi (full-screen, or in an overlay), lists the yaks a
conversation mentions, and makes the yaks link forms clickable. The extension itself only reads the farm, through `yaks ... --json` and
the farm's own files; the TUI it opens can write, as it always can.

It needs yaks 0.0.51 or later for `/yaks-view` and 0.0.52 or later for the session
digest; the rest works with any yaks that has JSON contract 6.

## Install

```sh
pi install npm:@j15r/yaks      # the launcher package ships the extension
```

The extension runs the `yaks` on your `PATH` (not the binary inside the
package), so install yaks itself first (`npm i -g @j15r/yaks`). From a checkout,
to try it for one session:

```sh
pi -e npm/yaks/extensions/yaks.ts
```

## The footer

```text
yaks 3 shaving · 1 awaiting you · 2 for agents · 1 overdue
```

| Segment | Counts |
|---|---|
| `shaving` | yaks in `shaving`, by anyone in the farm |
| `awaiting you` | yaks with `needs: human` (an `ask` nobody has answered) |
| `for agents` | yaks with `needs: agent` (an answer or a request nobody has picked up) |
| `overdue` | open yaks past their `due:` |

A count of zero is left out, except `shaving`, so the line shows the extension
is alive. `yaks ?` means a read failed (the farm is mid-sync, or on a schema
newer than this yaks): it clears on the next successful read.

The line is read at session start, when the agent finishes a run, after the
agent runs a `yaks` command in the bash tool, when you come back from
`/yaks-tui`, and every 60 seconds, so other actors' work shows up. Set
`YAKS_PI_POLL_MS` to change the interval (`0` turns the timer off).

## `/yaks-tui`

Opens `yaks tui` full-screen: Pi steps aside, gives it the whole terminal, and
comes back when you quit it (`q`). The footer is re-read on the way back.
Pi keeps running while it is away: an agent run carries on underneath, and when
you are back Pi says if one finished meanwhile.
`/yaks-tui <id>` opens on that yak alone (`yaks tui --yak <id>`, the [single-yak
view](tui.md#opening-on-one-thing): `Esc` back to Pi, `e` for the whole TUI); a yaks older than
0.0.52 says so and opens the full TUI.

## `/yaks-view`

Opens the yaks TUI **inside a Pi overlay** (`ctrl+shift+e`; `YAKS_PI_KEY_VIEW` changes the key,
`none` turns it off). Pi stays on screen around it and nothing is handed over, so an agent run
carries on underneath and the footer stays live. Your keys go to the yaks TUI: `q` quits it, which
closes the view, and `ctrl+]` closes the view without asking yaks. A link the TUI opens is opened
by Pi, on the machine you are at. The view follows the terminal's size.

It needs yaks 0.0.51 or later, which has `tui --embed` ([Embedding the TUI](tui.md#embedding-the-tui)); with an older
one, `/yaks-view` says so and opens the full-screen TUI as `/yaks-tui` does. Not yet: the mouse,
and a yak to open on (`yaks tui --open <id>` exists from 0.0.52; `/yaks-view` does not pass it yet).

## The yaks a conversation mentions: `/yaks-links`

`/yaks-links`, or `ctrl+shift+y`, opens an overlay listing the yaks and farm
documents (`/doks/...`, `/sources/...`) the conversation mentions, newest first,
with how often (`×3`), each yak's state and priority, and `⚠ awaiting you` when
it needs a human. It reads the user's and the assistant's text and custom
messages, and counts only yaks that exist in the farm.

| Key | In the list | In a yak or document |
|---|---|---|
| `↑` `↓` `j` `k` | move | scroll (`space` and `pageDown` page; `g` `G` the ends) |
| `enter` or `l` | read it, rendered as Markdown with its notes | |
| `tab` or `l` | | list what its text mentions (its parent, dependencies, other yaks and doks), then `enter` to read one |
| `t` | open the yak in the yaks TUI (full-screen; Pi comes back when you quit) | the same |
| `o` | open the file in the default app | the same |
| `esc` or `h` | one level back; closes at the top | back |
| `q` | close | close |

`YAKS_PI_KEY_LINKS` sets another key (`none` for no key; the command always
works). Plain `ctrl+<letter>` keys are all taken by Pi, which is why the default
is a shifted one; it needs a terminal that reports modified keys.

## Clickable links

Pi makes only `http(s)`, `mailto` and `file:` links clickable, so the link forms
the `yaks` skill tells agents to write (`[yaks-3217](yaks-3217)`,
`[the design](/doks/design/x.md)`) show as plain text. The extension rewrites
them for display, in the user's and the assistant's text and in custom messages:
a yak id (bare, or as the target of a link), a link to a yak's stored path, and a
link to a farm document become `file:` links to the farm's files. In fullscreen
mode a click opens the file in the default app for `.md`. The message itself,
what the model sees and the session file are unchanged.

Only yaks and documents that exist in the farm are linked, and code spans and
fenced blocks are left alone. `code:` and `commit:` links are not rewritten yet.
`YAKS_PI_LINKS=0` turns this off. Pi shows a link only in a terminal it can tell
supports hyperlinks (OSC 8); inside tmux that needs tmux to forward them, or
`PI_HYPERLINKS=1` / the `terminal.hyperlinks` setting.

## The digest at the start of a session

The first prompt of a session carries [`yaks context`](cli.md#context): one message
with the farm and where it stands against its upstream, who the agent is, the yaks it
holds, what waits on a human or an agent, what is ready and overdue, and what to
read. The agent need not spend its first turns on `whoami`, `inbox` and `next`.

In the transcript it is one folded line (`yaks session start: you are pi:93f39070 · 0
held · 7 for agents · 137 ready · 4 overdue`); `ctrl+o` expands it to the whole text,
which is what the model gets (about 450 tokens). It is a message, so it is stored with
the session and costs nothing again: a resumed session has its digest already, a new
one gets a fresh one, and `/reload` does not repeat it. It is as of the start: the
footer is the live view, and `yaks context` run again is a fresh digest.

It is run as the agent, with the session id in its environment, so the actor in it is
the agent's (`pi:<8 hex digits>`), not your git name. It is information, not
instructions: the text says so, because yak titles are written by people and other
agents. The first prompt waits at most four seconds for it; a slow or failing `yaks`
costs the digest, never the prompt. `YAKS_PI_CONTEXT=0` turns it off.

## Who the agent is

Notes and moves are stamped with an actor. In a Pi session yaks names the
agent `pi:<8 hex digits>` from `$PI_SESSION_ID`, which Pi sets for the agent's
bash tool only (see [Attribution](cli.md#attribution)). So an agent's work is not
stamped with your git name, two sessions are two actors, and a sub-agent is its
own. Your `!` commands and `/yaks-tui` have no such variable and stay yours.
The extension itself needs no code for this: it comes from yaks (0.0.51 or later). A name you choose (`yaks whoami --set`, `YAKS_ACTOR`, `--as`)
still wins.

## When it stays off

- No `yaks` on `PATH`, or no farm for Pi's directory: silent.
- No UI (`pi -p`, JSON mode): silent.
- A yaks older than JSON contract 6 (`yaks api --json`): one warning, then off.
  Upgrade with `npm i -g @j15r/yaks@latest`. A yaks with contract 6 (before 0.0.52)
  works without the session digest.
