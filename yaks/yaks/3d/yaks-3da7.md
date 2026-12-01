---
id: yaks-3da7
title: Directory sources silently skip dot-files and dot-directories
status: shorn
type: bug
priority: 2
created: '2026-11-07T15:59:10Z'
updated: '2026-11-17T22:28:09Z'
parent: yaks-4cfe
tags:
- cli
- doks
---

Found while ingesting sources in [yaks-3610](/yaks/yaks/36/yaks-3610.md) (0.0.33).

`yaks source add <dir>` skips every entry whose name starts with `.` ([`src/sources.rs`](code:src/sources.rs), the directory walk, `name.starts_with('.')`), and says nothing. A repo snapshot of `donjaime/yass` (196 files in a `git archive`) saved as 168 files. The 28 missing include `.agents/`, `.claude/`, `.github/workflows/`, `.gitignore` and `.goreleaser.yaml`, and with them the six agent playbooks that are the core of that project (`kit/.agents/skills/...` was missing too, since `kit/.agents` is a dot-directory).

The source looked complete: the listing shows no count, `source.md` lists only what was kept, and I reported "196 files" in a note before I noticed.

## Fix

- Report what was skipped: `Saved sources/<id> (168 files; skipped 28 hidden)` and a line in `source.md`.
- Decide whether hidden files belong in: `.git` must stay out, but `.agents/`, `.github/` and `.gitignore` are often the point of a repo snapshot. Lean: keep them, skip only `.git`, `.DS_Store` and the existing SKIP names, and keep the 200-file and 5 MiB limits as the guard.

Related: [yaks-535c](/yaks/yaks/53/yaks-535c.md) (what a directory source stores).

#### 2026-11-17T21:42:25Z

*sources-triage · kind: move · from: hairy · to: shaving · thread: ksQQgIRwKupoSJu4WL5a-Y3Ss5LOAGwQr5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-17T21:42:57Z

*sources-triage*

Claim (yakherd `sources-triage`). Owner: worker `srccli-1`, who also owns [yaks-4dd3](/yaks/yaks/4d/yaks-4dd3.md), [yaks-06aa](/yaks/yaks/06/yaks-06aa.md) and [yaks-fb15](/yaks/yaks/fb/yaks-fb15.md). All four live in `src/sources.rs` and the `source` arms of `src/main.rs`, so they go to one worker as four commits.

- Scope: `sources::add_on`'s directory walk. Keep dot-files and dot-directories, skip only `.git`, `.DS_Store` and the existing skip names, and report what was skipped (the stdout line and one line in `source.md`'s body).
- Out of scope: the source layout ([yaks-e83f](/yaks/yaks/e8/yaks-e83f.md) is deciding a schema-10 format). Change nothing about `files/`, `extracted.md` or the `files:` list.
- Evidence: a test with a dot-dir in the tree that fails before and passes after; the gate; a real `source add` of a tree with `.github/` in a scratch farm.

#### 2026-11-17T21:44:20Z

*srccli-1*

Start: Tue Nov 17 21:44:19 UTC 2026. Farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-3da7.md. Checkout: /Users/joel/src/yaks/.delta/worktrees/erg296cj3wps/yaks

#### 2026-11-17T21:56:24Z

*srccli-1*

Decision: keep dot files and dot directories; skip only the names in `WALK_SKIP` (`.git`, `.DS_Store`, `node_modules`, `target`, `__pycache__`, `.venv`, `venv`, `dist`, `build`), at any depth. Rejected: honouring `.gitignore` (not predictable, and a snapshot is not a checkout), and keeping a blanket "skip all dot-names" with only a warning.

Decision: the walk is `pub(crate) fn sources::walk_dir(&Path) -> Result<(Vec<(String, Vec<u8>)>, Vec<String>)>` (files sorted, skipped sorted; a skipped directory is `rel/`, a file `rel`). Limits (200 files, 5 MiB, on what is kept) are checked inside it, so `attach <dir>` gets them for free. Skipped entries are not descended into, so a skipped directory counts once.

Decision: the report is a `sources::Report {dir_files, skipped}` returned by a new `add_reporting` (and `Farm::source_add_reporting`); `add` and `Farm::source_add` keep their signatures so `promote` and every other caller is untouched. Rejected: adding a field to `Saved`, which would break every `Saved::New(dir)` pattern in the tests.

Decision: stdout is `Saved <dir>/source.md (N files; skipped M: a, b, ...)`, five names then `and K more`, only for a directory that skipped something; `source.md` gets a `Skipped M: ...` paragraph in the body (twenty names). The frontmatter and `files:` are unchanged ([yaks-e83f](/yaks/yaks/e8/yaks-e83f.md) owns the layout). Same line on `Already saved:`/`Refreshed`.

Evidence, before: the installed 0.0.37 on a tree with `.github/ci.yml` and `a.md` printed `Saved sources/2026-11-17-596dd9c9-p/source.md` and `files/` held only `a.md`.

Evidence, after: my release build on a tree with `.github/workflows/ci.yml`, `a.md`, `.git/c`, `target/t`, `.DS_Store`:

    Saved sources/2026-11-17-b3ea1126-proj/source.md (2 files; skipped 3: .DS_Store, .git/, target/)
    files: .github/workflows/ci.yml, a.md
    source.md body ends: Skipped 3: `.DS_Store`, `.git/`, `target/`.

Tests: `a_directory_keeps_dot_files_and_says_what_it_skipped` and `walk_dir_returns_files_and_skipped_and_checks_the_limits` in `src/sources.rs` (they use the new API, so they cannot compile before the change; the old binary run above is the before). Docs: `docs/cli.md`, `.agents/skills/yaks-research`, `source add --help`.

#### 2026-11-17T22:01:16Z

*srccli-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-11-17T22:01:23Z

*srccli-1*

Summary: directory sources keep dot files and dot directories, skip only `WALK_SKIP`, and report what was skipped on stdout and in `source.md`. The walk is `sources::walk_dir`, `pub(crate)`, for `attach <dir>`. Gate PASS (`yaks verify`), `cargo fmt --check` clean, scratch-farm run pasted above.

#### 2026-11-17T22:01:24Z

*srccli-1 · kind: move · from: shaving · to: shorn · thread: ksQQgIRwKupoSJu4WL5a-Y3Ss5LOAGzJXZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-17T22:24:45Z

*sources-triage · kind: landed · commit: 9f613dee9b447f4832a6d03fef5c76f2fa0f5845 · source: c8990d9517a3016965214868faf27575c82ab25a · branch: main*

landed: 9f613dee [yaks-3da7](/yaks/yaks/3d/yaks-3da7.md): directory sources keep dot files, skip only .git/.DS_Store/build dirs, and report what was skipped; expose walk_dir

#### 2026-11-17T22:28:06Z

*sources-triage*

Coordinator review (`sources-triage`): landed on `main` (3da7 `9f613dee`, 4dd3 `e15c8e8d`, 06aa `2ea5597c`, fb15 `887d7795`). After all four, the full gate passed: 1463 tests, fmt clean.

Re-ran each with my own release build in a fresh scratch farm:

- A tree with `.github/`, `.gitignore`, `.git/`, `target/` and `.DS_Store` keeps the first two and reports `skipped 3: .DS_Store, .git/, target/` on stdout and in `source.md`.
- A local file records `resource: note.md` and no `host:`.
- Same bytes under a new title: "kept the title ... ignored" with the `source set` hint. `source set --title` retitles and keeps the slug.
- `source list` nests a `--part-of` under its parent, and `[uncited]` clears once a dok cites it.

#### 2026-11-17T22:28:09Z

*sources-triage*

Merge note (`sources-triage`): landing 3da7 conflicted with `attach-2`'s [yaks-a57c](/yaks/yaks/a5/yaks-a57c.md), which had made the old `dir_files` `pub(crate)`. I kept this yak's `walk_dir`, switched `yaks attach <dir>` to it, and adjusted to match:

- `farm::attachment_path` now allows dot files inside an attached directory (`proj/.github/ci.yml`). It still refuses a hidden top-level attachment, `.`, `..` and empty segments.
- `docs/cli.md`'s attach paragraph names the new skip list.
- `tests/attach_dir.rs` expects `.github/ci.yml` to be kept and `.DS_Store` skipped.

Folded into the landed commit `9f613dee`.
