---
type: session-review
title: 'Upkeep rounds: first review, second reflection, tidy'
source: session-note
actor: memory-1
person: Joel Webber
host: j15r
harness: delta
thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O
day: 2026-12-09
written: '2026-12-09T03:44:27Z'
good: 2
unclear: 1
promoted: 2026-12-13
---

## Summary

Joel asked whether the three yaks I filed after the agent-memory research being shorn was expected, and whether the farm's upkeep had been set up. It was expected: he had answered the ask on [yaks-2b40](/yaks/yaks/2b/yaks-2b40.md) and other sessions built the work, and `herd-unlock` had created the three recurring yaks on 2026-11-10, after my first look. He then asked me to run the overdue rounds. I did the first review ([the account](/yaks/yaks/da/yaks-dad8.md#2026-12-09t034017z)), the second reflection ([the account](/yaks/yaks/20/yaks-20ff.md#2026-12-09t034246z)) and the tidy ([the account](/yaks/yaks/06/yaks-0686.md#2026-12-09t034329z)). The reflection updated [/doks/lessons.md](/doks/lessons.md) and ended in one proposal for Joel, [yaks-dab7](/yaks/yaks/da/yaks-dab7.md). The farm is 19 commits ahead of `origin/yaks`; I did not sync.

## Turns

- good: explain why the three yaks were shorn and whether upkeep was set up. The answer corrected my own earlier "not running" finding, which was only true on 2026-11-08.
- good: run the overdue upkeep rounds. Review (8 of 17 notes), reflection (13 notes, last round's two fixes checked: both gone), tidy (nothing clear-cut, nine findings accounted for).
- unclear: whether the Anthropic research is already rolled into upkeep. I gave an answer in chat; Joel has not reacted.

## Saved

- yaks-0686: Tidy the doks (hairy -> shorn)
  - [Tidy round by memory-1 (2026-12-09), `yaks check`: 19 findings, plus the `cod...](/yaks/yaks/06/yaks-0686.md#2026-12-09t034329z)
  - [Correction to the last note: the last Left-alone item is nine `not checked` n...](/yaks/yaks/06/yaks-0686.md#2026-12-09t034350z)
- yaks-20ff: Reflect on the week's sessions (hairy -> shorn)
  - [pickup: memory-1: working the overdue rounds in order: review (yaks-dad8), then refle...](/yaks/yaks/20/yaks-20ff.md#2026-12-09t033852z)
  - [Round 2 of the reflection, run by memory-1 at Joel's request (2026-12-09).](/yaks/yaks/20/yaks-20ff.md#2026-12-09t034246z)
- yaks-3dae: Headless TUI: address a tab or follow a link by name, not by counting Tab presses (created)
- yaks-74b8: RELEASING.md: npx can fail with ETARGET for minutes after a publish; check the registry with curl first (created)
- yaks-879e: yaks commit errors 'git commit failed ... nothing to commit' when an autocommit already took the change
  - [Second report (reflection round 2, memory-1): the noslop session saw `yaks st...](/yaks/yaks/87/yaks-879e.md#2026-12-09t034222z)
- yaks-87bf: land/preflight: refuse committed conflict markers, and regenerate snapshots instead of hand-merging (created)
- yaks-dab7: AGENTS.md: after a schema bump, install the last pre-bump build, not main (created)
  - [ask: Proposed addition to `AGENTS.md`, in "Hand the human a build to try", straigh...](/yaks/yaks/da/yaks-dab7.md#2026-12-09t034246z)
- yaks-dad8: Review session notes (hairy -> shorn)
  - [Round 1 of the weekly review, run by memory-1 at Joel's request (the first re...](/yaks/yaks/da/yaks-dad8.md#2026-12-09t034017z)
- yaks-f8f7: yaks log: filter by note kind or text, so a review reads Decision and shear notes only (created)
- changed [/doks/lessons.md](/doks/lessons.md): Lessons: how to work in this project

## Lessons

- The `yaks-upkeep` skill that `skill` loaded came from this thread's stale worktree (v0.0.35) and lacked the budget and `recurred`/`gone` steps. The main checkout had the current text; I read it from there. Load the skill from the checkout the farm's maintainers work in, or check `yaks --version` against the worktree.
- My review dropped a character off a session filename read from 80-column-wrapped output, and `yaks doctor` caught the broken link. Take paths from `--json`, not from the wrapped display.
- `yaks list --search` hides shorn yaks, and recurring yaks sit shorn between rounds. Use `--all` when looking for one.
- `yaks log --since 7d` is 220 KB, with no filter for note kind or text; filed [yaks-f8f7](/yaks/yaks/f8/yaks-f8f7.md).
