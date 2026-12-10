---
id: yaks-59fe
title: 'Research: knowledge-management patterns for an agent-maintained farm, and how to know they work'
status: shorn
type: task
priority: 2
created: '2026-12-10T21:05:36Z'
parent: yaks-5f7e
tags:
- research
- doks
---

Joel (2026-12-10): "wrestle this problem to the ground and get to a high degree of confidence in the patterns". Gate for the consolidation, always-loaded-set and measurement designs below: they should rest on evidence, not on one article.

## Read first, in the farm

- [agent memory and dreaming](/doks/research/agent-memory-dreaming.md) (Anthropic): the stack, dreaming, wiki plus search beating either alone, the small injected layer, the map as large as the empire.
- [Notion's context systems](/doks/research/notion-new-shape-for-work.md): ontology, validation, context rot as "Enemy No. 1", skills as proto-factories, evals.
- [No AI Slop](/doks/research/no-ai-slop-manifesto.md): the reader's cost, compounding (slop in a knowledge base is what the next agent copies), subtraction, twice means a mechanism.
- [Graphicle](/doks/research/graphicle.md): symbol-level drift, a model-written wiki (accurate where checked, inherits drift from comments, poorly cut areas).
- [session reflection](/doks/design/session-reflection.md), [the knowledge store](/doks/design/knowledge-store.md), and what Hearth did before yaks (yaks-1c89's origin).

## Read outside, and save as sources

Not yet read: the two cookbooks the Anthropic article ends with (dreaming, knowledge wikis); the Letta and Berkeley sleep-time compute paper it cites; Claude Code's auto memory and `CLAUDE.md` guidance (the 200 line, 25 KB index); other practice on memory consolidation, deduplication and note-taking systems (for example Zettelkasten and evergreen notes on "one home per idea", and Diataxis on separating kinds of document). Say who produced each source and discount vendor benchmarks.

## Questions it must answer

1. **Consolidation and overlap.** Does a maintained map lead to less duplication over time, as Joel expects, and what mechanism makes it so (a canonical home per concept, merge on detection, links not copies)? What guards against the Anthropic wiki that grew larger than its sources?
2. **The always-loaded set.** What belongs there, how big, and what demotes things out of it? Evidence on instruction length and adherence.
3. **Dreaming cadence and aim.** What should a tick do every time, and what only occasionally? How to aim passes at what is likely to change.
4. **Verification.** How an agent should check a note against ground truth (code, transcript, yak notes), and what a verify pass may rewrite.
5. **Measuring payoff.** What the literature and practice use: retrieval success, tokens per task, rework and recurrence, staleness found, reader time. Which of those the farm can derive from its own history without new state.

## Output

A research dok under `doks/research/` (extend the agent-memory one only where it fits; otherwise a new `topic` that links it), sources saved, a short list of patterns each marked adopted, rejected or open with the evidence, and a recommendation per question that the three "after research" yaks can build on. Open questions stay as checkboxes.

#### 2026-12-10T21:16:49Z

*delta:Research knowledge-management patterns f · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAK6V8ZIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-10T21:17:05Z

*km-research*

Started (km-research). Read the farm's inputs: agent-memory-dreaming, Notion, No AI Slop, Graphicle, session-reflection, knowledge-store, lessons, the epic and the three upkeep rounds (yaks-dad8, yaks-20ff, yaks-0686). Next: the Anthropic article's links (two cookbooks), sleep-time compute, Claude Code memory docs, then Zettelkasten / evergreen / Diataxis and KB health measures.

Note: `yaks whoami --set` is refused here (sandbox blocks writing the clone's git config), so I use `YAKS_ACTOR=km-research` on every command.

#### 2026-12-10T21:19:37Z

*km-research*

Milestone 1: Anthropic side read and saved (4 sources): Claude Code memory docs, the dreaming cookbook (prompts included), the knowledge-wiki quickstart (analyzer/organizer prompts, README, notebook with recorded outputs), and the sleep-time compute paper (Letta/Berkeley).

Facts worth keeping from them (all vendor's own runs):

- The organizer pass merges duplicates "preserving every fact line", marks `CONFLICT:` rather than guessing, and runs alone, once, after the analyzers; analyzers only add and link during a run.
- Their recorded wiki build still ended with 6 names claimed by more than one file and 30 dangling links out of 212 files; about 5% of lines written to the busiest shared page were lost.
- Claude Code warns at startup when a file passes 200 lines and offers an audit that cuts what can be derived from the code and keeps pitfalls and rationale.

Next: practice outside the vendor (evergreen notes, Zettelkasten, Diataxis, KCS metrics, ACE, AGENTS.md evaluation, self-correction limits).

#### 2026-12-10T21:29:48Z

*km-research*

Milestone 2: outside reading done, 22 sources saved in total (list is in the dok's `sources:` when it lands). Added since milestone 1: ETH Zurich evaluation of AGENTS.md files, ACE (context collapse, delta updates), IFScale and a 2026 replication, Context Rot, Huang et al. on self-correction, Mem0, Generative Agents (reflection trigger), Karpathy's LLM Wiki gist, Matuschak (concept-oriented, atomic), Diataxis map, KCS (reuse is review, content health, metrics matrix), DORA documentation quality, Wikipedia on merging, Tan et al. on outdated doc references.

Also measured on this farm and checkout (so the recommendations rest on numbers, not only on papers): always-loaded file sizes over git history, doks without incoming links, dok-to-source word ratios, `yaks check` replayed at past revisions, and a crude rework count. Writing the dok next.

#### 2026-12-10T21:35:39Z

*km-research*

Findings are in [knowledge-management patterns and measures](/doks/research/knowledge-management-patterns-and-measures.md) (about 7,200 words; `type: topic`, `stale_after: P6M`). 22 new sources saved and cited, plus the earlier Anthropic article: the two cookbooks, the sleep-time paper, Claude Code memory docs, ETH's AGENTS.md study, ACE, IFScale and a replication, Context Rot, self-correction, Mem0, Generative Agents, Karpathy's gist, evergreen notes (two), Diataxis, KCS (three pages), DORA, Wikipedia on merging, Tan et al. on outdated doc references. Each is labelled vendor, independent, practice or opinion.

**The five answers**

1. **Consolidation:** one home per claim (and kind of use) is the settled practice and redundancy has a measured cost, but nobody measured overlap before and after a pass; it holds if the home is findable, merges keep every fact and leave a pointer, one writer per commit, and a net-words ratchet. Findings to build in `check`: orphan (not counting yak links), overlap candidates, size ratio, dangling mention.
2. **Always-loaded set:** three tiers, budgets from cost and derivability (not an adherence curve), advice finding not a test; `AGENTS.md` went 9.6 to 20.5 KB and the `yaks` skill 12.8 to 44.5 KB in seven weeks.
3. **Cadence:** every tick a model-free check of everything plus bounded model passes on what is likely to have changed; reflection by signal; a manual tick raises the bounds.
4. **Verification:** against ground truth, never a re-read; localized edits, one commit per dok, dated corrections for research and decision doks, a shrink guard.
5. **Measuring:** outcomes from git (always-loaded bytes, flag age, net words, homes per concept, recurrence, rework proxy), no goals on activity; tokens per task and retrieval success are not derivable from the farm.

**Owner's claim:** supported as a rule, unproven as an outcome, with five conditions and six guards against a wiki larger than its sources (see the dok's "Testing the owner's claim").

**Asks awaiting Joel** (they edit `AGENTS.md` or skills): [yaks-113d](/yaks/yaks/11/yaks-113d.md) always-loaded budget and split, [yaks-5cda](/yaks/yaks/5c/yaks-5cda.md) home of a product fact against the "update every surface" rule, [yaks-741f](/yaks/yaks/74/yaks-741f.md) signal-triggered reflection and per-tick bounds. They are children of [yaks-5f7e](/yaks/yaks/5f/yaks-5f7e.md), which therefore stays open until they are answered.

Nothing was edited in `AGENTS.md`, skills or code. No other dok was changed except a note on [agent memory and dreaming](/doks/research/agent-memory-dreaming.md) pointing here. `yaks check` and `yaks doctor` show only findings that predate this work.

#### 2026-12-10T21:36:05Z

*km-research · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAK6V8ZIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-10T21:36:05Z

*km-research · kind: change · section: none*

No user-facing change.
