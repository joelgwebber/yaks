---
id: yaks-feaf
title: Collect yaks feedback from other farms
status: hairy
type: task
priority: 3
created: '2026-11-10T18:45:04Z'
tags:
- meta
- skills
needs: agent
due: 2026-12-16
every: P1D
wake: agent
regrown: 2026-12-15T05:04:37Z
---

Collect other farms' friction with yaks (design: [yaks-20fe](/yaks/yaks/20/yaks-20fe.md); acknowledgement: [yaks-24be](/yaks/yaks/24/yaks-24be.md); the convention: the `yaks-upkeep` skill, "Yaks feedback"). **Read only: never write to another farm.** Every entry triaged is recorded once, whatever came of it, in this farm's ledger [/doks/feedback-triage.md](/doks/feedback-triage.md) (its body says the columns and outcomes).

1. **Find the docs.** Every farm on this machine except this one: `ls ~/.local/share/yaks/farms/*/doks/feedback-to-yaks.md` (schema 9 and later) and `.../farms/*/.yaks/doks/feedback-to-yaks.md` (older). Skip `tmp.*` and other scratch farms.
2. **Key each entry** `<owner/repo>#<heading>`: `owner/repo` from that farm's `git -C <farm> config remote.origin.url` (not the farm dir name, which changes per clone), the heading after `## ` exactly.
3. **Skip what is acknowledged.** An entry with a ledger row (`yaks dok query --rows --where 'entry=~<owner/repo>#'`) is done, unless it has an `**Update YYYY-MM-DD:**` bullet later than the row's `triaged`: then look again and update the row.
4. **Triage the rest**, checking each against the current code or that farm's history (read its **Shows it** links: `yaks -C <farm checkout> peek <link>`, or the file), and reproduce what you can on a scratch farm:
   - new work: `yaks create "<title>" --key feedback-to-yaks:<key> ...`; outcome `new`;
   - already tracked: a note on that yak naming the entry; outcome `linked`;
   - not a yaks problem, already fixed, a duplicate of another entry, or won't fix: outcome `not-a-bug` / `done` / `duplicate` / `wontfix`, with the reason in `note`.
5. **Write the row**: `yaks dok row set 'doks/feedback-triage.md#<key>' --set outcome=... --set yak=... --set triaged=<today> --set 'note=...'`. Then a second pass (steps 1-3) must find nothing pending.
6. Shear with the account: per farm, entries seen, new, linked, other outcomes (with the yaks).

#### 2026-11-25T04:24:21Z

*feedback-triage*

Round 2026-11-25 (with [yaks-24be](/yaks/yaks/24/yaks-24be.md)'s ledger): cowpaths/joel 9 entries: 1 new ([yaks-6a2c](/yaks/yaks/6a/yaks-6a2c.md)), 1 re-triaged for its Update ([yaks-837d](/yaks/yaks/83/yaks-837d.md), linked), 7 skipped as acknowledged. fullstorydev/surveyor 4 entries, all new: [yaks-e0cd](/yaks/yaks/e0/yaks-e0cd.md), [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md), [yaks-dc7c](/yaks/yaks/dc/yaks-dc7c.md), [yaks-3c55](/yaks/yaks/3c/yaks-3c55.md). Ledger: /doks/feedback-triage.md, 14 rows. Second pass: nothing pending.

#### 2026-11-25T04:24:21Z

*feedback-triage · kind: move · from: hairy · to: shorn · thread: ksQQpRfd3SiPQbKzhUOE_ITXyJLOAG5JQpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-11-25T05:05:25Z

*sched-1 · kind: move · from: shorn · to: hairy*

moved: shorn -> hairy

#### 2026-11-25T05:05:25Z

*sched-1 · kind: regrow · occurrence: '2026-11-25'*

regrew for the 2026-11-25 occurrence (0 skipped)

#### 2026-11-25T05:05:25Z

*sched-1 · kind: request*

requested: needs agent

Recurring: regrew for the 2026-11-25 occurrence. Its description is the standing instruction.

#### 2026-12-13T20:27:21Z

*tick-1 · kind: pickup*

picked up

tick-1: triaging the new feedback entries (hearth x2, cowpaths/joel x4)

#### 2026-12-13T20:29:32Z

*tick-1*

Round 2026-12-13 (tick-1). Three farms have a feedback dok: cowpaths/joel 13 entries (4 new since last round, 9 acknowledged, no new Update bullets), fullstorydev/surveyor 4 (all acknowledged), joelgwebber/hearth 2 (both new).

- new: [yaks-8359](/yaks/yaks/83/yaks-8359.md) (migrate should set `min_version:` and warn about pinned consumers), [yaks-6dbd](/yaks/yaks/6d/yaks-6dbd.md) (p2 bug: `yaks commit` stages `git add -A` over the farm, so an untracked `hearth.env` with keys was pushed), [yaks-af9b](/yaks/yaks/af/yaks-af9b.md) (empty generated `## Saved`; `yaks note` guess).
- linked: cross-farm dok links to [yaks-1588](/yaks/yaks/15/yaks-1588.md); CLI install step in the skill to [yaks-ec00](/yaks/yaks/ec/yaks-ec00.md).
- not-a-bug: `create` herd precedence (`--herd` > `yaks.herd` > config) is as documented; that farm's default herd was stated only in its AGENTS.md.

Ledger: /doks/feedback-triage.md, 19 rows. Second pass: nothing pending.

#### 2026-12-13T20:29:33Z

*tick-1 · kind: move · from: hairy · to: shorn · thread: ksQQfiBAk9FkSlqZkciLJID2cZLOALJkypIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-12-13T20:29:40Z

*sched-1 · kind: move · from: shorn · to: hairy*

moved: shorn -> hairy

#### 2026-12-13T20:29:40Z

*sched-1 · kind: regrow · occurrence: '2026-12-13'*

regrew for the 2026-12-13 occurrence (17 skipped)

#### 2026-12-13T20:31:29Z

*tick-1*

The 2026-12-13 occurrence was covered by [the round above](/yaks/yaks/fe/yaks-feaf.md#2026-12-13t202932z), sheared seconds before this regrow (see [yaks-837d](/yaks/yaks/83/yaks-837d.md)). Second pass: nothing pending.

#### 2026-12-13T20:31:30Z

*tick-1 · kind: move · from: hairy · to: shorn · thread: ksQQfiBAk9FkSlqZkciLJID2cZLOALJkypIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-12-14T18:09:24Z

*delta-agent · kind: move · from: shorn · to: hairy · thread: ksQQXulny9c-QzuncDQU6OnxfpLOALXW-5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shorn -> hairy

#### 2026-12-14T18:09:24Z

*delta-agent · kind: regrow · occurrence: '2026-12-14'*

regrew for the 2026-12-14 occurrence (0 skipped)

#### 2026-12-14T18:09:24Z

*delta-agent · kind: request*

requested: needs agent

Recurring: regrew for the 2026-12-14 occurrence. Its description is the standing instruction.

#### 2026-12-14T18:21:42Z

*delta-agent · kind: pickup*

picked up

tick (delta-agent): feedback triage round 2026-12-14

#### 2026-12-14T18:21:43Z

*delta-agent*

Round 2026-12-14 (delta-agent). Three farms have a feedback dok: cowpaths/joel 13 entries, fullstorydev/surveyor 4, joelgwebber/hearth 2. All 19 have a ledger row (the entry keys and the rows match one for one); the only `**Update**` bullet (cowpaths/joel 2026-11-18 entry, Update 2026-11-24) predates its row's `triaged: 2026-11-25`. New 0, linked 0, other 0. Ledger: /doks/feedback-triage.md, 19 rows. Second pass: nothing pending.

#### 2026-12-14T18:21:44Z

*delta-agent · kind: move · from: hairy · to: shorn · thread: ksQQXulny9c-QzuncDQU6OnxfpLOALXW-5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-12-15T05:04:39Z

*Joel Webber · kind: move · from: shorn · to: hairy*

moved: shorn -> hairy

#### 2026-12-15T05:04:39Z

*Joel Webber · kind: regrow · occurrence: '2026-12-15'*

regrew for the 2026-12-15 occurrence (0 skipped)

#### 2026-12-15T05:04:39Z

*Joel Webber · kind: request*

requested: needs agent

Recurring: regrew for the 2026-12-15 occurrence. Its description is the standing instruction.
