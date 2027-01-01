---
id: yaks-6f51
title: 'yaks update <dok> --description replaces the whole body, and ''yaks check: has no description'' does not say to use --set description='
status: hairy
type: bug
priority: 3
created: '2027-01-01T20:28:33Z'
tags:
- cli
- doks
---

Hit while working on yaks-d03c: `yaks check` said `doks/design/pi-multi-farm.md has no description: (one sentence on when to read it)`, I ran `yaks update doks/design/pi-multi-farm.md --description "<one sentence>"`, and the dok's whole 19 KB body (the research) became that one sentence, printing only `hash: <h>`. Nothing failed and nothing warned; `yaks check` then saw a description and reported clean. I noticed only when the dok was 549 bytes, and restored it from the farm branch's git history (the commit before).

It is documented (`update --help`: for a dok `--description` is the body, the text before its notes), so this is a footgun, not a defect: the flag shares its name with the frontmatter *field* `description:` that the lint is talking about, which is set with `--set description=...`.

Options, smallest first: (1) the lint's message names the fix: `set it with: yaks update <path> --set description="..."`; (2) `update <dok> --description` prints what it replaced (old size, new size) and, when it would drop more than half of a body or over 1 KB, refuses without `--if-hash` (the guard already exists for stale reads) or a new `--replace-body`; (3) in `--help`, a one-line warning beside the flag. (1) alone would have prevented this.

Also worth a test: `update <dok> --description` keeps the dok's notes and the frontmatter byte for byte (it does, I checked by the restore), and a lint hint test.
