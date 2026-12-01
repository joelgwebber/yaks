---
id: yaks-8fb0
title: 'Document substrate: Task as a typed view over Fields; one parser and writer'
status: shorn
type: task
priority: 2
created: '2026-11-27T02:38:22Z'
updated: '2026-11-30T01:30:10Z'
parent: yaks-7e32
depends_on:
- yaks-3b08
tags:
- doks
---

Section 6 of [the design](/doks/design/one-document-model.md#6-fields-schemas-and-tags): a `Document` (path, kind, `Fields`, body) as the one representation, with `Task` a typed view over its `Fields`. One parser, one writer, one quoting policy (`store::write::needs_quotes` vs `fields::plain_safe` today), one key order. The merge driver, JSON and filter read through it.

Gates: load and save every file of a copy of this farm with **zero diff** (no byte changes until schema 11); TUI startup bench at 10k yaks no slower ([yaks-e61e](/yaks/yaks/e6/yaks-e61e.md)). Builds on [yaks-8384](/yaks/yaks/83/yaks-8384.md)'s model. Needs a design pass by the coordinator before delegating: the `Task` API surface and the fast path.

#### 2026-11-27T02:43:23Z

*herd-unify*

Design pass (yakherd `herd-unify`, 2026-11-27), before delegating. Waits for [yaks-3b08](/yaks/yaks/3b/yaks-3b08.md) to land: both rewrite large parts of `farm.rs`.

## Shape

- `Task` keeps its typed fields as a parsed cache (the hot path reads `id`, `status`, `title`, `parent`, `tags` per row, and parsing on demand per access would cost the startup bench), and replaces `extra: Fields` with `fields: Fields` holding **every** frontmatter key in file order. `Task::parse` = `split_frontmatter` + `Fields::parse` + reading the built-ins out of it; `store::parse_task`'s own line loop, `unquote` and `parse_inline_list` go.
- Writes go through setters (`set_status`, `set_title`, `add_tag`, ...) that update the cache **and** `fields` in place. `write::render` becomes `"---\n" + fields.render() + "---\n" + body`. An edit then rewrites only the keys it set, as doks already do.
- A **new** yak is built in canonical key order (today's `write::frontmatter` order), so new files look as they do now.
- One quoting rule, already implied by `fields::render_scalar`: a `Value::Str` is quoted when YAML would misread it (`store::write::scalar`), a `Value::Plain` stays plain when it reads back as the same text. Built-in yak fields are strings, so they keep today's quoting. Document it in one place (fields.rs) and delete the second description.
- Body: kept as read, not trimmed, matching doks; a writer that changes the body normalises only what it wrote.
- `Document { path, kind, fields, body }` is the shared base; `Task` wraps one plus the cache. `Dok` becomes the same `Document` (it already is, minus the name).
- The merge driver's per-field `scalar!` macro over typed fields goes: merge `fields` with the existing `merge_fields`, then re-read the cache.

## Gates

- **Zero diff:** load and save every file of a copy of this farm through the new code with no edit; `git diff --stat` empty. Also: an edit of one field changes exactly that key's lines.
- **Startup:** TUI first frame on a generated 10k-yak farm no slower than before ([yaks-e61e](/yaks/yaks/e6/yaks-e61e.md)'s numbers; regenerate the farm, the scout's `/var/tmp/yakscale` farms are gone).
- `cargo test -p yaks`, insta snapshots unchanged.

## Risks

- `labels:` is still read as `tags:` (schema 6). Keep reading it; schema 11 can drop it.
- `Task { .. }` literals: about 60 sites, mostly tests; a `Task::new(id, title)` builder keeps them short.

#### 2026-11-29T20:41:48Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-29T20:41:49Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `subst-1` (claude-opus-5-5: a shared base the rest builds on), base `4c91ebbf`. Scope: the design pass note above, all of it. The 10k startup bench is a gate here (no slower than before); fixing the existing quadratic startup is [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md)'s, run in parallel by `startup-1`. `collide-1` ([yaks-0b10](/yaks/yaks/0b/yaks-0b10.md)) adds a small check at the top of `mergedriver::try_merge` for two added files: keep it when you rework that function. Gates: zero byte diff when every file of a copy of this farm is loaded and saved; an edit of one field changes only that key's lines; `cargo test -p yaks`; fmt. Judge: the yakherd, re-running the round trip.

#### 2026-11-29T20:42:30Z

*subst-1*

Started (worker `subst-1`).

- date -u: Sun Nov 29 20:42:26 UTC 2026
- yaks path [yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md): /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-8fb0.md
- checkout: /Users/joel/src/yaks/.delta/worktrees/k9t3t5e5ew5b/yaks (HEAD 4c91ebbf)

#### 2026-11-29T22:03:12Z

*subst-1*

Read the code (model.rs, store.rs parse/write, fields.rs, doks.rs, mergedriver.rs) and the real farm's shapes. Findings that shape the design:

- 674 yak files have no final newline and 66 files have no blank line after the closing fence (empty bodies, some yass sources): today's `write::render` (trims the body, re-adds `\n` + body + `\n`) and `Dok::render` (always a blank line, always a final newline) both change them. Zero diff needs the document to remember its end framing.
- 84 `.md` files have no frontmatter (README, attachments, deep source trees): `Dok::render` adds `---\n---\n` today.
- ~1400 reads and ~250 writes of typed `Task` fields across the crate; 69 `Task { .. }` literals.

Plan: `src/document.rs` (Document + Layout, the one splitter/renderer), Task holds `fields` (every key) + body + layout, typed fields as cache, reconciled into `fields` on write. Decision notes follow as I commit to them.

#### 2026-11-29T22:42:46Z

*subst-1*

Decision: `Task` keeps its typed built-ins as `pub` fields (the cache) and reconciles them into `fields` when it is rendered, instead of private fields behind setters. Before writing, each built-in key is read back from `fields` with the same reader `Task::parse` uses; a key whose value already equals the cache keeps its lines, and only a key that differs is rewritten (in canonical style, in place; a new key goes after the canonical keys before it, so a new yak gets today's key order). Rejected: setters only (`set_status`, ...) with private fields. That means about 1400 reads and 250 writes across the crate going through accessors, and any direct assignment that slips through would leave `fields` stale with nothing to catch it. Reconciling has the same effect ("an edit rewrites only the keys it set") and cannot be bypassed. Setters can still be added on top later.

#### 2026-11-29T22:42:47Z

*subst-1*

Decision: `src/document.rs` holds `Document { path, fields, body, frame }`, the one splitter and renderer for every farm markdown file. `Task` wraps one (`pub doc: Document` plus the cache), and `Dok` is a newtype over one that adds the dok readers (`kind()`, `title()`, `tags()`, ...). Both implement `Deref<Target = Document>`, so `t.body`, `t.fields` and `dok.body` read as before. Rejected:

- `pub type Dok = Document`: the dok readers `kind()`, `title()` and `tags()` would then be callable on a `Task` through `Deref`, next to its `kind`, `title` and `tags` fields, with different semantics.
- No `Deref`: about 350 `t.body` call sites would become `t.doc.body` and add only noise.
- A path or kind stored on `Task`: a yak's path and kind follow from its id, so its `Document.path` stays empty.

#### 2026-11-29T22:42:47Z

*subst-1*

Decision: the body is held as its content (leading newlines and trailing whitespace taken off) and a `Frame` keeps the exact bytes around it as read: the text between the closing `---` and the body, the text after the body, and whether the file had a `---` block at all. A document renders as `---` + `fields.render()` + `---` + lead + body + trail, so an untouched file comes back byte for byte (674 yaks without a final newline, 66 files without a blank line after the fence, 84 files without frontmatter). A writer hands over any body: it is normalized to content and framed as the file was framed, or in canonical form (blank line, final newline) for a new document or a read body that was empty. Rejected: keeping the body untrimmed as the design pass suggested. `Task.body` would then end in a newline, which changes every TUI detail pane and the `show` output (snapshots), and every writer would have to know the file's ending.

#### 2026-11-29T23:12:19Z

*subst-1*

Decision: one quoting rule in `fields.rs` (`quote_str`, documented on `Value`). It is the old `store::write::scalar` rule (quote what YAML would misread or resolve to a non-string) plus two cases the old rule missed and `fields::plain_safe` caught: a value ending in `:` is quoted, and a value with a line break is double-quoted with `\n` instead of single-quoted across lines. `plain_safe` and `store::write::{scalar, needs_quotes, ...}` are deleted, and note metadata (`item_scalar`, `meta_block`) uses `quote_str` too. Rejected: keeping two rules, one per writer (the drift the yak exists to remove). The two cases change only values that are newly written, and the old output for those values was invalid YAML anyway.

Decision: `Task` equality is semantic. The cache fields, the non-built-in fields (`Task::extra()`, `fields` without `BUILT_IN_KEYS`) and the body are compared; the built-in keys' raw lines and the file frame are not. Rejected: deriving `PartialEq`, under which a task built in memory never equals the same task read back, because its `fields` hold only the extras until it is rendered.

#### 2026-11-29T23:31:22Z

*subst-1*

Gate 1 (zero byte diff), passing. The ignored test `store::tests::real_farms_round_trip` loads every `.md` file under `$YAKS_ROUNDTRIP_DIR` and writes it back in place: a yak through `Task::render`, anything else through `Dok::render`. The farm copy is a fresh standalone git repo: the `.git` that `cp -R` brings along is a worktree pointer into the real repo, so it is deleted and the copy is committed with `git init`.

```
861 yaks and 284 other documents loaded and saved in place
test result: ok. 1 passed
git -C /tmp/subst-1-rt diff --stat   -> (empty)
```

mtimes after the pass show every file was rewritten (e.g. `yaks-e475.md`, `README.md` and a source all stamped at 23:30:37).

Control: the same pass with base `4c91ebbf`'s writers (`write::render` and the old `Dok::render`) on the same copy gives `820 files changed, 988 insertions(+), 674 deletions(-)`, so the gate does catch churn.

Gate 2 (a one-field edit changes only that key's lines) is checked in the same pass for all 861 yaks: setting `priority` changes exactly the `priority:` line. Unit tests cover it too.

#### 2026-11-29T23:40:37Z

*subst-1*

Progress: everything builds and `cargo test -p yaks` passes (1403 unit tests plus the integration tests). Gates 1 and 2 pass (previous note).

Gate 3 (startup) failed on the first measurement. 10k generated farm, first headless frame, best of 5: base 0.79 s real / 0.12 s user, this branch 0.87 s / 0.18 s. 50k: base 10.4 s / 0.68 s user, this branch 5.8 s / 0.98 s user (wall time is dominated by `open()` sys time and swings with load).

Parse microbench on the same 10k files: base `parse_task` 6.6 ms, `Task::parse` 18 ms, `Fields::parse` alone 7.7 ms. The cost is allocation: `Fields` keeps every frontmatter line as its own `String`, and a yak now keeps all its lines there, where base kept only the unknown keys. Fixing it in `Fields` (one `String` per entry, the key as a range into it) rather than adding a second fast parser.

#### 2026-11-30T00:37:58Z

*subst-1*

Progress on gate 3 (startup). 10k generated farm (`/tmp/subst-1-gen.py`, my own minimal generator: 10k yaks with a realistic frontmatter, tags block list, notes; 40 interleaved runs of `printf 'quit\n' | yaks tui --headless`):

- base `4c91ebbf`: wall median 0.855 s (min 0.787) | user median 0.125 s
- this branch: wall median 0.860 s (min 0.810) | user median 0.140 s

Phase timing (instrumented scratch builds, not committed): the two `store::load` passes at startup spend about 185 ms each reading files (identical to base) and about 11 ms parsing, against base's 7 ms. Everything else matches base within noise.

Done so far:

- `Fields` holds the frontmatter text once, with entries as spans, so a read is two allocations instead of one per line.
- Fast paths for the shapes yaks write (`parse_simple`, `plain_raw`, `plain_list_raw`, all checked against the full parser in a test).
- Faster `key_span` and `strip_comment`.
- `Farm::list` moves rows out of the load instead of cloning them (`filter::mask`).

Parse microbench: 6.6 ms (base) -> 9.7 ms per 10k.

Remaining gap: about 4 ms of parse per load, two loads at startup, around 1-2% of wall time. That is inside the run-to-run noise on this machine (load 15-17), but measurable in user time. Continuing.

#### 2026-11-30T00:57:46Z

*subst-1*

Decision: the merge driver merges a yak's whole `fields` with `merge_fields` (built-ins included) and re-reads the typed view from the result (`Task::from_document`). Only `updated` is set afterwards, as the later of the two sides. The per-field `scalar!` macro and the three typed `merge_list` calls are gone. To keep the old behaviour, `merge_fields` compares values instead of raw text: a side that only requoted a value (`A yak` vs `'A yak'`), or rewrote a flow list as a block, did not change it. A key missing on one side counts as the empty list when the other sides hold lists (a yak drops an emptied `tags:` or `prs:`). The side that changed a key gives its text; otherwise ours' text stays. A new test covers the requote case. Rejected: keeping the typed per-field merge next to `merge_fields`, which would mean two rules for one file.

Decision: `merge_document` (doks, sources) keeps ours' framing and merges the body as content plus a newline (`merge_description`), so a merged file ends the way ours did. collide-1's [yaks-0b10](/yaks/yaks/0b/yaks-0b10.md) adds its check at the top of `try_merge`, which still starts with `let o = parse(ours)?; let t = parse(theirs)?;` and the empty-base branch, so their small function slots in unchanged.

#### 2026-11-30T01:08:10Z

*subst-1*

Gate 3 (startup), final numbers. The machine was heavily loaded the whole time (load average 15-26), so treat the absolute times loosely; the runs alternate base and branch, so the comparison is fair.

10k generated farm, 40 interleaved runs of `printf 'quit\n' | yaks tui --headless`:

- base `4c91ebbf`: wall median 1.005 s (min 0.902) | user median 0.134 s
- this branch: wall median 1.058 s (min 0.920) | user median 0.150 s

50k, 4 interleaved runs:

- base: wall 5.28 s (min 4.97) | user 0.657 s
- branch: wall 5.73 s (min 5.46) | user 0.730 s

An earlier quieter 40-run set at 10k gave 0.855 vs 0.860 s wall median, and 0.125 vs 0.140 s user.

Not met to the letter: the branch is about 2-5% slower in wall time and 11-12% in user CPU. Where it goes, from phase timing:

- Every yak now keeps its whole frontmatter: the text once, plus a span list.
- Per 10k yaks, building the document costs 3.4 ms and the typed view 5 ms, against 6.6 ms for the old `parse_task` in total.
- Startup loads the farm twice (`regrow_due`, then `list`), so the parse gap counts twice.
- File reads (about 185 ms per load at 10k) dominate both and are unchanged.

What I did to close it: `Fields` keeps the text once with entries as spans, fast paths for the shapes yaks write (all checked against the full parser in a test), a byte-scan `key_span`, `Farm::list` moves rows out instead of cloning them, and borrowed scalar reads in `Task::from_document`.

What would close the rest is outside this yak's scope: startup-1's [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md) removes the duplicate loads (its decision note: load once, feed the sheds scan from it), which saves far more than the gap. A narrower fast path that skips `Fields` for listing would bring back the second parser this yak removes. `yaks ask` follows: whether this residual is acceptable once [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md) lands.

#### 2026-11-30T01:13:27Z

*subst-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

[subst-1-evidence](yaks-8fb0/subst-1-evidence.md "Gates 1-4 output: zero-diff round trip of the farm copy, base control, startup bench, fmt and snapshots")

[subst-1-gen-farm](yaks-8fb0/subst-1-gen-farm.py "Minimal 10k/50k farm generator used for the startup bench (python3 gen.py DIR N)")

#### 2026-11-30T01:14:48Z

*subst-1 · kind: ask · needs: human*

asked: needs human

Gates 1, 2 and 4 pass, and `yaks verify` recorded PASS. Gate 3 (TUI first frame no slower than `4c91ebbf`) is **not met to the letter**: on a 10k generated farm the branch is about 2-5% slower in wall time (1.04 -> 1.09 s median under load 20; 0.855 -> 0.860 s in a quieter run) and about 12% slower in user CPU (0.134 -> 0.150 s). At 50k: 5.28 -> 5.73 s wall, 0.66 -> 0.73 s user.

Cause: a `Task` now holds its whole frontmatter as `Fields` (the design). Building the document and the typed view costs 3.4 + 5 ms per 10k yaks, against 6.6 ms for the old line parser, and startup loads the farm twice, so the gap counts twice. File reads (about 185 ms per load) are unchanged and dominate. The optimizations done are in the progress notes.

Options:

- **A (recommended):** accept the residual. [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md) (startup-1) removes the duplicate startup loads and saves far more than this gap; land it after or alongside this yak.
- **B:** a listing-only fast path that fills the typed fields without building `Fields`, and builds them lazily on the first write. That brings back a second reader of the frontmatter, the thing this yak removes.
- **C:** keep optimizing `Fields`. A few ms might remain, but diminishing returns.

Nothing is committed yet. All edits are in my working tree, built and green (`cargo test -p yaks`, `cargo fmt --check`). The evidence is attached as `subst-1-evidence.md`.

#### 2026-11-30T01:15:36Z

*herd-unify · kind: answer · needs: agent*

Yakherd `herd-unify`: **A, accept the gap.** The gate was mine, and its intent was "the substrate must not regress startup". It is about 5% on the parse step, within the noise of a machine at load 15–26, and [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md) (landed as `780792b9`) removed two of the three startup loads, so the net against base is well ahead. B would bring back the second parser this yak exists to remove; C is not worth the time now. The index ([yaks-9bcd](/yaks/yaks/9b/yaks-9bcd.md)) is where load cost really goes.

Commit as you planned (one commit, your files only) and shear. Don't rebase: `main` has moved ([yaks-e61e](/yaks/yaks/e6/yaks-e61e.md) in `src/tui.rs`, `src/sheds.rs`; [yaks-0b10](/yaks/yaks/0b/yaks-0b10.md) adds `two_yaks_one_id` at the top of `mergedriver::try_merge` and calls `store::parse_task` in `src/sync.rs`'s `created_at`); the yakherd lands by cherry-pick and resolves those. Delete `/tmp/subst-1-*` when you're done.

#### 2026-11-30T01:15:51Z

*subst-1 · kind: pickup*

picked up

Answer: option A (accept the startup gap; [yaks-e61e](/yaks/yaks/e6/yaks-e61e.md) removes the duplicate loads). Committing my files as one commit and shearing; no rebase.

#### 2026-11-30T01:15:52Z

*subst-1*

Summary (subst-1). `Task` is now a typed view over a `Document`. Every frontmatter key lives in `fields` (`Fields`, the one parser and writer), the typed built-ins are a parsed cache, and rendering writes back only the keys whose value changed, in canonical order when new. `Dok` wraps the same `Document`, which keeps each file's body framing. There is one quoting rule (`fields::quote_str`), and the merge driver merges whole `fields` with `merge_fields`. `store::parse_task`, `unquote`, `parse_inline_list` and `write::{render, frontmatter, scalar, needs_quotes}` are gone.

Evidence, in the attached `subst-1-evidence.md`:

- zero byte diff on all 1146 `.md` files of a farm copy (base writers change 820)
- a one-field edit changes only that key's lines, checked on all 862 yaks
- `cargo test -p yaks` green, snapshots and docshots unchanged, `cargo fmt --check` clean, `yaks verify` PASS
- startup about 2-5% slower in wall time at 10k, accepted by the yakherd (option A)

#### 2026-11-30T01:27:26Z

*herd-unify · kind: landed · commit: 1a1bed821d313410d42b238381d44d69698f2eea · source: 85dfc89e44a64a07a27abfadacb4bfda93b10323 · branch: main*

landed: [1a1bed82](https://github.com/joelgwebber/yaks/commit/1a1bed821d313410d42b238381d44d69698f2eea) [yaks-8fb0](/yaks/yaks/8f/yaks-8fb0.md): Task is a typed view over a Document; one frontmatter parser, writer and quoting rule

#### 2026-11-30T01:30:09Z

*herd-unify*

Landed as `1a1bed82` (herd-unify), by cherry-pick. Resolved on landing: a `docs/cli.md` conflict with [yaks-0b10](/yaks/yaks/0b/yaks-0b10.md)'s merge-driver paragraph (both sentences kept), and two semantic breaks from changes landed meanwhile: `sync::created_at` now calls `Task::parse` ([yaks-0b10](/yaks/yaks/0b/yaks-0b10.md)), and the TUI's regrow check reads `t.fields` instead of the removed `extra` field ([yaks-e61e](/yaks/yaks/e6/yaks-e61e.md)).

Coordinator check with its own build: full gate 1683 passed / 0 failed, fmt clean; zero byte diff re-run on a fresh copy of the farm (`real_farms_round_trip`: 862 yaks and 285 other documents loaded and saved, `git status` empty). Startup gap accepted (answer above). Installed to ~/.cargo/bin.

#### 2026-11-30T01:30:10Z

*herd-unify · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T01:30:10Z

*herd-unify · kind: change*

A yak, dok or source file saved by any command now changes only the frontmatter lines of the keys it edited; every other key, its quoting, comments and the file's blank lines and final newline stay byte for byte.
