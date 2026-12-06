---
id: yaks-59f2
title: 'Open URLs and files on the client machine: honor BROWSER and rex open'
status: hairy
type: bug
priority: 2
created: '2026-12-06T03:13:36Z'
parent: yaks-9551
tags:
- tui
---

The TUI opens a URL or an attachment with [`os_open`](code:src/tui/source.rs#L68-L77), which always runs `open` or `xdg-open` on the machine yaks runs on. When that machine is a remote Rex server (a Linux dev box), it opens nothing useful, or opens it on the wrong machine.

Rex sets `BROWSER=rex-open` in its terminals, and `rex open` opens a URL in the client's browser, or downloads a file to the client and opens it there. Findings: [Rex terminal integration](/doks/research/rex-terminal-integration.md#opening-on-the-client).

## Fix

- URLs: use `$BROWSER` when it is set (one program name, as most tools read it), else the OS opener. This also helps plain SSH sessions where the user set `$BROWSER`.
- Files (attachments, sources): when `REX_BLOCK` is set and `rex` is on `PATH`, use `rex open <file>`; else the OS opener.
- One place decides; the TUI's other openers go through it. A test for the choice, with the environment injected.

## Evidence

From a Rex pane on a remote server, open a link and an attachment in the TUI and see both open on the Mac. If no remote server is at hand, at least show `rex open` is chosen in a local Rex pane.
