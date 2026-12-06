---
id: yaks-ffa3
title: TUI reports its state with the Program Status Protocol (OSC 7501)
status: hairy
type: feature
priority: 2
created: '2026-12-06T03:13:32Z'
parent: yaks-9551
tags:
- tui
---

A `yaks tui` left open in a back tab should tell the terminal when it needs you. The Program Status Protocol (OSC 7501) does that: Rex shows it on the tab, in its Activity list, in the session picker, and (when Rex is in the background) as a macOS notification, a Dock badge and a sound. Terminals that don't know the sequence ignore it. Findings and the live test: [Rex terminal integration](/doks/research/rex-terminal-integration.md#program-status-protocol-osc-7501).

## What to report

- **Root record:** `state=blocked:kind=question:app=yaks:msg=<n yaks await you>` while the inbox has yaks awaiting a human (the same rows `yaks inbox --for human` lists), else `state=idle:app=yaks`. Re-report when the count changes, so the message stays current.
- **Background work as child records:** the interval sync ([`AutoSync`](code:src/tui/farmsync.rs)) as `id=sync`: `working` while it runs, `clear` on success, `error` with the reason on failure.
- **On exit:** nothing. The terminal drops `working` and `blocked` when the process exits.

## How

- One small module that formats a report (base64 `msg`/`title`, the protocol's limits) and writes it to the terminal only when stdout is a tty, never in `--headless`. No Rex detection needed.
- A test of the encoding against the spec's examples; for the live check, run the TUI in a Rex tab, `yaks ask` from another shell, and read the record with `rex block call -b <block> program_status` (and look at the tab).

## Questions for the design pass

- Does an answered-but-unpicked-up yak (`needs: agent`) count, or only `needs: human`? Lean: only human; the agent side has `yaks wait`.
- Should a new ask make the TUI report `done`-style attention once it has been seen in the TUI? Lean: no, `blocked` clears when the inbox empties.
- Other states worth reporting: a commit or sync that needs attention (conflicts) as `error`?
