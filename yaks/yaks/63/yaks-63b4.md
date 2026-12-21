---
id: yaks-63b4
title: 'attachment list goes through the farm''s one lister: directories are listed, --recursive lists their files, the CLI and TUI agree'
status: shorn
type: bug
priority: 2
created: '2026-12-21T18:09:39Z'
parent: yaks-c55a
tags:
- cli
- links
---

## The bug

`yaks attachment list <owner>` prints nothing (`no attachments on ...`, exit 1) for an owner whose attachments are all inside attached directories. Its lister, `attachments::list_attachments_in` ([code](code:src/attachments.rs#L66-L88)), is a second `read_dir` walker that keeps only plain files directly in the attachment directory, so a directory is dropped entirely, though its own doc comment says "an attached directory is one link".

The TUI lists the same directory through [`crate::entries`](code:src/entries.rs#L1-L16) (the directory view and the `Attachments: N files` count, `src/tui/dirview.rs`), which is documented as the farm's one lister so its readers agree. The TUI therefore shows 17 PDFs on hearth-webber's `family/doks/properties/400-summerhour.md` while the CLI shows none.

## What to build

- `attachments::list_attachments*` / `attachments_of` list through `entries::list` (a `Container::Dir`), not their own `read_dir`. Lower `attachments.rs` in `READ_DIRS` (`tests/architecture.rs`) in the same change.
- `yaks attachment list <owner>` prints a directory as one entry, with a trailing `/` (`.../400-summerhour/hoa/`); `--json` rows say which (an `is_dir`-style field, or the trailing `/` in `name`/`path`: record the choice).
- `--recursive` (`-r`) lists every file below, as farm-relative names (`hoa/Board/x.pdf`), so the count matches the TUI's `Attachments: N files`.
- The one-`FILE` form keeps working and accepts a directory (`hoa/`).
- Keep the rules that are about attachments, not listing: beside a dok or session note, a `.md` is a document of its own, not an attachment; record what happens to a sub-directory holding only `.md` documents. Archives (`.zip`, `.tar*`) stay one file entry here (the TUI unfolds them; `--recursive` does not).
- Any other caller of `list_attachments` (the `#` picker in `src/tui/fuzzy.rs`, `linkpick.rs`, migrations through `list_attachments_any`) keeps its behaviour or gains the directory row deliberately: check each.

## Evidence

- A test: a dok whose only attachment is a nested directory lists `dir/`, and `-r` lists its files; the count equals `dirview::count_files` on the same directory.
- A transcript on a scratch farm (attach it): `attachment list` with and without `-r`, `--json`, the `FILE` form on a directory.
- Docs and help: the `attachment list` clap help in `src/main.rs`, `docs/cli.md`, and the `yaks` skill's command-map line if it changes.

#### 2026-12-21T18:10:03Z

*attach-lead · kind: move · from: hairy · to: shaving · thread: ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMMhRpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-21T18:10:04Z

*attach-lead*

Claim (yakherd attach-lead). Owner: worker `attlist-1` (Sonnet).

- Scope: `src/attachments.rs` (`list_attachments*`, `attachments_of`, `list_attachments_in`), the `AttachmentAction::List` variant and its handler in `src/main.rs`, `READ_DIRS` in `tests/architecture.rs`, callers in `src/tui/fuzzy.rs` and `src/tui/linkpick.rs` only as far as they need, `docs/cli.md`'s attachment section.
- Out of scope: `src/address.rs` and the owner-argument help (worker `addr-1` on [yaks-082a](/yaks/yaks/08/yaks-082a.md) owns those).
- Evidence: the tests and transcript in the description; the gate; judge: the yakherd at landing.

#### 2026-12-21T18:10:47Z

*attlist-1*

Start (attlist-1).

- `date -u`: Mon Dec 21 18:10:40 UTC 2026
- `yaks path yaks-63b4`: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/63/yaks-63b4.md`
- checkout top-level: `/Users/joel/src/yaks/.delta/worktrees/e94jwfpexem2/yaks`
- `yaks whoami --set` refused (sandbox, git config write); using the `YAKS_ACTOR` prefix.

#### 2026-12-21T18:18:58Z

*attlist-1 · kind: verify · result: fail*

verify: `cargo test -p yaks` -> FAIL (exit 101)

#### 2026-12-21T18:19:42Z

*attlist-1*

Decision: JSON rows mark a directory by a trailing `/` in `name` and `path` (`"name": "hoa/"`), with no new key.

- Rejected: an `is_dir` key. A new key in a contract shape needs `json::CONTRACT` bumped in `src/json.rs` and the `yaks api` example in `docs/cli.md`, both outside my scope, and `addrpath-1` is changing the same neighbourhood.
- The trailing `/` is how a link and `attachment_path` already spell a directory, and `attachment list <owner> hoa` / `hoa/` both resolve. `-r` rows are all files, so none end in `/`.
- Text output prints the absolute path with a trailing `/` for a directory.

#### 2026-12-21T18:19:43Z

*attlist-1*

Decision: one lister, two views of it. `attachment_entries(dir, docs_own)` lists through `entries::list` (directories first, the TUI's order); `FoundAttachment` gains `is_dir`.

- `attachments_of` (the CLI and the `#` picker's dok rows) returns files and directories.
- `list_attachments` / `list_attachments_any` stay files-only: every caller (`links.rs`, `relocate.rs`, `archive.rs`, `migrate*.rs`) reads or rewrites `.md` files, so a directory row would only be filtered out again. Rejected: returning directories there and filtering in six callers.
- A directory is listed only when a file lies below it (for a document: a non-`.md` file). So an empty directory is not an attachment, as before, and `fuzzy.rs`'s "only when there is something in it" now holds in the lister too.

#### 2026-12-21T18:19:44Z

*attlist-1*

Decision: beside a dok or session note a sub-directory holding only `.md` documents is not an attachment, and `-r` skips `.md` files at every depth.

- Reason: `doks/x/sub/y.md` is a dok of its own (`dok_paths` walks `doks/` recursively), the same rule as the top level.
- Consequence: for a document `-r` can list fewer files than the TUI's `Attachments: N files`, which counts everything in the sibling directory. For a yak, with no such rule, the two counts are equal (a unit test compares `entries::count_files`, which `dirview::count_files` wraps with its cap of 999).
- Rejected: counting the `.md` files at depth, which would list documents as attachments.

#### 2026-12-21T18:19:45Z

*attlist-1*

Decision: callers other than the CLI.

- `src/tui/linkpick.rs` (`[](id/` completion): unchanged, files only. A directory is a legal link target, so offering `hoa/` there is a natural follow-up, but it is a picker change nobody asked for.
- `src/tui/fuzzy.rs` (`#` picker): yak rows still use `list_attachments` (files); dok rows use `attachments_of` and drop the directory entries, since `owned_files` already adds its own directory rows from its one `read_dir`. Its `READ_DIRS` count stays 1.
- Migrations (`list_attachments_any`), `links.rs`, `relocate.rs`, `archive.rs`: unchanged (files only, see the lister decision). Only their listing order changes, to the directory view's case-insensitive one.
- `src/farm.rs`: one re-export line (`attachment_files_of`, `find_attachment_of`) so `main.rs` reaches them as it does `attachments_of`; `src/tui/follow.rs`: `is_dir: false` on one literal.

#### 2026-12-21T18:19:45Z

*attlist-1*

Decision: `-r` with a FILE names the root: `attachment list <owner> hoa/ -r` lists the files below `hoa/` (names still from the attachment directory); a file named there is itself. The FILE form without `-r` accepts a file or a directory (new `find_attachment_of`; `locate_attachment_of`, used by rename and promote, stays files-only).

#### 2026-12-21T18:19:46Z

*attlist-1*

Milestone: code, docs and tests are in; the scratch-farm transcript is attached: [attachment-list-transcript.txt](yaks-63b4/attachment-list-transcript.txt).

- Old installed `yaks`: `no attachments on yak-89d6` (exit 1). New build: `.../hoa/`; `-r` lists the 4 files, `--json` rows end in `/`, the FILE form takes `hoa/`.
- hearth-webber `400-summerhour.md`: new build prints `.../400-summerhour/hoa/`; `-r` prints 19 files and `find -type f` counts 19. The brief said 17 PDFs; the directory holds 19 (all PDFs), so the count agrees with the disk.
- Tests: `tests/attachment_list.rs` (a yak whose only attachment is a nested directory; a dok with `.md` neighbours, a `.md`-only sub-directory) and `attachments::tests::a_nested_directory_is_one_entry_and_its_files_match_the_tuis_count`. I did not run them against the old code (the new flag does not exist there); the old binary's transcript is the before.
- `READ_DIRS`: `attachments.rs` removed (1 -> 0).

#### 2026-12-21T18:26:49Z

*attlist-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-21T18:33:26Z

*attlist-1*

Summary: `yaks attachment list` now lists through `crate::entries`, the farm's one lister.

- `attachments.rs` has no `read_dir` left (`READ_DIRS` 1 -> 0). An attached directory is one entry with a trailing `/`; `-r` lists the files below it (farm-relative names); the FILE form takes a directory.
- Beside a dok or session note its `.md` files, and sub-directories of only `.md`, stay out (see the Decision notes). Archives are one file entry.
- Docs and help: `AttachmentAction::List` clap help, `docs/cli.md` (command table, `attachment` section), the `yaks` skill's command-map line.
- Evidence: `yaks verify` PASS above; `tests/attachment_list.rs`, the `attachments` unit test, the attached scratch-farm transcript (old binary: nothing; new: `hoa/`, `-r`, `--json`, FILE form) and the hearth-webber case (`hoa/`; `-r` 19 = `find -type f`).
- Not changed: the `#` picker and link completion show what they showed (decision above); follow-up worth a yak: offer directory rows in `linkpick.rs`.

#### 2026-12-21T18:33:27Z

*attlist-1 · kind: move · from: shaving · to: shorn · thread: ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMMzwpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-21T18:33:27Z

*attlist-1 · kind: change*

`yaks attachment list` now lists an attached directory as one entry ending in `/` (it used to print nothing for a yak or dok whose attachments are directories), and `--recursive` lists every file below, the count the TUI shows

#### 2026-12-21T18:33:50Z

*attach-lead · kind: landed · commit: 554696149061f38ae0987e5c2fc2401c76028e06 · source: 935f40d7662ac1fc3d0b791dcb781fe246502126 · branch: main*

landed: [55469614](https://github.com/joelgwebber/yaks/commit/554696149061f38ae0987e5c2fc2401c76028e06) yaks-63b4: attachment list goes through entries::list: directories listed, --recursive lists their files
