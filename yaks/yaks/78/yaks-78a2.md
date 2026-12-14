---
id: yaks-78a2
title: 'check: code-moved ignores pinned citations in research doks'
status: shorn
type: task
priority: 3
created: '2026-12-10T21:06:30Z'
parent: yaks-5f7e
tags:
- cli
- doks
---

First real run of `code-moved` ([yaks-6cf2](/yaks/yaks/6c/yaks-6cf2.md), 2026-12-09): nine lines across four doks, of which three come from point-in-time research doks. `doks/research/vercel-board.md` pins `src/main.rs` at the commit it was read; its claim is "this is what the code was then", so 26 commits since say nothing about whether it is wrong. Joel agreed (2026-12-10) with the lean: skip pinned `code:` citations in doks tagged `research`. Needs no new field, since research doks already say "read on <date>".

Unpinned citations in research doks and everything in other doks stay flagged. Add a test for each, update the `yaks check` paragraph in `docs/cli.md` and the `yaks-research` skill, and say in the finding's help text why research pins are skipped.

#### 2026-12-14T01:16:47Z

*memory-1*

Evidence from the first verify pass (memory-1, 2026-12-14, [yaks-83e6](/yaks/yaks/83/yaks-83e6.md)), which widens this yak's scope. Of the five doks `code-moved` flagged, four carry only **pinned** citations, and all four are snapshots by intent: three research doks (`graphicle`, `no-ai-slop-manifesto`, `vercel-board`) and one *design* dok (`one-document-model`, a dated code inventory taken before the work it designs). The fifth (`knowledge-store`, an **unpinned** link to `docs/README.md`) was the only real drift, and fixing it took the whole pass. Earlier, `architecture-boundaries` was flagged for the same reason.

So skipping pinned citations only in doks tagged `research`, as planned, would still flag `one-document-model`. A pin says "as of this commit"; an unpinned link says "as of now". Lean, now with evidence: **flag only unpinned citations**, and drop the clock-since-pin finding, since a pinned citation cannot have drifted from what it pins. Joel's own 2026-11-14 remark on [yaks-6cf2](/yaks/yaks/6c/yaks-6cf2.md) (pinned ones shouldn't drift) points the same way. Decide when this is picked up.

#### 2026-12-14T17:05:20Z

*memory-1*

Joel, 2026-12-14: SGTM to flagging only unpinned citations. Not yet implemented.

#### 2026-12-14T21:24:28Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T21:28:45Z

*memory-1*

Landed (PR 8). check skips pinned code citations: a pin names a commit, so it is a snapshot; the clock-since-pin finding, the pinned part of code-gone's history rule and the 'pin the checkout lacks' note are gone. Unpinned citations behave as before. CI green.

#### 2026-12-14T21:28:45Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T21:28:45Z

*memory-1 · kind: change · section: changed*

`yaks check` no longer reports `code-moved` for a `code:` link pinned to a commit (`@<sha>`): a pin is a snapshot and cannot drift. Unpinned citations are checked as before.
