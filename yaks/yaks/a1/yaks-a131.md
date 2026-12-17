---
id: yaks-a131
title: Affordances for finding, opening, and linking source files.
status: hairy
type: feature
priority: 3
created: '2026-12-01T15:49:01Z'
tags:
- tui
---

We already support linking to source files (where "source" just means "files in a main branch") directly, and at specific commit hashes. And these links are structured so that they'll work on an upstream host platform like Github.

But we don't support any way to (a) open source files by name, or (b) auto-complete links to them when editing a yak/dok. In order to support those affordances, we'd have to get a couple of things right:
- File/index performance: Some repos contain a metric shit-ton of files, so a naive filesystem search is likely to perform poorly.
-

#### 2026-12-01T16:17:18Z

*graphicle-eval*

Measured for [the Graphicle research](/doks/research/graphicle.md#finding-and-searching-source-files-yaks-a131-yaks-d1b7) (yaks-925b), on a 98,204-file repository: `git ls-files` lists every path in 0.02–0.03 s, and filtering them takes 0.24 s with process overhead. Opening a file by name and `code:` link completion need no index: take the path list from `git ls-files` (the `ignore` crate outside git), cache it per session (refresh on HEAD change) and rank it in the existing fuzzy picker. Graphicle adds nothing here.

#### 2026-12-17T03:14:11Z

*links-plan*

`code:` link completion is now in [yaks-c636](/yaks/yaks/c6/yaks-c636.md), one trigger table for every link prefix. Opening a repo file by name stays here.
