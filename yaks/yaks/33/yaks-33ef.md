---
id: yaks-33ef
title: 'Fix what was just stored: update <id> --fix-links with no new text rewrites the last note in place'
status: shaving
type: feature
priority: 2
created: '2026-12-17T05:31:21Z'
parent: yaks-50df
tags:
- cli
- links
verify: cargo test -p yaks
---

Found checking [yaks-87b1](/yaks/yaks/87/yaks-87b1.md) at landing. A write prints its findings after the text is stored, but nothing fixes the text already stored: re-running with `--fix-links` adds a second note, and the brief only says "use it in your next text". So an agent that reads the warnings has no one-command way to correct the note it just wrote, and the farm keeps the bare references the lint named.

- `yaks update <id-or-dok> --fix-links` with nothing else to write applies the one-answer fixes in place to the yak's latest note (or `--all-notes`: description and every note; a dok's body), under the farm lock, as one commit, printing what it fixed and what it left (enumerations, run-ons).
- The warning block ends with that command, so the fix is one copy-paste away.
- The brief's notes line and `docs/cli.md` say so.

Also seen: with `YAKS_DIR` set, the lint finds no code checkout from the current directory, so commit and repo-path findings are silent (normal discovery finds them). Decide whether `YAKS_DIR` should still read the code repo from the working directory.

#### 2026-12-17T06:00:36Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
