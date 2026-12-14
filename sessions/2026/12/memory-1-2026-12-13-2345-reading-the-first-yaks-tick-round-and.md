---
type: session-review
title: Reading the first yaks-tick round, and fixing what it showed
source: session-note
actor: memory-1
person: Joel Webber
host: j15r
harness: delta
thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O
day: 2026-12-13
written: '2026-12-13T23:45:16Z'
good: 2
partial: 1
promoted: 2026-12-14
---

## Summary

Joel ran `/yaks-tick` in another thread and asked me to see how it went. I read that thread ([yaks-e46c](/yaks/yaks/e4/yaks-e46c.md#2026-12-13t234446z) has the account), checked its main claims against the farm and `origin/main`, fixed the two flaws it showed in the `yaks-tick` skill on branch `skills-tick-session` (commit 31675b14), and filed the friction. While checking I found this machine's farm worktree stuck in a rebase and my own `yaks.actor` left in Joel's checkout; I cleared the rebase and could not clear the setting.

## Turns

- good: read the Tick thread and say how it worked. The round worked six yaks and found a real bug ([yaks-6dbd](/yaks/yaks/6d/yaks-6dbd.md)); the skill had three flaws.
- good: build and cleanup on the way: skill fixes on the branch, a stuck farm rebase cleared with `git rebase --skip` (dropping a redundant regrow), four friction yaks filed ([yaks-072c](/yaks/yaks/07/yaks-072c.md), [yaks-d061](/yaks/yaks/d0/yaks-d061.md), [yaks-1cb8](/yaks/yaks/1c/yaks-1cb8.md), [yaks-b0c7](/yaks/yaks/b0/yaks-b0c7.md)).
- partial: Joel asked earlier for a fresh `cargo build`. I could not do it in the sandbox (git dependency checkouts blocked, crates.io downloads reset); he built on his laptop.

## Saved

- yaks-072c: yaks sync leaves the farm worktree mid-rebase, and every command then says no worktree has the farm checked out (created)
- yaks-1cb8: fetching howto: curl from the terminal needs --http1.1 -4 here; the fetch tool drops link targets; TMPDIR is deleted per command (created)
- yaks-5250: whoami --set names only the checkout it ran in: the farm worktree, the code checkout and Delta clones each need their own
  - [Third and fourth agent to hit it (memory-1, 2026-12-13): the research worker...](/yaks/yaks/52/yaks-5250.md#2026-12-13t234504z)
- yaks-b0c7: yaks check cannot replay on revisions before a schema bump, which limits measuring the loop from history (created)
- yaks-bdc3: Ticks on two machines: one regrow per occurrence after a merge
  - [Another case (memory-1, 2026-12-13): yaks-feaf was sheared on Joel's laptop a...](/yaks/yaks/bd/yaks-bdc3.md#2026-12-13t234446z)
- yaks-d061: source add -C <checkout> makes relative --text paths fail: say so, or resolve them against the caller's directory (created)
- yaks-d426: Skills: sync and rounds, so recurring agent yaks run without being asked
  - [Status (memory-1): the 'who runs a round' half and the sync wording are in th...](/yaks/yaks/d4/yaks-d426.md#2026-12-13t234446z)
- yaks-e46c: Entry points: skills yaks-tick and yaks-session, so a person names the round
  - [First real round, read from the Tick thread (2026-12-13, Joel's laptop; it ra...](/yaks/yaks/e4/yaks-e46c.md#2026-12-13t234446z)

## Lessons

- `yaks whoami --set` in a person's own checkout leaves the name there. I did it on 2026-12-09 and it stamped a TUI auto-regrow as `memory-1` four days later. Use `YAKS_ACTOR` on each command and don't run `whoami --set` in a checkout a human uses.
- A skill that says "don't write a session note" must say who does. The skill I wrote left the first real round with no note, because the round was the whole session.
- My first look at the Tick thread's output was truncated by `head`; the farm itself was mid-rebase. Read `git status` of the farm worktree when every `yaks` command fails with a discovery error.
