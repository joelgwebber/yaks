# yaks in Pi

The `@j15r/yaks` npm package carries an extension for the Pi coding agent. Pi
already runs the [yaks skills](skills.md) and the `yaks` CLI through its bash
tool; the extension puts the farm on Pi's own screen and gives you the yaks TUI
without leaving Pi.

It shows the farm in the footer, hands the agent a digest of the farm when a session
starts, opens the yaks TUI from Pi on a yak, a dok or a view (`/yaks`: in a split beside Pi,
over the conversation, or full-screen, as you choose), and makes the yaks link forms clickable. The extension itself only reads the farm, through `yaks ... --json` and
the farm's own files; the TUI it opens can write, as it always can.

It needs yaks 0.0.52 or later for opening on a yak or a view and for the session digest, and
0.0.51 for the overlay; the footer works with any yaks that has JSON contract 6.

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
`/yaks`, and every 60 seconds, so other actors' work shows up. Set
`YAKS_PI_POLL_MS` to change the interval (`0` turns the timer off).

## What this session is working on

When the session holds a yak, a line per yak appears above the editor, and goes when it does:

```text
 yaks-d7be  Pi extension: inject the `yaks context` digest once per session  · note 2m ago
```

"Holds" is what `yaks context` calls its `claims`: the yaks in `shaving` that this session's actor
moved there, which is `pi:<id>` unless the agent names itself otherwise (`--as`, `yaks whoami --set`:
then they are held under that name and this shows none). The newest note first, three at most and a
count for the rest. It is a widget, so it takes no room when empty and the conversation reflows
around it when not. It is read with the footer, when the agent finishes a run and every minute, so a
yak the agent claims from the bash tool shows up by the end of the run. `YAKS_PI_WIDGET=0` turns it
off. Needs yaks 0.0.52 (`context`).

## `/yaks`: open the TUI on something, somewhere

```text
/yaks                         the whole TUI
/yaks yaks-3217               one yak, alone (the TUI's single-yak view)
/yaks inbox                   a list: inbox, shaving, hairy, due, sheds, all, doks, pinned, or a view you saved
/yaks /doks/design/x.md       a dok;  /yaks yaks-3217#<note>  a note;  /yaks commit:<sha>  a commit
/yaks yaks-3217 --in overlay  and where, for this once
```

What opens is the **native TUI**, so everything it does is there: follow links, answer an ask, edit,
the editors, the mouse. The extension only decides where it appears. A yak is `yaks tui --open
<link>` ([the single-yak view](tui.md#opening-on-one-thing): `Esc` leaves, `e` brings the list
back), a view is `yaks tui --view <name>`; both need yaks 0.0.52, and an older one says so and
opens the whole TUI.

**Completion.** Type `/yaks ` and the menu lists the yaks and doks this conversation mentions,
newest first, with their titles; then the views; then, as you type, any yak by id prefix or by a
word of its title (`/yaks foot`). That is the quick lookup, and it replaces the old link picker,
which drew yaks itself: the TUI draws them now. (The session-start digest names yaks of its own;
they are not counted as mentions.)

**Where.** The first of your list that applies, in this order unless you say otherwise:

| Placement | Where it opens | Applies when |
|---|---|---|
| `pane` | a split beside Pi, 40% wide: the conversation reflows and the TUI has a whole pane (mouse and editors included) | Pi runs in tmux (`$TMUX`) or Rex (`$REX_BLOCK`), or `YAKS_PI_PANE_CMD` is set |
| `overlay` | inside Pi, over the conversation: a panel on the right (`side`, 42% wide) or most of the screen (`center`) | Pi has its interactive TUI and yaks has `tui --embed` (0.0.51) |
| `fullscreen` | Pi steps aside and the TUI takes the terminal; Pi comes back when you quit it | Pi has its interactive TUI |

- `YAKS_PI_PLACEMENT=overlay,fullscreen` is your order: the placements to try, first that applies
  wins, and one you leave out is never used (`none` opens nothing). The default is `pane,overlay,fullscreen`.
- `--in pane|overlay|fullscreen` picks one for a single open; it says so when that one does not apply.
- **Panes.** In tmux a second open reuses the pane (the command is respawned in it) while it lives, and splits
  again once you have closed it. `YAKS_PI_PANE_PERCENT` sets the share (default 40). For another
  multiplexer set `YAKS_PI_PANE_CMD` to its split command with `{cmd}` where `yaks tui ...` goes:
  `YAKS_PI_PANE_CMD='zellij run --direction right -- {cmd}'`, `'wezterm cli split-pane --right -- {cmd}'`.
  In Rex the command is `rex split --split=right --ratio 40 -b $REX_BLOCK -- yaks tui ...`.
- **Overlay.** `YAKS_PI_OVERLAY=center` for the near-full-screen shape. An overlay covers the
  conversation where it is drawn (Pi cannot reflow around it), so the side panel hides the right of
  each long line; a pane does not. Your keys go to the TUI: `q` quits it, which closes the view, and `ctrl+]` closes it without
  asking yaks. A link the TUI opens is opened by Pi, on the machine you are at. The agent keeps
  running underneath, and the footer stays live.
- **Full-screen.** Pi keeps running while it is away: an agent run carries on underneath, and when you
  are back Pi says if one finished meanwhile.

`/yaks-tui` and `/yaks-view` (and `ctrl+shift+e`, `YAKS_PI_KEY_VIEW`, `none` for no key) are the same
command with the placement named: full-screen and overlay.

The footer's segments are the views: `/yaks inbox` is what `1 awaiting you` and `7 for agents` count,
`/yaks shaving`, `/yaks overdue`.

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
