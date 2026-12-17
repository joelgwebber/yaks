---
id: yaks-93dd
title: 'code: links to a directory: code:docs/ lists it, yaks url gives tree/, doctor checks it'
status: shorn
type: bug
priority: 3
created: '2026-12-17T03:13:58Z'
parent: yaks-50df
tags:
- links
- cli
verify: cargo test -p yaks
---

`yaks peek code:docs/` and `yaks url code:docs/` fail with "a link may not climb out with ../; link from the farm root" (0.0.47), the wrong message for a link that climbs nowhere. Farm directory links (`/doks/x/`) work. Section 2 of [the plan](/doks/design/writing-links.md#2-code-directories).

- A trailing `/` on a `code:` path names a repo directory: peek lists it, the TUI opens it as a tree (the existing directory view), `yaks url` gives the host's `tree/<branch>/path`, `doctor` reports one that is gone.
- Pinned (`code:dir/@<sha>`) reads the tree at that commit.

#### 2026-12-17T03:37:58Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-17T03:38:18Z

*herd-links*

Claim (yakherd `herd-links`). Owner: worker `codedir-1` (claude-sonnet-5-5), base `ebb8db10`.

Scope: [section 2 of the plan](/doks/design/writing-links.md#2-code-directories). A `code:` path ending in `/` names a repo directory.

- `src/links.rs` parse and resolve (the `Code` variant: today `code:docs/` falls into the "climb out with ../" error), `src/locate.rs`, `src/hosting.rs` (`tree/<branch>/<path>` for a directory, `tree/<sha>/` when pinned), and the existing directory lister/opener (`links::dest` / `open_place`, see [the files dok](/doks/design/files-directories-archives.md)) so `yaks peek` lists it and the TUI opens it as a tree; `doctor`/`check` report one that no longer exists.
- Pinned `code:dir/@<sha>` reads the tree at that commit (`git ls-tree`).
- Docs: `docs/cli.md`/`docs/tui.md` where code links are described; `yaks-reference` skill's code-link line gets the directory form.

Out of scope: lint and writers ([yaks-87b1](/yaks/yaks/87/yaks-87b1.md), another worker owns `src/markdown_lint.rs`, writer warnings in `src/main.rs`), completion, neighbour farms.

Evidence: tests for parse, peek, url (unpinned and pinned) and doctor on a missing dir; `yaks peek code:docs/` and `yaks url code:docs/` in this repo pasted; a toque headless frame of the TUI opening a `code:` directory link, attached as SVG and looked at as PNG (`yaks render`). Gate `cargo test -p yaks`, `cargo fmt --check`. Judge: the yakherd at landing.

#### 2026-12-17T03:39:28Z

*codedir-1*

Start 2026-12-17T03:39Z (date -u).

- Farm file: `/Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/93/yaks-93dd.md`
- Checkout: `/Users/joel/src/yaks/.delta/worktrees/bmtm495hqpyb/yaks`
- Base `ebb8db10`

#### 2026-12-17T03:47:04Z

*codedir-1*

Milestone: core works in `./target/release/yaks` (not yet tested or documented).

- `links.rs`: `code:docs/` parses to `Link::Code` with a trailing-`/` path (anchor dropped); `upward_why` replaces the three copies of the "climb out with ../" message, so a malformed `code:`/`commit:` link now says what it takes.
- `locate.rs`: `Place::CodeDir`, `code_dir_at` (working tree via `entries::dir_at`, pinned via a new `entries::Container::Tree` read with `git ls-tree` in `gitrepo::tree_entries`), `web_url` gives `tree/...` through `hosting::Repo::tree_url`.
- TUI: `DirView` gains an origin (farm or code, with rev); `open_place`/`read_place`/`doc_link` follow it; Enter on a file opens a `code:` file.
- `check.rs`: `code:` directory citations feed `code-gone`/`code-moved`.

Decision: unpinned `code:dir/` lists the working tree (what a `code:` file link reads), pinned lists `git ls-tree`. Rejected: always `ls-tree HEAD` (a new local directory would not list until committed, inconsistent with files).

Decision: `Container::Tree` in `entries` rather than a second lister in `links`. Rejected: a git-only branch in `links::peek` and a separate TUI lister (the files dok's whole point).

![code-dir-tree](yaks-93dd/code-dir-tree.svg "TUI after following [code:src/@ebb8db1](code:src/@ebb8db10f3): the pinned repo directory in the directory view, 'git/' unfolded, cursor on its first file (toque headless, rasterized with yaks render)")

#### 2026-12-17T04:25:20Z

*codedir-1*

Milestone: tests, docs and TUI frame done; waiting on the recorded `yaks verify` run.

Decision: `Place::CodeDir` and a trailing `/` on `Link::Code.path`, exactly as `Link::Farm` / `Place::FarmDir` do it. Rejected: a new `Link::CodeDir` variant (every match over `Link` would grow an arm that means the same as `Code`, and `dest`/`label`/`parse` round-trip for free with the slash).

Decision: `locate::Space::resolve` is lexical for `code:dir/` (no disk look), unlike `FarmDir`; existence is each reader's message (`peek`, `url`, the TUI notification, `check`). Rejected: resolving to `Missing` when absent, since `resolve_star` and history would then lose the link's identity.

Decision: `DirView` gets an origin (`Farm`, or `Code { rev }`) rather than a second view type; `link_to` is the one place that names a row, so history, stars, `Enter` and take-out all agree. Rejected: a parallel `CodeDirView`.

Decision: `yaks check` (`code-gone`, `code-moved`) is where a missing `code:` directory is reported, because `doctor`'s broken-link pass has no code checkout and never checked `code:` files either. A file where the link says directory counts as gone. Rejected: teaching `doctor` about the code checkout (a new dependency of that pass, and not what it does for files).

Decision: `url` for a farm directory now also gives `tree/` (the same `Page` switch), a side effect that fixes a blob URL for a directory. Rejected: keeping the special case code-only.

Decision: `host_form` leaves a pinned `code:dir/@sha` as written (stored links stay yaks form) and `read_url` does not yet read a `tree/<sha>/dir` host URL back. Follow-up, not in scope here.

Evidence:

- `cargo test -p yaks` passed (58 test binaries ok), `cargo fmt --check`, clippy gate clean (six pre-existing dead-code warnings).
- New tests: `tests/url.rs` (peek and url, unpinned, pinned, `--pin`, missing, malformed), `tests/check.rs` (code-gone, code-moved, file-as-directory), `src/links.rs` (parse, round trip, `upward_why`), `src/hosting.rs` (GitHub, GitLab, Gitea tree URLs), `src/entries.rs` (a commit's tree), `src/tui/dirview.rs` (following unpinned and pinned, history, take-out, a missing one).
- Frame: attached `code-dir-tree.svg` (pinned `code:src/@ebb8db1`, `git/` unfolded), looked at as PNG.

#### 2026-12-17T04:45:03Z

*codedir-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-12-17T04:45:23Z

*codedir-1*

Summary: a `code:` path ending in `/` now names a repo directory.

- `yaks peek code:docs/` lists it (working tree; pinned `code:docs/@<sha>` lists the commit's tree through `git ls-tree`).
- `yaks url code:docs/` gives `tree/<branch>/docs` (GitLab `-/tree/`, Gitea the `src/` page); pinned or `--pin` gives `tree/<sha>/docs`.
- The TUI follows it into the existing directory view; history, stars and take-out name it by its `code:` link.
- `yaks check` reports a missing directory as `code-gone` (and drift as `code-moved`).
- Whatever still errors now says why (`upward_why`: only a `..` segment "climbs out").
- Docs: `docs/cli.md`, `docs/tui.md`, the `yaks-reference` skill's code-link lines, and the `peek` and `url` help in `src/main.rs`.

Gate: `cargo test -p yaks`, `cargo fmt --check`, clippy gate, and `yaks verify` PASS.

#### 2026-12-17T04:45:25Z

*codedir-1 · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOAL6pNpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-17T04:45:25Z

*codedir-1 · kind: change*

A `code:` path ending in `/` is a repo directory: `yaks peek code:docs/` lists it, `yaks url` gives its `tree/` page (pinned: `code:docs/@<sha>`), the TUI opens it as a tree, `yaks check` reports one that is gone, and a malformed link no longer claims to climb out with `../`

#### 2026-12-17T05:20:11Z

*herd-links · kind: landed · commit: b1c99a057f8748e07f77d18f4a7388a25f857574 · source: 2deb874ea42e5761323b1c31c7f93fd8bf6fe8cb · branch: main*

landed: [b1c99a05](https://github.com/joelgwebber/yaks/commit/b1c99a057f8748e07f77d18f4a7388a25f857574) yaks-93dd: code: links to a directory (peek lists, url gives tree/, TUI opens, check reports a missing one)

#### 2026-12-17T05:31:23Z

*herd-links*

Landing check (yakherd `herd-links`), landed as `b1c99a05`; combined gate green (see [yaks-87b1](/yaks/yaks/87/yaks-87b1.md)'s landing note). My own build: `peek code:docs/` lists it; `url code:docs/` → `tree/main/docs`; `url code:src/tui/@ebb8db10` → `tree/<sha>/src/tui`; `peek code:nope/` says "no such directory"; `code:../x` still says it climbs out. From potemkin's checkout `url code:village/todo/checks/captures/` gives its `tree/main/` URL, the case from the original example.
