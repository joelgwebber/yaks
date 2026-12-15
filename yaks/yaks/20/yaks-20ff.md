---
id: yaks-20ff
title: Reflect on the week's sessions
status: hairy
type: task
priority: 3
created: '2026-11-10T17:57:10Z'
tags:
- meta
needs: agent
due: 2026-12-22
every: P1W
wake: agent
regrown: 2026-12-15T05:04:37Z
---

Reflect on the sessions since the last round (the yaks-upkeep skill, "Reflecting on sessions"): check last round's fixes, keep /doks/lessons.md within its budget, file friction as yaks, at most one instruction-file proposal as an ask, shear with the account.

#### 2026-11-10T17:57:27Z

*herd-unlock · kind: move · from: hairy · to: shaving · thread: ksQQUQUvLIRxSc62aHEDNt0G0pLOAFQ8T5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-10T17:57:28Z

*herd-unlock*

Round 1, run by hand by herd-unlock for [yaks-2b40](/yaks/yaks/2b/yaks-2b40.md), 2026-11-10.

## Window

All four session notes so far (2026-11-06 to 2026-11-08). No earlier round, so no verdict comparison and no fixes to check: 9 turns, all `good`.

## Lessons dok

Created [/doks/lessons.md](/doks/lessons.md), 27 lines. Added:

- landing parallel workers that share a doc line (2 sessions)
- look at the real artifact: real-farm runs, rasterized docshots (2 sessions)
- flaky gates under load: rerun alone (2 sessions)

Left in their notes (one session each): disk before fan-out; never sync unasked (and that one is being reversed: [yaks-d426](/yaks/yaks/d4/yaks-d426.md)).

## Escalated, not written down

- `cargo fmt` rewriting `src/actor.rs` and `tests/commits.rs`: in all three working sessions' Lessons although `AGENTS.md` already warned. Fixed by mechanism in [yaks-b89d](/yaks/yaks/b8/yaks-b89d.md) (main formatted once, the caveat removed). Next round: `recurred` or `gone`.

## Yaks filed

- [yaks-760d](/yaks/yaks/76/yaks-760d.md): `yaks land` records nothing after a resolved cherry-pick.
- Already tracked, not refiled: [yaks-06cd](/yaks/yaks/06/yaks-06cd.md) and [yaks-717b](/yaks/yaks/71/yaks-717b.md) (flaky tests), [yaks-d426](/yaks/yaks/d4/yaks-d426.md) (sync guidance), [yaks-525b](/yaks/yaks/52/yaks-525b.md) (shorn: hand-edit attribution).

## Proposal

None as an ask this round; [yaks-2788](/yaks/yaks/27/yaks-2788.md) (cheaper-model delegation in `yaks-coordinating`) came from Joel directly.

#### 2026-11-10T17:57:29Z

*herd-unlock · kind: move · from: shaving · to: shorn · thread: ksQQUQUvLIRxSc62aHEDNt0G0pLOAFQ8T5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-24T05:03:54Z

*sched-1 · kind: move · from: shorn · to: hairy*

moved: shorn -> hairy

#### 2026-11-24T05:03:54Z

*sched-1 · kind: regrow · occurrence: '2026-11-24'*

regrew for the 2026-11-24 occurrence (0 skipped)

#### 2026-11-24T05:03:54Z

*sched-1 · kind: request*

requested: needs agent

Recurring: regrew for the 2026-11-24 occurrence. Its description is the standing instruction.

#### 2026-12-09T03:38:52Z

*memory-1 · kind: pickup*

picked up

memory-1: working the overdue rounds in order: review (yaks-dad8), then reflection, then tidy (yaks-0686), at Joel's request in the agent-memory thread.

#### 2026-12-09T03:38:52Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-09T03:42:46Z

*memory-1*

Round 2 of the reflection, run by memory-1 at Joel's request (2026-12-09).

## Window

`yaks session list --since 2026-11-09`: 13 notes, 2026-11-10 to 2026-12-08. Verdicts: 27 good, 4 partial, 0 failed, 2 unclear (33 turns). Round 1 (4 notes, all by hand, 2026-11-06 to 11-08): 9 turns, all good. The partials are real signal: a pending verdict on a fix (herd-files, twice), a build the human could not use as-is (linkplan-lead), and an interrupted write (sources-triage). The two unclear are research sessions with no reaction yet.

## Last round's fixes

- `cargo fmt` rewriting `src/actor.rs` and `tests/commits.rs` (yaks-b89d): **gone**. It appears only in the 2026-11-10 note whose briefs predated the fix.
- Flaky gates under load (yaks-06cd, yaks-717b, both shorn 2026-11-10): **gone**. One more flake, `doks_tab` from a pid-only temp dir, was fixed inside the 2026-11-15 session; none after.

## Lessons dok

[/doks/lessons.md](/doks/lessons.md) is 51 lines (budget about 50).

- Added: *Measure first* (2 sessions); *Schema bumps and installs* (2 sessions); *The reported case* (one `partial` turn).
- Merged: *Look at the real artifact* became *Re-run it yourself*, now with the scratch-copy rule (four more sessions); *Landing parallel workers* gained the file-naming brief that landed seven workers cleanly, and the 2026-12-03 conflict-marker incident, which I read from yak notes since no session note records it.
- Removed: *Flaky gates under load*, **absorbed** by the yaks that fixed it.
- Left in their notes, one session each: write a large new module in several calls (a `partial`, a harness quirk, dropped for budget), name yourself before the first write (already in the `yaks` skill), JavaScript-rendered sites need the browser (belongs in the fetching howto; the review round will see it).

## Escalated, not written down

The landing lesson was already in context and still recurred, so the fix is a mechanism: [yaks-87bf](/yaks/yaks/87/yaks-87bf.md), land/preflight refuse committed conflict markers.

## Yaks filed or extended

- [yaks-87bf](/yaks/yaks/87/yaks-87bf.md): conflict markers.
- [yaks-3dae](/yaks/yaks/3d/yaks-3dae.md): headless TUI actions that name a view or link (three notes).
- [yaks-879e](/yaks/yaks/87/yaks-879e.md): a second report added.
- [yaks-74b8](/yaks/yaks/74/yaks-74b8.md) came from the review round.

## Proposal

[yaks-dab7](/yaks/yaks/da/yaks-dab7.md): after a schema bump, install the last pre-bump build. Friction targeted: both sessions deviated from `AGENTS.md` by hand. Awaiting Joel.

#### 2026-12-09T03:42:47Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-10T19:58:15Z

*memory-1 · kind: move · from: shorn · to: hairy*

moved: shorn -> hairy

#### 2026-12-10T19:58:15Z

*memory-1 · kind: regrow · occurrence: '2026-12-08'*

regrew for the 2026-12-08 occurrence (1 skipped)

#### 2026-12-10T19:58:15Z

*memory-1 · kind: request*

requested: needs agent

Recurring: regrew for the 2026-12-08 occurrence. Its description is the standing instruction.

#### 2026-12-13T20:33:39Z

*tick-1 · kind: pickup*

picked up

tick-1: reflection round 3

#### 2026-12-13T20:35:25Z

*tick-1*

Round 3 of the reflection, run by tick-1 in a `yaks tick` round (2026-12-13).

## Window

`yaks session list --since 2026-12-09`: 2 notes, both memory-1 (2026-12-09, 2026-12-10). Verdicts: 4 good, 2 unclear, 0 partial or failed. Round 2: 27 good, 4 partial, 2 unclear over 13 notes. Too small a window to compare; under the signal rule Joel accepted on [yaks-741f](/yaks/yaks/74/yaks-741f.md) (three notes, or any partial/failed) this round would not have been due.

## Last round's fixes

- Conflict markers on landing ([yaks-87bf](/yaks/yaks/87/yaks-87bf.md), not built): no landing session in the window, so no evidence either way.
- Schema-bump installs ([yaks-dab7](/yaks/yaks/da/yaks-dab7.md)): Joel accepted the text today; no schema bump in the window.

## Lessons dok

[/doks/lessons.md](/doks/lessons.md) unchanged, 51 lines. Nothing taught twice in the window; one-offs left in their notes (stale worktree skill loaded by the harness; take paths from `--json`, not wrapped output; `list --search` needs `--all` for recurring yaks).

## Escalated, not written down

"Name yourself before the first write" is in the `yaks` skill and recurred: rex-research 2026-12-08, and this tick, where `whoami --set` cannot write git config under Delta's sandbox. Added to [yaks-5250](/yaks/yaks/52/yaks-5250.md#2026-12-13t203524z) as the mechanism.

## Yaks filed or extended

- [yaks-837d](/yaks/yaks/83/yaks-837d.md): recurred in this farm today (yaks-feaf reopened 7 s after its shear, for the occurrence it covered).
- [yaks-5250](/yaks/yaks/52/yaks-5250.md): Delta sandbox case.

## Proposal

None this round; [yaks-dab7](/yaks/yaks/da/yaks-dab7.md) is being applied.

#### 2026-12-13T20:35:26Z

*tick-1 · kind: move · from: hairy · to: shorn · thread: ksQQfiBAk9FkSlqZkciLJID2cZLOALJkypIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-12-14T18:26:01Z

*delta-agent*

Reflection, light round in the 2026-12-14 tick (delta-agent), run on signal ahead of this yak's due day: one session note since round 3 (memory-1, 2026-12-13 23:45), 2 good, 1 partial, so the partial-turn rule made it due. Round 3: 4 good, 2 unclear over 2 notes.

- The partial turn: a `cargo build` the Delta sandbox on j15r could not run (git dependency checkouts blocked, crates.io resets); Joel built on his laptop. Seen once as a turn (the v0.0.46 note on [yaks-5f7e](/yaks/yaks/5f/yaks-5f7e.md) says the same); `cargo fetch --locked` succeeded in this tick's sandbox, so it may be that machine or that day. One-off for now; not in the lessons dok.
- Its other lessons: `whoami --set` in a person's checkout is absorbed into the `yaks-tick` skill (Rules) and the mechanism is [yaks-2c1c](/yaks/yaks/2c/yaks-2c1c.md) / [yaks-5250](/yaks/yaks/52/yaks-5250.md); 'say who writes the note' is fixed in `yaks-tick`; 'read the farm's git status on discovery errors' is a one-off, filed as [yaks-072c](/yaks/yaks/07/yaks-072c.md).
- Last round's fixes: conflict markers ([yaks-87bf](/yaks/yaks/87/yaks-87bf.md)) no landing conflict in the window, no evidence; schema-bump installs ([yaks-dab7](/yaks/yaks/da/yaks-dab7.md)) no bump in the window.
- [/doks/lessons.md](/doks/lessons.md) unchanged, 51 lines (one over budget). No proposal.

#### 2026-12-15T05:04:38Z

*Joel Webber · kind: move · from: shorn · to: hairy*

moved: shorn -> hairy

#### 2026-12-15T05:04:38Z

*Joel Webber · kind: regrow · occurrence: '2026-12-15'*

regrew for the 2026-12-15 occurrence (0 skipped)

#### 2026-12-15T05:04:38Z

*Joel Webber · kind: request*

requested: needs agent

Recurring: regrew for the 2026-12-15 occurrence. Its description is the standing instruction.
