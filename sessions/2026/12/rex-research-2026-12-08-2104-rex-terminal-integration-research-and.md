---
type: session-review
title: Rex terminal integration research and yak family
source: session-note
actor: rex-research
person: Joel Webber
host: joel
harness: delta
thread: ksQQInXqLztBTKWFAya-WCfz_JLOAKC-npIBxBCA0aLJyrhJPreUvVwLftHG
day: 2026-12-08
written: '2026-12-08T21:04:46Z'
good: 6
promoted: 2026-12-13
---

## Summary

Joel asked what yaks could use from the Rex terminal. I read the Rex docs and the yaks code, then ran read-only probes and one short-lived test session against his Rex server (1.0.1). The probes covered the OSC 7501 status events, `program_status`, the block `process` method, his open tabs' cwds, and the app bundle's icon assets. Over several rounds of comment discussion we turned the findings into a family under [yaks-9551](/yaks/yaks/95/yaks-9551.md), plus a research dok, [/doks/research/rex-terminal-integration.md](/doks/research/rex-terminal-integration.md), and four sources.

The main outcomes:

- The TUI will report the inbox through OSC 7501 ([yaks-ffa3](/yaks/yaks/ff/yaks-ffa3.md)).
- It will save and restore its session state ([yaks-c961](/yaks/yaks/c9/yaks-c961.md)). Joel decided that a bare `yaks tui` restores by default.
- Rex resume ([yaks-d619](/yaks/yaks/d6/yaks-d619.md)) builds on that.
- The single-yak TUI mode ([yaks-c701](/yaks/yaks/c7/yaks-c701.md)) and `yaks farms` ([yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md)) are top-level building blocks for the palette actions ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md)).

The last question, about tab icons, found a real bug: the npm launcher keeps `node` as the foreground process ([yaks-fbed](/yaks/yaks/fb/yaks-fbed.md)). That would also break Rex resume, so yaks-d619 now depends on it. Checking "all farms" found 172 dead test farms in the real farms dir ([yaks-257f](/yaks/yaks/25/yaks-257f.md)).

## Turns

- good: skim the Rex docs for things yaks could use
- good: answer comment questions (where status shows, saving state, multi-agent pattern, palette actions); ran a live OSC 7501 test to answer where statuses go
- good: populate a yak family from the discussion
- good: cross-farm picker, inbox and single-yak mode; finding farms from tab cwds (verified against his open panes)
- good: make those updates (two top-level yaks, yaks-76dd rewritten)
- good: are tab icons extensible; found the launcher bug behind the Node icon

## Discussion

- Rex's palette prompts (`rex.ui.pick`/`input`) are the only native UI, and they are mirrored on all of Rex's own client apps (Mac and phone), not on programs running in terminals. Mac actions run on the Mac even for remote sessions.
- For listing across farms, running `yaks` once per farm beats asking open TUIs. Driving a running TUI stays with [yaks-2c16](/yaks/yaks/2c/yaks-2c16.md).
- Deferred: coordinating agent workers through `rex run`; revisit when real cases come up. Dropped: deriving actor names from Rex.

## Saved

- Yaks created: [yaks-9551](/yaks/yaks/95/yaks-9551.md) (parent), [yaks-ffa3](/yaks/yaks/ff/yaks-ffa3.md), [yaks-c961](/yaks/yaks/c9/yaks-c961.md), [yaks-d619](/yaks/yaks/d6/yaks-d619.md), [yaks-59f2](/yaks/yaks/59/yaks-59f2.md), [yaks-124b](/yaks/yaks/12/yaks-124b.md), [yaks-6a5c](/yaks/yaks/6a/yaks-6a5c.md), [yaks-76dd](/yaks/yaks/76/yaks-76dd.md); top level [yaks-c701](/yaks/yaks/c7/yaks-c701.md), [yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md), [yaks-fbed](/yaks/yaks/fb/yaks-fbed.md), [yaks-257f](/yaks/yaks/25/yaks-257f.md)
- Note: [icons and `app=yaks`](/yaks/yaks/ff/yaks-ffa3.md#2026-12-08t205113z)
- Dok: [/doks/research/rex-terminal-integration.md](/doks/research/rex-terminal-integration.md), with a later "Tab icons" section
- Sources: [/sources/2026/12/2026-12-06-9b3f32f6-rex-program-status-protocol-osc-7501.md](/sources/2026/12/2026-12-06-9b3f32f6-rex-program-status-protocol-osc-7501.md) (saved before `whoami --set`, so stamped with the derived `delta:` actor), [/sources/2026/12/2026-12-06-bc84790c-rex-program-resume-protocol-osc-7577.md](/sources/2026/12/2026-12-06-bc84790c-rex-program-resume-protocol-osc-7577.md), [/sources/2026/12/2026-12-06-9531de24-rex-session-restore-and-resume-trust-rules.md](/sources/2026/12/2026-12-06-9531de24-rex-session-restore-and-resume-trust-rules.md), [/sources/2026/12/2026-12-06-af8d75de-rex-custom-ui-rexuiinput-and-rexuipick.md](/sources/2026/12/2026-12-06-af8d75de-rex-custom-ui-rexuiinput-and-rexuipick.md)
- No code changed.

## Lessons

- `yaks create` rewrites `[x](yak-id)` links into path form on save, so a later string replace on the description must match `/yaks/yaks/<s1>/<id>.md`, not the id form I wrote. One replace silently failed the first time.
- Name yourself with `yaks whoami --set` before the first write, not after: the first source went out under the derived `delta:` thread-title actor.
- `curl` without `--max-time` hung a 60 s terminal call with no output. Fetch docs with a timeout.
- Leftover test farms make "list every farm on this machine" unusable until [yaks-257f](/yaks/yaks/25/yaks-257f.md) is fixed.
