---
id: yaks-5f7d
title: 'Reflection and review read beyond session notes: search yaks, doks and sources for what a lesson touches'
status: shorn
type: task
priority: 3
created: '2026-12-10T14:19:11Z'
parent: yaks-5f7e
tags:
- skills
---

Joel, 2026-12-09, on the round-2 reflection: reflection and dreaming should look over anything potentially relevant, using yak search and connectivity, not only session notes.

Evidence it matters: the strongest finding of round 2, a hand-resolved landing that committed conflict markers in 28 snapshots, appears in no session note, only in a yak note ([landing note](/yaks/yaks/60/yaks-60ad.md#2026-12-03t001315z)). I found it by an ad hoc script over `yaks log --since 7d` (220 KB for a week).

Change to `yaks-upkeep`, "Reflecting on sessions" (the edit is a skill change, so it goes through an ask when picked up):

- Start from the session notes' links: `yaks peek` the yak notes they cite.
- Then search outward for each candidate lesson: `yaks find <phrase>` across yaks, sessions and doks (does it recur outside the notes?), `yaks refs <yak> --incoming` (what links the yaks involved), and `yaks log --since <last round>` filtered to `Decision:`, `landed` and shear notes.
- Count a recurrence found only in yak notes the same as one in a session note, and cite it.

Depends on [yaks-f8f7](/yaks/yaks/f8/yaks-f8f7.md) to make the log filter a command rather than a script.

#### 2026-12-10T21:06:31Z

*memory-1*

Placed under the knowledge-loop epic [yaks-5f7e](/yaks/yaks/5f/yaks-5f7e.md), with [yaks-f8f7](/yaks/yaks/f8/yaks-f8f7.md) (the log filter) beneath it. Joel, 2026-12-10: reflection and dreaming should look over anything potentially relevant, using yak search and connectivity tools.

#### 2026-12-14T02:43:51Z

*memory-1 · kind: move · from: hairy · to: shaving · child: yaks-f8f7 · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T02:43:52Z

*memory-1*

Taking this with yaks-f8f7 in one change: `yaks log --kind <kind>` and `--grep <text>` (Rust), then the review and reflection steps in yaks-upkeep that use them with `yaks find` and `yaks refs --incoming`. One PR so the skill never names a flag the binary lacks. Joel, 2026-12-14: 'SG, let's do it' to the plan of doing this next.

#### 2026-12-14T02:47:59Z

*memory-1*

PR #7 (branch log-filter): `yaks log --kind/--grep` (yaks-f8f7) plus the yaks-upkeep review step 3 and reflection step 2 using them with `yaks find` and `yaks refs --incoming`. CI green on the first run (fmt, build, the new test log_filters_notes_by_kind_and_text). Awaiting Joel's OK to merge.

#### 2026-12-14T21:23:51Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T21:23:51Z

*memory-1 · kind: change · section: changed*

Review and reflection now start from the yak notes (`yaks log --kind plain`) and search outward with `yaks find` and `yaks refs --incoming`, not only from session notes.
