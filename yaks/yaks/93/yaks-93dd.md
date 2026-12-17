---
id: yaks-93dd
title: 'code: links to a directory: code:docs/ lists it, yaks url gives tree/, doctor checks it'
status: shaving
type: bug
priority: 3
created: '2026-12-17T03:13:58Z'
parent: yaks-50df
tags:
- links
- cli
---

`yaks peek code:docs/` and `yaks url code:docs/` fail with "a link may not climb out with ../; link from the farm root" (0.0.47), the wrong message for a link that climbs nowhere. Farm directory links (`/doks/x/`) work. Section 2 of [the plan](/doks/design/writing-links.md#2-code-directories).

- A trailing `/` on a `code:` path names a repo directory: peek lists it, the TUI opens it as a tree (the existing directory view), `yaks url` gives the host's `tree/<branch>/path`, `doctor` reports one that is gone.
- Pinned (`code:dir/@<sha>`) reads the tree at that commit.

#### 2026-12-17T03:37:58Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
