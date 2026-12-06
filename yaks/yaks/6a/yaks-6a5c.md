---
id: yaks-6a5c
title: Children run from farm content don't inherit OSC7577_TOKEN
status: hairy
type: task
priority: 3
created: '2026-12-06T03:13:38Z'
parent: yaks-9551
tags:
- cli
---

`yaks verify` runs a yak's `verify:` command (or the config default), which comes from farm files and can arrive through `yaks sync` from someone else. The Program Resume Protocol's security section says a program should remove `OSC7577_TOKEN` from children it trusts less than itself, or such a child could register a command the terminal later runs with the user's full rights. Findings: [Rex terminal integration](/doks/research/rex-terminal-integration.md#program-resume-protocol-osc-7577).

- Remove `OSC7577_TOKEN` from the environment of `verify:` commands, and from any other process yaks starts from farm content (audit for others).
- One line per spawn site; a test that the child's environment lacks the variable.

Independent of the rest of the family; can land any time.
