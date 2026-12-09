---
id: yaks-87bf
title: 'land/preflight: refuse committed conflict markers, and regenerate snapshots instead of hand-merging'
status: hairy
type: feature
priority: 3
created: '2026-12-09T03:42:22Z'
tags:
- cli
- git
---

Mechanism for a lesson that already sits in [/doks/lessons.md](/doks/lessons.md#landing-parallel-workers) and recurred: the rule (land workers that share a line as one serial arc; name each worker's part) was in context and a landing still went wrong. On 2026-12-03 a hand-resolved cherry-pick of [yaks-60ad](/yaks/yaks/60/yaks-60ad.md#2026-12-03t001315z) committed conflict markers in 28 insta snapshots and 27 docshot SVGs, found and fixed afterwards.

More words will not stop that. Two mechanisms, either alone helps:

- `yaks preflight` (and `yaks land` after a resolved cherry-pick) fails when any file in the commit range holds a line starting with `<<<<<<<`, `=======` and `>>>>>>>` in a tracked non-markdown file. It names the files.
- When the conflicted files are generated (`src/tui/snapshots/`, `docs/assets/`), `yaks land` says to regenerate them (`cargo insta`, `cargo test docshots -- --ignored`) rather than merge.

Related: [yaks-760d](/yaks/yaks/76/yaks-760d.md) (land records nothing after a resolved cherry-pick) is the same code path.
