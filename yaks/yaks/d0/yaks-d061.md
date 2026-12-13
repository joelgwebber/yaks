---
id: yaks-d061
title: 'source add -C <checkout> makes relative --text paths fail: say so, or resolve them against the caller''s directory'
status: hairy
type: bug
priority: 4
created: '2026-12-13T23:45:04Z'
tags:
- cli
- doks
---

From the research worker's friction report (km-research, 2026-12-10). `yaks source add -C <farm checkout> file.md --text page.txt` changes directory first, so a relative `--text` (or the file argument) is read from the checkout and fails with "no such file". The fetching howto says to give absolute paths but not why, and scratch directories are not git repositories, which is what makes `-C` necessary in the first place ([yaks-76a3](/yaks/yaks/76/yaks-76a3.md) is the related "not-in-a-repo error should name -C" yak).

Either resolve relative paths against the caller's directory before applying `-C` (like `git -C`'s siblings do for pathspecs they are given), or have the error name the checkout directory it looked in.
