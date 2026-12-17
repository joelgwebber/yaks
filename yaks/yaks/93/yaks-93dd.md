---
id: yaks-93dd
title: 'code: links to a directory: code:docs/ lists it, yaks url gives tree/, doctor checks it'
status: shaving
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
