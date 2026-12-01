---
id: yaks-1b9e
title: Generalize `#` (open-by-id)
status: shaving
type: feature
priority: 3
created: '2026-12-01T14:57:56Z'
parent: yaks-cdcb
tags:
- tui
---

Currently this only works for yaks, not other types of doks. It seems like this should be a fairly easy thing to implement alongside things like [yaks-728e](/yaks/yaks/72/yaks-728e.md).

#### 2026-12-01T19:59:04Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T19:59:07Z

*sched-1*

Claim (yakherd `nav-design`), batch 2. Owner: worker `pick-2` (claude-sonnet-5-5), base `d56ab979`.

Scope (`src/tui/fuzzy.rs`, plus the `#` open path in `handlers.rs`): doks, sources and sessions already landed with [yaks-958d](/yaks/yaks/95/yaks-958d.md). Add to the `#` picker:

- attachments of every yak and dok;
- directories (a yak's attachment directory; dok directories);
- sheds (actor names; open the shed in the pane as the Sheds tab does).

Each row shows its kind. Opening goes through the existing openers (`open_farm_doc`, the directory view, the shed pane), so `o` comes back. Ranking adds recency (the index's modified time, where present) as a tiebreak after the existing tiers. Compute `candidates()` once per keystroke, not twice per frame (`fuzzy_total` plus render). Completion in editors and `D`/`R`/`B` keep their current kind filters.

Out of scope: narrowing chips ([yaks-4d69](/yaks/yaks/4d/yaks-4d69.md), deferred); code files ([yaks-a131](/yaks/yaks/a1/yaks-a131.md)); `viewmodel.rs`, `view.rs` and `tree.rs` (worker `lens-1`); pane headers (worker `name-1`).

Evidence: tests for picking an attachment, a directory and a shed (each opens; `o` returns); a frame of `#` listing mixed kinds (attach); help lines (`NavGoto`), `docs/tui.md`; gate; fmt.
