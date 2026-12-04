---
id: yaks-bda5
title: 'What came of a dok: refs --incoming with each yak''s status, closing note and release'
status: shaving
type: feature
priority: 3
created: '2026-11-21T21:21:00Z'
parent: yaks-64c4
depends_on:
- yaks-045c
tags:
- cli
- doks
- search
---

From [the changelog design](/doks/design/changelog.md#archaeology-later). `yaks refs <dok> --incoming` lists the yaks linking a dok; add each yak's status, its closing note (verdict, or the reason for slaughter) and, once yaks release changes exists, the release that shipped it. Answers: what, if anything, ever came of this idea.

#### 2026-12-04T14:56:21Z

*herd-backrefs · kind: move · from: hairy · to: shaving · thread: ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJma45IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-04T14:58:22Z

*herd-backrefs*

Claim (herd-backrefs, coordinator). Worker: `dokrefs-1`. yaks-045c (release changes) has shipped, so the "once it exists" part is in scope.

Scope: `yaks refs <dok> --incoming` (`run_dok_refs` in `src/main.rs`, its `--json`, and the `refs` clap help) gives each referring *yak* its status, its closing note and the release that shipped it. Core logic in a library module (`src/farm.rs` or `src/release.rs`), not in `main.rs`, so the TUI can reuse it later. Docs: `docs/cli.md`, the `yaks` skill's refs line if it describes the output.

Out of scope: TUI (yaks-fb02 owns `src/tui/`); `refs <id> --incoming` for a yak (may share the helper, but its output stays unless trivially the same).

Evidence: real output of `yaks refs doks/design/changelog.md --incoming` before and after, pasted in a note; a test with a scratch git repo for the release lookup; timing of that command with and without `YAKS_NO_INDEX=1` (stays well under a second here). Gate `cargo test -p yaks`. Judge: the coordinator at landing.

#### 2026-12-04T15:22:36Z

*dokrefs-1*

Start (dokrefs-1).

- date -u: Fri Dec  4 15:22:35 UTC 2026
- yaks path yaks-bda5: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/bd/yaks-bda5.md
- checkout top-level: /Users/joel/src/yaks/.delta/worktrees/xqb0k2jrvnas/yaks
- read: the claim note, the design section "Archaeology, later", AGENTS.md (docs-and-help parity, index narrows never changes an answer, cargo fmt).

Before (real output, target/debug/yaks built from this checkout before any change): `refs doks/design/changelog.md --incoming` is one `path  L<n>  dest` row per link, no status/closing/release; 2.37 s cold, 0.54 s with `YAKS_NO_INDEX=1` (the first run rebuilt the index).

#### 2026-12-04T16:06:45Z

*dokrefs-1*

Decision: the closing note is the yak's last note that says something, whenever it was written. "Says something" = a plain note, or a `kind: change` note that is not the `--no-change` marker; every other kind (`move`, `verify`, `landed`, `ask`/`answer`/`pickup`, `checkpoint`, ...) and a bare `moved: a -> b` text is bookkeeping. Only for shorn and dead yaks; hairy/shaving yaks have none (their notes are work in progress).

- Why: `yaks shorn --change` writes the change line right after the move, and the farm has 65 shorn yaks with a plain note after the shear (landing remarks, corrections) against 80 with only bookkeeping after it, so "last note at/after shearing" is the change line or the later word. `yaks slaughter` writes only a `moved: .. -> dead` note, so the reason is the note before it (4 of 8 dead yaks that have a move note have one).
- Rejected: only notes at/after the move to shorn (misses a verdict written just before shearing, and a dead yak's reason is always before the move); the change line alone (a landing remark or correction after the shear is the later word, and a yak shorn without `--change` would show nothing); the first note after the move (arbitrary).

#### 2026-12-04T16:06:46Z

*dokrefs-1*

Decision: release = the earliest release tag whose history holds a non-merge commit that names the yak, by `release::naming`, which I extracted from `release::build` so `release changes` and this share one rule (message holds the whole id, or a recorded `commit:` sha of 7+ hex digits). Computed from ONE `git log --tags=<glob> --decorate-refs=refs/tags/<glob> --date-order --format=%H,%P,%D,%B` (glob = `v*` or `git config yaks.releaseTags`), walking the commits children-first and handing each parent the earliest tag reaching it (`outcome::releases_of`).

- Rejected: `git tag --contains` per commit (the brief says too slow); `git describe --contains` per commit; one `git log A..B` per tag range (N calls). Rejected re-implementing the message scan in outcome.rs (two rules would drift).
- Edge cases covered by `release::outcome::tests`: a yak named in two releases reports the earlier; a side branch merged before a tag counts for that tag; a merge commit's own message names nothing; a recorded sha names the yak; a commit after the last tag is `unreleased`; another glob is another set of releases.
- "Earliest" is by position in the date-ordered log, ties broken by the smaller tag name.

#### 2026-12-04T16:06:48Z

*dokrefs-1*

Decision: output shape. Text: one entry per yak, `  <id>  <status>  <release>`, then `    closed: <first line of the closing note, cut to 100>`, then `    L<n>  <dest>` per link; `unreleased` when releases were checked and none has it, nothing when there is no code checkout. Docs, session notes and attachments keep `path  L<n>  dest` rows, after the yaks. JSON keeps one row per LINK (the existing `from/line/dest/target/exists` row, nothing renamed) and adds `title`, `status`, `closing {ts, actor, text}|null`, `release|null` to rows whose `from` is a yak, plus top-level `releases_checked`. Rejected: nesting links under a yak object in JSON (changes the existing row shape that harnesses read); a `release: "unreleased"` string (null is the machine form; `releases_checked: false` tells unknown from none).

#### 2026-12-04T16:06:49Z

*dokrefs-1*

Decision: logic is in a new library module `src/release/outcome.rs` (`closing_note`, `releases_of`, `of_yaks`, `group_by_yak`, `Closing`, `YakOutcome`, `Outcomes`) so the TUI can call it; `main.rs` only renders. `TaskBackRefs`, `DocBackRef`, `BackRef` untouched. `run_yak_refs`/`render_backrefs` untouched (their rows are per reference with `via`, not per link, so the helper is not trivially reusable).
Decision: NOT bumped `json::CONTRACT` (3) although the `refs <dok> --incoming` contract shape gained keys: `src/json.rs` is outside my scope and yaks-fb02 may touch the same area. Coordinator: bump it to 4 (and the `{"contract": 2}` example in docs/cli.md is already stale) when landing.
Decision: when the farm's code repo is unavailable or `git log` fails, the git work is skipped, `releases_checked` is false and the text prints no release column; `of_yaks` runs no git at all when no yak links the dok.
