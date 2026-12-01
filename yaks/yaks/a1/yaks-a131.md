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
