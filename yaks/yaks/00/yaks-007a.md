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

#### 2026-12-26T20:25:04Z

*pi-yaks*

Correction to the cost counter-weight above, from [the survey](/doks/research/pi-extension-landscape.md#4-pi-can-carry-many-tools-without-paying-for-them-a-correction): a tool's schema is sent on every request only at `exposure: "direct"`. Pi also has `deferred` (found by `tool_search`, one prompt line per namespace) and `codemode`, and `pi-dogsled` registers its CLI as an MCP server (`<bin> mcp`) with everyday tools direct and the rest deferred. So the remaining question is only whether a typed tool beats a heredoc for the model; measure that. If tools go ahead, persist their result `details` as a versioned, size-bounded shape, as `pi-tickets` does, so replaying an old session cannot throw.
