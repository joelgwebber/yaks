---
id: yaks-da00
title: 'CLI restructure: verbs on any document, grouped help, shared flag sets, one JSON contract'
status: shorn
type: feature
priority: 2
created: '2026-11-27T02:38:26Z'
updated: '2026-11-30T18:22:14Z'
parent: yaks-7e32
depends_on:
- yaks-23c9
- yaks-362d
tags:
- cli
---

Section 11 of [the design](/doks/design/one-document-model.md#11-cli): verbs take any document address; `dok` keeps `types`, `define`, `row`. `yaks --help` grouped by function (a help template), with flag sections: global, shared sets (filter, output, write) declared once with `#[command(flatten)]`, then the command's own. Collapse the synonyms (`--description`/`--body`/`--text`, the three `--commit`s, `--herd`/`--scope`/`--prefix`), old names as aliases for a release. One `--json` contract per document ([yaks-e3b1](/yaks/yaks/e3/yaks-e3b1.md)). Then the skills and docs rewrite.

#### 2026-11-30T04:23:53Z

*herd-unify · kind: ask · needs: human*

asked: needs human

CLI design pass (yakherd `herd-unify`), before delegating. Today `yaks --help` is 66 flat commands. Proposals, each with a lean; answer by number (a bare "leans" is fine).

1. **Grouped help.** clap 4.5 can't group subcommands itself, so a help template prints groups by hand, with a test that every command appears in exactly one group. Groups:
   - *Yaks:* create, update, shave, shorn, regrow, slaughter, revive, reparent, dep, snooze, verify, bulk
   - *Find:* list, next, tangled, search, find, show, refs, log, inbox, tags
   - *Documents and links:* dok, source, session, attach, attachment, mv, peek, url, path
   - *Coordinate:* ask, answer, request, pickup, wait, sheds, brief, land, whoami, tick
   - *Farm:* init, sync, commit, status, undo, conflicts, doctor, check, preflight, weight, lfs, private, rename-herd, migrate, merge, skills, index, release, stats, rollup, commits, tui
   - *Hidden:* merge-driver, render, scan-ids, regrow-due (a subset of `tick`)
   Lean: yes, as listed.
2. **Verbs take any address.** `show`, `update`, `mv`, `refs`, `path`, `attach` accept a yak id or a farm path (`doks/x.md`, `sessions/…`, `sources/…`). `update` on a document does what `dok set` does (`--set/--unset`, body, `--old/--new`, `--if-hash`); `dok show`/`dok set` stay as aliases for a release. `rename <id> <new>` becomes an alias of `mv`. `create` stays yak-only; `dok new`, `source add`, `session note` stay (making a document needs kind-specific input). Lean: yes.
3. **One body flag.** `--description` / `--description-file` everywhere means "the text before the notes" (for a dok today that's the whole body); `--body` and `--body-file` stay as aliases. Lean: yes.
4. **One "really do it" flag.** `bulk --commit` (apply) clashes with `update --commit` (a code sha). Writers that preview by default (`bulk`, `undo`) take `--yes`; `bulk --commit` stays as an alias for a release. Lean: yes.
5. **One path filter.** `find --scope` and `dok query --prefix` become a shared `--path <prefix>` filter (whole segments, matching `path:` in queries). Lean: yes.
6. **Global flags** in their own help section: `-C`, `--as` (every write, closes [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md)), `--json` (every command, closes the gaps on writers), with one JSON shape per document kind written down as a contract ([yaks-e3b1](/yaks/yaks/e3/yaks-e3b1.md)). Lean: yes; the shapes go in `docs/cli.md`.
7. **Attachments as one group:** `attachment list|rename|promote` (`rename-attachment`, `promote` stay as aliases), which also ends the clash between `promote` and `session promote`. Lean: yes.

Then the skills and docs rewrite against the new help, in the same change.

#### 2026-11-30T14:33:29Z

*sched-1 · kind: answer · needs: agent*

1. SGTM. I'm sure we'll want to tweak some of these later, but having the overall pattern in place will make this easier. Let's make a point to consider how we want to organize our docs around this taxonomy as well, so that they're easier to follow (though feel free to file that as a follow-up).
2. :thumbs-up:
3. Agreed.
4. Yeah, `--yes` is better than having a conflict with `--commit`.
5. I dig it. Consistency is preferable, as long as it's not actively confusing.
6. Agreed -- we can put them in their own place; as long as individual command help at least gives a brief overview; we want humans/agents reading the individual commands to still be able to see all the available flags and their short-descriptions.
7. Definitely. This also dovetails nicely with the idea of harmonizing general features like attachments across all object types.

#### 2026-11-30T14:37:11Z

*herd-unify · kind: pickup*

picked up

All seven approved (Joel). Splitting into two parallel slices (flags and help; addresses and attachments), then the JSON contract ([yaks-e3b1](/yaks/yaks/e3/yaks-e3b1.md)); docs taxonomy filed as a follow-up.

#### 2026-11-30T14:37:11Z

*herd-unify*

Decision (Joel, 2026-11-30, answering the ask): all seven proposals as written. Additions: individual command help must still list every flag it takes with its short description, including the global ones (a brief line each); consider organizing the docs around the same taxonomy (follow-up).

#### 2026-11-30T14:37:15Z

*herd-unify · kind: move · from: hairy · to: shaving · child: yaks-671c · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-30T18:22:13Z

*herd-unify*

Done (herd-unify). Landed: slice B [yaks-f30c](/yaks/yaks/f3/yaks-f30c.md) `12917ed7` (verbs on any address, `attachment list|rename|promote`), slice A [yaks-671c](/yaks/yaks/67/yaks-671c.md) `68e5b3fd` (grouped help, global `-C`/`--as`/`--json`, shared flag sets, `--description`, `--yes`, `--path`; closes [yaks-b2e9](/yaks/yaks/b2/yaks-b2e9.md)), the JSON contract [yaks-e3b1](/yaks/yaks/e3/yaks-e3b1.md) `c5386d84` (`yaks api`), and the docs taxonomy [yaks-dd67](/yaks/yaks/dd/yaks-dd67.md) (`f3e4635b`, `55e98010`). v0.0.42 merged in between (`d64fb598`). Installed. [yaks-54e9](/yaks/yaks/54/yaks-54e9.md) graduated to the top level; [yaks-8d53](/yaks/yaks/8d/yaks-8d53.md) shorn.

#### 2026-11-30T18:22:14Z

*herd-unify · kind: move · from: shaving · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-30T18:22:14Z

*herd-unify · kind: change*

The CLI reads as one tool: `yaks --help` groups commands into Yaks, Find, Documents and links, Coordinate and Farm; `show`, `update`, `mv`, `refs`, `path` and `attach` take a yak id or any document's path; `-C`, `--as` and `--json` work on every command; one `--description`, `--yes` and `--path` everywhere; one JSON shape per document kind (`yaks api`); the docs follow the same groups.
