---
id: yaks-38ed
title: 'Follow a neighbour farm''s link locally: open and peek it when its repo is checked out here'
status: shorn
type: feature
priority: 3
created: '2026-12-17T03:14:04Z'
parent: yaks-1588
depends_on:
- yaks-9cbd
tags:
- links
- tui
verify: cargo test -p yaks
---

A host URL into another farm or its repo (recognised by shape, [yaks-1588](/yaks/yaks/15/yaks-1588.md)) opens in the pane and peeks when this machine has that repo: matched by origin URL through the farms catalog ([yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md)), whose farm worktrees know their code checkout. Otherwise it opens in the browser ([yaks-59f2](/yaks/yaks/59/yaks-59f2.md)). `doctor` checks such links when the repo is local.

#### 2026-12-22T01:28:36Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-22T01:28:37Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `follow-1` (claude-sonnet-5-5), base `3602750a`.

Scope:

- A neighbour link (`Link::Foreign` / `Place::Foreign`, from [yaks-1588](/yaks/yaks/15/yaks-1588.md), `src/neighbors.rs`) whose repo is checked out on this machine, found with `farms::Farms::on_machine()` and `by_repo_url` ([yaks-9cbd](/yaks/yaks/9c/yaks-9cbd.md), `src/farms.rs`), is read locally: a yak or dok from that farm's worktree, a `code:` file or directory from its code checkout (working tree, or `git show`/`ls-tree` at a pin), a commit with `git show` in that checkout.
- `yaks peek` prints it (today it prints the name and URL); the TUI opens it in the pane as it opens this farm's yaks, doks, code files, directories and commits (read-only: no `E` on another farm's document), with the neighbour's short form in the header; `o` comes back. Not checked out here, or the file is missing there: as today (name and URL in peek, Enter opens the browser), with a status-line word saying why.
- `doctor` checks a neighbour link when its repo is local (missing file, missing yak), and stays quiet when it is not.
- Load the machine's farm listing once per command / lazily once per TUI session, never on the UI thread's hot path per frame.
- Docs: `docs/cli.md` (the neighbours paragraph says local reading is later work: update it), `docs/tui.md`.

Out of scope: completion into neighbours ([yaks-ad4c](/yaks/yaks/ad/yaks-ad4c.md), worker `nbcomplete-1`, in `src/tui/editor.rs`/`src/tui/linkpick.rs`), writing to another farm, the cross-farm inbox.

Evidence: tests with two scratch farms (one the neighbour of the other) for peek, doctor and the TUI follow; `yaks peek` of a real neighbour link on this machine (a sightkick farm copy with `neighbors:` for sightmap, read-only for sightmap) pasted; a headless frame of the TUI showing a sightmap yak opened from a sightkick note, attached as SVG and looked at as PNG. Gate `cargo test -p yaks`, fmt, clippy git lint. Judge: the yakherd.

#### 2026-12-22T01:29:02Z

*follow-1*

Start (worker `follow-1`).

- start: 2026-12-22T01:28:58Z
- farm file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/38/yaks-38ed.md`
- checkout: `/Users/joel/src/yaks/.delta/worktrees/s64j915fs5c1/yaks`

#### 2026-12-22T01:35:10Z

*follow-1*

Milestone: `yaks peek` of a neighbour link reads it locally.

- `neighbors::Foreign::local_link()` says what a URL names in the neighbour's own vocabulary (`Link::Yak`, `Farm`, `Code`, `Commit`); `neighbors::Home` (farm worktree, code checkout) and `neighbors::peek` read it with the existing `links::peek`; `farms::Farms::home_of` finds the Home by origin URL.
- Tried on this machine from a sightkick clone with `neighbors: sightmap`: a yak, a code range, a directory, a commit, a file at `main` all print; a missing yak and a missing file fall back to the old "open it in a browser" error with the reason appended.

Decision: a `Foreign` is turned into a local `Link` and read by the one existing reader against the neighbour's roots, rather than a second per-kind reader.

- Rejected: a new `Place::NeighborX` family, because every kind of reader (peek, TUI, doctor) would grow a copy.

Decision: the listing is loaded by the command (peek) or lazily once per TUI session (field on `App`), and passed in: `home_of` is a pure read of it.

- Rejected: a process-wide cache (`tests/architecture.rs` forbids it).

#### 2026-12-22T01:42:05Z

*follow-1*

Milestone: the TUI opens a neighbour's yak, dok, code file (with its range), directory and commit in the pane, read-only; `o` comes back. Checked in a headless run of a sightkick farm copy whose yak links to sightmap (checkout `~/src/fs/subtext/sightmap`, read only).

- `Place::Foreign` is read by `App::read_foreign`: it resolves `Foreign::local_link()` in a `Space` of the neighbour's `Home` and reuses the existing readers with explicit roots (`read_farm_doc_in`, `read_code_view_in`, `read_commit_view_in`).
- The views carry the `Foreign` they show (`foreign` on `AttachView`, `DirView`, `CommitView`), so `doc_link` returns `Link::Foreign` and history, stars and the header keep the short form; a directory's rows and a commit's files open as links into that repository.
- Not checked out, or the file is missing there: the browser as before, with the reason in the status line (`opened sightmap:code:NOPE.md (NOPE.md: no such file)`).
- A yak opens as its file with its notes (`DocKind::Farm(YAK)`), not as a detail row of this farm's list.

Decision: `E`, `M` and the take-out menu `O` refuse on a neighbour's document ("another farm's, read-only here").

- Rejected: letting `O` build places against this farm: they would name this farm's files.

Decision: a link inside a neighbour's document (`/doks/x.md`, a yak id) says it is not followed here; URLs and links into a third farm follow.

- Rejected: resolving them against this farm (wrong files); resolving against the neighbour's `Space` with the same pane (needs every opener to take roots: a follow-up).

Decision: the TUI peek pane for a neighbour link is unchanged (it reads per cursor stop, near the frame path); `yaks peek` is where it reads locally.

![neighbor-follow-yak](yaks-38ed/neighbor-follow-yak.svg)

[neighbor-follow-yak](yaks-38ed/neighbor-follow-yak.txt)

![neighbor-follow-code](yaks-38ed/neighbor-follow-code.svg)

[neighbor-follow-code](yaks-38ed/neighbor-follow-code.txt)

![neighbor-follow-dir](yaks-38ed/neighbor-follow-dir.svg)

[neighbor-follow-dir](yaks-38ed/neighbor-follow-dir.txt)

![neighbor-follow-commit](yaks-38ed/neighbor-follow-commit.svg)

[neighbor-follow-commit](yaks-38ed/neighbor-follow-commit.txt)

![neighbor-follow-missing](yaks-38ed/neighbor-follow-missing.svg)

[neighbor-follow-missing](yaks-38ed/neighbor-follow-missing.txt)

[neighbor-peek](yaks-38ed/neighbor-peek.txt)

![missing](yaks-38ed/missing.png)

#### 2026-12-22T01:52:33Z

*follow-1*

Evidence (before the gate).

`yaks peek` of real neighbour links, run in a clone of sightkick whose farm lists `neighbors: sightmap` (sightmap's own farm and checkout on this machine, read only): [neighbor-peek.txt](yaks-38ed/neighbor-peek.txt). A yak, a code range, a directory, a commit and a file at `main` print; a missing yak and file keep the old "open it in a browser" error with the reason; `yaks doctor` there flagged only the link to a missing file.

TUI frames from a sightkick yak whose body links sightmap (headless, 120x40, each opened with Enter, text frame beside):

![a sightmap yak opened in the pane](yaks-38ed/neighbor-follow-yak.svg "sightmap-71d0 opened from a sightkick yak: its file with notes, header `sightmap-71d0`")

![a code range](yaks-38ed/neighbor-follow-code.svg "sightmap:code:README.md narrowed to lines 1-6")

![a directory](yaks-38ed/neighbor-follow-dir.svg "sightmap:code:docs/")

![a commit](yaks-38ed/neighbor-follow-commit.svg "sightmap:commit:4d39762")

![a file missing there](yaks-38ed/neighbor-follow-missing.svg "the browser, with the reason on the status line: opened sightmap:code:NOPE.md (NOPE.md: no such file)")

Text frames: [yak](yaks-38ed/neighbor-follow-yak.txt), [code](yaks-38ed/neighbor-follow-code.txt), [dir](yaks-38ed/neighbor-follow-dir.txt), [commit](yaks-38ed/neighbor-follow-commit.txt), [missing](yaks-38ed/neighbor-follow-missing.txt).

Tests added: `src/neighbors.rs` (local links, `below`, `Home::has`, `peek`), `src/farms.rs` (`home_of`), `src/tui/follow.rs` (follow, read-only, `o`/`i`, directory rows, fallback with the reason), `tests/neighbors.rs` (two scratch farms on one machine: `peek`, short forms, `doctor`).

#### 2026-12-22T02:00:01Z

*follow-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-22T02:03:20Z

*follow-1*

Summary: a neighbour's link whose repository is checked out here is read locally; `yaks verify` recorded PASS.

- `yaks peek`: reads the neighbour's yak, dok, code file or directory and commit in its own farm worktree and checkout (`neighbors::peek`, `Farms::home_of`).
- TUI: opens it in the pane read-only with the short form in the header; `o` and `i` keep it in history; a directory's rows and a commit's files stay in that repository.
- Not checked out here, or missing in the copy: the browser as before, with the reason on the status line (and in the `peek` error).
- `doctor`: a `broken-link` for a missing yak or file of a local neighbour (`farms::neighbor_link_issues`); silent otherwise.
- Docs: `docs/cli.md`, `docs/tui.md`, `peek` and `doctor` help, the `yaks-reference` skill.

Gate: `cargo test -p yaks` exit 0 (62 result lines, 0 failed), `cargo fmt --check` clean, the clippy git lint clean.

Left for later:

- Links written for the neighbour inside its documents (`/doks/x.md`, a yak id) are not followed from the pane.
- The TUI peek pane does not read a neighbour link (only `yaks peek` does).
- Images of a neighbour's farm open in the browser (the text viewer refuses them).

#### 2026-12-22T02:03:20Z

*follow-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAMUEDpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-22T02:03:20Z

*follow-1 · kind: change*

Following a neighbour farm's link reads it locally when its repository is checked out here: yaks peek and the TUI pane open its yak, dok, code and commit read-only, doctor checks the link, else the browser with the reason

#### 2026-12-22T02:03:52Z

*herd-links · kind: landed · commit: 51eba5c07ae1d415f72949b5fdc1fa433d8b8580 · source: b762cdb7bd843abce1c3d01cdf75f884b1e761e4 · branch: main*

landed: [51eba5c0](https://github.com/joelgwebber/yaks/commit/51eba5c07ae1d415f72949b5fdc1fa433d8b8580) yaks-38ed: follow a neighbour farm's link locally (peek, TUI pane, doctor) when its repo is checked out here

#### 2026-12-22T02:04:52Z

*herd-links*

Landing check (yakherd `herd-links`), landed as `51eba5c0`: looked at `neighbor-follow-yak` as PNG (sightmap-71d0 opened read-only in the pane from a sightkick note, headed by its short form). Nit: the bottom hint still offers `E edit` and `O take out` on a neighbour's document, which refuse; the hint should drop them there.
