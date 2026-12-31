# yaks in Pi

The `@j15r/yaks` npm package carries an extension for the Pi coding agent. Pi
already runs the [yaks skills](skills.md) and the `yaks` CLI through its bash
tool; the extension puts the farm on Pi's own screen and gives you the yaks TUI
without leaving Pi.

It shows the farm in the footer, hands the agent a digest of the farm when a session
starts, names the yaks the session holds above the editor, opens the yaks TUI on a yak, a
dok or a view (`/yaks`: in a split beside Pi, or full-terminal), and makes the yaks link forms
clickable. The extension itself only reads the farm, through `yaks ... --json`; the TUI it opens
can write, as it always can.

It needs the current yaks (JSON contract 8, `yaks open` and `yaks context`) and does not work around
an older one: it says once that it is too old and stays off. `npm i -g @j15r/yaks@latest` updates both.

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

The footer, the widget below and the numbers are one read, `yaks context --json --limit 0`, made as the
agent. It is read at session start, when the agent finishes a run, after the agent runs a `yaks`
command in the bash tool, when you come back from the TUI, and every 60 seconds, so other actors'
work shows up (`poll`, below).

## What this session is working on

When the session holds a yak, a line per yak appears above the editor, and goes when it does:

```text
 yaks-d7be  Pi extension: inject the `yaks context` digest once per session  · note 2m ago
```

"Holds" is what `yaks context` calls its `claims`: the yaks in `shaving` that this session's actor
moved there, which is `pi:<id>` unless the agent names itself otherwise (`--as`, `yaks whoami --set`:
then they are held under that name and this shows none). The newest note first, three at most and a
count for the rest. It is a widget, so it takes no room when empty and the conversation reflows
around it when not. It is the footer's own read, so a yak the agent claims from the bash tool shows up by the end of
the run. `widget: false` turns it off.

## `/yaks`: open the TUI on something

```text
/yaks                         the whole TUI
/yaks yaks-3217               one yak, alone (the TUI's single-yak view)
/yaks inbox                   a list: inbox, shaving, hairy, due, sheds, all, doks, pinned, or a view you saved
/yaks /doks/design/x.md       a dok;  /yaks yaks-3217#<note>  a note;  /yaks commit:<sha>  a commit
/yaks yaks-3217 --in full     and where, for this once
```

What opens is the **native TUI**, so everything it does is there: follow links, answer an ask, edit, the
editors, the mouse. *Where* it opens is not the extension's decision but `yaks open`'s, which the
extension runs, so Pi, a shell and anything else behave the same: a split of your tmux or Rex beside
Pi, replacing the previous one, or this terminal. Your settings are the `open:` section of
`~/.config/yaks/config.yaml` ([`yaks open`](cli.md#open) has them: `in`, `direction`, `size`,
`reuse`, `focus`, `command` for another multiplexer), and a flag overrides them for one open:

| Flag | Meaning |
|---|---|
| `--in split` | a split of the multiplexer Pi runs in; the previous yaks pane is replaced in place, keeping its side and share |
| `--in full` | the whole terminal: Pi steps aside, and comes back when you quit the TUI |
| `--in overlay` | over the conversation, inside Pi, as a panel on the right: **experimental**, off unless you ask |
| `--dir auto\|right\|left\|below\|above`, `--size PCT` | the split's direction and share, for the first open (a reopen keeps them) |

With no flag, the first of your `open.in` that applies wins (by default `split`, then `full`). A
target that does not exist is a notice in Pi, in `yaks open`'s words, and nothing opens. A full-terminal
open leaves Pi running: an agent run carries on underneath, and when you are back Pi says if one
finished meanwhile. The overlay shares the agent's terminal too, and covers the conversation where it is
drawn (Pi cannot reflow around it); your keys go to the TUI (`q` quits it, which closes the view, and
`ctrl+]` closes it without asking yaks).

**Completion.** Type `/yaks ` and the menu lists the yaks and doks this conversation mentions,
newest first, with their titles; then what [`yaks goto`](cli.md#goto) finds for what you have typed,
ranked as the TUI's `#` ranks: the views whose name starts with it, then yaks and doks by id or path, title
and tags (`/yaks foot`, `/yaks yaks-c7`, `/yaks tag:pi`). Under three letters you get the views only,
and the mentions that fit. The session-start digest names yaks of its own; they are not counted as mentions.
Each menu is one or two `yaks goto` calls, about a tenth of a second each (a little more through the npm
launcher), so the menu appears a moment after you stop typing.

The footer's segments are the views: `/yaks inbox` is what `1 awaiting you` and `7 for agents` count,
`/yaks shaving`, `/yaks overdue`.

## Settings

Everything about where the TUI opens is yaks' own config (above). The extension's own settings are a
`yaks` key in Pi's settings, `~/.pi/agent/settings.json` for you and `.pi/settings.json` in a project (the project's wins,
key by key, once the project is trusted):

```json
{ "yaks": { "poll": 60, "digest": true, "widget": true, "links": true, "key": "ctrl+shift+e" } }
```

| Key | Default | |
|---|---|---|
| `poll` | `60` | Re-read the farm this often, in seconds, so other actors' work shows up; `0` turns the timer off. |
| `digest` | `true` | Put `yaks context` in the first prompt of a session. |
| `widget` | `true` | The few lines above the editor naming the yaks the session holds. |
| `links` | `true` | Make yak ids and the yaks link forms clickable. |
| `key` | none | A key for `/yaks` (a Pi key id such as `ctrl+shift+e`; it needs a terminal that reports modified keys). |

For one session, an environment variable overrides a setting: `YAKS_PI_POLL_MS` (milliseconds),
`YAKS_PI_CONTEXT=0`, `YAKS_PI_WIDGET=0`, `YAKS_PI_LINKS=0`, `YAKS_PI_KEY`.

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
`links: false` turns this off. Pi shows a link only in a terminal it can tell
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
costs the digest, never the prompt. `digest: false` turns it off.

## Who the agent is

Notes and moves are stamped with an actor. In a Pi session yaks names the
agent `pi:<8 hex digits>` from `$PI_SESSION_ID`, which Pi sets for the agent's
bash tool only (see [Attribution](cli.md#attribution)). So an agent's work is not
stamped with your git name, two sessions are two actors, and a sub-agent is its
own. Your `!` commands and the TUI `/yaks` opens have no such variable and stay yours.
The extension itself needs no code for this: it comes from yaks (0.0.51 or later). A name you choose (`yaks whoami --set`, `YAKS_ACTOR`, `--as`)
still wins.

## When it stays off

- No `yaks` on `PATH`, or no farm for Pi's directory: silent.
- No UI (`pi -p`, JSON mode): silent.
- A yaks older than JSON contract 8 (`yaks api --json`): one warning, then off.
  Upgrade with `npm i -g @j15r/yaks@latest`.
