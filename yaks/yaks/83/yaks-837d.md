---
id: yaks-837d
title: A recurring yak sheared after its due day regrows at the next tick for an occurrence the late round covered
status: hairy
type: bug
priority: 3
created: '2026-11-09T15:37:41Z'
tags:
- cli
---

Seen 2026-11-09 in cowpaths/joel: `fullstory-cc8e` (`every: P1D`, regrown 2026-11-07, due 2026-11-08) was worked and sheared on 2026-11-09. `yaks tick --dry-run` then says it would regrow "for 2026-11-09", so the next session the same day runs a second round. Moving `due:` to 2026-11-09 doesn't help, since `regrow-due` counts from `regrown:`.

The skill says "shear it on its due day and it waits for the next one"; there is no way to say "this late round covered today". Options: count from the shear time when it is after the latest occurrence, or a `yaks shorn --covers <date>` style flag. Snooze applies only to open yaks.

#### 2026-11-18T14:43:02Z

*feedback-triage*

Seen again in cowpaths/joel: its feedback dok's entry `2026-11-18: a recurring yak regrows right after it is sheared` (fullstory-cc8e and two others, 11-16/17/18). Checked against the farm's history and `recur::plan`:

- The daily round regrows in the afternoon (11-17 16:17Z, `due: 2026-11-18`); the agent works it the next morning and shears it at 13:43Z on 11-18, the due day. A regrown yak counts from `due:` with k from 0, so the 11-18 occurrence is already past and the next tick regrows it at once. Each day's round is one behind, which is this yak exactly.
- The entry says `due:` "was already tomorrow" when sheared; the commits show `due: 2026-11-18` at the shear, and 11-19 only after the regrow.
- The `yaks-scheduling` skill's "shear it on its due day and it waits for the next one" holds for a never-regrown yak (k from 1) and not for a regrown one (k from 0). Whatever the fix, the rule and the skill must say the same thing: that inconsistency is what the reporter hit.

#### 2026-11-25T04:22:20Z

*feedback-triage*

cowpaths/joel's entry has an **Update 2026-11-24**: since its review-watch skill told agents to re-shear, the same-day reopen stopped. From 11-19 each round was sheared with `due:` already tomorrow, and it regrew once a day at the next occurrence; a missed weekend counted once (`1 skipped`). That matches this yak's analysis: the bug is a shear while `due:` is still today, after a regrow. Still open: the rule and the `yaks-scheduling` text disagree for that case, and the workaround (re-shear) lives in another farm's skill.

#### 2026-11-25T04:24:37Z

*feedback-triage*

Hit again here on 2026-11-25: [yaks-feaf](/yaks/yaks/fe/yaks-feaf.md) (P1W, never regrown, due 2026-11-17) sheared a week late; `regrow-due --dry-run` then said it would regrow for 2026-11-24 at once. Workaround: `--due 2026-11-24` (the occurrence the round covered), after which it waits for 12-01. The fix should let a late shear say which occurrence it covered.

#### 2026-12-13T20:31:28Z

*tick-1*

Seen again 2026-12-13 in this farm: [yaks-feaf](/yaks/yaks/fe/yaks-feaf.md) (`every: P1D`, last regrown 2026-11-25, overdue) was worked and sheared at 20:29:33Z by tick-1, and a regrow by `sched-1` at 20:29:40Z reopened it "for the 2026-12-13 occurrence (17 skipped)", the day the round had just covered. A second report of the same rule, in the farm that owns it.
