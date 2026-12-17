---
id: yaks-87b1
title: 'Lint on write: findings with exact fixes from every prose writer, --fix-links, list --lint'
status: shorn
type: feature
priority: 3
created: '2026-12-03T18:43:33Z'
parent: yaks-50df
tags:
- markdown
- skills
- cli
verify: cargo test -p yaks
---

A recent example from another farm, that I see far too often:

```
Gathered from design-next/MIGRATION-*.md; each limit kept rules written that could be generated. Recommended (awaiting Joel's call): (1) richer example steps: type, pick the nth item, set ?scenario=, drag (named in all 12 records); (2) a view may declare more than one root (issues, projects, views); (3) model storage keys only, in the platform bindings; request bodies stay eval, clipboard deferred; (4) shared files may use patterns (collection keys -> list-navigation). Small: stability: unstable, a control owned by another view's component, generated loading/error state rules. Pass test as in 1cac: identical pilot results; other areas byte-identical except rules deliberately turned generated. Before fb73, since it changes what the shipped spec says.c
```

We need agents to stop using `(1) ... (2) ...` and focus on markdown-friendly list structures.

#### 2026-12-17T03:13:56Z

*links-plan*

Re-scoped as section 1 of [the plan](/doks/design/writing-links.md#1-lint-on-write) under [yaks-50df](/yaks/yaks/50/yaks-50df.md): the list guidance already exists (since [yaks-075c](/yaks/yaks/07/yaks-075c.md)) and is ignored, so the inline-enumeration rule becomes one finding of a lint that runs on every write.

Scope:

- `src/markdown_lint.rs` returns findings (kind, line and column, message, replacement) for the table in the plan: inline enumeration, run-on lines, bare ids of this farm's yaks (any herd), bare commit hashes that resolve, bare repo and farm paths that exist (a cut-off `...` path by prefix), `--flags` and `~/` paths outside code. Neighbour ids join when [yaks-1588](/yaks/yaks/15/yaks-1588.md) lands.
- Every prose writer prints them on stderr after writing; `--fix-links` applies the one-answer replacements first. Never refuses (Joel: no strict setting).
- `list --lint [<kind>]` (`--run-on` stays as an alias), the tidy request's text and a `check` count use the same list.
- Docs and help in the same change: `docs/cli.md`, clap help, the brief's notes line.

Evidence: the `sightkick-38e9` landing note and `fullstory-b154` replayed through `update --note` on a scratch copy print each finding with its fix; `--fix-links` output shown.

#### 2026-12-17T03:37:57Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-17T03:38:18Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `lint-1` (claude-sonnet-5-5), base `ebb8db10`.

Scope: [section 1 of the plan](/doks/design/writing-links.md#1-lint-on-write).

- `src/markdown_lint.rs`: a `Finding { kind, line, col, message, fix: Option<String> }` list over a markdown text, outside code spans, fences, link text and destinations, headings and note metadata lines. Kinds: inline enumeration, run-on, bare yak id of this farm (any herd, the id exists), bare commit hash (7-40 hex with a digit and a letter, resolved in one batched `git cat-file --batch-check` in the code checkout; no checkout, no finding), bare repo path (in `git ls-files`, directories too, as `code:dir/`), bare farm path that exists (a cut-off `...` one resolved by unique prefix), `--flag` and `~/`/`/Users/`/`/home/` paths outside code.
- Writers print findings on stderr after writing, never refuse: `create`, `update --note`/`--description`, `ask`, `answer`, `request`, `shorn --change`, `dok new`/`update <dok>`, `session note`. Format, one per line: `warning: <where> <line>:<col>: <message>` then `  → <fix>` when there is one.
- `--fix-links` on those writers applies the one-answer fixes before writing.
- `list --lint [<kind>]` in the shared filters (`--run-on` stays, as an alias of `--lint run-on`); the tidy instruction in `src/notes.rs` names the findings; `yaks check` reports a count.
- Docs and help in the same change: clap help, `docs/cli.md`, the brief's notes line in `src/brief.rs`.

Out of scope: TUI, link grammar (`src/links.rs` read-only, reuse its parser), neighbour farms ([yaks-1588](/yaks/yaks/15/yaks-1588.md)), `code:` directory resolution ([yaks-93dd](/yaks/yaks/93/yaks-93dd.md), another worker: lint only needs `git ls-files` to say a directory exists), skills.

Evidence: unit tests per kind (one that would false-positive: a hex word that is no commit, a path in backticks); the `sightkick-38e9` 2026-12-14T04:34 note and `fullstory-b154`'s note text replayed through `update --note` on a scratch farm with a code repo, output pasted; `--fix-links` result pasted. Gate `cargo test -p yaks`, `cargo fmt --check`. Judge: the yakherd at landing.

#### 2026-12-17T03:39:04Z

*lint-1*

Started 2026-12-17T03:39:04Z. Farm file: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/87/yaks-87b1.md. Checkout: /Users/joel/src/yaks/.delta/worktrees/7hf19pe5cct2/yaks.

#### 2026-12-17T03:54:39Z

*lint-1*

Milestone 1 (about 1h in): the lint core and both surfaces work in a debug build, on a scratch farm.

- `src/markdown_lint.rs`: `Finding { kind, line, col, message, fix, span }`, `Kind` (enumeration, run-on, yak-id, commit, repo-path, farm-path, code-text), a `Facts` trait, `lint`, `lint_body`, `apply_fixes`, `LintFilter`. Unit tests per kind with the near-misses (no-such-commit hex word, path in backticks, id in a link, fence, heading).
- `src/lintfacts.rs` (new, L2 in `LAYERS`): the real `Facts`: ids from the farm, one `git ls-files -z`, one batched `git cat-file --batch-check`, farm paths through `entries`.
- Hook: `Farm::stored`, the one function every prose writer's text already passes through (the canonical-link rewrite lives there too); the CLI turns it on with `Farm::linting_writes(fix)`, the TUI never does.
- `--fix-links` is a flattened `LintFlags` on create, update, ask, answer, pickup, request, shorn, `dok new`/`dok set`, `session note`.
- `list --lint [<kind>]` is a `Rel::Lint` in the query tree, so every command with the shared filter flags honours it.

Still to do: tidy text in `notes.rs`, `check` count, docs and brief, the replay evidence, the full gate.

#### 2026-12-17T04:18:04Z

*lint-1*

Evidence: replay on a scratch farm (`yaks init` in a fresh git repo with three code commits, `docs/capture-format.md`, a `sightkick` herd of yaks and `doks/topics/doppelganger.md`), release build `./target/release/yaks`. Ids and shas of the real texts were swapped for ones in the scratch farm so the resolvers fire; ids with no such yak (`sightmap-a47b`, `potemkin-30c8`) and hashes with no such commit (`acdf0272`, `2531d6c1`) stay quiet, as they should.

The `sightkick-38e9` note of 2026-12-14T04:34:42Z through `yaks update <id> --note -` prints (stderr, as written; the note is stored unchanged):

```text
warning: sightkick-f357 3:17: `bcb299d` is a commit of the code repository: link it
  → [bcb299d](commit:bcb299d)
warning: sightkick-f357 3:26: `10f7c7a` is a commit of the code repository: link it
  → [10f7c7a](commit:10f7c7a)
warning: sightkick-f357 3:35: `fb51423` is a commit of the code repository: link it
  → [fb51423](commit:fb51423)
warning: sightkick-f357 3:73: inline enumeration `(1) ... (2) ...`: make it a list
warning: sightkick-f357 3:591: `--capture` is code or a path of this machine: put it in backticks
  → `--capture`
warning: sightkick-f357 3:607: `--capture` is code or a path of this machine: put it in backticks
  → `--capture`
warning: sightkick-f357 3:623: `--json` is code or a path of this machine: put it in backticks
  → `--json`
warning: sightkick-f357 3:654: `--checks` is code or a path of this machine: put it in backticks
  → `--checks`
warning: sightkick-f357 3:691: `docs/capture-format.md` is a file of the code repository: link it
  → [docs/capture-format.md](code:docs/capture-format.md)
warning: sightkick-f357 5:151: `~/.local/bin/sightmap-int` is code or a path of this machine: put it in backticks
  → `~/.local/bin/sightmap-int`
warning: sightkick-f357 7:67: `sightkick-f03f` is a yak of this farm: link it
  → [sightkick-f03f](sightkick-f03f)
warning: sightkick-f357 7:109: `/doks/topics/doppelganger.md` is a document of this farm: link it
  → [Doppelganger](/doks/topics/doppelganger.md)
```

The same text with `--fix-links`: 11 findings fixed, only the enumeration remains a warning. Stored result (first note of the yak):

```text
#### 2026-12-17T04:17:26Z

*lint-1*

Built and landed.

sightkick main ([bcb299d](commit:bcb299d), [10f7c7a](commit:10f7c7a), [fb51423](commit:fb51423); pushed to origin and local): (1) recognition over a change-driven state timeline: a capture may carry coverage; appear:/vanish: are transitions between consecutive samples; negated state, a state/edge inside without:, and hold: are judged over an interval; uncovered = unobserved, never a pass; no edge across a gap or replaced document. A check is found by its caused events and judged in a window ending at the person's next action (given at the start, condition in the window, drive as the app answered, then expect/without). (2) signals check `--capture` FILE [`--capture` ...] [`--json`] (chosen over recognize `--checks`: same verb, same verdicts). [docs/capture-format.md](code:docs/capture-format.md) is the contract for a recorder. dok section 20.

sightmap: browser watch (sightmap-a47b under sightmap-cd4b), branch browser-watch acdf0272 off origin/main, merged into local/integration (2531d6c1); `~/.local/bin/sightmap-int` rebuilt. Not pushed to sightmap main.

Numbers: old demo capture 3/15 checks counted. Follow-up filed as [sightkick-f03f](/sightkick/yaks/f0/sightkick-f03f.md) (rep: in recognition); see [Doppelganger](/doks/topics/doppelganger.md).

Not done: demo runtime-log slides (potemkin-30c8, filed: the deck's live stages were already stale at HEAD).

```

`fullstory-b154`'s description through `update <id> --description -` warns for the dok path and the four ids (`warning: sightkick-1de7 1:125: ... → [Doppelganger](/doks/topics/doppelganger.md)`, then one per id), and with `--fix-links` stores:

```text

Hackathon this week (Logan, Clint) uses sightkick as the basis for a persona-simulation experiment, Doppelganger. Main dok: [Doppelganger](/doks/topics/doppelganger.md) (what it is, Clint's two designs mapped onto sightkick, state of the pieces, hackathon plan, open questions). Sources: Clint's 'features and noise' sketch (truncated after 4.2) and his interactive pipeline page. sightkick yaks this depends on: [sightkick-e93d](/sightkick/yaks/e9/sightkick-e93d.md) (weighted choice points + sampler), [sightkick-f03f](/sightkick/yaks/f0/sightkick-f03f.md) (rep: in recognition), [sightkick-52d2](/sightkick/yaks/52/sightkick-52d2.md) (Fullstory capture adapter), [sightkick-5d14](/sightkick/yaks/5d/sightkick-5d14.md) (signals as tool schemas). Hang further hackathon notes and doks off this yak.
```

#### 2026-12-17T04:18:40Z

*lint-1*

Decision: the hook is `Farm::stored`, the one function every prose writer's text already passes through (it also canonicalises links), switched on by `Farm::linting_writes(fix)` in `main` for every command but the TUI. Rejected: calling a `warn_lint` per command the way `warn_unknown_tags` is called (ten call sites, one forgotten per new writer); lint always on in the library (the TUI's writes would print on a screen it owns).

#### 2026-12-17T04:18:45Z

*lint-1*

Decision: the findings print as the text is stored, just before the write lands in the same call, not strictly after it. Rejected: buffering and flushing after the command (the writers `process::exit` in several places, so a flush point per exit); flushing in `Drop` (`process::exit` skips it). Cost: a write that then fails (a description conflict) has already printed; nothing is ever refused by the lint.

#### 2026-12-17T04:18:50Z

*lint-1*

Decision: `--fix-links` is a small flattened `LintFlags` on each writer (create, update, ask, answer, pickup, request, shorn, `dok new`, `dok set`, `session note`), read once by `Command::fix_links`. Rejected: a global flag (it would show on every read command and silently do nothing there); a field of `BodyFlags`/`NoteFlags` (`update` flattens both, so clap would see the id twice). `pickup` and `dok set` got it too, being writers on the same hook.

#### 2026-12-17T04:18:55Z

*lint-1*

Decision: a finding the fix settled prints as `fixed: <where> <line>:<col>: <message>` with the same `  → <fix>` line, the unsettled ones stay `warning:`. Rejected: printing nothing under `--fix-links` (the writer then never learns what changed) or printing the old `warning:` for text that was in fact fixed.

#### 2026-12-17T04:19:01Z

*lint-1*

Decision: `list --lint [<kind>]` is a `Rel::Lint` in the query tree, holding an `Arc` of the lint's facts (ids, `git ls-files` and commits asked once, lazily), so every command with the shared filter flags honours it. `--run-on` keeps its own `FilterSpec::run_on` bool (the TUI and saved views serialise it) and `--lint run-on` sets that bool: one predicate, two spellings. A saved view refuses `--lint` (it asks the code checkout, a view cannot keep that). Rejected: a post-filter in `list` only (`next`, `rollup`, `bulk` would ignore the flag silently); putting the facts in `query::Ctx` (seven construction sites and callers that have no farm root).

#### 2026-12-17T04:19:04Z

*lint-1*

Decision: the matching is per word, not a regex over the text. The prose outside code, links, headings and HTML is split on whitespace, each word is trimmed of brackets, quotes and trailing punctuation (a trailing `...` kept, for a cut-off path), and it gets at most one finding, tried in the order flag or machine path, yak id, commit, farm path, repo path. Rejected: scanning the raw text with regexes per kind (a path inside a URL or a hash inside a path would match twice, and every kind would need its own exclusion of links and code).

#### 2026-12-17T04:19:09Z

*lint-1*

Decision: bare repo paths need an exact `git ls-files` match and, to be a candidate at all, either a `/` or a file extension (so `Cargo.toml` and `src/` are found, a prose word like `docs` or `Makefile` is not); `:12` and `:12-40` after a file are kept in the link. Directories are written `code:dir/`, as the design says. Hashes must be lowercase 7 to 40 hex with a digit and a letter, and not touch `-`, `/`, `.`, `@` or `:` (so `abc1234.rs`, `v1.abc1234` and `@abc1234` are not hashes). Rejected: matching a path suffix (`main.rs` for `src/main.rs`: not an exact fact).

#### 2026-12-17T04:19:12Z

*lint-1*

Decision: a farm path's link label is the dok's title (`doks::load`), a yak's file is `[id](id)`, and a directory keeps its path; a path cut off with `...` completes only when exactly one entry of its directory has the prefix, listed through `entries::list` (the shared lister; a new `read_dir` is a ratchet failure). Rejected: the path as the label (design says `[title](/path)`); the first alphabetical match for a cut-off path (a guess is not a fix).

#### 2026-12-17T04:19:15Z

*lint-1*

Decision: `session note` lints only what the writer wrote, before yaks adds its generated `## Saved` section: that section lists yak ids bare, and warning about text yaks wrote itself would be noise on every session note. Rejected: linting the assembled body; changing `render_saved` to emit links (another area).

#### 2026-12-17T04:19:19Z

*lint-1*

Decision: `check` reports the count as an information line (`note: markdown lint: N findings in M yaks ...`, in `Report::notes`), not as a finding, so the exit code and `--json` array stay as they were. It counts yaks only (the doks are checked on write and by `list --lint` over doks). Rejected: a finding kind (it would turn every farm with old prose into exit 1, against "keep it advisory").

#### 2026-12-17T04:19:21Z

*lint-1*

Decision: run-on is one finding per paragraph (list item, table cell), at the paragraph's first line, from the same `SoftBreak` event `has_run_on` uses, and a unit test pins the two together. Rejected: one finding per soft break (a ten-line paragraph would print nine), and a stricter rule than `--run-on`, which would make `--lint run-on` differ from its alias.

#### 2026-12-17T05:09:58Z

*lint-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-17T05:10:22Z

*lint-1*

Summary: every prose writer now lints the text it stores and prints findings with exact fixes on stderr; `--fix-links` applies them; `list --lint [<kind>]` finds existing offenders; `check` and the tidy request use the same list. `yaks verify` recorded PASS.

- Core: `src/markdown_lint.rs` (findings, kinds, `Facts`, `apply_fixes`, `LintFilter`) and `src/lintfacts.rs` (ids, one `git ls-files`, one batched `git cat-file --batch-check`, farm paths). Hook: `Farm::stored`.
- Surfaces: `--fix-links` on create, update, ask, answer, pickup, request, shorn, `dok new`, `dok set`, `session note`; `list --lint`; a `check` information line; the tidy text in `src/notes.rs`; `docs/cli.md` ("Lint on write"), clap help and the brief's notes line.
- Tests: unit tests per kind with the near-misses; `tests/lint_on_write.rs` drives the binary (all nine writers, `--fix-links`, `list --lint`, `check`).

Watch for the yakherd: the directory fix is `[dir/](code:dir/)` as the design says, and until [yaks-93dd](/yaks/yaks/93/yaks-93dd.md) lands `code:` directory resolution, `yaks check` reports such a link as a broken link (`climbs out with ../`). Saw it on the scratch farm. Docs and the brief do not mention it; `.agents/skills/` untouched, as asked.

#### 2026-12-17T05:10:23Z

*lint-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAL6nWZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-17T05:10:23Z

*lint-1 · kind: change*

Every writer of prose (create, update, ask, answer, request, shorn, dok, session note) now warns on stderr about bare yak ids, commits, paths, flags, inline enumerations and run-on lines, printing the exact fix; --fix-links applies it, list --lint finds existing cases

#### 2026-12-17T05:20:50Z

*herd-links · kind: landed · commit: 53ecd381e4e4726c392611216fd3791390863b99 · source: 4cffd026a63bc358a824d2a228e5901d8688b18a · branch: main*

landed: [53ecd381](https://github.com/joelgwebber/yaks/commit/53ecd381e4e4726c392611216fd3791390863b99) yaks-87b1: lint on write: findings with exact fixes from every prose writer, --fix-links, list --lint

#### 2026-12-17T05:31:22Z

*herd-links*

Landing check (yakherd `herd-links`), landed as `53ecd381` on top of `b1c99a05` and `f99a240c`. Combined tree: `cargo test -p yaks` exit 0, `cargo fmt --check` clean, the clippy git-boundary lint clean.

Replayed the real `sightkick-38e9` landing note on a scratch clone of sightkick with its farm branch (normal discovery):

- bare commits `20c0a79`, `ab63cc0`, `a09f7f6` → `[sha](commit:sha)`; `docs/capture-format.md` → `code:`; a bare `sightkick-38e9` → link; `--capture`, `--json`, `--checks` and `~/.local/bin/sightmap-int` → backticks; the `(1) … (2)` enumeration warned with no fix.
- Other farms' ids (`potemkin-30c8`, `sightmap-a47b`) and commits stay quiet, as designed until [yaks-1588](/yaks/yaks/15/yaks-1588.md).

Gaps, filed as a sibling: no way to apply the fixes to the text already stored; with `YAKS_DIR` set the code repo is not found, so commit and path findings are silent. A command's flags get backticked one by one (`signals check `--capture` FILE`): the skill rewrite ([yaks-2e9e](/yaks/yaks/2e/yaks-2e9e.md)) should say a whole command goes in backticks.
