---
id: yaks-fbed
title: 'npm launcher keeps node as the foreground process: Rex shows a Node icon, and resume and process detection see node'
status: hairy
type: bug
priority: 2
created: '2026-12-08T20:50:54Z'
tags:
- release
---

An npm or pnpm install runs yaks through [the launcher](code:npm/yaks/bin/yaks.js), which starts the native binary with `spawnSync` and waits. `node` stays alive as the parent and as the terminal's foreground process, so anything that looks at the foreground process sees `node`, not `yaks`.

Found on 2026-12-08 in Rex: after Joel switched to the pnpm install, his `yaks tui` tabs changed to Rex's Node icon. `rex block call -b <block> process` on those panes reports `foreground: { name: "node", path: ".../node/26.13.1_2/bin/node" }` (the cwd is still right). The pnpm shim itself is fine (`exec node .../bin/yaks.js`); the extra process is the launcher's.

## Why it matters beyond the icon

- **Rex resume ([yaks-d619](/yaks/yaks/d6/yaks-d619.md))**: Rex refuses to resume a program that "runs under another program that isn't a shell" (`untrusted_reason: wrapped`), and checks that the process that reported is the program its command starts (`program_differs`). A TUI under the node launcher would be refused.
- **Detect rules**: a `detect = true` rule for `yaks tui` matches the foreground command line, which is now `node .../yaks.js tui`.
- **Finding TUIs by process ([yaks-76dd](/yaks/yaks/76/yaks-76dd.md))**: "a pane whose foreground is `yaks`" stops working.
- **Signals**: a binary killed by a signal exits the launcher with status 1, so the shell never sees the signal.

## Options

- **Replace the launcher at install time**, as esbuild does: a `postinstall` that links or copies the platform binary over the bin entry, keeping the JS launcher as a fallback. pnpm skips install scripts by default, so this alone doesn't fix Joel's case.
- **A Unix bin that `exec`s**: npm and pnpm shims honour a `#!/bin/sh` bin, so a tiny shell script that resolves the platform package and runs `exec <binary> "$@"` replaces itself. Windows still needs the JS path (or `.cmd`); check how cmd-shim handles both.
- Node can't `exec` in place, so a pure-JS fix isn't available.

## Evidence

In a Rex pane after the fix: `rex block call -b <block> process` shows `name: "yaks"` for an npm- and a pnpm-installed `yaks tui`, and the tab icon is no longer Node.
