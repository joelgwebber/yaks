---
id: yaks-12ef
title: 'Releases: a GitHub Release per tag, made by the workflow from CHANGELOG.md; backfill v0.0.48 to v0.0.51'
status: shorn
type: task
priority: 3
created: '2026-12-28T19:02:48Z'
tags:
- release
---

**Intent, as far as the record shows.** `yaks release changelog --release <version>` was built in [yaks-7278](/yaks/yaks/72/yaks-7278.md) to print "one release's section for a GitHub Release body", and Releases were made by hand for v0.0.41 (which also started the changelog), v0.0.46 and v0.0.47. Then it stopped: v0.0.48 to v0.0.51 have none, so the repo's "Latest release" badge says v0.0.47. Nothing records a decision to stop. The step was never in `RELEASING.md`'s checklist or the workflow, so it lapsed. The Releases carry no assets (npm carries the binaries), and nothing else consumes them.

**Why keep it.** The "Latest" badge, the releases feed for people who watch the repo, and notes readable without opening `CHANGELOG.md`; and the text already exists in the release commit.

## Do

- `release.yml`: a final job, only for a tag push and only after `publish`, creates the GitHub Release from the `## [vX.Y.Z]` section of `CHANGELOG.md` in the tagged commit (the same text as `yaks release changelog --release`, with no yaks binary or farm needed); idempotent, so a rerun edits instead of failing.
- Fail early, before any irreversible publish: the lockstep check also refuses a tag whose `CHANGELOG.md` has no section for it, so a release commit that forgot `yaks release changelog -o CHANGELOG.md` cannot publish.
- `RELEASING.md` says all of that, and the manual fallback.
- Backfill v0.0.48 to v0.0.51 from the farm's generator, so "Latest" is right.

Family of [yaks-7278](/yaks/yaks/72/yaks-7278.md) and [yaks-c754](/yaks/yaks/c7/yaks-c754.md) (the other release-pipeline yak).

#### 2026-12-28T19:02:49Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-29T23:23:09Z

*pi-yaks*

Verified on the first real tag, v0.0.52 (run 52632923615): the `github-release` job ran after `publish` and succeeded; `gh release view v0.0.52` shows it published, not a draft, marked Latest (v0.0.51 and the backfilled 0.0.48 to 0.0.50 behind it), no assets, and its body is the changelog section byte for byte (heading line included). The release commit carried the regenerated CHANGELOG.md, which is what the workflow's new guard checks before anything is published. No manual step was needed; nothing was re-tagged.

#### 2026-12-29T23:23:12Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T23:23:12Z

*pi-yaks · kind: change · section: none*

No user-facing change.
