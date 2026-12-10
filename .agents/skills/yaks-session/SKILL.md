---
name: yaks-session
description: "Use when the person says \"session note\", \"write the session note\" or \"wrap up\", and at the end of any working session in a farm that did real work: writes the one session note (`yaks session note`) that ties the session's yak notes together, grades its turns and records its lessons."
---

# Session notes

A session's work is mostly in yak notes already. The session note ties it together for a later review and reflection: what the session was about, how each request went, what to do differently. Review and reflection (the `yaks-upkeep` skill) read it; nothing else does.

**When.** Once, at the end of a session that did real work in the farm: when the task is done, or the person says they're stopping. Skip a session that only answered a quick question and changed nothing. One note at the end covers a long session, even one that changed direction.

**Delegated sessions write none.** If another agent started you (a worker, a subthread, a scout), don't write a note. Put your friction in your final report instead: commands that refused or surprised you, skill or doc text that was missing or wrong, what you had to guess. The session that talks with the person writes one note for the whole piece of work, its workers' friction included under Lessons.

## What it holds

- `## Summary`: a short narrative of what the session was about, how it went and how it ended, linking the yaks and notes that carry the detail.
- `## Turns`: one line per request the person made, in order, `- <verdict>: <reason>`. The verdict is `good` (did what was asked, correctly), `partial` (helped but missed something), `failed` (wrong, or the person gave up) or `unclear`. Judge honestly: a correction, a repeated request or an abandoned one is the signal that matters most.
- `## Discussion` (optional): what no yak holds. A session heavy on talk (options weighed, a design argued out, what the person explained about their setup) puts that exposition here; one heavy on yak work needs little or none.
- `## Saved`: leave it out and yaks writes it, from `yaks session touched`: each yak you created, moved or noted, with a link to each of your notes, then the doks, sources and schemas you wrote. Run `yaks session touched` first to see it. Write your own `## Saved` (start from that output) when it misses something: code you changed isn't in the farm at all. A dok you edited by hand is recorded as the person's unless you commit it with `yaks commit --as <you>`; do that, and `## Saved` lists it.
- `## Lessons`: what to do differently, one line each, or `- none`. Most useful when it names concrete friction with a command, skill or doc ("`dok set` replaced the whole body; I meant to append"); generic advice ("be more careful") teaches nothing.

Link one note of a yak as `[the decision](yaks-1a2b#2026-11-04T22:13:03Z)`: copy the link `yaks update --note` printed, or the one `touched` lists. Keep secrets, credentials and the text of private messages out; say where something lives instead.

```sh
yaks session touched                # what yaks will put in ## Saved
yaks session note --title "Parser first pass" --description - <<'EOF'
## Summary

Built the date parser ([the result](yaks-1a2b#2026-11-04T22:13:03Z)) and wrote up why it rejects partial dates.

## Turns

- good: build the parser
- partial: document it; the person asked twice for the edge cases

## Lessons

- `yaks-research` didn't say whether a decision record is a `note` or a `topic`
EOF
```

The note lands at `sessions/YYYY/MM/<actor>-<day>-<hhmm>-<slug>.md` as its own commit (`type: session-review`, with who, where, `written:` and a count of each verdict; the path, `day:` and `written:` are all UTC. Notes from before the rename carry `reviewed:` for the same time). `touched` and the generated `## Saved` cover the time since your last session note, at most 12 hours back; pass `--since 3h` (or a time) when the session was longer or started elsewhere. `yaks refs <yak-id> --incoming` lists the session notes (and doks) that link a yak; `yaks find <yak-id> --kind sessions` also finds bare mentions.

Never edit a session note's body: it is the record of what happened.
