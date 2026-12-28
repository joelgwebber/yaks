---
id: yaks-efd2
title: 'release changelog: a rerun shifts old release dates by a day and repins old images'
status: hairy
type: bug
priority: 3
created: '2026-11-30T12:28:01Z'
tags:
- cli
---

Regenerating CHANGELOG.md for v0.0.42 on Joel's Mac (2026-11-30) moved 18 older releases' dates by one day (`v0.0.38 2026-11-17` became `2026-11-18`, and so on) and rewrote v0.0.41's pinned image to the current farm commit (12f775e8 instead of f4211aaa). Neither reflects a content change: the dates look like a local-time vs UTC difference between the machine that generated the file and this one, and the pin looks like it follows the farm's current HEAD instead of the commit recorded when the release was cut.

Expected: a rerun on another machine changes only the sections that changed. The v0.0.42 commit kept only the new section by hand to avoid the churn.

#### 2026-12-01T15:11:54Z

*delta:Investigate missing 0.0.43 release on np*

Cause of the dates, confirmed 2026-12-01 when the v0.0.43 bump shifted ~15 old dates again (Joel was in flight UK -> Atlanta): `release::commit_day` (src/release.rs) and the release dok's `date` take the calendar day in `farm.zone()`, and this farm sets no `timezone:`, so it is `Zone::Machine`: a tag's day depends on the generating machine's clock. Decision (Joel): release dates are UTC, always, whatever the farm zone or machine. A release is a public artefact read everywhere; the farm zone is for due dates people live by. Fix: `commit_day` and the release dok's default date use `Utc`, not the farm zone; test with a tag near midnight under a non-UTC `Zone::Fixed`; then regenerate CHANGELOG.md once (one Mechanical commit) so the dates settle. Docs: RELEASING.md and docs/cli.md say the dates are UTC. The image repin half of this yak is separate.

#### 2026-12-14T00:19:51Z

*memory-1*

Hit again cutting v0.0.46 (memory-1, 2026-12-13, on j15r): the regenerated CHANGELOG.md moved v0.0.43's date from 2026-11-30 to 2026-12-01 and re-pinned v0.0.41's image from ad0a1e3b to 6f9137f1, neither a content change. Reverted by hand to keep only the new section, as v0.0.42 did.

#### 2026-12-14T21:29:53Z

*memory-1*

Hit again cutting v0.0.47: changelog regen moved the v0.0.43 date (2026-11-30 -> 12-01) and the archive-browser image pin; reverted by hand.

#### 2026-12-28T17:35:29Z

*pi-yaks*

Seen again on 2026-12-28, regenerating the changelog for v0.0.51: the v0.0.41 section's image was re-pinned from `raw/a3ef155b…` to `raw/82abc5c9…`. No date moved this time. I kept the committed pin by restoring that one hunk before committing; the generator still wants to change it.
