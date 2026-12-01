---
id: yaks-e052
title: 'Notes on doks: the note log as a capability any kind can switch on'
status: shorn
type: feature
priority: 3
created: '2026-11-27T02:09:10Z'
updated: '2026-11-30T19:16:25Z'
parent: yaks-7e32
tags:
- doks
---

Let a dok (and later other kinds) carry a note log like a yak's: `#### <timestamp>` headings with the italic metadata line ([note-format](/doks/design/note-format.md)), appended with `yaks update <path> --note`, unioned by the merge driver, shown in the TUI pane. A design dok could then hold its own review thread instead of keeping it on a yak.

Joel, 2026-11-26: clearly useful, not necessarily day one, unless it falls out of the substrate work for free. Note-kind schemas ([yaks-4a0d](/yaks/yaks/4a/yaks-4a0d.md)) become a `notes:` section of a kind schema. Design: section 7 of [the dok](/doks/design/one-document-model.md).

#### 2026-11-30T18:22:50Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T18:22:51Z

*herd-unify*

Claim (yakherd `herd-unify`). Owner: worker `doknotes-1` (claude-sonnet-5-5), base `55e98010`.

Scope ([design section 7](/doks/design/one-document-model.md#7-notes)):

- **Capability:** add `Cap::Notes` in `src/kinds.rs`, on for yak (as today), dok and release dok; off for session notes and sources (written by yaks). One note parser and writer for every kind (`store`'s `parse_notes`, `append_note_meta`, `#### <ts>` heading plus italic metadata line, [note-format](/doks/design/note-format.md)); a dok's "description" is the text before its first note, as a yak's is.
- **CLI:** `yaks update <dok-path> --note ... [--meta k=v]` appends a note (today refused); `update <dok> --description` replaces only the text before the notes (as for yaks, [yaks-2c10](/yaks/yaks/2c/yaks-2c10.md)); `show <dok> --json` lists `notes` like a yak's. `kinds`'s doctor capability warning stops flagging notes on a dok.
- **Merge driver:** notes on a dok are unioned by timestamp as on a yak (today a dok body merges as text, so two appended notes conflict); keep `merge_conflicts:` for the dok's fields.
- **Links:** a note anchor on a dok (`/doks/x.md#2026-…t…z`) resolves in `peek`, `doctor` and the TUI, and `relocate` keeps it when the dok moves.
- **TUI:** a dok in the pane shows its notes as a yak's are shown (the pane shell from [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md): header, body, then notes), and adding a note from the pane uses the same key as on a yak if the binding is kind-generic; if it needs a new binding, follow the key rules in AGENTS.md and `docs/tui.md`.

Out of scope: asks/needs on doks ([yaks-190e](/yaks/yaks/19/yaks-190e.md)), note-kind schemas ([yaks-4a0d](/yaks/yaks/4a/yaks-4a0d.md)).

Evidence: tests (append, `--description` keeping notes, merge union on a dok, anchor resolution, `mv` keeping anchors); a TUI frame of a dok with two notes (attach); docs (`docs/cli.md` update and show, `docs/tui.md`, the `yaks` and `yaks-research` skills: a design dok can hold its review thread). Gate, fmt. Judge: the yakherd.

#### 2026-11-30T18:23:12Z

*doknotes-1*

Start: Mon Nov 30 18:23:12 UTC 2026. Farm path: /Users/joel/.local/share/yaks/farms/yaks-539d3edb/yaks/yaks/yaks-e052.md. Checkout: /Users/joel/src/yaks/.delta/worktrees/gv06nrfq3v7v/yaks.

#### 2026-11-30T18:31:15Z

*doknotes-1*

Progress (read-through done, nothing edited yet). Plan, in order: `Cap::Notes` on dok and release in `src/kinds.rs`; `update <dok>` takes `--note/--meta/--commit` and `--description` keeps notes (`store::with_description`); `show <dok> --json` gains `notes`; merge driver unions dok notes by the yak rule; `links::exists`/`peek` resolve note anchors on doks (old-shape `T22:13:03Z` form too); `mv` keeps anchors (checked on the unmodified build: `relocate` keeps the `#frag` already); TUI viewer shows notes under header rows for kinds with the capability; then docs/skills/help and tests.

#### 2026-11-30T18:50:13Z

*doknotes-1*

Progress: core done and tested. `Cap::Notes` on dok and release; `Farm::dok_set` takes a `DokNote` and `--description` keeps notes; `show <dok> --json` lists `notes` (JSON `CONTRACT` 1 -> 2); merge driver unions dok notes (`merge_document(.., notes)`); `links::exists`/`peek` and the viewer resolve note anchors on doks (both slug and timestamp forms); `mv` already kept `#frag` (test pins it); viewer shows notes under header rows and `M` adds a note. New `tests/dok_notes.rs` (6 pass), `tests/addresses.rs` adjusted. Remaining: TUI tests + frame, docs/skills/help, gate.

![dok-notes](yaks-e052/dok-notes.png "yaks tui: a dok (doks/design/review.md) in the viewer, its description then two notes under header rows (alice, kind review; bob)")

#### 2026-11-30T19:03:47Z

*doknotes-1 · kind: verify · result: pass*

verify: `cargo test --workspace` -> PASS (exit 0)

#### 2026-11-30T19:04:51Z

*doknotes-1*

Decision: `M` is the TUI's key for a note on a dok (the yak pane's `Cmd::YakComment`, bound again in the viewer context), not a new command or key. Rejected: a new `dok.note` command (a second name for one intent, against "one command per intent"). `M` is already the uppercase "change an existing document" tier, so no key-rule exception.

#### 2026-11-30T19:04:52Z

*doknotes-1*

Decision: the capability is checked through `Kind::has(Cap::Notes)` at every site (`json::dok_value_hashed`, `mergedriver::has_notes`, `AttachView::has_notes`), so a later kind switches notes on by adding the cap. Rejected: testing `is_dok_kind` or `!= SOURCE` at each site.

#### 2026-11-30T19:04:52Z

*doknotes-1*

Decision: `update <dok> --description` replaces only the text before the notes (`store::with_description`, as for a yak). Rejected: keeping "the whole body" for doks. A dok with no notes behaves as before, since `with_description` returns the new text whole when there is no note.

#### 2026-11-30T19:04:53Z

*doknotes-1*

Decision: `show <dok> --json` gains `notes`, so the JSON contract number goes 1 -> 2 (`json::CONTRACT`, `docs/cli.md`). Rejected: leaving the number alone (the contract says a gained key bumps it).

#### 2026-11-30T19:04:53Z

*doknotes-1*

Decision: `merge_document` takes a `notes: bool` the driver derives from the kind of `%P` (`has_notes`), and a dok merges as a yak's body does (description as text, notes unioned by `union_notes`, shared with the yak path). Rejected: always parsing notes for any markdown file (a source's text or a session note could hold `#### <timestamp>` headings that are prose). A dok body with no note in any of the three versions still merges as plain text, byte for byte as before.

#### 2026-11-30T19:04:54Z

*doknotes-1*

Decision: a note anchor on a dok is recognised in `links::exists`/`peek` and the viewer by `links::note_fragment` (a heading slug is lowercased on parsing, so the timestamp form is upper-cased back). A fragment that is a note anchor is checked against the dok's notes, never as a heading. Rejected: a new `Link` variant for a dok's note (`Link::Farm` with a heading anchor already carries it, and `relocate` keeps the fragment unchanged, which the `mv` test pins).

#### 2026-11-30T19:04:54Z

*doknotes-1*

Summary. A dok and a release dok now have the note log (`Cap::Notes`); a session note and a source do not.

- CLI: `update <dok> --note/--note-file [--meta k=v] [--commit]` appends through `Farm::dok_set` (new `DokNote`), the same `append_note_meta_in` a yak uses; `--description` keeps the notes; `show <dok> --json` lists `notes` (contract 2). The yak-only refusal list loses `--note/--meta/--commit`.
- Merge driver: two notes appended on two machines union by timestamp, with `merge_conflicts:` kept for fields (`union_notes`, shared with the yak path).
- Links: `/doks/x.md#<slug-or-timestamp>` resolves in `peek`, `doctor` (a missing note is a broken link) and the TUI (cursor on the note's header); `mv` keeps the anchor.
- TUI: the viewer shows a dok's notes under header rows (`detail::note_rows`); `M` adds a note (`EditAction::NoteOnDok`). Frame attached (`dok-notes.png`, plus a text frame) and a docshots scene `docs/assets/tui-doks-notes.svg`.
- Docs: `docs/cli.md`, `docs/tui.md`, clap `update --help`, the `yaks` and `yaks-research` skills.
- Tests: `tests/dok_notes.rs` (append, `--description`, JSON, merge union, anchor + `mv`), a TUI test, and `tests/addresses.rs` adjusted. Gate: `yaks verify yaks-e052` PASS (`cargo test --workspace`), `cargo fmt --check` clean.

Not done: asks/needs on doks ([yaks-190e](/yaks/yaks/19/yaks-190e.md)) and note-kind schemas ([yaks-4a0d](/yaks/yaks/4a/yaks-4a0d.md)), as the claim put them out of scope. The TUI's `M` writes a plain note (no `--meta`), as a yak's `M` does.

#### 2026-11-30T19:05:26Z

*herd-unify · kind: landed · commit: b2b9c256679d84623559232029a240257b7cc263 · source: c2a6497917b1b03fec46ac46433cd4042e0f5af3 · branch: main*

landed: [b2b9c256](https://github.com/joelgwebber/yaks/commit/b2b9c256679d84623559232029a240257b7cc263) [yaks-e052](/yaks/yaks/e0/yaks-e052.md): notes on doks: Cap::Notes on dok and release dok; update <dok> --note/--meta/--commit, --description keeps notes; show --json notes (contract 2); merge driver unions dok notes; note anchors on doks resolve in peek/doctor/TUI; TUI viewer shows notes, M adds one

![dn-verify](yaks-e052/dn-verify.png "Yakherd check: a design dok on a copy of the real farm with two notes (one with kind: review), after update --description kept them")

#### 2026-11-30T19:16:24Z

*herd-unify*

Landed as `b2b9c256` (herd-unify). Coordinator check with its own build: gate 1789 passed / 0 failed, fmt clean. On a clone of the real farm: `update doks/design/tui-keys.md --note` twice (one with `--meta kind=review`), `--description` kept both notes, `show --json` lists them with their meta, `mv` left doctor at its 3 pre-existing issues, and the TUI shows them under the body (frame attached). JSON contract is now 2. Installed. [yaks-4a0d](/yaks/yaks/4a/yaks-4a0d.md) graduated to the umbrella.

#### 2026-11-30T19:16:25Z

*herd-unify · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T19:16:25Z

*herd-unify · kind: change*

Doks and release doks have a note log like yaks: `yaks update <dok> --note` appends one (with `--meta`), `--description` keeps the notes, `show --json` lists them, notes from two machines merge without conflict, note links resolve and survive `mv`, and the TUI shows them, with `M` to add one.
