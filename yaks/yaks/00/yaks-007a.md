---
id: yaks-007a
title: 'Pi extension: a `yaks_note` tool, so notes never pass through shell quoting'
status: hairy
type: idea
priority: 4
created: '2026-12-26T19:47:29Z'
parent: yaks-f43a
tags:
- agent
---

Much of the `yaks` skill's note-writing guidance is about shell quoting: stdin heredocs, and never a backtick or `$` inside a double-quoted argument. A tool `yaks_note({ id, text, meta? })` takes the text as a parameter and pipes it to `yaks update <id> --note -`, so the failure cannot happen: the model never builds the command line. Possibly the same for the `--change` line of `yaks shorn`. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

Counter-weights, to measure before building:

- A tool's schema is sent on every request. One small tool is cheap; seventy typed tools are not, which is why the family does not propose them.
- Models are already good at heredocs. How often was a note actually mangled? Search the farm for the symptom (stray backticks, shell errors recorded in a note) and count.
- The skill text it would replace, in bytes: the "Writing it" paragraph and the quoting warnings in the `yaks` skill.

If the numbers are small, close this as not worth it. A decision from data, not an assumption.
