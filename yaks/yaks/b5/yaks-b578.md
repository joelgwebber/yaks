---
id: yaks-b578
title: The TUI's background sync can make git or ssh prompt on the TUI's terminal and swallow keystrokes
status: shaving
type: bug
priority: 3
created: '2026-12-29T19:03:07Z'
tags:
- tui
---

The TUI's background sync can make `git` (or `ssh` under it) prompt on the terminal the TUI owns. The prompt is drawn over the frame and reads the person's keystrokes, so `j`/`k` and most other keys seem dead. Found while looking into [yaks-1b7b](/yaks/yaks/1b/yaks-1b7b.md) (keys dead over ssh); it is one real way to get that symptom, not shown to be Joel's.

## Cause

`tick_auto_sync` ([src/tui/farmsync.rs](code:src/tui/farmsync.rs)) runs `Farm::sync` on a thread every `sync_interval` (default 5 m) when the farm has a remote. `sync.rs` runs `git ls-remote`, `fetch` and `push` with `.output()`: stdin is null, but git's credential prompt and ssh's passphrase / host-key prompt open `/dev/tty`, not stdin. A machine with no credential helper or no loaded key (a fresh ssh target is the common case) prompts. The TUI's `U` key runs the same sync in the foreground, so it has the same hole. Only `branchlog.rs` sets `GIT_TERMINAL_PROMPT=0`, and that does not cover ssh.

## Repro

Pty harness (attached `ptyharness.py`; a fake terminal that answers the startup queries), a scratch farm whose `origin` is an https URL that needs a login, `sync_interval: 3s`, and no credential helper:

```sh
GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 YAKS_NO_AUTOSYNC= \
  python ptyharness.py --keys "8:j,8.5:j,9:k,9.5:j,12:j,12.5:j" -- yaks tui
```

The last frame has `Username for 'https://github.com':` at the bottom, the tab row gone, rows drawn twice, and the selection did not follow the last two `j` (attached `frame-git-prompt.txt`).

## Done when

A sync the TUI starts (the interval's and `U`'s) never reads or writes the terminal: a missing credential is a one-line failure in the notification, as an unreachable remote is today. Lean: run these `git` calls in a new session (`setsid` in `git::command`'s policy, so `/dev/tty` cannot be opened and git and ssh both fail instead of asking), rather than `GIT_TERMINAL_PROMPT=0` plus `BatchMode`, which covers git's own prompt but needs a `GIT_SSH_COMMAND` that overrides the person's `core.sshCommand`. A test that a prompting child cannot reach the tty.

[ptyharness](yaks-b578/ptyharness.py)

[frame-git-prompt](yaks-b578/frame-git-prompt.txt)

#### 2026-12-29T21:04:42Z

*pi-ssh-keys · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-29T21:10:25Z

*pi:69ff124f · kind: verify · result: fail*

verify: `cargo test --workspace` -> FAIL (exit 101)

#### 2026-12-29T21:18:57Z

*pi-ssh-keys · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

[frame-after-fix](yaks-b578/frame-after-fix.txt)

[frame-after-fix-notification](yaks-b578/frame-after-fix-notification.txt)

#### 2026-12-29T21:19:56Z

*pi-ssh-keys · kind: landed · commit: 82913840a84f078b6afb99f57e3a12b1626fdba1 · source: cce138877048b06f1836ac1336c1553f7357d5fc · branch: main*

landed: [82913840](https://github.com/joelgwebber/yaks/commit/82913840a84f078b6afb99f57e3a12b1626fdba1) yaks-b578: the TUI's syncs run git with no terminal, so a login it lacks is an error, not a prompt
