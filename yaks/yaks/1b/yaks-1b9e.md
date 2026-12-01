---
id: yaks-1b9e
title: Generalize `#` (open-by-id)
status: shorn
type: feature
priority: 3
created: '2026-12-01T14:57:56Z'
parent: yaks-cdcb
tags:
- tui
verify: cargo test --workspace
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

#### 2026-12-01T20:24:02Z

*pick-2*

Start `Tue Dec  1 20:00:03 UTC 2026`. Top-level `/Users/joel/src/yaks/.delta/worktrees/rxd1rh7y6nn1/yaks`, base `d56ab979`. Farm file `yaks path yaks-1b9e`.

Plan (read the code first):

- Rows: `PickKind` gains `Attachment`, `Directory`, `Shed`. Files are gathered once when `#` opens (`FuzzyPick::files`, one `read_dir` per yak and per dok with attachments, through `farm::attachments_of` and `Address::attachment_dir`, the CLI's own rules); sheds come from the Sheds tab's snapshot.
- Open: yak and shed as now; dok, source and session by `open_farm_doc`; attachment and directory through `place_of_dest` / `open_place` (the one resolver); a shed switches to the Sheds view, cursor on its row, pane on its detail, all inside one `App::jump`.
- Rank: `rank, priority, recency (index time of the row, or of the owner's file for an attachment; a shed's last write), key`.
- Cache: the ranked handles live in `FuzzyPick::ranked`, keyed by query text + `App::data_gen`, so a frame never re-ranks.
- `offers_docs` keeps meaning "doks too" (completion); a new `offers_files` is `Goto` without `only`, so completion, `D`, `R` and `B` keep their filters.

![pick-mixed](yaks-1b9e/pick-mixed.png "# over 'v0.0.41' on a copy of the farm: dok, session, yak, then dir and attach rows")

![pick-mixed](yaks-1b9e/pick-mixed.svg "same frame, SVG")

[pick-mixed](yaks-1b9e/pick-mixed.txt "same session, text frames (last is the mixed one)")

#### 2026-12-01T20:55:20Z

*pick-2*

Milestone: implementation, tests, docs, frames done; running the full gate via yaks verify (background).

#### 2026-12-01T21:03:21Z

*pick-2 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-01T21:06:15Z

*pick-2*

Summary. The `#` picker now lists attachments (`attach`), directories (`dir`) and sheds (`shed`) beside yaks, doks, sources and sessions.

- **Rows.** `goto_files` gathers them once when `#` opens, through `farm::attachments_of` and the yak and dok attachment directories, plus the Sheds snapshot. A directory row appears only when something is in it, and one row per sub-directory.
- **Open.** An attachment or directory goes through `place_of_dest` and `open_place`, the link opener, so `o` comes back. A shed goes through `goto_shed`, one `App::jump`: Sheds view, cursor on the shed, pane open.
- **Rank.** After the existing tiers (rank, then priority) comes recency, newest first: the index modified time of a yak or dok, of the owner for an attachment or directory, and a shed's last write. With no index answer the order is by key, as before.
- **Once per keystroke.** The ranking is kept in `FuzzyPick::ranked`, stamped with query and data generation, so the frame and key handlers read it. A test pins this with a rank counter.
- **Filters kept.** Only `#` fills `FuzzyPick::files`; completion, `D`, `R` and `B` never see the new kinds (test).
- **Docs.** `NavGoto` help lines (6) and `docs/tui.md` (the `#` paragraph and the completion bullet).

Evidence: frames attached (`pick-mixed.png`, `.svg`, `.txt`) from a copy of the farm. Gate `yaks verify`: PASS, 1493 passed, 24 ignored in the lib, 54 test binaries, none failed. `cargo fmt --check` clean.

Decision: a shed pick that the Sheds view's live query hides says so rather than opening nothing.
Decision: `kind:` scopes read an attachment or directory as its owner's kind and a shed as a yak; own kinds wait for the narrowing chips, yaks-4d69.
Decision: an attachment or directory row is found by its name (`yaks-1a2b/shot.png`), not by the owner's title.

#### 2026-12-01T21:06:16Z

*pick-2 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIvsq5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-01T21:06:16Z

*pick-2 · kind: change*

# picker also lists attachments, directories and sheds (kind column, recency tiebreak, one ranking per keystroke)

#### 2026-12-01T21:06:56Z

*nav-design · kind: landed · commit: 562708bab80150c82f9ac16d0aa1a8afafd88df6 · source: c962eef7b6c70ac605e41d19e39bfa1df79dddcb · branch: main*

landed: [562708ba](https://github.com/joelgwebber/yaks/commit/562708bab80150c82f9ac16d0aa1a8afafd88df6) yaks-1b9e: # opens attachments, directories and sheds; recency tiebreak; rank once per keystroke

#### 2026-12-01T21:07:45Z

*sched-1*

Yakherd check (nav-design): landed as `562708ba`. I looked at the frame: `#` with the query v0.0.41 lists dok, session, yak, dir and attach rows, each showing its kind. The ranking is computed once per query and stored on `FuzzyPick`; fmt is clean. The picker's row is still its own renderer; it gets the shared row with [yaks-60ad](/yaks/yaks/60/yaks-60ad.md).
