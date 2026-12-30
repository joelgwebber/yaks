---
id: yaks-60d4
title: 'yaks open: put a yak, dok or view in a split beside you, or full-terminal, as your config says'
status: shorn
type: feature
priority: 2
created: '2026-12-30T16:28:29Z'
parent: yaks-89b3
tags:
- pi
---

`yaks open [TARGET] [--in split|full] [--dir auto|right|left|below|above] [--size PCT] [--dry-run] [--json]`: open a yak, note, dok, commit, code range or view (the target of `yaks tui --open`, or a view name, as `/yaks` takes) where the person's setup says, so Pi, a shell and later Rex blocks behave identically.

- **Config**, in `~/.config/yaks/config.yaml` (an `open:` map: `in: [split, full]`, `split: {direction: auto, size: 40, reuse: true, focus: true, command: ""}`), read with the file's existing rules; the flags override it.
- **Split**: the person's own command (`command`, `{cmd}` for the line) wins, then tmux (`$TMUX`, targeting `$TMUX_PANE`, not whichever pane is active), then Rex (`$REX_BLOCK`). It runs this yaks' own `current_exe`, not whatever `yaks` is on the multiplexer's PATH, with the cwd and `YAKS_DIR` passed on. Reuse: tmux marks the pane with the pane option `@yaks_open` and respawns it; Rex labels the block and closes and re-splits it. Focus the new split by default. Direction `auto`: from the terminal's shape (`TIOCGWINSZ` on `/dev/tty`).
- **Full**: runs `yaks tui ...` in this terminal. With `--json` it never takes the terminal: it reports the plan (`placement`, `argv`, `opened`) and the caller (Pi) runs it.
- **Validates first**: an unknown yak or path is an error on stderr, exit 1, before anything opens (today the split opens and vanishes in under 1.5 s with the error unseen).
- A view name is recognised as `/yaks` does (`views::find`, `overdue` for Due).

Tests against fake `tmux` and `rex` on PATH (calls logged), as the extension's are today. Docs: `--help`, `docs/cli.md`. Design: [yaks-89b3](/yaks/yaks/89/yaks-89b3.md), decisions in its notes.

#### 2026-12-30T16:28:38Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-30T16:41:55Z

*pi-yaks*

Committed and pushed (the commit above). Verified in a real tmux (auto right/below, mark, focus, replace-on-reopen) and with fake tmux/rex shims for every branch; 14 mutations caught. Rex's reuse path (rex block ls --json, close the labelled block in the anchor's window, then split) is unverified on a live Rex: Joel, please try `yaks open yaks-c701` twice from a Pi or shell inside Rex and watch that the second open replaces the first. Also needs a look: what `rex split --json` prints (the pane field is read from `block_id` and may be null).

#### 2026-12-30T17:24:23Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-30T17:24:23Z

*pi-yaks · kind: change*

yaks open: a yak, dok, view or commit opened in a split of tmux/Rex or this terminal, from ~/.config/yaks/config.yaml (JSON contract 8)
