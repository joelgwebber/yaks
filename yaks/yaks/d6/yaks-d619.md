---
id: yaks-d619
title: 'Rex resume: the TUI reports a resume command (OSC 7577)'
status: hairy
type: feature
priority: 3
created: '2026-12-06T03:13:34Z'
parent: yaks-9551
depends_on:
- yaks-c961
- yaks-fbed
tags:
- tui
---

When a Rex server restarts (an update, a reboot), it restores every session and pane; a pane comes back running its program only if the program reported a resume command with the Program Resume Protocol (OSC 7577) **and** a trust rule in the user's `init.lua` allows it. Findings: [Rex terminal integration](/doks/research/rex-terminal-integration.md#program-resume-protocol-osc-7577).

Builds on the saved session state ([yaks-c961](/yaks/yaks/c9/yaks-c961.md)): without it, a resumed TUI is no better than what a no-code detect rule already gives.

## Shape

- Give each TUI instance an id and keep its state per instance. Report `argv = yaks -C <checkout> tui --resume <instance-id>` (or `cwd` plus the id), and report again whenever it changes. `--resume` with a missing state file starts normally.
- Report only when `OSC7577_TOKEN` is set; compute `mac` as the spec says (SHA-256 of body, `:`, token; no HMAC).
- Remove `OSC7577_TOKEN` from every child the TUI starts (`$EDITOR`, openers, sync), and report again after a suspended `$EDITOR` returns.
- `clear` when the user quits; never on SIGHUP or SIGTERM.
- Prune per-instance state files by age (about 30 days since last saved or loaded).

## Docs

- `docs/tui.md`: the trust rule to add, for example `rex.set("resume.trust.yaks", { command = { "yaks", "tui", "--resume", rex.match.id }, flags = { ["-C"] = { "keep", values = 1 } } })` (check the real flag shape against Rex), and how to debug with `rex block call -b "$REX_BLOCK" program_resume_records`.
- Also the no-code fallback: a `detect = true` rule for plain `yaks tui`.

## Evidence

Run the TUI in Rex, check `program_resume_records` shows the command as trusted, restart the Rex server, and confirm the pane comes back at the same place.
