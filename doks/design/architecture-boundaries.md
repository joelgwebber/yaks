---
type: topic
title: 'Architecture: boundaries that hold (core, git, farm state, TUI)'
created: '2026-12-07T21:05:54Z'
tags:
- design
- architecture
- perf
- git
description: 'Plan for yaks-4df8: the measured module graph, git spawns, statics, walkers and reloads; a layering (vocabulary, git, farm read, farm tx, handle, commands, frontends), how each boundary is enforced, where the slow-write lessons land, and twelve slices; read before restructuring the core or adding a git call, a cache, a walker or a reload'
---

# Architecture: boundaries that hold (core, git, farm state, TUI)

Plan for yaks-4df8, written under yaks-5edf. **Status: reviewed and accepted by
Joel on 2026-12-07** (decisions under "Open questions"); the slices are
yaks-798d .. yaks-6b85 under yaks-4df8. Decision 5 was answered differently
from the recommendation: the optimization yaks wait for the whole family. Measured on branch
`yaks-6959-reload-fixes` at `bb573b0` (three commits ahead of `main` at
`f798f00`, not landed); `code:` pins below use that commit, so they resolve
once the branch lands as is.

## The proposal in one page

**What the measurements say.** The core is not a ball of mud in the sense of
"everything tangled". 40 of the 66 modules form one dependency cycle, but
only **18 of the 423 module edges point the wrong way**, and each of those is
a handful of misplaced functions (Appendix A.2). What is missing is not
structure but *doors*: there is no type that owns the farm's git facts (the
`Farm` handle holds only a root path and a herd; 213 non-test functions take
`root: &Path` and re-derive what they need), there are 17 private `git`
wrappers with three different environment policies, five process-wide caches
of git facts, six walkers with different ideas of what the farm's content is,
and 22 TUI call sites that end in "reload everything".

**Layering**, bottom to top (each layer may use only the layers below it):

```
L6 frontends   main (clap), tui, help, skills, clipboard
L5 commands    check, find, release, land, preflight, migrate*, weight, sheds,
               init, brief, tick, json, views, render
L4 handle      Farm: the one door for the CLI and the TUI (owns a git::Repo,
               the write policy, and turns fs events into ChangeSets)
L3 farm tx     lock, atomic write, the write transaction and its ChangeSet,
               per-change commit, status/changes, merge driver, sync, relocate;
               index (derived, reads below, consumes ChangeSets later)
L2 farm read   farm::layout (paths, classify, the one walker), config, doks,
               sessions, sources, links, locate, refs, query, filter, lens,
               recur, schemas, kinds, archive, address, columns, entries
L1 git         git::Runner (the only process spawner for git), git::Repo
               (facts + invalidation), git::read, git::write (CommitBuilder),
               git::remote; absorbs gitrepo, hosting, branchfarm::git, the
               17 wrappers and every `.git/` read
L0 vocabulary  model, document, fields, matcher, zone, notes (from store.rs),
               time parsing; no IO
```

**Where the lessons land** (details in "Lessons, placed"):

| Lesson (yaks-4df8) | Lands in |
|---|---|
| (a) facts in scattered statics, ad-hoc forget hooks | `git::Repo`: one registry keyed by canonical root, one `invalidate(VcsChange)`; the six caches become its fields |
| (b) farm content vs VCS bookkeeping | `farm::layout::classify(rel) -> PathClass` and `farm::layout::walk`, used by the watcher, the index walker, the doks stamp, `find`, and `changes` |
| (c) no change-set | `ChangeSet` produced by the watcher, every `Farm` write (via the transaction) and sync; the TUI's one consumer `App::apply`; `reload*` become private |
| (d) a git facade | `git::read` (typed queries) and `git::write::CommitBuilder` ("parent + these path changes -> commit"); callers never see the plumbing chain |
| (e) reftable fast path | a `ref_format` fact on `git::Repo`, and `Repo::head_branch()` as the one place that knows how to read HEAD for each format |
| lesson 8, test flakiness | **not shared statics** (see "Surprises"): the git runner's environment, and a hermetic test environment |

**Crate split: not first, maybe never more than two.** Compile time gives no
reason either way: an incremental `cargo build` after editing `store.rs` is
2.4-3.8 s and an incremental `cargo test --no-run` 4.2-4.3 s; the yaks crate
is 12.5 s of a 38 s cold build, the rest is dependencies (Appendix C). What a
crate edge buys is that `pub(crate)` stops at the edge. But the rules we most
need are *prohibitions* ("nothing outside git spawns git"), and a crate edge
cannot forbid a module from calling `Command::new("git")` itself; a lint or a
test does that in one crate or five. So: do the layering in one crate, with
nested modules (`src/git/`, `src/farm/`) whose internals are
`pub(in crate::git)` / `pub(in crate::farm)`, and an architecture test that
ratchets. Then decide (Joel) whether to cut `yaks-core` (L0-L5) from the
`yaks` binary (L6) once the graph is a DAG and the public surface is known
(today about 200 distinct items the TUI uses from the core).

**Migration**: twelve slices, each green alone, the first two tiny and
test-only (see "Slices"). The ratchet test (slice 2) is the backbone: it
records today's violations as an explicit allowlist, fails on any new one, and
each later slice deletes lines from it.

## Decisions for Joel

These are yours; each has my recommendation.

1. **Crate split.** (a) now, (b) after the in-crate layering, (c) never.
   *Recommend (b)*: slices 1-11 in one crate, then a go/no-go on slice 12
   (`yaks-core` lib + `yaks` bin, two crates, not five) with its measured
   compile and test-time cost. A separate `yaks-git` crate only if gix lands
   and its feature flags want isolating.
2. **A gate that runs on every change.** Today nothing runs on push: the only
   workflow is `release.yml` (tags and manual dispatch), clippy runs nowhere
   and has 176 warnings on the bin. *Recommend*: the enforcement lives in
   `cargo test` (which everyone runs), plus a small `ci.yml` on push/PR
   (`cargo test --workspace --locked`, `cargo fmt --check`, and
   `cargo clippy --all-targets -- -A clippy::all -D clippy::disallowed_methods`,
   which needs no clippy cleanup first). CI minutes and the extra workflow are
   your call.
3. **How much churn.** Splitting `store.rs` (5,754 lines) and moving
   `gitrepo`/`hosting` under `src/git/` touches most files' `use` lines.
   *Recommend*: move with `pub use` re-exports left in `store` for one slice,
   then drop re-exports module by module; one restructuring branch in flight
   at a time; land `yaks-6959-reload-fixes` before slice 3.
4. **Slices may span releases?** *Recommend yes*: each slice is behaviour
   neutral and shippable; no feature flag, no long-lived branch.
5. **Which optimization yaks wait for what.** *Recommend* unblocking each one
   when its slice lands, not the whole family: yaks-1f9c after slice 4,
   yaks-15e4 / yaks-7eae after slice 8, yaks-768f and yaks-5c55 after
   slice 10.
6. **Behaviour changes found along the way** (the walkers' differing skip
   rules, the git env policy, the cross-thread `Mechanical` stamp) are not
   fixed inside restructuring slices (the family's non-goal). *Recommend*:
   each becomes its own small yak after the slice that makes it a one-line
   change. Yours to accept or batch.

## Biggest risk

A half-done restructure: two ways to do each thing (the registry and the old
statics, `ChangeSet` and bare `reload()`), which is the problem we started
with, plus merge pain for every branch in flight while `store.rs` moves. The
ratchet test is the mitigation for the first (the old way cannot grow, and the
allowlist shows how much is left); doing the mechanical moves in quiet windows,
one at a time, is the mitigation for the second.

## Surprises (where the evidence in the yaks did not hold)

- **Lesson 8 is the user's git config, not shared statics.** The full unit
  suite (`cargo test --bin yaks`) failed 4, 5, 5 and 7 tests in four runs with
  the default environment, a different set each time, all passing alone. With
  `core.fsmonitor=false` injected (`GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor
  GIT_CONFIG_VALUE_0=false`) it passed **twice out of two** (1577 passed) and
  ran in 31-40 s instead of 50-64 s. `core.fsmonitor=true` is in Joel's
  `~/.gitconfig`; the failing tests are the ones that write a file and
  immediately ask `git status` (`status::tests::removed_yak`: `left: []`).
  Only `tests/attribution.rs` sets `GIT_CONFIG_GLOBAL`. Two runs is not
  proof, but the signal is strong and it is the cheapest first slice.
  Whether fsmonitor can make the per-change commit miss a just-written path
  in production is an open question (below).
- **A write is 22 git spawns on a `files` repo and 29 on a reftable one**
  (scratch clones of hearth-webber, 1505 tracked files, `GIT_TRACE`, one
  `yaks update --note`). The 7 extra are `symbolic-ref` x5 (the `farm_git`
  fallback) and `rev-parse MERGE_HEAD`/`CHERRY_PICK_HEAD` (the reftable branch
  of `changes::pending_operation`). On `files` the only true repeat left is
  `config --get yaks.branch` x2 (discovery and `worktree_facts` each ask).
  `config --get yaks.actor` is down to one: the branch's actor cache works.
  So yaks-1f9c's "26-30, mostly repeats" is mostly *reftable*, and every
  fresh clone on Joel's machine is reftable.
- **Two reftable detectors already exist** and disagree in method:
  `farm_git` looks for the `.invalid` placeholder in `HEAD`
  ([store.rs:564](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/store.rs#L558-L588)),
  `changes::uses_reftable` looks for a `reftable/` directory
  ([changes.rs:236](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/changes.rs#L236-L241)). A linked worktree of a
  reftable repo has both (checked).
- **The `Mechanical:` stamp leaks across threads.** `MECHANICAL` is
  process-wide; the TUI runs `sync::run` on a background thread
  ([farmsync.rs:224](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/tui/farmsync.rs#L216-L228)), and sync's id-clash
  repair holds `autocommit::mechanical` across `relocate::run`
  ([sync.rs:273](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/sync.rs#L273)). A UI write that takes the
  lock in that window is stamped mechanical, so the index would not date it.
  Latent, not observed. `LAST_ERROR` and `OURS` share the shape.
- **Git env policy is three policies.** Of the 34 production
  `Command::new("git")` sites, 18 scrub nothing, 9 remove `GIT_DIR` and
  `GIT_WORK_TREE`, 7 also `GIT_INDEX_FILE` (Appendix B.1). Under a git hook
  or merge driver, the unscrubbed ones see git's environment.
- The premise "split into crates to get boundaries" overstates what crates
  give (see above), and compile time is not a cost or a benefit worth
  weighing at this size.

## Lessons, placed

### (a) `git::Repo`: the facts and their invalidation

Today (Appendix B.2) the facts about one checkout are
cached in five places with three key types: `WORKTREE_FACTS` (store, by farm
root), `common_dir`'s `KNOWN` (gitrepo, by checkout), `has_identity`'s
`KNOWN` (autocommit, by top), `code_repo`'s `KNOWN` (locate, by code
checkout) and `REPO_ACTOR`/`GIT_USER` (actor, per process, branch-only).
Discovery (`store::discover_with` and its helpers, store.rs:123-442) bypasses
`WORKTREE_FACTS` and asks again. Two forget hooks exist
(`forget_worktree_facts`, `#[cfg(test)]`, one test caller; `forget_repo_actor`).

Proposal: `git::Repo` holds, per checkout: `top`, `git_dir`, `common_dir`,
`ref_format`, the configured farm branch, the `yaks.*` config values, the
git identity flag, the actor config, the host and hosting repo. It is
obtained from one registry, `git::Repo::at(dir) -> Arc<Repo>` (one static,
canonical key), so cold commands that still pass `&Path` share it, and the
hot paths (the write path, the TUI) hold the `Arc` in `Farm`. Invalidation is
one method, `Repo::invalidate(&VcsChange)`: config changed -> config facts;
HEAD or refs moved -> branch; nothing else is ever dropped (top, git dir and
ref format do not change under a process). Tests that change config call the
same method. Discovery (`store::discover*`) builds on `Repo::at`, which fixes
the bypass. `Farm` grows from `{root, repo_herd}` to
`{root, repo: Arc<git::Repo>, policy: WritePolicy}`.

The write-scoped statics (`MECHANICAL`, `COALESCE`, `OURS`, `LAST_ERROR`)
are not git facts; they are the write policy. They move onto the handle and
the transaction: `farm.mechanical("why")` scopes a `Farm` (not the process),
coalescing is chosen when the TUI opens its `Farm`, the last commit made is
the handle's, and a commit failure is returned in the write's result rather
than parked in a slot. The TUI's background sync opens its own `Farm` and so
cannot stamp the UI's writes.

### (b) One definition of the farm's content

Six walkers decide for themselves (Appendix B.4): the watcher drops a path
with a `.git` component and counts everything else, including `.lock`; the
index walker skips dot names and symlinks and keeps `.md`; `find` skips dot
names; `archive::walk_md` skips nothing; the doks stamp walks
`doks/`, `sources/`, `sessions/` and each herd's `doks/` (a second copy of
`doks::doks_roots`); `changes` asks `git status --untracked-files=all` and
`sync` adds `:(exclude).agents`.

Proposal: `farm::layout` (the path rules now in store.rs:666-930, with
`yak_rel_dir`/`yak_path_parts` unchanged as the one writer/reader of yak
paths) gains

```rust
pub enum PathClass {
    Yak { id }, YakAttachment { id }, Dok, Source, Session, Schema,
    Config,                   // config.yaml, .gitignore
    FarmMeta,                 // .lock, .<name>.<pid>.tmp, .archive/ bookkeeping
    Vcs(VcsKind),             // under .git/: Head, Refs, Config, Index, Noise
    Other,
}
pub fn classify(farm_rel: &Path) -> PathClass;
pub fn walk(root: &Path, want: Want) -> impl Iterator<Item = (RelPath, PathClass, Stat)>;
```

`VcsKind::Noise` is `index.lock`, the fsmonitor cookies, `objects/`,
`FETCH_HEAD`: the yaks-6959 loop. `Head`/`Refs`/`Config` are not content but
are exactly what invalidates `git::Repo` (for reftable, writes to
`reftable/tables.list`). In the restructuring slice each caller keeps its
current answer, written as a `Want` over `classify`, and table tests pin
today's decisions; making them agree (should the watcher ignore `.lock`?
should `archive` skip dot dirs?) is a separate, visible change.

### (c) `ChangeSet`: what moved

```rust
pub struct ChangeSet {
    paths: BTreeMap<RelPath, PathClass>,  // farm content that changed
    vcs: VcsChange,                       // head / refs / config / index moved
    all: bool,                            // unknown extent: sync, overflow, startup
}
```

Producers: the watcher (it already receives the paths at
[runtime.rs:118](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/tui/runtime.rs#L118-L133) and drops
them into a `()` channel); every `Farm` write, because the transaction
(the `FarmLock` guard) records the paths written through it and the
per-change commit already knows what changed since its snapshot; `sync` and
`yaks commit` (`all` at first; later `git diff --name-only old..new`).
Consumer: `App::apply(&ChangeSet)` in a `tui::refresh` module, the one
place that decides what to re-read. The 22 call sites (20 in `handlers.rs`,
`farmsync.rs:314`, `runtime.rs:55`, Appendix B.3) call it with the write's
ChangeSet. In the slice that introduces it, `apply` does exactly what
`reload_preserving_selection` does today for any non-empty set; yaks-15e4
then makes it smaller without touching a caller.

### (d) The git facade

- `git::Runner`: the only `Command::new("git")`. One env policy, chosen per
  call where it differs today (`Env::Inherit` / `Env::Scrubbed`), one
  `YAKS_TRACE_GIT` counter (replacing ad-hoc `GIT_TRACE` runs), stdin null.
- `git::read`: typed queries the core asks today by string (`head_branch`,
  `rev_parse`, `show_blob`, `log_since`, `status`, `config_get`,
  `is_ancestor`, `pending_operation`). This is the seam where gix can
  replace spawns one query at a time (yaks-5c55), with the spawn kept as
  the fallback (for reftable, see (e)).
- `git::write::CommitBuilder`: `CommitBuilder::on(parent)`,
  `.put(path, blob)`, `.remove(path)`, `.commit(message, trailers,
  identity) -> Oid`, `.advance(ref, expected_old)`. Today it runs the chain
  in [autocommit.rs:271-313](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/autocommit.rs#L265-L315)
  (temporary index: `read-tree`, `update-index`, `write-tree`,
  `commit-tree`, `update-ref`); later it can edit only the changed trees
  (the O(farm) `write-tree`, 170-270 ms on 1505 files, yaks-1f9c) or use
  gix, with no caller change. Callers: `autocommit::finish`,
  `commit::run_as`, `migrate::commit_all`, `land`.
- `git::remote`: fetch, push, ls-remote for `sync` and the Sheds scan.

### (e) Reftable

`ref_format` is a `git::Repo` fact, found once (`extensions.refStorage` in
the repo config, else `files`). `Repo::head_branch()` is the only reader of
HEAD: for `files` it reads the `HEAD` file each call (today's behaviour);
for `reftable` the structure slice keeps today's spawn, and the later
optimization caches the answer on the `Repo`, invalidated by
`VcsChange::Head` (the watcher sees `reftable/tables.list`; our own
`update-ref` reports it). `changes::uses_reftable` and the `.invalid` check
in `farm_git` both go. gix's reftable support is unconfirmed (its
reftable tracking issue, GitoxideLabs/gitoxide#109, reads as research), so a
Rust read path must keep the spawn fallback for reftable; the facade makes
that a per-format choice inside `git`.

## Enforcement

| Rule | Mechanism | Does not catch |
|---|---|---|
| Only `src/git/` spawns git | clippy `disallowed-methods = ["std::process::Command::new"]` in `clippy.toml`, `#[allow]` on `git::Runner` and the 5 non-git spawns (`sh` hook, `hostname`, the TUI opener and custom command, `land`'s self-exec); measured: 39 hits today, exactly the 34 git + 5 others. Backed by the architecture test (literal `Command::new("git")` outside `src/git/`), so it holds even where clippy is not run | a spawn through another crate; a git *reimplementation* by hand |
| Only `src/git/` reads `.git/` | architecture test: no `".git"`, `"HEAD"`, `MERGE_HEAD`, `reftable`, `commondir` literals outside `src/git/` and `farm::layout::classify` | a path built from parts |
| Layer direction | architecture test parses `crate::X` edges (Appendix A's script, in Rust) against a layer table; a new module must be placed (like `help::GROUPS`); phase 2 adds the crate edge core -/-> frontends | an edge through a re-export or a trait object |
| Facade internals stay inside | `pub(in crate::git)` / `pub(in crate::farm)` (compiler) once the modules nest | anything made `pub(crate)` by hand: review |
| No new process-wide caches | architecture test: `static X: ...Mutex/OnceLock/LazyLock/Atomic*/thread_local` outside an allowlist with a reason per entry (kinds tables, clipboard, archive index cache, lens warn-once, query empties, mergedriver counter, TUI image dims) | a cache in a struct someone keeps globally via `Box::leak` |
| Walk the farm through `farm::layout::walk` | architecture test: `read_dir(` outside `farm::layout`, `entries` and listed non-farm dirs (skills, views, TUI drafts/cache) | `glob`/`metadata` stat loops |
| Writers report what changed | `Farm` write methods return `#[must_use] Written { changes, .. }`; `#![deny(unused_must_use)]`; `App::reload*` private to `tui::refresh` (compiler) | a writer that returns `all` out of laziness |
| Writes go through the transaction | `atomic_write` and `lock` become `pub(in crate::farm)` (compiler); architecture test forbids `store::lock`, `commit::run`, `sync::run`, `branchfarm::git`, `gitrepo::` in `src/tui/` | `std::fs::write` on a farm path (the test can list `fs::write` outside `farm` with an allowlist) |
| Tests do not inherit the user's git config | one test env (slice 1) | a test that spawns `git` with its own `Command` and env |

The architecture test is a **ratchet**: today's violations are its
allowlist (with counts), so it lands green in slice 2, fails on any new
violation, and each slice deletes entries. It runs in `cargo test`, which is
the gate everyone runs; clippy is the editor-time early warning.

## Slices

Each lands alone with `cargo test` green and no behaviour change. "Verify"
is in addition to the suite; the spawn check means: `YAKS_TRACE_GIT` (or
`GIT_TRACE`) counts for `list`, `show`, `update --note` and a headless TUI
script on scratch clones of hearth-webber in both ref formats, compared with
Appendix B.1's 6 / 6 / 22 (files) and 6 / 6 / 29 (reftable).

1. **Hermetic git for tests.** `.cargo/config.toml` `[env]` with
   `GIT_CONFIG_COUNT=1`, `core.fsmonitor=false` (or the fuller
   `GIT_CONFIG_GLOBAL` fixture, Joel's call). *Enforced after*: nothing
   new; the flake source is gone. *Verify*: five full runs green. *Size*:
   one new file, ~10 lines.
2. **Architecture test with today's allowlist.** `tests/architecture.rs`
   (or a unit test module) for the rules in the table; `clippy.toml` with
   the `Command::new` rule. *Enforced after*: no new git spawn site, no new
   upward edge, no new static, no new walker. *Verify*: deliberately add a
   violation locally, see it fail. *Size*: ~300 lines of test, 5 `#[allow]`s.
3. **`git::Runner`.** `src/git/` (mod, run); the 17 wrappers become thin
   calls with their current env policy made explicit; `gitrepo` and
   `hosting` move under `src/git/` (re-exported). *Enforced after*:
   `Command::new("git")` only in `src/git/` (allowlist empty). *Verify*:
   spawn counts and argv identical. *Size*: ~25 files, a few hundred lines
   moved.
4. **`git::Repo` registry.** The six caches become `Repo` fields; one
   `invalidate`; discovery uses it; `ref_format` fact replaces the two
   detectors; the forget hooks go. *Enforced after*: statics allowlist
   loses six. *Verify*: spawn counts drop by exactly the repeats
   (`config --get yaks.branch` 2 -> 1), argv otherwise equal. *Size*:
   store, gitrepo, autocommit, actor, locate, changes; ~400 lines.
5. **Split `store.rs` by concern** (pure moves): notes and note-text
   conventions -> L0 `notes`; paths -> `farm::layout`; config + init ->
   `farm::config`; lock + atomic write -> `farm::tx`; schema version and
   refusals -> `farm::schema`; discovery -> `git::discover` +
   `farm::discover`; `pub use` re-exports keep call sites compiling.
   *Verify*: `git diff -M --stat` shows moves; warnings unchanged. *Size*:
   5.7k lines moved, small edits.
6. **Break the 18 upward edges** (Appendix A.2): attachment listing out of
   `farm.rs` into `farm::layout`; `relocate` and the release-dok kind below
   `Farm`; `Farm::migrate` up into `migrate`; `repo_config` and
   `normalize_remote_url` into `git`; `sources -> check::citations` and
   `changes -> preflight::yak_id_of` moved to their callee's layer.
   *Enforced after*: the layer table has no allowlisted edges: the graph is
   a DAG. *Size*: ~15 files.
7. **`farm::layout::classify` and `walk`.** Watcher, index walker, doks
   stamp, `find`, `archive`, `changes::classify` use them, each with its
   current rule as a `Want`; table tests pin the decisions. *Enforced
   after*: `read_dir` allowlist shrinks to the non-farm entries. *Verify*:
   the index's document set and the doks list identical on hearth-webber
   (a dump before and after). *Size*: ~8 files.
8. **`ChangeSet` and `App::apply`.** Watcher keeps paths; `Farm` writes
   return `Written`; the 22 call sites and the 6 direct `reload_doks` calls go through `apply`; `reload*` private.
   *Enforced after*: compiler (privacy, `must_use`). *Verify*: headless
   TUI scripts' frames equal (the insta snapshots), reload count in a trace
   equal. *Size*: ~6 TUI files, `farm.rs` signatures.
9. **Write policy off statics.** `MECHANICAL`, `COALESCE`, `OURS`,
   `LAST_ERROR` onto `Farm`/the transaction. The cross-thread stamp
   disappears (the one behaviour difference, and a fix: name it in the
   commit). *Enforced after*: statics allowlist has only the listed
   non-facts. *Size*: autocommit, commit, farm, sync, migrate, main, TUI
   runtime; ~300 lines.
10. **`git::read` and `CommitBuilder`.** Typed queries; the commit chain
    behind `CommitBuilder`; `autocommit`, `commit`, `migrate`, `land` use
    it. Same spawns. *Enforced after*: `pub(in crate::git)` on the
    plumbing. *Verify*: argv identical, commit trees and messages
    byte-identical on a scripted sequence of writes in a scratch farm.
    *Size*: medium-large, the biggest semantic slice.
11. **TUI through the handle.** The 41 `.root()` escapes that derive farm
    facts, and the direct `store::lock`/`atomic_write`
    ([handlers.rs:2050-2058](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/tui/handlers.rs#L2050-L2058)),
    `commit::run`, `sync::run`, `branchfarm::git`
    ([farmsync.rs:139-150](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/tui/farmsync.rs#L139-L150)) go
    through `Farm` methods. *Enforced after*: architecture test forbids
    them in `src/tui/`. *Size*: ~10 TUI files.
12. **(Joel's go/no-go) `yaks-core` + `yaks`.** `crates/yaks-core` holds
    L0-L5, the root package stays the `yaks` binary (so
    `cargo install --path .`, `cargo build --release --bin yaks` in
    `release.yml`, the npm packages and the version lockstep grep on the
    root `Cargo.toml` are unchanged; the member uses
    `version.workspace = true`). Costs to measure first: the `pub` surface
    (~200 items for the TUI alone), `#[cfg(test)]` helpers the TUI tests use
    from the core (they stop being visible across the edge: a
    `test-support` feature), `cargo test -p yaks ...` lines in AGENTS.md,
    the `land` skill, docs/cli.md, RELEASING.md (docs parity), and the
    extra unit-test binary's link time. `skills.rs` stays in the bin (its
    `include_str!("../.agents/...")` and `CARGO_MANIFEST_DIR` assume the
    root).

## Risks

- **Churn against in-flight work.** Slices 3, 5 and 6 rewrite `use`
  lines across the tree. *Recommend*: land the open branch first, one
  restructuring branch at a time, re-exports for one slice.
- **A "pure move" changes behaviour.** *Recommend*: the spawn-count/argv
  comparison and the dumps named per slice, on scratch clones only (never
  hearth-webber itself: the yaks-1f9c incident).
- **The ratchet test is textual.** It catches literal patterns and edges,
  not intent. It is a guardrail that makes the right door the easy one;
  review still matters.
- **The registry is still global state.** One static with one
  invalidation instead of six with two hooks, and the hot paths hold the
  handle. Threading `&Farm` through all 213 `root: &Path` functions is out
  of scope; the cold commands do not need it.
- **fsmonitor and the per-change commit.** If a stale fsmonitor answer
  can make `git status` miss a just-written path (as the tests suggest
  under load in `/var/folders` temp dirs), the transaction's own record of
  written paths (slice 8) is the safer source than `status` alone.
  Unverified in production.

## Open questions

- [x] Crate split: (a) now, (b) after slice 11, (c) never. **Joel (2026-12-07): (b)**, layer in place first; slice 12 (yaks-6b85) is the go/no-go.
- [x] Add `ci.yml` on push/PR with tests, fmt and the clippy rule? **Joel: yes** (in slice 2, yaks-9fd2).
- [x] Churn: re-exports for one slice, one restructuring branch at a time? **Joel: yes**, agent's judgement on the details.
- [x] Slices may span releases? **Joel: yes.**
- [x] Unblock optimization yaks per slice? **Joel: no.** The restructure is a blocking wait-state: the optimization yaks (yaks-169f's family) stay blocked on yaks-4df8 until the architecture is done, then the parent wakes for them.
- [x] Slice 1 scope: fsmonitor off only now (measured), full isolation later (yaks-798d).
- [ ] Can fsmonitor make the per-change commit miss a path in a real farm? Not filed (Joel: keep the family simple); an earlier fsmonitor flake is yaks-9b9f.
- [ ] Unify the walkers' skip rules (watcher counts `.lock`; `archive` walks dot dirs)? Each a small behaviour yak after slice 7.

## Appendix A: module graph

Method: every non-test `crate::X` reference (doc comments and
`#[cfg(test)]` items stripped), grouped by top-level module (`tui`, `index`,
`release`, `matcher` as one node each), `main.rs` counted by its bare
`X::` paths. 66 modules, 423 edges.

### A.1 Shape

- One strongly connected component of **40 modules**: actor, address,
  archive, autocommit, branchfarm, branchlog, changeline, changes, check,
  commit, conflicts, doks, farm, filter, gitrepo, hosting, index, kinds,
  lens, links, locate, markdown_lint, mergedriver, migrate, migrate10-12,
  preflight, privatefarm, query, recur, release, relocate, rollup, schemas,
  sessions, sources, status, store, yakcommits.
- Fan-in: store 45, model 31, doks 23, fields 21, links 20, sources 19,
  farm 18, gitrepo 15. Fan-out: main 51, tui 39, farm 29, release 15.
- `store` uses actor, autocommit, branchfarm, document, fields, filter,
  gitrepo, links, model, skills, zone. The `store -> autocommit` edge is the
  `FarmLock` drop committing ([store.rs:1509](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/store.rs#L1502-L1543)):
  the per-change commit is a side effect of releasing the lock.

### A.2 The 18 edges that point up under the proposed layering

| Edge | What it uses |
|---|---|
| changeline -> store | `parse_notes` (moves to L0 notes) |
| gitrepo -> store | `repo_config` |
| hosting -> store | `normalize_remote_url` |
| privatefarm -> store | `configured_farm_branch` |
| store -> autocommit (3) | `Snapshot`, `snapshot`, `finish`: the lock's commit |
| sessions -> autocommit | `farm_commits` |
| archive -> farm | `list_attachments`, `EVERY` |
| links -> farm | `list_attachments`, `locate_attachment` x2 |
| locate -> farm | `attachment_path` |
| sessions -> farm | `EVERY` |
| kinds -> release | `DOK_KIND` |
| sources -> check | `citations`, `Citations` |
| changes -> preflight | `yak_id_of` |
| sync -> relocate | `Move`, `run` |
| farm -> branchlog | `gather`, `BranchCommits` |
| farm -> migrate | `run`, `Report` |
| farm -> release | `Saved`, `DOK_KIND`, `schema` |
| farm -> relocate | 18 uses (`Move`, `run`, `Edit`, `moved_text`) |

### A.3 `store.rs` by concern (5,754 lines; 2,666 of them tests)

| Lines | Concern | Goes to |
|---|---|---|
| 1-665 | discovery, `repo_config`, `git_line`, `WORKTREE_FACTS`, `farm_git` | `git::discover`, `git::Repo`, `farm::discover` |
| 666-945 | layout: herds, shards, yak paths, `yak_files`, `load` | `farm::layout` |
| 946-970 | `write::{save, atomic_write}` | `farm::tx` |
| 972-1431 | config cascade, `init` | `farm::config` |
| 1432-1497 | ids | `farm::layout` |
| 1498-1594 | lock (+ per-change commit on drop) | `farm::tx` |
| 1595-1690, 2833-2937 | moves, deps, reparent | `farm::tx` (writes) |
| 1694-1910 | note-text conventions (ask, request, pickup) | L0 `notes` |
| 1911-2590 | note format and parsing | L0 `notes` |
| 2590-2646 | time parsing | L0 |
| 2938-3087 | schema version and refusals | `farm::schema` |

### A.4 The TUI's reach

The TUI references 39 core modules and about 200 distinct core items. It
calls `.root()` 41 times, takes the farm lock and writes directly
(handlers.rs:2050-2058), runs `commit::run` and `sync::run`
(farmsync.rs:286-316, 192-230), and spawns git through `branchfarm::git`
(farmsync.rs:145).

## Appendix B: git, statics, reloads, walkers

### B.1 Who runs git

76 `Command::new("git")` in `src/`; **34 in production code in 24 files**
(42 are tests; `tui/docshots.rs` is test-only). Each production site, its
wrapper and env scrub (D = `GIT_DIR`, W = `GIT_WORK_TREE`,
I = `GIT_INDEX_FILE`):

| Site | Wrapper | Calls (in file / outside) | Scrub |
|---|---|---|---|
| actor.rs:257, 274 | `git_config`, `set_config` | 2 / 0 | - |
| autocommit.rs:128 | `git_in` | 24 / 0 | D W |
| branchfarm.rs:16 | `git` (pub(crate)) | 10 / 7 (migrate 5, migrate12, tui/farmsync) | D W I |
| branchlog.rs:229 | `git` | 5 / 0 | D W |
| changes.rs:18 | `git` (pub) | 6 / 2 (status) | - |
| check.rs:298, 727 | `last_commit`, `commit_times` | | D W / D W I |
| commit.rs:154 | inline in `run_as` | | - |
| farm.rs:2026, 3713, 3751 | `code_repo`, `git_commits`, `git_commit_ref` | | D W |
| gitrepo.rs:40 | `git_raw` / `git` | 6 + 11 / 0 | D W I |
| index/git.rs:64 | `run` | 6 / 0 | D W I |
| land.rs:188 | `cmd` | | D W I |
| links.rs:1235, 1272, 1309 | `exists_at`, `git`, `smudge_if_lfs` | 3 / 0 | - |
| locate.rs:909 | `git` | 2 / 0 | - |
| main.rs:6913 | inline in `run_session` | | - |
| mergedriver.rs:277, 649, 664 | `merge_text`, `git_config`, `set_git_config` | | - |
| migrate.rs:1375, 1419 | `commit_all`, `tracked_by_git` | | - |
| preflight.rs:103 | `git_out` | 7 / 0 | - |
| privatefarm.rs:48 | `git` | 3 / 0 | D W |
| release.rs:252 | `git` | 4 / 0 | D W |
| sessions.rs:539 | `changed_paths` | | - |
| sheds.rs:232 | inline in `read` | | - |
| store.rs:373 | `git_line` | 14 / 0 | D W |
| sync.rs:58 | `git` | 4 / 0 | D W I |
| weight.rs:17, 173 | `git`, `report` | 13 / 0 | D W I / - |

Spawns per command (`GIT_TRACE`, debug build of `bb573b0`, scratch clones of
hearth-webber, `YAKS_NO_INDEX=1`):

| Command | files | reftable |
|---|---|---|
| `list` | 6 | 6 |
| `show <id>` | 6 | 6 |
| `update <id> --note` | 22 | 29 (+5 `symbolic-ref`, +`MERGE_HEAD`, +`CHERRY_PICK_HEAD`) |

The write's 22 on `files`: `status` x2 (snapshot and finish, both needed),
`config --get yaks.branch` x2, one each of `yaks.herd`, `yaks.farm`,
`yaks.actor`, `rev-parse` (toplevel; toplevel+git-dir; common-dir;
`-q --verify HEAD`; `<tree>^{tree}`), `worktree list`,
`var GIT_COMMITTER_IDENT`, `show HEAD:<file>`, `hash-object`, `read-tree`,
`update-index`, `write-tree`, `commit-tree`, `update-ref`, `reset`.

`.git/` is read outside any git module in changes.rs:237 (`commondir`,
`reftable/`), store.rs:564 (`HEAD`), skills.rs:229/1059, sync.rs:240,
preflight.rs:352, release.rs:288/899, check.rs:782, gitrepo.rs:112, and the
watcher's rule (runtime.rs:128).

### B.2 Process-wide statics

| Static | Where | Written by | Read by | Invalidation |
|---|---|---|---|---|
| `WORKTREE_FACTS` | store.rs:502 | `worktree_facts` | `farm_git` (23 calls in 15 files), `farm_branch` (16 in 9) | `forget_worktree_facts` (cfg(test), one test) |
| `KNOWN` (common dir) | gitrepo.rs:386 | `common_dir` | `common_dir` | none |
| `KNOWN` (identity) | autocommit.rs:212 | `has_identity` | `identity_env` (autocommit, commit, migrate) | none |
| `KNOWN` (code repo) | locate.rs:498 | `code_repo` | link rendering | none |
| `REPO_ACTOR`, `GIT_USER` (branch only) | actor.rs:200-201 | `repo_actor`, `git_user_name` | `actor::resolve*` (41 calls in 10 files) | `forget_repo_actor` (after `set_config`) |
| `EXPLICIT`, `WARN_DERIVED`, `WARNED` | actor.rs:18, 62-63 | `--as`, warnings | `resolve` | none needed |
| `MECHANICAL` | autocommit.rs:45 | `mechanical()` guard (farm 5, main 2, migrate, sync) | `trailers` | guard drop |
| `COALESCE` | autocommit.rs:96 | `set_coalesce` (main.rs:4829, the TUI) | `finish` | none |
| `LAST_ERROR` | autocommit.rs:97 | `keep_error` | `take_error` (main, tui/runtime) | read clears |
| `OURS` | autocommit.rs:100 | `finish` | `finish` (coalescing) | none |
| `CACHE` (archive index) | entries.rs:556 | `index` | `index` | (path, mtime, size) key |
| `CLIPBOARD` | clipboard.rs:20 | TUI | TUI | n/a |
| others | kinds.rs tables, lens.rs:335, query.rs:311-312, mergedriver.rs:262, tui/detail.rs:902 (thread_local), tui/keymap.rs:453 | | | constants or warn-once |

### B.3 Reload call sites

`App::reload` ([viewmodel.rs:84](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/tui/viewmodel.rs#L84-L116))
and `App::reload_preserving_selection` (viewmodel.rs:105) are called from 22
places: `handlers.rs` 20 (`commit_create`, `commit_edit_form` x6,
`attach_bytes`, `commit_rename_attachment`, `needs_edit`, `commit_fuzzy` x2,
`resolve_pick`, `commit_snooze`, `transition_one`, `bulk_transition`,
`apply_edit` x2, `resolve_confirm` x2), `farmsync.rs:314`
(`run_pending_farm_op`) and `runtime.rs:55` (the watcher). Each runs
`Farm::list` (all yaks), `refresh_farm_sync` (`git status`) and
`reload_doks`, which on this branch walks the document trees for a stat
fingerprint first ([doks_tab.rs:131](https://github.com/joelgwebber/yaks/blob/bb573b078c293111608aaea5253955b2107dc6cc/src/tui/doks_tab.rs#L131-L185))
and re-reads only when it changed; `reload_doks` is also called directly
from 6 more places (`App::with_farm`, doks_tab.rs 2, handlers.rs 3).

### B.4 Who walks the farm

About 45 `read_dir` sites in 22 files. The recursive walkers over farm
content and their rules:

| Walker | Skips | Keeps |
|---|---|---|
| watcher `is_farm_change` (runtime.rs:118, branch only) | any `.git` component; access/metadata events | everything else, incl. `.lock` and atomic-write temp files |
| index `go` (index/mod.rs:789) | dot names, symlinks | markdown |
| `find::walk_md`, `walk_text` (find.rs:153, 173) | dot names | `.md` / text |
| `archive::walk_md` (archive.rs:258) | nothing | `.md` |
| `doks_stamp` (doks_tab.rs:131, branch only) | dot herds at top only | every file under doks/sources/sessions/herd doks |
| `store::yak_files` (store.rs:831) | non-shard dirs | yak files |
| `changes` | git's ignore rules | `status --untracked-files=all` (sync adds `:(exclude).agents`) |
| migrate10/11/12 walkers | varies | one-off migrations |

## Appendix C: build cost (Apple, 14 cores, rustc 1.99)

- Cold `cargo build` (dev, fresh target dir, `--timings`): **38.2 s** wall,
  2 m 10 s user. The `yaks` bin unit is 12.5 s and starts at 25.7 s (after
  tantivy 9.6 s, read-fonts 9.7 s, moxcms 9.0 s, image 6.0 s).
- Incremental `cargo build` after adding a function to `store.rs`: 3.8,
  2.8, 2.4 s; to `tui/render.rs`: 2.3, 2.8 s; to `model.rs`: 2.9 s.
- Incremental `cargo test --no-run`: 4.2-4.3 s (store or render edit);
  cold test build 30 s on top of a dev build.
- `cargo clippy --all-targets` incremental: 22 s; 176 warnings on the bin.
- Full `cargo test`: 1 m 10-1 m 20 s wall; the unit suite (1577 tests)
  50-64 s with the user's git config, 31-40 s with `core.fsmonitor=false`.
- Source size: 118k lines; tui 46k, main+help 9k, git-ish modules 2.2k,
  commit/sync/status modules 4.9k, index 2.2k, the rest 53k.

A split cannot improve a 2.4-3.8 s incremental build by much; it adds a
unit-test binary to link per crate. Cold builds are dominated by
dependencies either way.

## Appendix D: method and caveats

- Edges, call sites and statics come from a Python scan of `src/` with
  `#[cfg(test)]` items and comments stripped by brace matching; counts are
  exact for the patterns, approximate for intent (a re-export or a glob
  import can hide an edge).
- Spawn counts are from `GIT_TRACE` with the debug build, on scratch clones
  (`git clone --branch yaks ~/src/hearth-webber`, reftable by default here;
  `--ref-format=files` for the other). Nothing was written to hearth-webber.
- The flakiness numbers are four default runs (one in a source copy) and two
  runs with fsmonitor off: strong, not conclusive.

#### 2026-12-08T03:50:33Z

*sched-1*

Implementation, 2026-12-07/08: slices 1-11 landed on main and pushed (42f82144 .. 4d9b7a71), each with the suite green and, where it touched git, GIT_TRACE argv identical on scratch clones in both ref formats. Deviations, each noted on its yak: slice 3 kept gitrepo/hosting in place; slice 4 found the ref format from the reftable/ dir (no config read); slice 8 writers pass ChangeSet::everything (Farm writes do not yet return their paths); slice 9 made only MECHANICAL thread-local (the real cross-thread fault); slice 10 built the commit seam (git::write) but no typed read API; slice 11 moved the TUI's farm VCS operations onto Farm (farmops), read-only code-commit views stay. Slice 12 (yaks-6b85, crate split) waits for Joel, with a no-go recommendation.

#### 2026-12-14T18:24:15Z

*delta-agent*

Verify pass, 2026-12-14 (delta-agent, yaks-tick): not rewritten, `verified:` not set. The nine `code-moved` findings are GitHub blob links pinned at `bb573b0`, the commit this plan was measured on (its opening paragraph says so), and the plan was carried out as slices 1-11 (note of 2026-12-08). A pin says 'as of that commit', so later commits cannot make these citations wrong: this dok is a dated plan by intent. The finding stops when `check` flags only unpinned citations ([yaks-78a2](/yaks/yaks/78/yaks-78a2.md), accepted by Joel 2026-12-14).
