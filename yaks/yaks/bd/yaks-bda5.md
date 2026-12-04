---
id: yaks-bda5
title: 'What came of a dok: refs --incoming with each yak''s status, closing note and release'
status: shorn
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

#### 2026-12-04T16:07:03Z

*dokrefs-1*

Evidence (dokrefs-1), real output of `refs doks/design/changelog.md --incoming` in this checkout's farm.

BEFORE (installed 0.0.44 / my binary before the change), text:

```text
doks/design/changelog.md  Changelog: release notes that read breadth-first into the farm
  yaks-045c  L1  /doks/design/changelog.md#2-release-membership-is-computed-never-stored
  yaks-3696  L1  /doks/design/changelog.md#7-history-is-backfilled-best-effort
  yaks-7278  L1  /doks/design/changelog.md#5-changelogmd-is-a-projection-per-branch
  yaks-a4d8  L21  /doks/design/changelog.md
  yaks-a4d8  L63  /doks/design/changelog.md
  yaks-bcb8  L1  /doks/design/changelog.md#1-the-change-line-is-a-note-on-the-yak
  yaks-bda5  L1  /doks/design/changelog.md#archaeology-later
  yaks-c059  L1  /doks/design/changelog.md#archaeology-later
  yaks-c708  L1  /doks/design/changelog.md#4-a-release-is-a-dok-with-a-generated-block
  yaks-c955  L1  /doks/design/changelog.md#6-images-following-vs-pinned
  doks/releases/v0.0.41.md  L9  /doks/design/changelog.md
  doks/research/changelogs.md  L3  /doks/design/changelog.md
  sessions/2026/11/herd-files-2026-11-22-0016-changelog-research-design-and-the.md  L3  /doks/design/changelog.md
  sessions/2026/11/herd-files-2026-11-22-0016-changelog-research-design-and-the.md  L31  /doks/design/changelog.md
```

AFTER (target/debug/yaks), text:

```text
doks/design/changelog.md  Changelog: release notes that read breadth-first into the farm
  yaks-045c  shorn  v0.0.41
    closed: Landed 5d8a524c (herd-files). Reproduced with my build: `yaks release changes` on v0.0.40..HEAD lis...
    L1  /doks/design/changelog.md#2-release-membership-is-computed-never-stored
  yaks-3696  shorn  unreleased
    closed: Release doks for every past tag, v0.0.1 to v0.0.40, with headlines from each release's yak; older y...
    L1  /doks/design/changelog.md#7-history-is-backfilled-best-effort
  yaks-7278  shorn  v0.0.41
    closed: Landed 53d8eb8a (herd-files) + my follow-up (`--release` planned every tag: 40 describe + 40 log ca...
    L1  /doks/design/changelog.md#5-changelogmd-is-a-projection-per-branch
  yaks-a4d8  shorn  unreleased
    closed: yaks keeps its own changelog: a change line per yak at shear, release membership computed from comm...
    L21  /doks/design/changelog.md
    L63  /doks/design/changelog.md
  yaks-bcb8  shorn  v0.0.41
    closed: Landed d63203fc (herd-files), plus my follow-up c20ad225: `shorn --change` on a yak that is already...
    L1  /doks/design/changelog.md#1-the-change-line-is-a-note-on-the-yak
  yaks-bda5  shaving  unreleased
    L1  /doks/design/changelog.md#archaeology-later
  yaks-c059  hairy  unreleased
    L1  /doks/design/changelog.md#archaeology-later
  yaks-c708  shorn  v0.0.41
    closed: Landed e1cf16c1 (herd-files) + f6494008 (docs/tui.md: dok names may hold a dot). Reproduced: `yaks...
    L1  /doks/design/changelog.md#4-a-release-is-a-dok-with-a-generated-block
  yaks-c955  shorn  v0.0.41
    closed: Links pinned to a commit (`path@<rev>`) show files stored in Git LFS (images included) instead of t...
    L1  /doks/design/changelog.md#6-images-following-vs-pinned
  doks/releases/v0.0.41.md  L9  /doks/design/changelog.md
  doks/research/changelogs.md  L3  /doks/design/changelog.md
  sessions/2026/11/herd-files-2026-11-22-0016-changelog-research-design-and-the.md  L3  /doks/design/changelog.md
  sessions/2026/11/herd-files-2026-11-22-0016-changelog-research-design-and-the.md  L31  /doks/design/changelog.md
```

AFTER --json, first yak row and the top-level keys:

```json
{'kind': 'dok', 'path': 'doks/design/changelog.md', 'title': 'Changelog: release notes that read breadth-first into the farm', 'incoming': '[14 rows]', 'releases_checked': True}
{
 "from": "yaks-bcb8",
 "line": 1,
 "dest": "/doks/design/changelog.md#1-the-change-line-is-a-note-on-the-yak",
 "target": "doks/design/changelog.md#1-the-change-line-is-a-note-on-the-yak",
 "exists": true,
 "title": "Change lines: yaks shorn --change/--no-change, a kind: change note per yak",
 "status": "shorn",
 "closing": {
  "ts": "2026-11-21T22:01:49Z",
  "actor": "herd-files",
  "text": "Landed d63203fc (herd-files), plus my follow-up c20ad225: `shorn --change` on a yak that is already shorn printed only \"is already shorn\" and dropped the line; it now warns with the `yaks update <id> --note \"<line>\" --meta kind=change` correction (test `a_change_line_for_a_yak_already_shorn_is_not_dropped_silently`).\n\nReproduced with my build on a scratch farm:\n\n- multi-id `--change` refused; `--section security` stored; `--no-change` stores `section: none`; plain `--change` on a feature stores no section.\n- TUI: `S` \u2192 `n` shows `Shear yak-2977 \u2014 change line (edit; empty for none \u00b7 Enter shears \u00b7 Ctrl-C cancel): Live preview`; appending ` (TUI)` and Enter wrote `kind: change` \"Live preview (TUI)\".\n\nGate on the landed tree with the follow-up: fmt clean, 1541 passed, 0 failed."
 },
 "release": "v0.0.41"
}
```

BEFORE --json row had only: from, line, dest, target, exists (no status/closing/release, no releases_checked).

#### 2026-12-04T16:07:16Z

*dokrefs-1*

Timing (dokrefs-1). Same farm, 15 interleaved runs each, `min / median` seconds, machine under load (load average 21-27, so absolute numbers are noisy; the comparison is interleaved):

- indexed: before (installed 0.0.44) 0.323 / 0.475; after, release build 0.465 / 0.621; after, debug build 0.534 / 0.742
- `YAKS_NO_INDEX=1`: before 0.320 / 0.476; after release 0.480 / 0.670; after debug 0.598 / 0.811

So the command costs about 0.15 s more (a `git log` of the release tags at 0.05 s, plus reading each referring yak's file and resolving the code repo) and stays under a second with and without the index, in a debug build too.

Git processes (PATH shim counting spawns): installed 0.0.44 = 10 for the command; mine = 23. Exactly ONE of them is the release lookup (`git log --tags=v* --decorate-refs=refs/tags/v* --date-order --format=...`), however many yaks link the dok (9 here). The other 13 are repo discovery that the command did not need before: `code_repo` (rev-parse, farm worktree facts), `yaks.releaseTags` config (2), and the `Space` host facts (`symbolic-ref`, `remote get-url`, `config yaks.host`) that `Space::read_url` asks once, memoised, to read a commit URL in a note. They are fixed costs, not per yak. I did not trim them: the host facts are what make a recorded commit URL count, the same rule `release changes` uses. A follow-up could ask for them only when a yak's notes actually hold an http link.

#### 2026-12-04T16:14:59Z

*dokrefs-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-04T16:15:15Z

*dokrefs-1*

Correction to the timing note: the 13 extra git spawns are as listed in the shim output (rev-parse, 2x `yaks.releaseTags`, the one `log`, then `symbolic-ref`, `config branch.main.remote`, 2x `remote get-url origin`, `config yaks.host` x2). That the last group comes from `Space::read_url` resolving an http commit link in some yak's notes is my inference from the order and the code, not something I isolated; treat it as unverified.

#### 2026-12-04T16:15:16Z

*dokrefs-1*

Summary (dokrefs-1): `yaks refs <dok> --incoming` now answers what came of a dok. Each referring yak is one entry with its status, closing note and release (`unreleased` when no release tag has it, nothing outside a code checkout), its links grouped; docs and session notes keep their rows. `--json` rows gain `title`, `status`, `closing`, `release` for yak rows and the document gains `releases_checked`. Logic: new `src/release/outcome.rs`; `release.rs` shares one membership rule (`naming`) with `release changes`. Tests: `tests/dok_refs_outcome.rs` (3, failed before: no `releases_checked`/status in the output) and 6 unit tests in `release::outcome` incl. the scratch-repo release lookup. Docs: `docs/cli.md` (refs section, JSON contract row, dok line), clap help, `yaks` skill refs line. Gate: `yaks verify` PASS; `cargo fmt --check` clean. Not done: `json::CONTRACT` bump (see Decision), TUI.

#### 2026-12-04T16:15:16Z

*dokrefs-1 · kind: move · from: shaving · to: shorn · thread: ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJmnnpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-04T16:15:16Z

*dokrefs-1 · kind: change*

`yaks refs <dok> --incoming` now says what came of a dok: each yak that links it is one entry with its status, closing note (the verdict, or the reason it was slaughtered) and the release that shipped it; `--json` gains `status`, `closing`, `release` and `releases_checked`.

#### 2026-12-04T16:29:40Z

*herd-backrefs · kind: landed · commit: c49f1005e5568b3523ca6f0edee796d4eccc279f · source: 6f0f8bd5dfbbdd7522d44e41064ae9a2ff3dc5dc · branch: main*

landed: [c49f1005](https://github.com/joelgwebber/yaks/commit/c49f1005e5568b3523ca6f0edee796d4eccc279f) yaks-bda5: refs <dok> --incoming says what came of it (status, closing note, release per yak)

#### 2026-12-04T16:46:31Z

*herd-backrefs*

Review (herd-backrefs, coordinator): landed as c49f1005 (from 6f0f8bd5, dokrefs-1, claude-sonnet-5-5), plus my follow-up bumping `json::CONTRACT` 3 -> 4 (the dok refs row gained keys) and fixing the stale `yaks api` example in docs/cli.md.

- Gate on main after both: `cargo test -p yaks` 56 binaries ok, 0 failed; `cargo fmt --check` clean.
- Reproduced with a release build: `yaks refs doks/design/changelog.md --incoming` groups each yak with status, release (v0.0.41 for 045c/7278/bcb8/c708/c955; unreleased for 3696, a4d8, bda5, hairy c059) and its closing line; docs/sessions keep their rows. Warm timing 0.43-0.47 s under load average ~23 (was ~0.32 s idle).
- Accepted: 13 fixed repo-discovery git calls beyond the one release `git log`; a follow-up could avoid them.
