---
id: yaks-56c8
title: 'tests/lint_on_write: fails about one run in seventy when the scratch commit''s sha starts with nine decimal digits'
status: shorn
type: bug
priority: 3
created: '2026-12-29T22:59:37Z'
tags:
- tests
---

`tests/lint_on_write.rs` failed on the v0.0.52 release commit's CI (`a_writer_prints_each_finding_with_its_fix_and_writes_the_text_as_given` and `fix_links_applies_the_one_answer_fixes_and_leaves_the_rest`, both missing a `commit:` link for `127681522`), and passed on the commit before.

Cause, shown with this repo's own history: the lint links a commit only when its 7-40 hex characters include a digit and a letter (`markdown_lint.rs`: a bare number is not a commit). The test names the scratch commit by `sha[..9]`. About one sha in seventy has nine decimal digits first (a probe of 100,000 shas: 1.48%), and then the lint is correctly silent. Both tests commit the same content in the same second, so they get the same sha and fail together. A commit of this repo with an all-digit prefix (`313116359`) produced no finding in a scratch clone; one with a letter (`24ac80e0f`) was linked.

Fix: the fixture commits again, with a different message, until the abbreviation has a letter. Not touched: the lint's rule, which is right.

#### 2026-12-29T22:59:38Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-29T22:59:41Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T22:59:41Z

*pi-yaks · kind: change · section: none*

No user-facing change.
