---
id: yaks-588c
title: 'Pi extension: a `/yaks` picker (next, inbox, shaving) and yak-id autocomplete'
status: hairy
type: feature
priority: 3
created: '2026-12-26T19:47:27Z'
parent: yaks-f43a
depends_on:
- yaks-b836
tags:
- agent
---

After the first slice ([yaks-b836](/yaks/yaks/b8/yaks-b836.md)). Pi can show lists and dialogs itself, so a quick look or a one-line action need not leave Pi; anything bigger hands off to `yaks tui` (`/yaks-tui`). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

- **`/yaks`**: `ctx.ui.select` over `yaks next --json`, `yaks inbox --json` and the shaving yaks. Choosing a row shows `yaks show --json` (the freshest note first) with a few actions: shave, add a note, open in the TUI (with `tui --yak` once [yaks-c701](/yaks/yaks/c7/yaks-c701.md) exists).
- **Autocomplete**: `ctx.ui.addAutocompleteProvider` completing the herd prefix (`yaks-`, `schism-`) to the id and title, from `yaks list --json`, the way `examples/extensions/github-issue-autocomplete.ts` does for issues. A distinct trigger character if the prefix collides with prose.
- **Writes** go through the CLI with the session's actor ([yaks-3217](/yaks/yaks/32/yaks-3217.md)), never to files.

Open: whether the picker earns its keep beside `/yaks-tui`. Decide after living with the first slice.
