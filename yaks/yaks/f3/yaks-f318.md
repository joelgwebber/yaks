---
id: yaks-f318
title: Pi session id as the harness name in session notes and the `thread:` on moves
status: hairy
type: task
priority: 3
created: '2026-12-26T22:21:17Z'
parent: yaks-f43a
tags:
- cli
- agent
---

Follow-up to [yaks-3217](/yaks/yaks/32/yaks-3217.md). Two more places a harness is recognised, both Delta-and-Claude-Code only today:

- `harness_from_env()` in `src/main.rs` names the agent app for a session note's `harness:` field (`delta` from `DELTA_*`, `claude-code` from `CLAUDECODE`). A Pi session gives none. `PI_CODING_AGENT=true` is in the environment of every command Pi runs, including a person's `!` commands, which is fine here: a session note written from Pi is a Pi session's note.
- `thread:` metadata on state moves and session notes comes from `$YAKS_THREAD`, else `$DELTA_CURRENT_THREAD_ID` (`THREAD_VARS` in `src/actor.rs`). The Pi session id is the stable id of the conversation and is greppable in Pi's session file name; the full id, not the 8-digit tail.

Decide with [yaks-f4ea](/yaks/yaks/f4/yaks-f4ea.md) (a harness-neutral thread id) and [yaks-3fc6](/yaks/yaks/3f/yaks-3fc6.md) (a session note that records the Delta thread under another `--harness`): the open point is whether `thread:` means "a Delta thread" or "the conversation, whichever harness".
