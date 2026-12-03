---
id: yaks-adb5
title: 'Schema 12: sources move to sources/YYYY/MM/, with every link and citation rewritten'
status: shorn
type: feature
priority: 3
created: '2026-12-03T04:33:30Z'
parent: yaks-0fa8
tags:
- doks
---

Joel, 2026-12-03 on [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md): "Let's go ahead and migrate them on disk. Minor pain, but better than accumulating yet another special case in the display code."

Sources are one flat `sources/` directory today (50 files and 11 attachment directories on this farm, named `YYYY-MM-DD-<hash>-<slug>`). Sessions already nest as `sessions/YYYY/MM/`. Sources should too, so the generic directory tree from [yaks-9c3e](/yaks/yaks/9c/yaks-9c3e.md) shows them by month with no special case, and GitHub browsing gets the same shape.

**Shape:** a source `sources/2026-11-05-0272f64e-proton.md` (and its directory) moves to `sources/2026/11/2026-11-05-0272f64e-proton.md`. The file name keeps its date, so a file is still identifiable out of context and ids stay unique and unchanged.

**Pattern:** follow [schema 11](/yaks/yaks/48/yaks-48b6.md) (`src/migrate11.rs`): a byte-identical move commit (100% renames), then the link-rewrite commit, then the `schema` marker, each stamped `Mechanical:`. The writer (`source add`) and every reader (`sources::list`, `ref_path`, the `/sources/<id>` resolver, `is_source_path`, `check`'s uncited list, the index) learn the dated path in the same change. Old flat paths are recognised by `migrate` only.

Never run `yaks migrate` on the real farm: that is Joel's call (the skill's rule).

#### 2026-12-03T04:33:43Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-03T04:33:44Z

*sched-1*

Claim (yakherd `nav-design`). Owner: worker `src12-1` (claude-opus-5-5: a farm format change and a migration, where a mistake costs a human's data), base `7de4d7ad`.

Scope: as the description says. A new `src/migrate12.rs`, modelled on `src/migrate11.rs` (plan/apply, `Mechanical:` commits, idempotent, a farm outside git edited in place). `store::SCHEMA` goes to 12. The source writer and readers in `src/sources.rs`, link resolution in `src/links.rs`/`src/address.rs`, `check`, and the index all learn the dated path; grep for `SOURCES_DIR` and `"sources/"`. Docs: `docs/cli.md` (sources, migrate), the `yaks-research` skill (it cites `sources/<id>.md` paths), the `yaks` skill's link section, and `CHANGELOG`/release notes where the schema bump is described.

Decide in `Decision:` notes:

- whether a citation's link form stays `/sources/<id>.md` (an id-addressed alias the resolver maps to the dated file) or becomes the full dated path. Lean: the full dated path, since that is what a host follows; an alias would be a second address;
- what `source add --refresh` does with an existing source.

Out of scope: running `migrate` on the real farm (never); the summary pane ([yaks-65ef](/yaks/yaks/65/yaks-65ef.md)); display code beyond what the move needs. The tree should need no special case.

Evidence:

- tests: plan/apply on a scratch farm with sources, attachment directories and links from yaks, doks and session notes; idempotent re-run; renames at 100%; a citation still counted after the move;
- a dry run of `yaks migrate --dry-run` against a COPY of the real farm, with its report attached;
- the Doks tree frame on the migrated copy, showing `sources/2026/11/` (attach);
- gate and fmt.

Judge: the yakherd, then Joel runs the real migration.

#### 2026-12-03T04:48:15Z

*src12-1*

Started (worker `src12-1`): `date -u` Thu Dec  3 04:34:04 UTC 2026.

- yak file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/ad/yaks-adb5.md`
- top-level: `/Users/joel/src/yaks/.delta/worktrees/2jfegv0kwbrm/yaks`
- base commit: `7de4d7ad`
- installed yaks does not ask for `yaks migrate` (real farm is at schema 11).

Real-farm copy (archive of `yaks` HEAD): 61 entries in `sources/` (50 `.md` + 11 sibling dirs), every name date-prefixed.

#### 2026-12-03T06:24:29Z

*src12-1*

Decision: a citation's link is the full dated path, `/sources/YYYY/MM/<id>-<slug>.md`, as `source add`, `--part-of`, `--superseded-by` and the migration all write it.

Rejected: keeping `/sources/<id>.md` as an id-addressed alias the resolver maps to the dated file. A host (GitHub) would not follow it, and it would be a second address for one file, the special case Joel asked to avoid. The bare-id lookup that already existed still works *within* the month directory: `/sources/2026/11/2026-11-03-81364278` finds `2026-11-03-81364278-<slug>.md`, because the month comes from the id itself.

#### 2026-12-03T06:24:29Z

*src12-1*

Decision: `source add --refresh` keeps the existing source's stem, month directory included, and rewrites it in place, exactly as before (the same `dir`, the same id, the same slug).

Rejected: re-filing a refreshed source under the month it was refreshed in. Its id carries the date it was first saved, and the month directory is derived from the id ([`sources::month_dir`]), so moving it would make the path disagree with the name and break every link to it. Nothing about refresh needed to change: `prior.dir` is already the dated stem.

#### 2026-12-03T06:24:30Z

*src12-1*

Decision: the old flat paths are recognised nowhere but `src/migrate12.rs` (and `sources::flat_list`, which only the schema-11 stage calls, because it must read flat sources before schema 12 files them). `is_source_path`, `farm_file`, `check`'s citation scan and the index's `links_to` all require `sources/YYYY/MM/<name>` where the month is the name's own; `sources/<id>.md` is no longer a source path, and a month that disagrees with the name (`sources/2026/10/2026-11-...`) is not one either.

Rejected: a fallback in the resolver for the flat form. It would be the alias decision above by another name.

#### 2026-12-03T06:24:31Z

*src12-1*

Decision: the schema-11 stage now writes its own number (`migrate11::SCHEMA = 11`) as the marker instead of `store::SCHEMA`, and schema 12 writes 12 in a third commit of its own. So an interrupted run from schema 10 never leaves a farm claiming 12 with its sources still flat, and a farm already at 11 skips stage 11 entirely.

Rejected: folding the marker into the links commit, which would leave no commit at all on a farm whose sources have no references (the marker must still move).

#### 2026-12-03T06:24:32Z

*src12-1*

Decision: what the link rewrite touches. Link destinations and the `sources:`/`part_of:`/`superseded_by:` frontmatter in yaks, their markdown attachments, doks (live and archived), schemas and session notes; plus the frontmatter of each source's own file. Never a source's body (a snapshot; its relative links to its own sibling directory still resolve, since the directory moved with it), code spans, prose mentions or pinned `@rev` links (they name the path as it was at that commit).

Archived sources (`.archive/sources/<name>`) move to `.archive/sources/YYYY/MM/` too, since `archive` keeps the live path under `.archive/`.

To keep pinned flat links from showing as broken, `links::exists` now asks git (`git cat-file -e rev:./path`) when a pinned path is not on disk. The real farm has exactly one (`yaks-c955` L19, `...manifesto-2.png@33f5db7f`). Without this, `doctor` would have reported a new broken link after the migration.

Rejected: rewriting pinned links, which would point the rev at a path that did not exist then.

[migrate-report](yaks-adb5/migrate-report.md "yaks migrate --dry-run and real run on copies of the real farm: 50 files + 11 dirs moved (233 R100), 129 refs in 29 files, check/doctor unchanged, re-run no-op")

![doks-sources-by-month](yaks-adb5/doks-sources-by-month.png "Doks tab on the migrated copy of the real farm (/kind:source, z, Space): sources/ -> 2026/ -> 11/, the generic directory tree with no special case")

![doks-sources-by-month](yaks-adb5/doks-sources-by-month.svg "Doks tab on the migrated copy of the real farm (/kind:source, z, Space): sources/ -> 2026/ -> 11/, the generic directory tree with no special case")

[doks-sources-by-month](yaks-adb5/doks-sources-by-month.txt "Doks tab on the migrated copy of the real farm (/kind:source, z, Space): sources/ -> 2026/ -> 11/, the generic directory tree with no special case")

#### 2026-12-03T06:32:05Z

*src12-1*

Progress: implementation, tests and docs are done; the gate is running.

- New `src/migrate12.rs` (plan/apply, three `Mechanical:` commits: move, links, marker), wired into `migrate::run` after schema 11. `store::SCHEMA` = 12.
- The writer (`source add`) and the readers (`sources::{list, stems, dirs_named, find, resolve_dir, is_source_path, split_path}`, `locate::farm_file{,_in}`, `check::source_refs` and the uncited finding, `index::lookup::links_to`, `archive`, `find`, `columns::display_key`, `sessions` changed-paths, TUI `files_of`) know only `sources/YYYY/MM/`.
- Tests: `migrate12::tests` (a farm branch with sources, an attachment dir, links from a yak, its evidence doc, a dok and a session note; three commits; 100% renames; links rewritten, pins kept; citations still counted; idempotent re-run), the same outside git with an interrupted run, a clashing destination refused before any move. Existing fixtures moved to the dated layout. The doks-tab snapshots now show `sources/2026/10/`.
- Rehearsal on copies of the real farm: [migrate-report.md](/yaks/yaks/ad/yaks-adb5/migrate-report.md). 50 files and 11 dirs moved (233 R100), 129 refs in 29 files; `check` and `doctor` output identical before and after; the re-run is a no-op. Frame: [doks-sources-by-month.png](/yaks/yaks/ad/yaks-adb5/doks-sources-by-month.png).
- Docs: `docs/cli.md` (source, migrate schema 12, links, check, archive), `docs/tui.md`, `README.md`, the `yaks` and `yaks-research` skills, clap help (`migrate`, `source`, `archive`). CHANGELOG is generated from release doks, so it is not hand-edited; the changelog line goes in `shorn --change`.

#### 2026-12-03T06:37:20Z

*src12-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-12-03T06:37:36Z

*src12-1*

Summary: `yaks verify yaks-adb5` PASS (`cargo test --workspace`, exit 0); `cargo fmt --check` clean.

Schema 12 files every source by the month of its id, `sources/YYYY/MM/<id>-<slug>.md`, with its directory beside it. `yaks migrate` does it as three `Mechanical:` commits: a pure move, the links, the marker. The writer and every reader know only the dated path, and the flat path is read by the migration alone. On copies of the real farm: 50 files and 11 dirs moved as 233 R100 renames, 129 references rewritten in 29 files, `check` and `doctor` output identical before and after, and a re-run is a no-op ([report](/yaks/yaks/ad/yaks-adb5/migrate-report.md), [frame](/yaks/yaks/ad/yaks-adb5/doks-sources-by-month.png)).

For Joel: the real farm is still at schema 11. Running the migration is your call, after every machine has this build.

#### 2026-12-03T06:37:37Z

*src12-1 · kind: move · from: shaving · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJUrZJIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T06:37:37Z

*src12-1 · kind: change*

Schema 12 (run `yaks migrate` once per farm, after every machine has this yaks): sources are filed by month, `sources/YYYY/MM/<id>-<slug>.md`, like session notes; the migration moves them as pure renames and rewrites every link, `sources:`, `part_of:` and `superseded_by:` to the dated path

#### 2026-12-03T15:28:42Z

*nav-design · kind: landed · commit: 2c309af11ea1370a0961ba64f0f8896f70dbc92c · source: df39f58d6ab2fc06eecbeb09dd1a9ce29162d13c · branch: main*

landed: [2c309af1](https://github.com/joelgwebber/yaks/commit/2c309af11ea1370a0961ba64f0f8896f70dbc92c) yaks-adb5: schema 12, sources filed by month (sources/YYYY/MM/), with every link and citation rewritten by yaks migrate

#### 2026-12-03T15:36:35Z

*sched-1*

Yakherd check (nav-design): landed as `2c309af1`. Full gate: 1913 passed, 0 failed; fmt clean.

I reproduced the migration on a `git clone --branch yaks` of the real farm (with LFS):

- `migrate --dry-run`: 50 files and 11 dirs to move, 129 references in 29 files;
- `migrate`: three `Mechanical: migrate` commits, the move at 233 R100;
- `doctor` and `check` give byte-identical output before and after;
- a second run reports "nothing to migrate".

Not run on the real farm: Joel runs that.
