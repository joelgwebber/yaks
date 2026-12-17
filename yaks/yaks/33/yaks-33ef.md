---
id: yaks-33ef
title: 'Fix what was just stored: update <id> --fix-links with no new text rewrites the last note in place'
status: shorn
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

#### 2026-12-17T06:00:42Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `fixstored-1` (claude-sonnet-5-5), base `53ecd381`.

Scope:

- `yaks update <id> --fix-links` with nothing else to write applies the one-answer lint fixes in place to the yak's latest note; `--all-notes` widens it to the description and every note. On a dok path it fixes the dok's body (and notes with `--all-notes`). Under the farm lock, one write, one commit. Prints `fixed:` lines and the warnings it left (enumerations, run-ons); prints `nothing to fix` and writes nothing when clean.
- The warning block a write prints ends with one line naming that command (`fix them in place: yaks update <id> --fix-links`), only when some finding has a fix.
- `YAKS_DIR` set: the lint still looks for the code checkout from the current directory (`lintfacts::FarmFacts::code`) — find why it comes back empty and make the commit and repo-path findings work there too, or `yaks ask` if that needs a discovery change.
- Docs/help in the same change: clap help, `docs/cli.md` "Lint on write", the brief's notes line in `src/brief.rs` (replace "use it in your next text" with the in-place command).

Out of scope: lint kinds and neighbour farms (worker `neighbors-1` adds a neighbour-id finding in `src/markdown_lint.rs`/`src/lintfacts.rs` — touch those only for the `code()` fix, and keep it small), TUI, skills.

Evidence: tests (latest note fixed in place, `--all-notes`, a dok, clean text writes nothing, notes' headers and metadata untouched); a scratch-farm run pasted. Gate `cargo test -p yaks`, fmt, clippy git lint. Judge: the yakherd.

#### 2026-12-17T06:01:12Z

*fixstored-1*

Start 2026-12-17T06:01Z. Checkout `/Users/joel/src/yaks/.delta/worktrees/1ptv7nftar74/yaks`, farm path `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/33/yaks-33ef.md`. Reading the lint hook first.

#### 2026-12-17T06:13:04Z

*fixstored-1*

Milestone 06:15Z: the command works on a scratch farm (`target/scratch/s1`, a `YAKS_DIR` plain directory with a separate git repo as the cwd).

- `update <id> --fix-links` rewrites the latest note in place; `--all-notes` also the description and older notes; a dok fixes its body, `--all-notes` its notes too.
- The warning block now ends with `fix them in place: yaks update <id> --fix-links` (plus ` --all-notes` for a description or dok note write).
- Cause of the empty `YAKS_DIR` lint: `links::code_base` returns the farm's parent for a farm outside a farm branch, and a scratch directory's parent is no checkout. `FarmFacts::code` now keeps that parent only when it is a git top level, else takes the cwd's checkout.

Decision: the fix is `Farm::fix_stored_yak` / `fix_stored_dok`, built on a new `notes::map_texts` that rewrites only the text region of a block (headings, actors, metadata, blank lines come back byte for byte). Rejected: re-appending a corrected note (the problem being fixed), and rewriting through `parse_notes` + reassembly (it would normalise formatting of notes it never touched).

Decision: with no notes a yak's "latest text" is its description, so `create --description` text is fixable with the same command; a dok defaults to its body as the claim says, notes only with `--all-notes`.

Decision: `--all-notes` is refused unless `--fix-links` stands alone (clap `requires`, plus a check that nothing else is being written): a text being written is already fixed by `--fix-links`.

Still to do: unit tests, docs/cli.md, brief line, clap help, gate.

#### 2026-12-17T14:51:56Z

*fixstored-1*

Evidence (scratch farm `target/scratch/s1`: `YAKS_DIR` plain directory, cwd a separate git repo; binary `target/release/yaks`).

A write warns, ending with the command:

```text
warning: zz-b56d 1:9: `f05af30` is a commit of the code repository: link it
  → [f05af30](commit:f05af3079)
warning: zz-b56d 1:22: `src/a.rs` is a file of the code repository: link it
  → [src/a.rs](code:src/a.rs)
warning: zz-b56d 2:11: inline enumeration `(1) ... (2) ...`: make it a list
fix them in place: yaks update zz-b56d --fix-links
```

The fix, on the latest note only:

```text
$ yaks update zz-b56d --fix-links
fixed: zz-b56d#2026-12-17t061244z 1:9: `f05af30` is a commit of the code repository: link it
warning: zz-b56d#2026-12-17t061244z 2:11: inline enumeration `(1) ... (2) ...`: make it a list
Fixed 4 in zz-b56d; left 2 for you (an enumeration or run-on lines)
$ yaks update zz-b56d --fix-links
nothing to fix in zz-b56d; left 2 for you (an enumeration or run-on lines)
```

A dok: `update doks/x.md --fix-links` fixed the body only, `--all-notes` then its note; each run prints the new `hash:`. Before the `code()` change the same scratch farm printed no commit or repo-path finding at all (only `--flag`).

Tests: `tests/lint_on_write.rs` (latest note fixed, older note, description and headings/metadata untouched, second run writes nothing, `--all-notes`, a yak without notes, a dok, `--all-notes` refused alone and with an edit, `YAKS_DIR` finds the cwd checkout) and `notes::map_texts_tests`. Gate `cargo test -p yaks`: 2000 passed, 0 failed; `cargo fmt --check` clean; the clippy git lint clean.

#### 2026-12-17T15:03:34Z

*fixstored-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-17T15:06:16Z

*fixstored-1*

Summary: `update <id-or-dok> --fix-links` with nothing else to write now fixes stored text in place (`--all-notes` widens it), the warning block ends with that command, and the `YAKS_DIR` lint finds the cwd's code checkout. `yaks verify` recorded PASS; gate 2000 passed, fmt and the clippy git lint clean. Committing the code now.

#### 2026-12-17T15:06:17Z

*fixstored-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAL-BWZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-17T15:06:17Z

*fixstored-1 · kind: change*

update <id> --fix-links with nothing else to write fixes the latest note (--all-notes: every note) in place; lint warnings end with that command; the lint finds the code checkout under YAKS_DIR

#### 2026-12-17T15:06:41Z

*herd-links · kind: landed · commit: 2aaf6bf07c137d86dc8c970aa66c8b7ae9c75681 · source: cf390360ebde16fc5a7a9b461fb2177adb0693e8 · branch: main*

landed: [2aaf6bf0](https://github.com/joelgwebber/yaks/commit/2aaf6bf07c137d86dc8c970aa66c8b7ae9c75681) yaks-33ef: update --fix-links fixes stored text in place (--all-notes), warnings end with the command, lint finds the code checkout under YAKS_DIR
