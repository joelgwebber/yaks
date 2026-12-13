---
type: session-review
title: 'Research: what Trama does and what yaks could take'
source: session-note
actor: Research
person: Joel Webber
host: joel
harness: delta
thread: ksQQTMVEuq5PRICyOuS13P-IHpLOAKmgfpIBxBCA0aLJyrhJPreUvVwLftHG
day: 2026-12-08
written: '2026-12-08T21:01:17Z'
good: 1
unclear: 1
promoted: 2026-12-13
---

## Summary

The person asked for a clear picture of Trama (trama.alessandrobrunoh.it), a hosted task tracker for people and coding agents, to decide whether it holds ideas for yaks. The landing page is JavaScript-rendered, so a plain fetch returned nothing; the browser tool read the landing and `/why` pages, and a shallow clone of its GitHub repo gave `VISION.md`, `NON-GOALS.md`, the `/trama` skills and the CLI and MCP READMEs. I did not sign up or run it. The report compared it with yaks and listed ideas worth taking and ideas to skip. No yaks were filed and no farm documents were written: the report is only in the thread.

The main finding: Trama's one strong idea for yaks is decisions recorded with file paths and looked up before editing a file (`trama decisions --path`). Second is a staleness flag on a record whose source thread has moved on.

## Turns

- unclear: survey Trama and say whether it has useful ideas for yaks. No reaction yet. The report's claims about yaks (no path-scoped decision lookup, `Decision:` notes only) rest on grepping `docs/cli.md`, the README and the yaks skill, not on reading the code.
- good: run the upkeep skill and leave this session note.

## Saved

Nothing in the farm. The Trama clone lived in the turn's scratch directory and is gone.

## Lessons

- A JavaScript-rendered site returns only "enable JavaScript" to `fetch`. Use the browser's `evaluate` with `document.querySelector('main').innerText` for readable text. Check for a public repo too, since the repo's docs said more than the site did.
- A "does yaks already have X" claim needs more than grepping the docs. The next session should check `src/` and the farm's yaks (`yaks find`) before saying a feature is missing.
- `yaks list --search decision` matched hundreds of yaks, so it is no use for checking whether a topic already has a yak. Try `yaks find` or a tighter query.
