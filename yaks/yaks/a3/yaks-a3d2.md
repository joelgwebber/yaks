---
id: yaks-a3d2
title: 'Design pass: CLI affordances and skill/workflow changes for agents using shed discovery (before the UI)'
status: shorn
type: task
priority: 3
created: '2026-10-09T20:12:45Z'
updated: '2026-10-27T01:19:37Z'
parent: yaks-ee0a
tags:
- cli
- skills
- delta
- design
---

Joel (2026-10-09): before the UI, pause to work through the CLI and skill/workflow changes agents need to use shed discovery well. Inputs: [yaks-ee0a](/yaks/yaks/ee/yaks-ee0a.md) (proposed per-shed commands: `yaks changes <shed>`, `yaks inbox --sheds`, `yaks show <id> --sheds`, `yaks answer <id>@<shed>`), [yaks-7eea](/yaks/yaks/7e/yaks-7eea.md) (names and the -C/--shed selector; visit vs full access), and the facts from [yaks-c635](/yaks/yaks/c6/yaks-c635.md) (from inside any checkout an agent sees every shed, including a worker that has not committed yet; a clone on a shared machine cannot see the human's checkout).

Questions to settle with Joel:
1. Which skill steps should now call `yaks sheds` (spawn, while a worker runs, a worker that is overdue, landing), and where `yaks discover` belongs (diagnosis only)?
2. How does a shed get a human-readable name? The thread title is in DELTA_THREAD_TITLE only inside that thread; a worker's YAKS_ACTOR name shows in `who:` only after its first note.
3. The selector: -C <path> and/or --shed <name|dir|actor>; which commands take it first?
4. A worker on a shared machine cannot see the human's checkout: does any skill step assume it can?

Output: a short design note on this yak and one yak per agreed change.

#### 2026-10-09T20:23:49Z

*delta:Delta :Yaks (cont'd)*

moved: hairy -> shaving

#### 2026-10-09T20:23:49Z

*delta:Delta :Yaks (cont'd)*

Design note (coordinator, 2026-10-09). Build order, each piece read-only unless marked:

0. DONE in the prep commit: `sheds::resolve(sheds, query)` resolves a shed by exact path, Delta dir id, branch (`main` = the primary), an actor in `who`, then a unique case-insensitive substring; ambiguity and no-match errors list the candidates. `Shed` gains `dir` (Delta dir id), `primary`, and `name()` (main, else the first `who`, else dir, else branch, else the dir name); `yaks sheds` prints and emits `name`, `dir` and `primary`.
1. Global `yaks -C <path>`: identical to cd-ing there first (full access, like `git -C`). Worker yak.
2. `yaks inbox --sheds`: open asks across sheds with each shed's name and the question text, read from each shed's working tree. Worker yak.
3. `yaks changes <shed>`: per yak, what that shed created, moved and noted since it forked (from `FarmDelta` plus the note entries), with actors. Worker yak.
4. Next wave: `yaks show <id> --sheds`; `yaks answer <id>@<shed>` (the one cross-shed write, under that shed's farm lock); `--shed` on read commands; then a skills pass that wires `sheds`/`changes`/`inbox --sheds` into yaks-coordinating(-delta) and yaks-working, followed by a cold read.

Questions for Joel are two asks on this yak (names; what --shed may do).

#### 2026-10-09T20:23:49Z

*delta:Delta :Yaks (cont'd)*

asked: needs human

Q1 NAMES. A thread's title exists only inside that thread (DELTA_THREAD_TITLE). To show it from other sheds, yaks has to record it. My lean: any yaks command run inside a Delta clone writes `yaks.shed.title` (and the thread id) into that clone's OWN git config (never committed, rebuildable), and `yaks sheds` reads it through the pin chain; the name falls back to who:/dir/branch as now. The cost: an ordinary command then writes to that clone's git config. Alternative: no recording; names stay who:/dir. Q2 WHAT --shed MAY DO. My lean: `--shed <name>` is a VISIT: read commands, plus answer/ask, with a one-line banner naming the shed; `-C <path>` stays the deliberate full-access route. Alternative: --shed is just -C by name (full access). Please answer each Q (yes, no, or another option).

#### 2026-10-09T20:26:07Z

*delta:Delta :Yaks (cont'd)*

Spawned (base 192af4b, all claude-sonnet-5-5): cflag-1 83ecd85713f64fc7 -> [yaks-4e39](/yaks/yaks/4e/yaks-4e39.md); inbox-1 69ae675719914f1d -> [yaks-2917](/yaks/yaks/29/yaks-2917.md); chg-1 92c1a81063e44ac0 -> [yaks-e39c](/yaks/yaks/e3/yaks-e39c.md).

#### 2026-10-09T20:44:15Z

*delta:Delta :Yaks (cont'd)*

Landed wave 1: [yaks-4e39](/yaks/yaks/4e/yaks-4e39.md) (-C, d763638), [yaks-2917](/yaks/yaks/29/yaks-2917.md) (inbox --sheds, 6fb56a2), [yaks-e39c](/yaks/yaks/e3/yaks-e39c.md) (changes, f0e6f0b). Review fixes in the next commit: inbox --sheds repeated every ask whose shed forked before our later note (seen live: 3 copies), and 'main' was ambiguous because Delta clones are on branch main. Gate after all three plus fixes: 12 suites ok, 493 unit tests.

#### 2026-10-09T20:45:52Z

*delta:Delta :Yaks (cont'd)*

Spawned wave 2 (base 1081d2f, all claude-sonnet-5-5): show-1 54c574c39d07404d -> [yaks-e7ed](/yaks/yaks/e7/yaks-e7ed.md); ans-1 d3af06f49c29425b -> [yaks-f347](/yaks/yaks/f3/yaks-f347.md); dedupe-1 b5ec518ad52349f7 -> [yaks-5138](/yaks/yaks/51/yaks-5138.md).

#### 2026-10-09T20:57:21Z

*delta:Delta :Yaks (cont'd)*

Landed wave 2: [yaks-5138](/yaks/yaks/51/yaks-5138.md) (93e1a7e; sheds JSON byte-identical before/after on the real Mac), [yaks-f347](/yaks/yaks/f3/yaks-f347.md) (903bab1), [yaks-e7ed](/yaks/yaks/e7/yaks-e7ed.md) (110c413). Delta applied both workers' results at once; landed each by SHA after setting the untracked leftovers aside (all four byte-identical to the landed files). Real-machine check: an ask made in the finished probe clone (dv4fmmmdm74z) showed in show --sheds and inbox --sheds from ~/src/yaks with its text; answer yaks-a398@probe wrote only into the probe clone, left it uncommitted (git status ' M'), our copy untouched; probe restored with git checkout afterwards. Gate: 14 suites ok, 494 unit. dedupe-1 recommends YES on counting a created yak's notes in sheds: left for Joel/next pass.

#### 2026-10-09T22:11:30Z

*Joel Webber*

Yes to thread titles -- could use a good way to shorten/slug them closer to normal git worktree names.

#### 2026-10-09T22:13:17Z

*Joel Webber*

asked: needs human

On --shed, just make it full access; we can tighten it later if it proves problematic.

#### 2026-10-09T22:29:19Z

*delta-lead*

picked up

Joel's answers (2026-10-09): Q1 yes, record thread titles, slugged close to normal git worktree names; Q2 --shed is full access (tighten later if needed); counting a created yak's notes in sheds: yes. Filed as three yaks below, run as wave 3 with a narrated CLI walkthrough.

#### 2026-10-09T22:51:35Z

*delta:Delta :Yaks (cont'd)*

Wave 3: notes-1 4096595049444717 -> [yaks-85d9](/yaks/yaks/85/yaks-85d9.md) (landed 8ee705f, fast-forward); title-1 f7dcad579ea84c7b -> [yaks-886a](/yaks/yaks/88/yaks-886a.md) (landed 49c2d5d by cherry-pick, docs/cli.md row conflict resolved by hand keeping both). Next: shed-1 -> [yaks-440d](/yaks/yaks/44/yaks-440d.md).

[walkthrough-wave3](yaks-a3d2/walkthrough-wave3.md)

#### 2026-10-09T23:01:29Z

*delta:Delta :Yaks (cont'd)*

Done. The design pass produced and landed, every child shorn:
- wave 1: [yaks-4e39](/yaks/yaks/4e/yaks-4e39.md) `-C`, [yaks-2917](/yaks/yaks/29/yaks-2917.md) `inbox --sheds`, [yaks-e39c](/yaks/yaks/e3/yaks-e39c.md) `changes <shed>` (plus coordinator review fixes c24609c);
- wave 2: [yaks-e7ed](/yaks/yaks/e7/yaks-e7ed.md) `show --sheds`, [yaks-f347](/yaks/yaks/f3/yaks-f347.md) `answer <id>@<shed>`, [yaks-5138](/yaks/yaks/51/yaks-5138.md) one rule for compare_farms/yak_changes;
- skills: [yaks-f6ff](/yaks/yaks/f6/yaks-f6ff.md) (two Sonnet cold reads, all gaps fixed);
- wave 3 (Joel's answers): [yaks-886a](/yaks/yaks/88/yaks-886a.md) thread-title shed names, [yaks-85d9](/yaks/yaks/85/yaks-85d9.md) created-yak notes counted, [yaks-440d](/yaks/yaks/44/yaks-440d.md) `--shed` (full access).

Nine Sonnet workers in all, every landing clean or a one-row docs conflict; two real-machine bugs found in review. AGENTS.md now has "Delegating to cheaper models". The wave-3 walkthrough (25 real steps) is attached above.

Open for later (not this yak): the TUI view of sheds ([yaks-38dc](/yaks/yaks/38/yaks-38dc.md) / [yaks-7204](/yaks/yaks/72/yaks-7204.md)), and whether `--shed` should be tightened (Joel: only if it proves problematic).

#### 2026-10-09T23:01:30Z

*delta:Delta :Yaks (cont'd)*

moved: shaving -> shorn