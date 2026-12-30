---
id: yaks-66a8
title: 'A title with an escaped apostrophe and a '' #'' reads back empty: strip_comment ends a single-quoted scalar at the first of '''''
status: shorn
type: bug
priority: 1
created: '2026-12-30T17:25:49Z'
tags:
- pi
---

`yaks create "the TUI's # lookup"` writes `title: 'the TUI''s # lookup'` (correct YAML) and every read of it gives an empty title: `yaks list`, `show`, `--json`, the TUI. Found when `yaks goto` listed yaks-95e2 with no title.

Cause: `fields::strip_comment` ends a single-quoted scalar at the first `'`, so the escaped `''` closes it, the second `'` does not reopen it (the char before it is a quote), and the following ` #` is taken as a comment: the value is cut to `'the TUI''s`, which parses as empty. A double-quoted `\"` has the same hole. A title with an apostrophe and ` #` (`# `-prefixed things like `#` the picker, `#12`) is enough; `'a # hash'` is fine, which is why it went unseen.

Fix: in `strip_comment`, `''` inside single quotes is an escaped quote and a backslash escapes the next character inside double quotes. Regression tests at the `fields` level and through `yaks create` + `list --json`; then look in this farm for yaks whose title read as empty (`yaks list --json`, title ``).

#### 2026-12-30T17:25:51Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-30T17:32:10Z

*pi-yaks*

Fixed and pushed (09d65b88). Cause: fields::strip_comment ended a single-quoted scalar at the first of '' (and a double-quoted one at \"), so a ' #' after the escape was cut as a comment. Two yaks in this farm were blank (yaks-95e2 and this one); none now. Unit test fails against the old function and each half of the fix is pinned (mutations); a CLI test creates, lists, shows and goto-finds the title. Not checked: other parsers of YAML in the repo (the merge driver, the index) — they share fields.rs, but I did not read them for the same shape of bug.

#### 2026-12-30T17:32:10Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-30T17:32:10Z

*pi-yaks · kind: change*

A title with an escaped apostrophe and a ' #' (the TUI's # picker) no longer reads back empty; fields::strip_comment steps over '' and backslash escapes
