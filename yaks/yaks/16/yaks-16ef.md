---
id: yaks-16ef
title: 'Release doks: schema 11''s mention linking makes old release doks'' generated blocks look out of date; e61e''s change line lands in v0.0.21''s range'
status: hairy
type: bug
priority: 3
created: '2026-12-01T01:27:27Z'
tags:
- doks
---

Found preparing v0.0.43. After the schema-11 migration `yaks check` reports three release doks out of date:

- v0.0.42 only lacked `range: v0.0.41..v0.0.42` and `tag:` (filled once the tag exists); regenerated.
- v0.0.13: the migration linked bare yak ids inside the generated block, but the generator writes titles (bare ids) for yaks with no change line, so the block no longer matches. migrate11 should leave the `<!-- yaks:changes -->` block alone, or the generator should write the links the writer would.
- v0.0.21: its range `v0.0.20..v0.0.21` contains an old in-tree farm commit `9d2a61c2` ("yaks: created yaks-e61e") from before the farm moved to its own branch, so yaks-e61e (shorn this cycle, released in v0.0.43) now appears there. `release changes` should ignore farm commits (`yaks:` subjects or farm-path-only commits) in a code range.

Not regenerated, since doing so would put e61e in the wrong release.
