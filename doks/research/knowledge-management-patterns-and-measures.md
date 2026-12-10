---
type: topic
title: Knowledge-management patterns for an agent-maintained farm, and how to know they work
created: '2026-12-10T21:34:17Z'
tags:
- research
- doks
- agent
description: What the evidence says about consolidation and one home per concept, the always-loaded set, dreaming cadence, verification and measuring a knowledge loop, with each pattern marked adopted, rejected or open; read before building yaks-a5f7, yaks-7b92, yaks-89d1 or yaks-83e6.
stale_after: P6M
sources:
- sources/2026/11/2026-11-08-f2310691-anthropic-the-components-of-agent-memory-lance.md
- sources/2026/12/2026-12-10-071a5596-lin-snell-et-al-letta-and-uc-berkeley-sleep-time.md
- sources/2026/12/2026-12-10-11682677-dora-google-cloud-capabilities-documentation.md
- sources/2026/12/2026-12-10-1e3d01a9-kcs-v6-practices-guide-consortium-for-service.md
- sources/2026/12/2026-12-10-21e57c15-zhang-et-al-stanford-sambanova-uc-berkeley.md
- sources/2026/12/2026-12-10-23624a90-tan-wagner-treude-wait-wasnt-that-code-here.md
- sources/2026/12/2026-12-10-24ca44c5-kcs-v6-practices-guide-consortium-for-service.md
- sources/2026/12/2026-12-10-3488e4d4-kcs-v6-practices-guide-consortium-for-service.md
- sources/2026/12/2026-12-10-3e5bc6b0-chhikara-et-al-mem0-mem0-building-production.md
- sources/2026/12/2026-12-10-5ac52aa7-daniele-procida-ditaxis-the-map-documentation.md
- sources/2026/12/2026-12-10-636aade0-wikipedia-merging-information-page-on-merge-and.md
- sources/2026/12/2026-12-10-71cb5608-anthropic-cookbook-dreaming-with-a-dynamic.md
- sources/2026/12/2026-12-10-77c1035c-claude-code-docs-memory-claudemd-files-and-auto.md
- sources/2026/12/2026-12-10-7b94566d-hong-troynikov-huber-chroma-context-rot-how.md
- sources/2026/12/2026-12-10-7fde7918-gloaguen-et-al-eth-zurich-logicstar-evaluating.md
- sources/2026/12/2026-12-10-9382fcb4-jaroslawicz-et-al-distyl-ai-how-many.md
- sources/2026/12/2026-12-10-a83d1916-huang-et-al-google-deepmind-uiuc-large-language.md
- sources/2026/12/2026-12-10-b95a84ff-arize-ai-ifscale-replication-instruction.md
- sources/2026/12/2026-12-10-bc236c37-andy-matuschak-evergreen-notes-should-be-concept.md
- sources/2026/12/2026-12-10-da8a4fd0-anthropic-claude-quickstarts-knowledge-wiki.md
- sources/2026/12/2026-12-10-dc3efe98-andrej-karpathy-llm-wiki-github-gist-idea-file.md
- sources/2026/12/2026-12-10-ec8e7b5a-park-et-al-stanford-google-generative-agents.md
- sources/2026/12/2026-12-10-f2628c6b-andy-matuschak-evergreen-notes-should-be-atomic.md
---

# Knowledge-management patterns for an agent-maintained farm, and how to know they work

Read 2026-12-10 for [yaks-59fe](/yaks/yaks/59/yaks-59fe.md), the research gate of [yaks-5f7e](/yaks/yaks/5f/yaks-5f7e.md). Joel asked to "wrestle this problem to the ground" so that the consolidation, always-loaded-set and measurement designs rest on evidence and not on one article. This dok extends [agent memory and dreaming](/doks/research/agent-memory-dreaming.md) (one vendor article) with the two cookbooks that article ends with, the sleep-time compute paper, Claude Code's memory documentation, independent studies of instruction files and self-correction, and practice from note-taking, documentation and support knowledge bases. It also measures this farm, so each recommendation says what the farm looks like today.

## In one paragraph

The evidence backs the owner's design in outline and tightens it in five places. **Overlap:** "one main home per concept" is the settled practice everywhere it has been used (Wikipedia merges, KCS "unique" checks, evergreen notes), and redundancy has a measured cost (ETH Zurich: instruction text that restates existing docs added about 20% cost for no gain), but nobody measured overlap before and after a consolidation pass, and the one vendor wiki that was checked still had six names claimed by two files; consolidation reduces overlap only if the home is findable, merges keep every fact, and a ratchet stops the pass from adding net text. **Always-loaded set:** budget it, but argue from cost and from "not derivable elsewhere", not from an adherence curve (the vendor says longer files lower adherence; the independent study found no length effect on success, only on cost); this farm's `yaks` skill went from 12.8 KB to 44.5 KB in seven weeks with no budget. **Cadence:** every tick runs the cheap model-free check over everything and a bounded, aimed model pass over what is likely to have changed; reflection is better triggered by accumulated signal than by the clock. **Verification:** check against ground truth (code, yak notes, sources), never by re-reading the note, because models do not reliably self-correct without outside feedback; rewriting is fine when it is localized, one commit per dok, and guarded against collapse. **Measuring:** count outcomes (recurrence, flag age, always-loaded bytes, net words, rework), derive them from git, and never put goals on activity counts.

## Who said what

Every claim below says what kind of source it comes from. Sources saved for this research are cited in `sources:`; the three Anthropic pages and the sleep-time paper are the primary sources for the dreaming idea.

| Short name | What it is | Who produced it, and how far to trust it |
|---|---|---|
| [Anthropic article](/sources/2026/11/2026-11-08-f2310691-anthropic-the-components-of-agent-memory-lance.md) | "The components of agent memory", 2026-11-06 | Anthropic's own evaluations; one run per Pokémon case, 25 questions for the wiki |
| [Dreaming cookbook](/sources/2026/12/2026-12-10-71cb5608-anthropic-cookbook-dreaming-with-a-dynamic.md) | A working nightly dream with prompts | Anthropic; example, not an evaluation |
| [Wiki quickstart](/sources/2026/12/2026-12-10-da8a4fd0-anthropic-claude-quickstarts-knowledge-wiki.md) | Knowledge-wiki build with analyzer and organizer prompts and a recorded run | Anthropic; one recorded run and a benchmark it ran itself |
| [CC memory docs](/sources/2026/12/2026-12-10-77c1035c-claude-code-docs-memory-claudemd-files-and-auto.md) | CLAUDE.md, AGENTS.md and auto memory (200 lines or 25 KB) | Anthropic documentation; guidance, no data |
| [Sleep-time paper](/sources/2026/12/2026-12-10-071a5596-lin-snell-et-al-letta-and-uc-berkeley-sleep-time.md) | Letta and UC Berkeley, arXiv 2504.13171 | Academic plus a vendor (Letta); synthetic reasoning tasks and one SWE case |
| [ETH study](/sources/2026/12/2026-12-10-7fde7918-gloaguen-et-al-eth-zurich-logicstar-evaluating.md) | "Evaluating AGENTS.md", arXiv 2602.11988 | ETH Zurich and LogicStar; measured, Python repositories only, four agents |
| [IFScale](/sources/2026/12/2026-12-10-9382fcb4-jaroslawicz-et-al-distyl-ai-how-many.md), [Arize replication](/sources/2026/12/2026-12-10-b95a84ff-arize-ai-ifscale-replication-instruction.md) | Instruction-following at 10 to 500 (and 5,000) keyword instructions | A vendor paper (Distyl AI) and a vendor replication (Arize); keyword task, not project rules |
| [Context Rot](/sources/2026/12/2026-12-10-7b94566d-hong-troynikov-huber-chroma-context-rot-how.md) | Chroma research blog on input length | A vector-database vendor's blog; intro read only |
| [ACE](/sources/2026/12/2026-12-10-21e57c15-zhang-et-al-stanford-sambanova-uc-berkeley.md) | Agentic Context Engineering, ICLR 2026 | Stanford, SambaNova, Berkeley; their own method on AppWorld and finance tasks |
| [Self-correction paper](/sources/2026/12/2026-12-10-a83d1916-huang-et-al-google-deepmind-uiuc-large-language.md) | "LLMs cannot self-correct reasoning yet" | Google DeepMind and UIUC; reasoning tasks, 2023 models |
| [Mem0 paper](/sources/2026/12/2026-12-10-3e5bc6b0-chhikara-et-al-mem0-mem0-building-production.md) | Write-time ADD/UPDATE/DELETE/NOOP memory | The vendor's own benchmark (LoCoMo) |
| [Generative Agents](/sources/2026/12/2026-12-10-ec8e7b5a-park-et-al-stanford-google-generative-agents.md) | Reflection triggered by accumulated importance | Stanford and Google; a simulation, not a knowledge base |
| [Tan et al.](/sources/2026/12/2026-12-10-23624a90-tan-wagner-treude-wait-wasnt-that-code-here.md) | Detecting outdated code references in documentation | Academic tool paper; counts from their earlier study |
| KCS: [Reuse is Review](/sources/2026/12/2026-12-10-24ca44c5-kcs-v6-practices-guide-consortium-for-service.md), [Content Health](/sources/2026/12/2026-12-10-1e3d01a9-kcs-v6-practices-guide-consortium-for-service.md), [Metrics Matrix](/sources/2026/12/2026-12-10-3488e4d4-kcs-v6-practices-guide-consortium-for-service.md) | Knowledge-Centered Service v6 | A practitioner consortium (Consortium for Service Innovation); long practice in support organizations, advocacy, few controlled results |
| [DORA](/sources/2026/12/2026-12-10-11682677-dora-google-cloud-capabilities-documentation.md) | Documentation quality capability | Google Cloud's research programme; survey-based, observational |
| [Matuschak: concept-oriented](/sources/2026/12/2026-12-10-bc236c37-andy-matuschak-evergreen-notes-should-be-concept.md), [atomic](/sources/2026/12/2026-12-10-f2628c6b-andy-matuschak-evergreen-notes-should-be-atomic.md) | Evergreen notes (a Zettelkasten variant) | One practitioner's working notes; opinion |
| [Diataxis map](/sources/2026/12/2026-12-10-5ac52aa7-daniele-procida-ditaxis-the-map-documentation.md) | Four kinds of documentation | A framework by Daniele Procida; widely used, no controlled evidence found |
| [Karpathy gist](/sources/2026/12/2026-12-10-dc3efe98-andrej-karpathy-llm-wiki-github-gist-idea-file.md) | "LLM Wiki": ingest, query, lint | An idea file; opinion, no evaluation |
| [Wikipedia: Merging](/sources/2026/12/2026-12-10-636aade0-wikipedia-merging-information-page-on-merge-and.md) | How and when to merge articles | A community information page; norms, not a policy |

## How to read the marks

- **adopted**: recommended for the designs in [yaks-a5f7](/yaks/yaks/a5/yaks-a5f7.md), [yaks-7b92](/yaks/yaks/7b/yaks-7b92.md), [yaks-89d1](/yaks/yaks/89/yaks-89d1.md), [yaks-83e6](/yaks/yaks/83/yaks-83e6.md) and the tick yaks.
- **rejected**: recommended against, with the reason.
- **open**: the evidence does not settle it; a named test in the farm would.
- The *Evidence* column holds what was measured or observed, and by whom. The *Opinion and caveats* column holds judgement, vendor claims and limits. A vendor's evaluation of its own product is evidence of its claim, not of the truth.

## What the farm looks like today (2026-12-10)

Measured with throwaway scripts over this farm and the code checkout (branch `skills-tick-session`, which contains `main` at 43e5471); the derivation is in the last column so the numbers can be redone.

| What | Value | How derived |
|---|---|---|
| `AGENTS.md` | 181 lines, 9.6 KB (10-21); 228, 13.0 KB (11-10); 332, 20.5 KB (12-09) | `git show <rev>:AGENTS.md`, last commit before each date |
| `yaks` skill | 12.8 KB (10-21); 25.8 (11-01); 32.4 (11-10); 42.7 (12-01); 44.5 KB (12-10) | same, `.agents/skills/yaks/SKILL.md` |
| Skill catalog | 10 descriptions, 3.0 KB | `description:` of each `SKILL.md` |
| `lessons.md` | 27 lines in round 1, 51 in round 2 (budget about 50); one lesson removed as absorbed | `wc`; [yaks-20ff](/yaks/yaks/20/yaks-20ff.md) |
| Doks | 28 outside `releases/` (47,191 words), 45 release doks (13,320 words); 22 of 28 have a `description:` | file scan |
| Findings | `yaks check` held the same 7 findings (1 broken link, 6 missing descriptions) on 12-05 and 12-09; the six doks had lacked a description for 9 to 30 days | `check --json` replayed on a clone; `git log -S` |
| Incoming links | 27 of 28 doks are linked from a yak (the skills require it); 16 from another dok; 12 from no dok. `research/tui-style-eval.md` has no incoming link in the farm, but the code repo's `AGENTS.md` links it | path string searched across farm files |
| Verbatim overlap | 3 pairs among 28 doks and 11 always-loaded files share 15 or more 8-word runs (the most: 31, `yaks-upkeep` and the reflection design) | 8-word shingles |
| Shared citations | no two doks cite the same source | frontmatter `sources:` |
| Dok words per cited-source word | 11 research doks, 0.03 to 2.18; four above 1.0 (`changelogs` 1.06, `haks` 1.19, `no-ai-slop` 1.95, `spec-driven` 2.18) | word counts of dok and cited sources |
| One claim in many files | the cadence "weekly" appears in 8 files (5 doks, 3 in the code repo); "about 50 lines" in 4; "no model inside yaks" in 4 doks | `grep -l` |
| Rework proxy | 79 of 166 bug yaks name an earlier, already shorn yak that is not their parent; 99 of 781 shorn yaks (12.7%) are named by a later bug; non-recurring yaks moved shorn to hairy: 0 | scan of yak files; crude |
| Replaying `yaks check` | works back to 12-03 (schema 12); earlier revisions refuse with "is on schema 11" | `check` on a local clone checked out at past commits, about 8 s each |

Two things the numbers say. The farm's overlap is paraphrase, not copy (few verbatim runs, but one cadence stated in eight files), so a model-free detector can propose candidates and cannot decide. And the always-loaded files grew two to three and a half times in seven weeks with nothing pushing back, while the one file with a budget stayed inside it.

## Patterns

### 1. Consolidation and overlap

| Pattern | Mark | Evidence | Opinion and caveats |
|---|---|---|---|
| One authoritative home per claim; every other place links | **adopted**, refined to "per claim and kind of use" | KCS's content standard asks "Is the article Unique?" and calls a duplicate a more serious error than a wordy article (practice). ETH study: context files that restate existing docs raised cost about 20% for no gain, and helped only once the docs were removed (measured). Farm: eight files state the "weekly" cadence the tick decision changes | Matuschak: factor notes by concept, or you get "a scattered set of notes on the concept, perhaps referring to it by different names" (opinion, no data). Diataxis: one page does one job, so a concept can have a reference home and an explanation home |
| Merge, leave a pointer where the text was, repoint every link | **adopted** | Wikipedia: a merge copies content to the destination and replaces the source with a redirect; for a duplicate, the newer goes into the older (norm over many years). KCS: the earlier article is the original. Anthropic's organizer prompt leaves `MOVED TO [[slug]]` and repoints links (vendor prompt). Farm: `yaks mv` rewrites links | Wikipedia also lists when not to merge: the result would be too long, or the topics could stand as cross-linked articles |
| Find the home before writing: search, then link, extend or create | **adopted** | KCS: "linking, improving or, if it doesn't exist, creating" (practice). Claude Code's auto memory skips what CLAUDE.md already says (vendor docs). The Anthropic analyzer prompt globs for similar names before creating a file | The farm's `yaks-research` skill already says extend before starting a second dok; the missing part is a findable home (see orphans) |
| A merge keeps every fact; disagreement is marked, not guessed | **adopted** | Organizer prompt: merge "preserving every fact line", mark `CONFLICT: A says...; B says...`, never overrule a recorded decision with an agent's inference (vendor prompt). ACE: asking a model to rewrite a whole accumulated context shrank it from 18,282 tokens to 122 in one step and accuracy fell from 66.7 to 57.1 (measured, one benchmark case, prompt playbooks not wikis) | "Less overlap" is trivially reached by deleting; the fact-preserving rule is what makes it a consolidation |
| Whole-dok regeneration as the consolidation step | **rejected** as the default | ACE merges small "delta" edits with non-model logic; the authors report 82% lower adaptation latency than GEPA and 84% lower token cost than Dynamic Cheatsheet, the method that collapsed (their own method and comparisons) | Joel allows rewriting prose because every write is a commit; that is the safety net, not the method. Edit passages (`--if-hash --old --new`), not whole bodies |
| One writer per load-bearing page; quote what must survive | **adopted** | Anthropic: agents sharing one contract table kept 41 of 57 facts; one page per contract, one agent each, terms quoted, kept 57 of 57 (vendor, one task). The quickstart itself admits about 5% of lines filed to the busiest shared page lose content | The farm has `--if-hash`, field-wise merge and a commit per write; the practice to add is one dok per commit in a pass |
| Detect overlap by shared words | **rejected** as a detector | Farm: only 3 pairs share 15 or more 8-word runs, while one claim sits in eight files | Fine for exact copies, blind to paraphrase |
| Propose overlap candidates from shared linked yaks, shared tags, shared citations and title words; a person or agent judges | **open** | Farm: top pairs by shared yaks are `farm-layout-and-links`, `note-format`, `files-directories-archives`, and `design/changelog` with `research/changelogs`; no pair shares a cited source. Anthropic's ACE de-duplicates by embeddings and Mem0 compares each new fact with its ten most similar memories (their methods) | Embeddings would need a model; the farm's rule is no model inside yaks, and its index is lexical. Precision is unknown until a round records its verdicts |
| Orphan = no incoming link from another dok, a skill, `AGENTS.md` or `docs/`; links from yaks and session notes do not count | **adopted** | Farm: 27 of 28 doks have a yak link because the skills require one, so "any link" would never fire; 12 of 28 have no dok link; `tui-style-eval` would be a false positive if the code repo were not read. Anthropic: a second pass repointed nine dangling links to an existing page and added an index (vendor, one task) | Karpathy's lint list names orphans, contradictions, stale claims, missing cross-references (opinion). `check` already reads the code checkout for `code:` paths and can read it for this |
| Size guard: dok words against the words of what it cites | **adopted** as advice, never a refusal | Anthropic: on one task "the wiki grew to be larger than the raw files" (vendor, no cause given). Farm: 4 of 11 research doks exceed 1.0 | Two of the four are legitimate (`no-ai-slop` contains measurements of the farm; `spec-driven` cites a short summary). A prompt to look, not a verdict |
| A model-written derived layer over doks and yaks | **rejected** for the farm | Joel, 2026-12-01 ([Graphicle](/doks/research/graphicle.md)). Anthropic: wiki plus search beat either alone (61% against 53% and 48%) and the gain was on multi-document questions (87% against 73%); the quickstart's recorded build was 212 files, 12 over 20 KB, 30 dangling links, 6 names claimed twice (vendor) | What stays: Karpathy-style lint operations as `yaks check` findings, run on doks the user's own agent writes |
| Separate kinds of document; never merge across kinds without a reason | **adopted** | Diataxis: tutorials, how-to guides, reference, explanation answer different questions and mixing them makes each worse (framework, no controlled evidence). Farm folders already follow kinds (`design`, `research`, `howto`) | A design dok and a research dok may both discuss a topic and still be right to stay apart |

### 2. The always-loaded set

| Pattern | Mark | Evidence | Opinion and caveats |
|---|---|---|---|
| A small index that points down, with a cap the tool enforces and reminds at | **adopted** | Claude Code loads the first 200 lines or 25 KB of `MEMORY.md`; near the limit it reminds the model to "keep one line per entry, move detail into topic files, and merge or drop stale entries", over it returns an error; startup warns for a CLAUDE.md past 200 lines (vendor docs). Farm: `lessons.md` has a budget and stayed at 51 lines across two rounds while its lessons grew, one leaving as absorbed | The 200 lines and 25 KB are Anthropic's choice for its own index; our numbers are a policy, not a finding |
| Justify the budget by adherence loss | **rejected** as the only reason | Claude Code docs and the Anthropic article say longer files reduce adherence (vendor assertion; no data in the pages). ETH study: file length showed no clear relation to success or cost; the agents followed the instructions and cost rose 20 to 23% (measured). IFScale: best 2025 model 68% at 500 keyword instructions; the Arize replication: one 2026 model at 99% or better up to 5,000, another decaying from 750 (vendor replication, keyword task). Context Rot: accuracy falls with input length even on simple tasks (vendor blog) | Adherence depends on model and task. Argue the budget from cost, from reader time and from derivability |
| Admit only what the agent cannot derive: pitfalls, rationale, conventions that differ from defaults | **adopted** | ETH: repository overviews did not reduce the steps before the agent touched the right file; context files "should only contain specific additional instructions beyond what is already available". Claude Code skips what it can derive from the code and its `/doctor` trims directory layouts, dependency lists and architecture overviews while keeping pitfalls, rationale and conventions (vendor docs). Anthropic: Pokémon memory of 413 files against nine plus a `global.md` (vendor, one run each) | ETH is Python only. Our `AGENTS.md` layout section is the kind of content it found unhelpful, but a human wrote it for humans too |
| Move detail down and leave a link; turn must-happen rules into mechanisms | **adopted** | Anthropic: "much of dreaming's work here is keeping it that way—by moving some details down the hierarchy and leaving links behind". Claude Code: an instruction that must run at a fixed point should be a hook; `@` imports do not reduce context cost. Farm: round 2 filed [yaks-87bf](/yaks/yaks/87/yaks-87bf.md) instead of more text for a recurring conflict-marker lesson, and `cargo fmt` was `gone` after its mechanism | Splitting one big always-loaded file into several does nothing; moving text to on-demand does |
| Fixed rules about what agents may write ("record only failures") | **rejected** | Anthropic: strong models lost much of memory's benefit under such rules; telling them what memory is for was enough (vendor, CL-Bench) | The farm already puts its threshold on promotion, not on writing |
| Load rarely used instructions on demand by scope | **adopted** | Claude Code: path-scoped rules and skills load only when relevant (vendor docs). Farm: skills are on demand, but the `yaks` skill is read every session by rule, so its reference parts are effectively always loaded | A reader needs to know a thing exists to load it; keep one catalog line |

### 3. Dreaming cadence and aim

| Pattern | Mark | Evidence | Opinion and caveats |
|---|---|---|---|
| Every tick: a model-free check of everything plus bounded model passes on what is likely to change | **adopted** | Anthropic: continuously checking all memories "might not be practical"; aim dreaming at what is likely to change and tune cadence by how often a memory is read (stated as an open problem; no experiment). Sleep-time paper: the benefit grows with how predictable the future query is from the context, and amortizing over related queries cut cost per query 2.5 times; in the SWE case it helped at low test-time budgets and not at high ones (measured, small tasks). Farm: `yaks check` over 28 doks and 45 release doks took about 8 s | The paper's tasks are synthetic. For the farm, "predictable" means a dok about code that is moving |
| The window is "since the last run"; a failed run keeps its window | **adopted** | Dreaming cookbook: each night takes sessions created since the last run, a failed night keeps its window, a session still running is skipped and never revisited (vendor example; $8 and ten minutes for fifty transcripts) | The farm needs no cursor file: the last round's shear note and the commits since give the window |
| Review on every tick, not weekly | **adopted** (Joel's decision) | KCS: review is demand-driven, done by the people who use an article when they use it, and "reviewing every article that is created is a huge waste" (practice). Cookbook: nightly | The cost control is the bound on each pass, in items, not minutes |
| Trigger reflection by accumulated signal, not by the clock | **open** | Generative Agents: reflect when the summed importance of recent events passes a threshold (150), about two or three times a day (research simulation) | For the farm: a round when three or more session notes are new, or any turn was `partial` or `failed`. Needs Joel's view because reflection feeds `AGENTS.md` proposals |
| Aim by evidence of change, not only by `stale_after:` | **adopted** | Farm: `code-moved` and `code-gone` exist. Tan et al.: more than a quarter (28.9%) of the 1,000 most popular GitHub projects had at least one documentation reference to code that no longer exists, found by comparing two revisions, no model (tool paper, counts from their earlier study) | Add: yaks that link the dok and changed state since its last verification |
| Review a sample by someone other than the author | **adopted** | KCS: coaches check a random sample monthly, a few hours per reviewer, and the score is for coaching, not a target (practice) | Agents reviewing agents is not enough alone (the manifesto dok); the human sample is part of the design |
| Re-read every dok with a model each tick | **rejected** | Anthropic (cost); at 28 doks it would be affordable and would still spend tokens on doks nothing has touched | Revisit when the farm is ten times larger |

### 4. Verification

| Pattern | Mark | Evidence | Opinion and caveats |
|---|---|---|---|
| Check against ground truth, not by re-reading the note | **adopted** | Self-correction paper: without outside feedback models "struggle to self-correct" reasoning and sometimes do worse (measured, 2023 models, reasoning tasks). Anthropic: checking a wrong note against the transcript fixed it, and the run with the corrected note finished while the other looped three times (vendor, one case). The wiki analyzers verify filed claims against the source documents | The analogy from reasoning answers to notes is mine |
| A model-free finder, an agent as fixer, as two steps | **adopted** | ACE: a separate Reflector and Curator; adding the Reflector with iterative refinement lifted AppWorld from 55.1 to 56.8 average points (the authors' ablation, a small gain). Tan et al.: the finder needs no model. Farm: `check` finds, the skill fixes | The fixer is only as good as its inputs: ACE says a weak reflector yields noisy context |
| Treat "not found" as a hypothesis; write "not in this file", never "nowhere" | **adopted** | Quickstart design rule 3: "extraction, query answers, judging and even our own answer keys made false 'not disclosed' claims" (vendor) | Applies to a verify pass concluding a claim is false because grep found nothing |
| Keep superseded facts, dated, instead of deleting them; mark corrections | **adopted** for research and decision doks | Quickstart: "was X until <date>"; "superseded figures stay superseded". Cookbook: early facts are "dated and superseded, not copied". Claude Code stamps `modified` on memory writes "to show how current the fact is" (vendor) | A research dok is a record of what was read on a date; edit it only to mark a dated correction |
| A verify pass may rewrite prose (Joel's decision) | **adopted** with guards | Anthropic runs: every write a memory version kept 30 days (vendor); the farm has git without a limit and `yaks undo --by`. ACE: collapse comes from rewriting whole contexts | Guards: edit passages, not bodies; one commit per dok; a rewrite that removes more than a third of a dok's words, a `sources:` entry or a link needs a stated reason (the threshold is a lean) |
| Symbol-level checks of named paths, flags and functions | **open** | [Graphicle](/doks/research/graphicle.md): Rust paths did not resolve in this farm; the file-level `code-moved` exists. Tan et al.: flag a reference that existed at the dok's revision and not now | Depends on [yaks-2b9f](/yaks/yaks/2b/yaks-2b9f.md) and [yaks-7fbd](/yaks/yaks/7f/yaks-7fbd.md) |
| A periodic model audit of the always-loaded files | **adopted**, rarely | Claude Code's `/doctor prompt-audit` looks for instructions written for older models, references to files or commands that do not exist, and files that contradict each other, and changes nothing until asked (vendor docs); contradictory instructions "may pick one arbitrarily" | Dead path mentions can be a model-free finding every tick |
| Agent review as the only assurance | **rejected** | Manifesto dok: agent reviews are "not sufficient on their own" (opinion). Cookbook: no review by default, mitigated by a read-only mount, versions, and treating transcript text as data (vendor) | Source text is data, never instructions, in the verify pass too |

### 5. Measuring payoff

| Pattern | Mark | Evidence | Opinion and caveats |
|---|---|---|---|
| Count outcomes; put no goals on activities | **adopted** | KCS metrics matrix: activity measures are leading indicators marked "DO NOT PUT GOALS ON ACTIVITIES!", outcomes are lagging (practice, many organizations). Farm: agents grade their own sessions, 27 good, 4 partial, 0 failed in round 2 | Self-grades are context, not a measure |
| Always-loaded bytes over time | **adopted**, tested | Farm: recomputed from git history in seconds (table above) | A budget needs a series to show the trend |
| Findings by kind, flag age, cleared per round | **adopted**, tested | Farm: `check` replays back to schema 12; stale age is date arithmetic; six doks flagged 9 to 30 days; 7 findings unchanged 12-05 to 12-09 | Replay across a schema bump refuses; compute from files at a revision for older points |
| Recurrence after a promotion (`recurred` or `gone`) | **adopted** | Farm: round 2 found `cargo fmt` and the flaky gates `gone`, and the landing lesson `recurred`, which became [yaks-87bf](/yaks/yaks/87/yaks-87bf.md) (by hand) | A handful of notes per round: a signal, not a score |
| Rework: shorn yaks later contradicted | **open** | Farm proxy: 79 of 166 bugs name an earlier shorn yak; 99 of 781 shorn yaks are named by a later bug; no non-recurring regrow exists to count | A bug may cite a yak for context. Needs the review-note kind of [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) to be sharper |
| Reuse rate and reuse accuracy | **open** | KCS wants link rates above 60% and accuracy above 90% before reuse data is used to steer product work, and says accuracy matters more than rate; accuracy is measured by sampling (practice) | Farm analogue of the link rate: research yaks whose notes link an existing dok or source before a new one; accuracy needs a judged sample |
| A small golden-question set the farm should answer | **open** | Anthropic: 25 questions graded by criteria (13% to 48% over 128 sessions; 61% with search added); the quickstart advises asking each question more than once before trusting a saving (vendor, small) | New stored state, though only a table dok; the one place it may be worth it |
| Tokens and steps per task; retrieval success | **open**, not derivable here | ETH measured steps and cost per task: context files added 2.45 to 3.92 steps and 20 to 23% cost (measured) | The harness holds these, the farm does not |
| A reader survey | **open** | DORA: eight survey items on clarity, findability and reliability; documentation quality amplified every technical capability's effect on organizational performance (observational) | The readers here are agents and Joel; three questions to Joel every few rounds is the affordable form |

## Testing the owner's claim

> Done properly, consolidation should leave less overlap, not more, because each concept gets one main home.

**Verdict: supported as a rule, unproven as an outcome, and true only under five conditions.** Nobody in what I read measured overlap before and after a consolidation pass. Anthropic reports question accuracy; its wiki build included a merge-duplicates organizer and still finished with six names claimed by more than one of 212 files and 30 dangling links. What supports the claim is convergence plus one measured cost:

- Wikipedia, KCS and evergreen notes arrived at the same rule independently: merge duplicates and overlaps into one place and leave a redirect; check uniqueness before accepting an article; factor by concept so new thoughts accumulate on the old note.
- Redundancy is not free: in the ETH study, instruction files that restate what the repository already says cost about 20% more per task and gained nothing, and gained only where the documentation they restated was removed.
- The farm has the premise: the weekly cadence that the tick decision retires is written in eight files.

**What makes it true.** The home rule enforced at write time, not the consolidation pass alone. Overlap falls when the cheapest edit for the next agent is to extend the home, which needs five things:

1. A findable home: a `description:` line, a link from a hub or another dok, and `yaks find`. Without it an agent writes a fresh copy, so orphans and missing descriptions are overlap generators.
2. A search step before any new dok or paragraph (link, extend, or create).
3. Merges that keep every fact, leave a pointer, and rewrite links (`yaks mv`).
4. The home chosen by what already holds the history: citations, incoming links, the earlier creation (Wikipedia and KCS both merge the newer into the older).
5. One writer per dok per commit, so the merge itself does not lose lines.

**Where it fails.**

- A restating layer is overlap by construction. Anthropic's wiki grew larger than its sources on one task; a dok that summarizes its sources doubles them.
- Removing overlap by rewriting can remove content (ACE collapse); "less overlap" is only good with "no fewer facts".
- A pass adds text of its own: hubs, "see also" links, pointers, notes. Consolidation can raise total words even as copies fall.
- A concept legitimately has a home per kind of use (Diataxis); forcing one dok per concept would mix explanation, reference and how-to.
- `AGENTS.md` requires every user-facing change to update the docs, the skills and the in-app help in the same change, which puts one fact in four to six places on purpose. The claim and that rule conflict until someone says which surface is the home of a product fact.
- Overlap by paraphrase is invisible to model-free checks; the farm's verbatim overlap is almost nil while one cadence sits in eight files.

**Guards against a wiki larger than its sources.**

1. *Net-subtractive ratchet:* a consolidation pass with no new sources must not add net words to `doks/` (sum the numstat of the pass's commits, no new state). If words rise, the claim failed for that pass.
2. *Size finding:* dok words over cited-source words, advice only; today four of eleven research doks sit above 1.0 and two are legitimate.
3. *Claims with citations, not restatements*, and verbatim quotes only for what must survive (existing rules; keep them).
4. *No generated derived layer* in the farm (Joel, 2026-12-01).
5. *A pointer instead of a copy*: a moved passage leaves one line and a link, and a `yaks archive` takes retired doks out of search.
6. *Count homes*: each round samples five to eight concepts, counts the files stating each before and after (`yaks find`), and records the numbers in its shear note. Pass: homes fall to one per kind, net words do not rise, ten spot-checked claims are still findable, no new orphan.

## Recommendations

### Consolidation: [yaks-a5f7](/yaks/yaks/a5/yaks-a5f7.md)

- **Findings** in `yaks check`, model-free, all advice:
  - `orphan`: a dok with no incoming link from another dok, `AGENTS.md`, a skill or `docs/`. Ignore yak and session links. Read the code checkout the way `code:` checks do; say "not checked" when it is unreachable.
  - `overlap-candidate`: pairs sharing two or more linked yaks, or a cited source, or two tags plus title words, ranked and capped (five per tick). A candidate is a question for the agent, not a verdict.
  - `oversize`: dok words over cited-source words above 1.0, for doks that cite sources.
  - `dangling-mention`: a prose mention of a dok title or yak id that is not a link. The index already has `mentions_of` (per `AGENTS.md`); this is the sketch's strongest model-free signal and should come first.
  - Do not build a repeated-claim detector yet. The verbatim signal is nearly empty here; the agent running a pass finds repeats with `yaks find`.
- **The pass** (agent, one concept per tick unless the tick was manual): list the files stating the concept; pick the home by citations, incoming links, then earlier creation, and ask when those disagree; move the claim with its citation and date; leave a one-line link with the reason; use `yaks mv` for a whole dok; mark `CONFLICT` instead of choosing; one dok per commit under `--if-hash`; note the pass on the round's yak with homes before and after.
- **The ratchet** above, and the rule that a pass adds no "see also" links except as part of a move with a reason.
- **First pass:** the cadence claim (eight files) is a ready test case, after Joel decides the home of product facts (ask below).

### Always-loaded set: [yaks-7b92](/yaks/yaks/7b/yaks-7b92.md)

- **Define it by what loads without a decision:** tier 0 is `AGENTS.md`, the skill catalog (names and descriptions, 3.0 KB today) and `/doks/lessons.md`; tier 1 is the body of the `yaks` skill, which `AGENTS.md` names as the workflow every session follows; tier 2 is everything else, loaded on demand (other skills, doks, `docs/`). Per harness the table differs (Claude Code adds `MEMORY.md`, rules without `paths`); the check reads the farm's config for which files count.
- **Budgets as policy, starting from the size before the growth spurt:** `AGENTS.md` 200 lines and 13 KB (11-10 value; 20.5 KB today); the `yaks` skill 30 KB (32 KB on 11-10; 44.5 KB today); the catalog 4 KB; `lessons.md` 50 lines. These are leans to confirm, set in `config.yaml`, re-tuned after the first trend.
- **Advice, not a failing test:** a `yaks check` finding per file over budget and a line in the tick report ("always-loaded: 68 KB, budget 47 KB"). A hard test blocks unrelated work and invites workarounds; the farm's rule is that checks advise.
- **Demotion rule:** an entry leaves tier 0 or 1 when it is derivable from code or the farm, used by one workflow only (it moves to that skill or a howto dok, with a link), enforced by a mechanism now (`absorbed`), or duplicated in another always-loaded file. An entry enters on a second occurrence or a failed turn, and every addition names a subtraction (the tick report shows bytes added since last round).
- **Cheap model-free finding:** backticked paths or commands in tier 0 and 1 that no longer exist.
- **Fold in** the word budget of [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) item 4 as the same check, not a second one.

### Verify pass: [yaks-83e6](/yaks/yaks/83/yaks-83e6.md)

1. **Input:** flagged doks, oldest flag first, at most three per ordinary tick (more on a manual one): stale, `code-moved`, `code-gone`, no description, over-size, overlap candidates assigned to it.
2. **Per dok:** list its checkable claims (paths, flags, counts, layout, named behavior); check each against ground truth in this order: the code at HEAD (read it, run `--help`), the yak notes and commits that changed it (`yaks refs --incoming`, `git log -S`), then its sources. Never judge by re-reading the dok.
3. **May rewrite:** claims, examples, layout tables, links, a missing `description:`, and a copy that duplicates a home (replace with a link). **Must not:** a decision record's decision, a research dok's account of what was read on a date (mark a dated correction), or quoted source text.
4. **How:** passages by `--if-hash --old --new`, one commit per dok under the agent's name; set `verified:` only for what was checked, and write what was checked as a note on the dok. A claim that cannot be checked stays unmarked and gets a note saying so; "not found" is a hypothesis.
5. **Guards:** a pass that removes over a third of a dok's words, a `sources:` entry or a link says why in its note; a research or decision dok never shrinks silently. The round's account lists the doks rewritten with their commits so Joel can sample and `yaks undo --by` a bad pass.
6. **Also here:** the rare model audit of tier 0 and 1 (contradictions, dead references, text for older models), proposing edits as asks because they touch `AGENTS.md` and skills.

### Measuring the loop: [yaks-89d1](/yaks/yaks/89/yaks-89d1.md)

Everything below comes from git history and files, with no new stored state. The series lives in the commits and in each round's shear note, which pastes its own block.

| Measure | Derivation | Use and gaming risk |
|---|---|---|
| Always-loaded bytes and lines per file, delta since last round | `git show <rev>:<path>` at the last round's revision and now | The budget trend. Gamed by moving text to an uncounted file, so count tier 2 pointers too |
| Findings by kind now, and how many cleared | `yaks check --json` now; the last round's count from its note; for older points compute from files at a revision (replay stops at the schema bump) | Throughput of the tidy loop |
| Flag age: median and maximum days a finding has stood | stale: `max(verified, last commit) + stale_after`; no description: first revision lacking it (`git log -S`) | The six doks flagged 9 to 30 days show a verify pass is needed; falls when it works |
| Net words in `doks/` per round, and per pass by actor | `git log --numstat` over `doks/`, grouped by `Yaks-Actor` | The ratchet. Nothing to gain by padding: it counts net text |
| Homes per concept, before and after, for the sampled concepts | `yaks find` counts, recorded in the round's note | Is overlap falling? The sample is chosen by the agent: let the previous round name next round's concepts |
| Overlap-candidate precision | each round records verdicts (same job, different job, not related) | Tunes the detector; decides whether embeddings are ever worth it |
| Recurrence after promotion | reflection's `recurred` or `gone`, plus lessons added, removed, absorbed and faded from the `lessons.md` diff | The best outcome signal the farm has; few data points per round |
| Rework proxy | shorn yaks named by a later bug; non-recurring regrows; later `redo` reviews if [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) lands | Crude; report it as a trend, not a score |
| Verify-pass churn | doks changed again within 14 days by someone else, and reverted verify commits (`yaks undo`) | A rewrite that cost the next reader |
| Reader cost proxies | words per dok, words per round note, dok words over cited words | Prompts to look |

Show it as a "since last round" block in the tick report and the shear note, with no targets. Not derivable from the farm: tokens and steps per task, retrieval success, reader time. Those need the harness's logs or a small stored set of golden questions (open question below).

### Cadence: [yaks-3b46](/yaks/yaks/3b/yaks-3b46.md), [yaks-2c45](/yaks/yaks/2c/yaks-2c45.md)

- **Every tick, model-free:** `yaks check` over everything, the measures block, sessions without a note, unreviewed session notes.
- **Every tick, bounded model passes:** review at most eight oldest unreviewed notes (the current cap); verify at most three flagged doks; one consolidation concept. Bounds are item counts.
- **By signal:** reflection when three or more session notes are new or any turn was `partial` or `failed`; otherwise skipped, and the tick says so (ask below).
- **Manual tick means harder, not different:** raise the three bounds, run the consolidation sample, run the tier 0 audit.
- **Occasionally:** the model audit of tier 0 and 1 when over budget or monthly; the golden questions if adopted; a review of the detectors' precision.
- **Aim:** order the verify queue by flag age, then by yaks that link the dok and changed state since its last verification (demand-driven, as KCS reviews through use).

### Proposals filed as asks

Edits to `AGENTS.md` or a skill are proposals only. Three yaks awaiting Joel carry them:

- [yaks-113d](/yaks/yaks/11/yaks-113d.md): trim and split the always-loaded text to the budget (the `yaks` skill's reference parts to an on-demand home).
- [yaks-5cda](/yaks/yaks/5c/yaks-5cda.md): the home of a product fact against the "update every surface" rule in `AGENTS.md`.
- [yaks-741f](/yaks/yaks/74/yaks-741f.md): signal-triggered reflection and the per-tick bounds, as `yaks-upkeep` and `yaks-tick` text.

## Limits

- **Not read:** the figures of the Anthropic article (text only); the helper code of the two cookbooks (`memory_distill_utils.py`, `utilities.py`) and the benchmarks behind them (CL-Bench, Harvey LAB); Letta's sleep-time agent documentation; MemGPT, A-MEM and Zep's dispute of Mem0; ETH's appendices beyond B; Context Rot beyond its introduction; the other KCS techniques (linking, searching, archiving) and its case studies; Zettelkasten.de, Luhmann and Ahrens directly; Diataxis beyond the map; Wikipedia's policy pages; the code-comment inconsistency study that appeared in a search. I ran no dreaming job.
- **Vendor evidence:** every Anthropic, Mem0, Chroma, Arize, Letta and Distyl number is the vendor's own. The ETH and DeepMind papers are the independent measurements, both narrow (Python repositories; reasoning answers).
- **Practice, not trials:** KCS, Wikipedia, Diataxis and evergreen notes are long practice and opinion. I found no controlled study that consolidation reduces overlap or that a one-home rule improves retrieval.
- **Farm numbers:** one farm, one day, throwaway scripts that are not committed; 28 doks is small, so the detectors' precision and the budgets are untested; the rework proxy is crude; AGENTS.md sizes are from this checkout's history (`yaks-7b92` quoted 225 lines on 12-09 from an older main).
- **Mapping:** the move from prompt-playbook and chat-memory results (ACE, Mem0, Generative Agents) to a farm of markdown documents is mine.

## Open questions

- [ ] Does Joel mean one home per claim and kind of use (this dok's reading), or one dok per concept?
- [ ] What is the home of a product fact: the code's `--help`, `docs/`, or a skill? ([yaks-5cda](/yaks/yaks/5c/yaks-5cda.md))
- [ ] Budget numbers for tier 0 and 1, and advice finding against failing test. ([yaks-113d](/yaks/yaks/11/yaks-113d.md))
- [ ] Should reflection be triggered by accumulated signal rather than every tick? ([yaks-741f](/yaks/yaks/74/yaks-741f.md))
- [ ] Is a small golden-question dok (10 to 15 questions with the dok that answers each) acceptable as the farm's first stored measurement state?
- [ ] Does the adherence evidence hold for the models used here? A cheap test: the same five tasks with `AGENTS.md` trimmed and full, counting steps and misses (the ETH method on one repository).
- [ ] Can a harness thread log (Delta) serve as the transcript ground truth for review and verification, the way Anthropic's dreaming reads transcripts?
- [ ] What shrink threshold for a verify rewrite is right? The third in this dok is a lean; the first rounds' diffs will say.
- [ ] How precise are overlap candidates at 28 doks, and above what size would embeddings be worth breaking "no model inside yaks"?
- [ ] Who judges the reuse-accuracy sample (KCS's coaches): Joel, or a second agent with Joel sampling that?
