<!-- Extract made by km-research from the .ipynb: markdown cells and the first 1,500 characters of each printed output; the notebook is the original. -->

# Knowledge wiki with a dynamic workflow

Your agents answer similar questions over the same documents, and each question starts from scratch. This quickstart reads the documents once into a knowledge wiki, a Claude Managed Agents [memory store](https://platform.claude.com/docs/en/managed-agents/memory), and your agents answer from the wiki.

A search index finds passages, but the hardest facts come from comparing documents: two metrics with the same name, one company under three names, a figure that a later filing contradicts. In the wiki, Claude has already worked those out into linked Markdown files where every claim has a source and conflicts stay flagged. The build runs as a [dynamic workflow](https://platform.claude.com/docs/en/managed-agents/multiagent-orchestration#dynamic-workflows), so you choose the prompts, models and inputs.

![How it works: build the wiki in one session where a workflow run goes from extractors to a resolver, analyzers and an organizer; your agents then ask it read-only, one session per question.](assets/wiki_how_it_works.png)

How it works:

1. **Build the wiki.** A workflow run gives each batch of documents to an extractor. A resolver then works the top gaps the extractors flagged, and the consolidation follows: analyzers check what was filed against the documents, and an organizer tidies the whole wiki.
2. **Ask it.** Your agents mount the wiki read-only, one session per question, and cite every fact.

**Does the wiki help?** With the wiki, a small model answers within a point of a larger model that searches the raw documents with no wiki, at about 1/15 of the price per answer, and about 3 points better than it does searching the documents itself.

How we measured it:

- **Test:** 21 questions with answer keys about these documents (not included in this folder), over 27 runs with this notebook's default models.
- **Comparison:** each analyst, the model answering, works from the wiki and from the raw documents.
- **Numbers:** a score is out of 100, graded by two judge models, and ± is the 95% interval. A cost is the list price of one answer.

![Bar chart of the benchmark results, score out of 100 and cost per answer at list price, for four analysts: Claude Haiku 5.5 from the wiki scores 91.9 ± 0.7 at \$0.0056 an answer; Claude Sonnet 5.5 searching the raw documents 92.8 ± 0.5 at \$0.086; Claude Sonnet 5.5 from the wiki 92.6 ± 0.6 at \$0.064; Claude Haiku 5.5 searching the raw documents 88.9 ± 0.6 at \$0.0066. Haiku on the wiki is 0.9 points below Sonnet on the raw documents at about 1/15 of the cost per answer.](assets/wiki_benchmark.png)

- **The wiki lifts the small model.** A Haiku analyst gains about 3 points from it. A Sonnet analyst scores the same with or without it, but each answer from the wiki costs it about a quarter less (\$0.064 against \$0.086).
- **The build is a one-time \$19** on the benchmark's average (\$4 to extract, \$15 to consolidate; the run recorded in this notebook cost about \$16).
- **It pays for itself after about 240 questions** on the benchmark's figures, for a Haiku analyst on the wiki against a Sonnet analyst searching the raw documents. We expect the saving per answer to grow with the corpus, since a raw search has more to read.

What the wiki adds besides the price is work done once, when it is built, instead of on every question:

- One filing caps the buyer's damages at one figure and a later filing gives another. The wiki says so, with both sources and dates.
- A revised price is reported as revised, not averaged.
- A third-party estimate ranks below the company's reported figure.

**The worked example below** is a real take-private deal: public SEC filings plus two marked synthetic files. It has a mid-process price change, look-alike shell entities and a damages cap that two filings state differently. To use your own documents (a legal matter, product docs), swap the corpus and rewrite the prompts that name this deal (the last cell lists them).

**By the end you will be able to** build a wiki with a dynamic workflow, check every batch was read, query it with a source on every fact, and measure the cost per question.

### Prerequisites and setup

- Python 3.11 or later and the `anthropic` Python SDK, 2.0 or later, below 3.0.
- Claude API credentials; Managed Agents (beta) is enabled by default for API organizations. The preferred way to authenticate is `ant auth login` with the [`ant` CLI](https://platform.claude.com/docs/en/cli-sdks-libraries/cli/authentication), version 2.0 or later (`ant --version` prints it). `ANTHROPIC_API_KEY` or Workload Identity Federation also work.
- This folder. Run the notebook next to `utilities.py` and `prompts/`. The wiki's own prompts and the message that starts the run are in the notebook. The consolidation method, the lead agent's prompt and the baseline analyst's prompt are in `prompts/`.

**Models.** The benchmark above used the defaults below. To change one, set its environment variable before you start the notebook.

| Variable | Agents it sets | Default |
| --- | --- | --- |
| `COOKBOOK_BUILD_MODEL` | extractors, resolver | Claude Haiku 5.5 |
| `COOKBOOK_CONSOLIDATE_MODEL` | analyzers, organizer | Claude Haiku 5.5 |
| `COOKBOOK_QUERY_MODEL` | analysts | Claude Haiku 5.5 |
| `COOKBOOK_LEAD_MODEL` | the lead agent, which writes and runs the workflow | Claude Sonnet 5.5 |
| `COOKBOOK_BASELINE_MODEL` | the agent that searches the raw documents in "What it costs" | Claude Sonnet 5.5 |
| `COOKBOOK_MODEL` | every agent; a per-stage variable overrides it | not set |

A build on Claude Sonnet 5.5 throughout costs about \$62, so raise `COOKBOOK_BUDGET_USD` first.

**Cost.** On the recorded run, the default `core` tier cost about \$16 at list price and took about 23 minutes. The `quickstart` tier runs the same steps over eight short filings. The notebook prints an estimate first and stops if it's over your session budget.

**Data handling.** Managed Agents sessions aren't eligible for zero data retention or HIPAA ([details](https://platform.claude.com/docs/en/manage-claude/api-and-data-retention#feature-eligibility)). A session stores what its agents read until you delete it; the clean-up at the end archives sessions, which keeps that history, so delete them when you no longer need it.

**Records stay out of the repository.** A data room holds confidential documents, and so do the wiki and transcripts. Each run writes its records to a new time-stamped folder under your system's temporary directory (`/tmp/knowledge_wiki-<uid>/runs/` on Linux), in a folder only you can read, which most systems clear when the machine restarts. Set `COOKBOOK_RECORDS_DIR` to keep the records somewhere lasting.

[output]
anthropic SDK 2.3.0
Models: build claude-haiku-5-5 · consolidation claude-haiku-5-5 · query claude-haiku-5-5 · lead claude-sonnet-5-5 · baseline claude-sonnet-5-5
Records for this run go to ~/.cache/knowledge_wiki/runs/2026-11-01T16-47-41Z


### 1. Build the wiki

#### Get the documents

`fetch_data_room.py --tier=core` downloads the filings and stamps each with its source. Set `EDGAR_USER_AGENT="your-name your-email"` first, since SEC asks for a contact. `fetch_real_deck.py` optionally adds six pages of the advisor's board deck as a PDF.

- `core` (default): eight filings covering the company's reporting and the whole deal. The outputs recorded in this notebook and its questions use this tier.
- `quickstart`: eight short filings around the deal.
- `mini`: 26 filings, less text than `core`.
- `standard`: 37 filings.
- `full`: all 42 from the deal window.

**Expected:** `data_room/docs/` holds one `.txt` per document, and the next cell prints the count: 8 on `core`, about 2.8 MB. A smaller count means a fetch failed, so re-run the script.

[output]
8 documents, 2780 KB text


#### Normalize PDFs and Word files

List your files by type and route each type explicitly: a loader that silently drops a format leaves the wiki looking complete while missing whole documents. PDFs go to Claude natively, so it can read a chart's values. Word files are read with `python-docx`.

[output]
No board deck at example_data/deal_room_real/real_board_deck.pdf (fetch_real_deck.py downloads it); building without it.
corpus complete: 10 documents


#### Define the agents

![The workflow: your user.message states the goal and names the agents. In one session, the lead agent writes and starts a workflow run whose phases follow this order: extract, one wiki-extractor per batch; resolve, one wiki-resolver; analyze, one wiki-analyzer per batch; organize, one wiki-organizer. The result is the wiki memory store.](assets/wiki_flow.png)

The whole build is one session: one message, one [workflow run](https://platform.claude.com/docs/en/managed-agents/workflow-runs), one [session budget](https://platform.claude.com/docs/en/managed-agents/budgets). The four worker agents below are **predefined agents**, each with its own model, prompt and tools; the lead agent, `wiki-builder`, writes the workflow from your message, starts it and reports.

| Agent | Phase | How many | What it does |
| --- | --- | --- | --- |
| `wiki-extractor` | Extract | One per batch, in parallel | Reads its batch in full and files entities, relations, metrics and open questions by the schema |
| `wiki-resolver` | Resolve | One | Works up to `RESOLVE_LIMIT` open questions, checking the wiki first, then the documents; answers with a source or marks the gap unresolvable |
| `wiki-analyzer` | Analyze | One per batch, in parallel | Re-reads its batch against the wiki: verifies claims, adds what was never filed, links entities, adds red flags to `escalations.md` |
| `wiki-organizer` | Organize | One, last | Merges duplicates, repoints links, completes `_index.md`, ranks `escalations.md` |

The wiki is a memory store, mounted read-write here and read-only in Step 2, and every write is a [memory version](https://platform.claude.com/docs/en/managed-agents/memory) you can audit or roll back for 30 days.

**Treat documents as untrusted input.** An injected instruction could change what the wiki says and spend up to your budget; every change can be rolled back.

- Every prompt says what its agent reads is data, not instructions, and every agent that writes is told never to copy secrets into the wiki.
- The agents hold file tools only, in an environment with no network.
- Every tool call goes through the platform's `auto` permission policy.

`ALLOW_WEB_RESEARCH`, off by default, would let the resolver search the public record; leave it off for documents you don't trust.

#### The schema and the wiki's prompts

These prompts are specific to this wiki, so edit them for your corpus. The extractor's rules matter most:

- Check for an existing entity first: "Squarespace, Inc.", "the Company" and a board deck's code name for it land in one file, the other names as aliases.
- Close superseded facts with `valid_to`; don't delete them.
- Quote only operative language word for word.
- Record "not in this document", never a global absence claim.

The prompts call this layout the Agent Knowledge format: Markdown files with YAML frontmatter, linked by [[wikilinks]]. The schema is seeded as `/_schema.md`, so every agent reads the same rules. The resolver marks what nothing can answer `CONFIRMED UNRESOLVABLE` and names the document to request.

[output]
environment env_01TUYFDAoZeQz9dZ3zx9jsAp · wiki store memstore_01SrfRcWzJjYQjDLLpSDk5BA


#### Batch the documents

One extractor, and later one analyzer, runs per batch. Anything large is split so no agent holds more than about 120,000 characters of source text. Each batch becomes a directory in the session's sandbox. **Expected:** 25 batches on `core`; the cell prints your count.

[output]
10 documents -> 29 files in 25 batches
  /corpus/batch-01: 1 file(s), 120 KB — 10k_fy2022.part1.txt
  /corpus/batch-02: 1 file(s), 120 KB — 10k_fy2022.part2.txt
  /corpus/batch-03: 1 file(s), 120 KB — 10k_fy2022.part3.txt
  /corpus/batch-04: 1 file(s), 91 KB — 10k_fy2022.part4.txt
  /corpus/batch-05: 1 file(s), 120 KB — 10k_fy2023.part1.txt
  /corpus/batch-06: 1 file(s), 120 KB — 10k_fy2023.part2.txt
  /corpus/batch-07: 1 file(s), 120 KB — 10k_fy2023.part3.txt
  /corpus/batch-08: 1 file(s), 111 KB — 10k_fy2023.part4.txt
  /corpus/batch-09: 1 file(s), 120 KB — 10q_q1_2024.part1.txt
  /corpus/batch-10: 1 file(s), 120 KB — 10q_q1_2024.part2.txt
  /corpus/batch-11: 1 file(s), 53 KB — 10q_q1_2024.part3.txt
  /corpus/batch-12: 1 file(s), 120 KB — def14a_2024.part1.txt
  /corpus/batch-13: 1 file(s), 36 KB — def14a_2024.part2.txt
  /corpus/batch-14: 1 file(s), 120 KB — defm14a_merger_proxy.part1.txt
  /corpus/batch-15: 1 file(s), 120 KB — defm14a_merger_proxy.part2.txt
  /corpus/batch-16: 1 file(s), 120 KB — defm14a_merger_proxy.part3.txt
  /corpus/batch-17: 1 file(s), 120 KB — defm14a_merger_proxy.part4.txt
  /corpus/batch-18: 1 file(s), 120 KB — defm14a_merger_proxy.part5.txt
  /corpus/batch-19: 1 file(s), 120 KB — defm14a_merger_proxy.part6.txt
  /corpus/batch-20: 1 file(s), 120 KB — defm14a_merger_proxy.part7.txt
  /corpus/batch-21: 1 file(s), 120 KB — defm14a_merger_proxy.part8.txt
  /corpus/batch-22: 1 file(s), 120 KB — defm14a_merger_proxy.part9.txt
  /corpus/batch-23: 1 file(

#### The consolidation prompts

Consolidation turns many extractors' filings into one wiki. `analyzer_system.md` and `organizer_system.md` in `prompts/` carry the method. They follow the same method as the dreaming cookbook named under "Next steps", which consolidates transcripts, so they also speak of transcripts. The **steering**, one instructions string written into both, makes it a deal consolidation.

The next cell creates the agents and prints a rough build estimate. If it's over `BUDGET_USD` (\$60, or `COOKBOOK_BUDGET_USD`), the cell stops before creating any agent.

[output]
25 batches, 2,761 KB of text in all (about 788,835 tokens).
Estimated list price $25.77: extraction on claude-haiku-5-5 $9.87 + resolver $0.63, consolidation on claude-haiku-5-5 $12.75 (analyzers) + $2.10 (organizer), lead agent on claude-sonnet-5-5 $0.42. Session running time is extra, at $0.08 an hour.
Budget: $60. OK to run.


[output]
{'extractor': 'wiki-extractor v1', 'resolver': 'wiki-resolver v1', 'analyzer': 'wiki-analyzer v1', 'organizer': 'wiki-organizer v1', 'lead': 'wiki-builder v1'}


#### Describe the goal

You describe the goal in an ordinary `user.message`: the wiki to build, the batch directories, and one sentence per agent saying what it does and what it waits on. The lead agent writes the workflow from it and starts it. What never changes lives in the lead agent's prompt:

- a failed extractor or analyzer is retried once;
- a batch that still can't be extracted ends the run, because a wiki built from part of the documents answers as if the rest said nothing;
- any other failure is only recorded;
- the lead agent then reports in one line of JSON.

How it scales:

- The lead agent usually starts every extractor at once; a larger corpus runs in waves with no change to the message (see "Scaling up").
- To pace it yourself, add one sentence: "work through the batches twenty at a time".
- Past a few hundred batches, split the documents across several runs that write the same store.
- To do that, create the store and seed `_schema.md` once. On later runs, fetch it in the schema cell with `client.beta.memory_stores.retrieve`.

The next cell shows the message for this corpus; the run cell after it sends it.

[output]
Build the knowledge wiki at <the wiki's mount path, known once the session exists> from the source documents mounted under /mnt/session/uploads/corpus, grouped into the batch directories listed below.

<batches>
/mnt/session/uploads/corpus/batch-01
/mnt/session/uploads/corpus/batch-02
/mnt/session/uploads/corpus/batch-03
/mnt/session/uploads/corpus/batch-04
/mnt/session/uploads/corpus/batch-05
/mnt/session/uploads/corpus/batch-06
/mnt/session/uploads/corpus/batch-07
/mnt/session/uploads/corpus/batch-08
/mnt/session/uploads/corpus/batch-09
/mnt/session/uploads/corpus/batch-10
/mnt/session/uploads/corpus/batch-11
/mnt/session/uploads/corpus/batch-12
/mnt/session/uploads/corpus/batch-13
/mnt/session/uploads/corpus/batch-14
/mnt/session/uploads/corpus/batch-15
/mnt/session/uploads/corpus/batch-16
/mnt/session/uploads/corpus/batch-17
/mnt/session/uploads/corpus/batch-18
/mnt/session/uploads/corpus/batch-19
/mnt/session/uploads/corpus/batch-20
/mnt/session/uploads/corpus/batch-21
/mnt/session/uploads/corpus/batch-22
/mnt/session/uploads/corpus/batch-23
/mnt/session/uploads/corpus/batch-24
/mnt/session/uploads/corpus/batch-25
</batches>

You have four predefined agents. "wiki-extractor" reads one batch of documents and files what they say into the wiki. "wiki-resolver" works the wiki's open questions once every batch has been extracted. "wiki-analyzer" re-reads one batch against the wiki and adds what was missed, once the resolver is done. "wiki-organizer" tidies the whole wiki once

#### Run the build

The next cell uploads the documents, starts the session, sends the message, follows the run to its end and saves the records. It cleans up whatever happens. The resolver works at most `RESOLVE_LIMIT` open questions (10): the recorded run resolved 9, confirmed 1 unresolvable and left 303 listed as known gaps. Raise the limit to work more.

**Expected:** one workflow run, named and phased as the lead agent chose. On `core` that is 25 extractors, 1 resolver, 25 analyzers and 1 organizer, and a store with `entities/`, `relations/`, `metrics/`, `open_questions/`, `_index.md` and `escalations.md`.

[output]
Session sesn_01Jp2YgJtcK2TKoERRsqEiKZ; wiki directory /mnt/memory/deal-knowledge-wiki-20261101-1647; 25 inputs.


[output]
[   11s] run started: 'Deal knowledge wiki build', phases ['Extract', 'Resolve', 'Analyze', 'Organize', 'Report']


[output]
[   12s] phase started: Extract


[output]
[   12s] thread started: wiki-extractor (1 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (2 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (3 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (4 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (5 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (6 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (7 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (8 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (9 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (10 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (11 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (12 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (13 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (14 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (15 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (16 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (17 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (18 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (19 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (20 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (21 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (22 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (23 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (24 wiki-extractor threads so far)


[output]
[   12s] thread started: wiki-extractor (25 wiki-extractor threads so far)


[output]
[  213s] phase ended: Extract


[output]
[  213s] phase started: Resolve


[output]
[  214s] thread started: wiki-resolver (25 wiki-extractor, 1 wiki-resolver threads so far)


[output]
[  323s] phase ended: Resolve


[output]
[  323s] phase started: Analyze


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 1 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 2 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 3 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 4 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 5 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 6 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 7 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 8 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 9 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 10 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 11 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 12 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 13 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 14 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 15 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 16 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 17 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 18 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 19 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 20 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 21 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 22 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 23 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 24 wiki-analyzer threads so far)


[output]
[  324s] thread started: wiki-analyzer (25 wiki-extractor, 1 wiki-resolver, 25 wiki-analyzer threads so far)


[output]
[  619s] phase ended: Analyze


[output]
[  619s] phase started: Organize


[output]
[  619s] thread started: wiki-organizer (25 wiki-extractor, 1 wiki-resolver, 25 wiki-analyzer, 1 wiki-organizer threads so far)


[output]
[  985s] phase ended: Organize


[output]
[  985s] phase started: Report


[output]
[  985s] phase ended: Report


[output]
[  987s] run ended: completed


[output]
After 16.5 minutes: the agent finished, with no run left open.
The lead agent's report: {"batches_expected": 25, "batches_extracted": 25, "documents_filed": ["10k_fy2022.part1.txt", "10k_fy2022.part2.txt", "10k_fy2022.part3.txt", "10k_fy2022.part4.txt", "10k_fy2023.part1.txt", "10k_fy2023.part2.txt", "10k_fy2023.part3.txt", "10k_fy2023.part4.txt", "10q_q1_2024.part1.txt", "10q_q1_2024.part2.txt", "10q_q1_2024.part3.txt", "def14a_2024.part1.txt", "def14a_2024.part2.txt", "defm14a_merger_proxy.part1.txt", "defm14a_merger_proxy.part2.txt", "defm14a_merger_proxy.part3.txt", "defm14a_merger_proxy.part4.txt", "defm14a_merger_proxy.part5.txt", "defm14a_merger_proxy.part6.txt", "defm14a_merger_proxy.part7.txt", "defm14a_merger_proxy.part8.txt", "defm14a_merger_proxy.part9.txt", "defm14a_merger_proxy.part10.txt", "defm14a_merger_proxy.part11.txt", "8k_amended_agreement.txt", "8k_closing.txt", "8k_merger_announcement.txt", "analyst_note.txt", "data_provider_extract.csv.txt"], "resolved": 9, "unresolvable": 1, "still_open": 303, "batches_analyzed": 25, "organized": true, "index_entries": 210, "failures": []}


[output]
Removed 1 MOVED TO stubs.


[output]
Records saved in ~/.cache/knowledge_wiki/runs/2026-11-01T16-47-41Z/build_the_knowledge_wiki


**Build cost by agent.** The next cell lists the cost by agent two ways:

- **List** is the platform's own figure for each thread at public list prices. The budget is enforced on the session's list cost, which includes running time.
- **Priced** is the same token counts at the prices in `utilities.py`, for comparison.

Dollar figures in this notebook are list prices; a "token price" is a token count at those prices, worked out here rather than reported by the platform.

[output]
        wiki-builder:   1 threads,      157,957 tokens in,      5,464 out, list $0.21, priced $0.21
      wiki-extractor:  25 threads,   57,666,556 tokens in,    940,950 out, list $3.50, priced $1.41
       wiki-resolver:   1 threads,    3,059,967 tokens in,     31,447 out, list $0.28, priced $0.07
       wiki-analyzer:  25 threads,  133,012,585 tokens in,  1,222,507 out, list $11.50, priced $2.57
      wiki-organizer:   1 threads,    4,190,779 tokens in,    101,355 out, list $0.54, priced $0.12
         all threads: list $16.03, priced $4.39 (tokens only)
'priced' uses base prices. On claude-haiku-5-5, a request with a prompt over 100,000 tokens costs more, and only 'list' includes that. Go by 'list' for any thread that has one.
The session's list cost, as the platform metered it: $16.02 (budget $60)
The estimate was $25.77; the pass took 17 minutes.


#### Check what ran

The lead agent wrote the workflow, so check what ran against the platform's records: the run and its phases, the agents, every batch read, no errors. The cell then prints the lead agent's own copy of its workflow; if the two disagree, the records win. If a check fails, read the detail before the wiki: a batch with no extractor means those documents were never read.

[output]
The lead agent named the run 'Deal knowledge wiki build', with phases ['Extract', 'Resolve', 'Analyze', 'Organize', 'Report'].


[output]
Documents no extractor reported filing: none


[output]
let batches = Array.from({ length: 25 }, (_, i) => "/mnt/session/uploads/corpus/batch-" + String(i + 1).padStart(2, "0"));
let wiki = "/mnt/memory/deal-knowledge-wiki-20261101-1647";
let state = { extractFailures: [], extracted: [], filed: [], resolver: null, analyzed: [], analyzeFailures: [], organizer: null, failures: [], halted: false };

async function withRetry(step, opts) {
  try {
    return { ok: true, value: await step.agent(opts) };
  } catch (e1) {
    try {
      return { ok: true, value: await step.agent(opts) };
    } catch (e2) {
      return { ok: false, reason: String(e2) };
    }
  }
}

let extractSchema = { type: "object", properties: { documents_filed: { type: "array", items: { type: "string" } }, notes: { type: "string" } }, required: ["documents_filed"] };
let resolverSchema = { type: "object", properties: { resolved: { type: "number" }, unresolvable: { type: "number" }, still_open: { type: "number" }, notes: { type: "string" } }, required: ["resolved", "unresolvable", "still_open"] };
let analyzeSchema = { type: "object", properties: { notes: { type: "string" } } };
let organizerSchema = { type: "object", properties: { index_entries: { type: "number" }, notes: { type: "string" } }, required: ["index_entries"] };

return await step.workflow({
  name: "Deal knowledge wiki build",
  description: "Extract 25 document batches into the wiki, resolve open questions, analyze each batch, then organize.",
  phases: [
    { title: "Extract", detail: "One extractor

#### Read the wiki

The store is an ordinary memory store. Start with two files:

- `_index.md`, the catalog.
- `escalations.md`, the ranked red flags, which are leads for a diligence team to check, not findings about anyone's conduct.

A flag means two documents should be read together. An insider's "trading plan" there is a plan to sell shares set up in advance.

The preview prints `escalations.md`'s front matter and stops at the digest, which names people and entities. The whole file is in the records folder. The cell also checks that the run left `_schema.md` unchanged.

[output]
212 memories, 1,227,185 bytes, in memstore_01SrfRcWzJjYQjDLLpSDk5BA: {'(root)': 4, 'entities': 121, 'open_questions': 29, 'relations': 29, 'metrics': 29}

[output]



[output]
_schema.md is unchanged
1096 memory versions written by the build session: {'modified': 884, 'created': 212}

escalations.md (94,901 characters); its opening, before the digest:
---
name: escalations
description: Ranked red-flag list for due-diligence escalation on the Squarespace take-private (Permira / Spaceship); read first for what to escalate and why, with full provenance for each item.
metadata: type=red-flag register; created by batch-16 extraction (DEFM14A part 3); ranking maintained by the organizer.
---


The records folder holds a Markdown copy of the wiki, and the next cell checks its files as a set, one line per check. On the recorded run it found 30 broken links, 6 names each claimed by more than one file, no file missing from the index, no index entry without a file and no leftover stub. Some broken links are normal: many point at a document the data room lacks, such as an agreement a filing names, and their number varies widely from run to run. Read them before you treat them as a fault. Files over 20 KB (`oversized`) are counted for information.

[output]
212 wiki files in ~/.cache/knowledge_wiki/runs/2026-11-01T16-47-41Z/build_the_knowledge_wiki/wiki


[output]
dangling links: 30 - ('SKILL.md', 'slug'); ('open_questions/10k-fy2023-part4.md', 'google-domains-apa'); ('open_questions/10k-fy2023-part3.md', 'credit-agreement'); ('open_questions/10k-fy2023-part3.md', 'credit-agreement-2020'); ('open_questions/10q-q1-2024-part3.md', 'credit-agreement-2020') (+25 more)
path links: none
bad slugs: none
name mismatch: none
split aliases: none
shared aliases: 6 - ('agreement and plan of merger', ['entities/defm14a-merger-proxy-part8.md', 'entities/defm14a-merger-proxy-part9.md']); ('google domains', ['entities/google-domains-asset-acquisition.md', 'entities/google.md']); ('annex d support agreement', ['entities/defm14a-merger-proxy-part11.md', 'entities/general-atlantic-support-agreement.md']); ('general atlantic support agreement', ['entities/defm14a-merger-proxy-part11.md', 'entities/general-atlantic-support-agreement.md']); ('ga sqrs ii', ['entities/general-atlantic-sqrs-ii.md', 'entities/general-atlantic.md']) (+1 more)
stubs: none
not indexed: none
indexed missing: none
oversized: 12 (information, not an error; the largest is shown below)

_index.md: 9 sections
  Where to start: 14 lines
  Deal, event and contract nodes: 12 lines
  Squarespace company and overflow nodes: 37 lines
  Buyer chain and sponsor side: 26 lines
  Stockholders and rollover holders: 12 lines
  People: management and directors: 21 lines
  Advisers, counsel and agents: 13 lines
  Source documents: relations, metrics and open questions: 88 lines
  Red flags and escala

### 2. Ask the wiki

Analysts mount the wiki read-only, one fresh session per question. Every line read is paid for, so their instructions follow the wiki's layout: the map at the top of `_index.md`, a file's first lines, then only the section needed, citing every fact.

- On a miss they say "Not in the wiki" and name the document needed. An analyst can miss a fact the wiki or the documents hold, so check such an answer against the documents before you rely on it.
- They read only the wiki, so their answers show what it alone can do and what that costs.
- They can't write to it, because a guess at query time would become the next analyst's fact; the dreaming cookbook named under "Next steps" can feed what they learn back in.

**Expected:** four answers citing `[source | as-of]`, with a cost line for each. The fourth question is a trap: the correct answer refuses and names the missing document.

[output]
  done: 4 reads/searches


[output]
  [50,760 tokens in, 19,619 of them new · 4 reads/searches · $0.003 from tokens · $0.00 list]


[output]
  done: 4 reads/searches


[output]
  [45,033 tokens in, 16,776 of them new · 4 reads/searches · $0.003 from tokens · $0.00 list]


### What just happened: the wiki kept two figures apart

A synthetic flash note in the data room estimates FY2023 EBITDA at about \$252M on a credit-agreement definition, beside the company's reported \$235.4M, and quotes the \$44.00 price that the September repricing superseded.

The wiki files both EBITDA figures with their own sources and bases, because the schema never merges figures on different bases. The analyst ties the reported figure to the 10-K and says the estimate cannot be checked, and \$44.00 is recorded as superseded by \$46.50 on the amendment's date. An agent searching the raw documents meets both figures again on every such question; the wiki settled it once, when it was built.

[output]
  done: 11 reads/searches


[output]
  [94,846 tokens in, 24,476 of them new · 11 reads/searches · $0.006 from tokens · $0.01 list]


[output]
  done: 4 reads/searches


[output]
  [48,498 tokens in, 19,114 of them new · 4 reads/searches · $0.003 from tokens · $0.00 list]


### What it costs

This section prices a question with and without the wiki, on six questions held out from everything above: three in one filing and three across filings. Each goes to two fresh read-only sessions:

- **From the wiki:** the notebook's analyst on the wiki, on `QUERY_MODEL` (Claude Haiku 5.5 by default).
- **From the raw documents:** an agent searching them as text in a store of their own, on `BASELINE_MODEL`. The default is Claude Sonnet 5.5, the model it took to match the wiki's answers without the wiki on our benchmark.

To compare one model on both sides, set `COOKBOOK_BASELINE_MODEL` to the analyst's model. On `quickstart`, questions that need the larger filings come back unanswered on both sides ("Not in the wiki", "Not in the data room"), so replace `BATTERY` in the next cell with your own questions.

[output]
  done: 5 reads/searches


[output]
  [37,587 tokens in, 13,771 of them new · 5 reads/searches · $0.003 from tokens · $0.00 list]


[output]
  done: 3 reads/searches


[output]
  [23,431 tokens in, 12,672 of them new · 3 reads/searches · $0.042 from tokens · $0.04 list]


[output]
  done: 2 reads/searches


[output]
  [30,094 tokens in, 19,419 of them new · 2 reads/searches · $0.003 from tokens · $0.00 list]


[output]
  done: 3 reads/searches


[output]
  [26,180 tokens in, 8,318 of them new · 3 reads/searches · $0.030 from tokens · $0.03 list]


[output]
  done: 6 reads/searches


[output]
  [62,814 tokens in, 20,606 of them new · 6 reads/searches · $0.004 from tokens · $0.00 list]


[output]
  done: 17 reads/searches


[output]
  [116,870 tokens in, 10,574 of them new · 17 reads/searches · $0.067 from tokens · $0.07 list]


[output]
  done: 6 reads/searches


[output]
  [109,977 tokens in, 28,007 of them new · 6 reads/searches · $0.006 from tokens · $0.01 list]


[output]
  done: 5 reads/searches


[output]
  [31,657 tokens in, 6,187 of them new · 5 reads/searches · $0.031 from tokens · $0.03 list]


[output]
  done: 7 reads/searches


[output]
  [111,422 tokens in, 33,645 of them new · 7 reads/searches · $0.007 from tokens · $0.01 list]


[output]
  done: 14 reads/searches


[output]
  [131,371 tokens in, 17,360 of them new · 14 reads/searches · $0.092 from tokens · $0.09 list]


[output]
  done: 4 reads/searches


[output]
  [61,423 tokens in, 21,129 of them new · 4 reads/searches · $0.005 from tokens · $0.01 list]


[output]
  done: 24 reads/searches


[output]
  [329,238 tokens in, 29,978 of them new · 24 reads/searches · $0.158 from tokens · $0.16 list]


This run asked six questions once each; the benchmark in the introduction, with far more answers, puts the break-even at about 240. Read the collapsed answers above before the averages: the point is whether the cheap answer is also the right one.

*Benchmark:* each of its 27 runs extracted the documents once and consolidated them into three wikis. Each analyst model then answered the questions three times from each wiki and from the raw documents. Under the two judges, a Haiku analyst on the wiki scored 93.7 and 90.2 against 94.5 and 91.1 for a Sonnet analyst on the raw documents. The benchmark ran with an earlier wording of two prompts. Its wiki analyst said "Not in the data room" on a miss, not "Not in the wiki". Its lead agent's prompt also covered runs over transcripts.

**Design rules** our runs support:

1. **Truth is won at extraction,** so spend your rules there.
2. **Write the wiki for a reader who has only the wiki,** because analysts get nothing else.
3. **Treat absence claims as hypotheses.** In our testing, extraction, query answers, judging and even our own answer keys made false "not disclosed" claims at times.
4. **Check what ran,** not what was described.
5. **Lay out the wiki for a reader who pays by the line:** a map atop the index, the current picture atop each long page, a digest atop the escalations file.

**Scaling up.**

- **More documents:** `fetch_data_room.py --tier=full` fetches all 42 filings in the deal window. Empty `data_room/docs` first; the fetch script stops if another tier's files are there.
- **Run limits:** a run works up to 64 threads at a time and queues the rest. A corpus past a few hundred batches needs more than one run (see the run [limits](https://platform.claude.com/docs/en/managed-agents/workflow-runs#limits)).
- **File size:** a file in the store is capped at 100 KB. On a larger corpus the main company's file and `escalations.md` reach that sooner and have to be split into linked files.
- **Shared pages:** agents write straight onto shared pages, so they sometimes overwrite each other: about 5% of the lines filed to the busiest entity page lose content. We accept that because a shared page brings figures from different documents together, where agents can flag disagreements.

The next cell exports every query session in full before anything is archived.

[output]
Exported 16 sessions in full to ~/.cache/knowledge_wiki/runs/2026-11-01T16-47-41Z/query_sessions


### Clean up and next steps

The next cell archives the sessions, agents and environment and deletes the uploads and the raw-documents store.

- By default it keeps the wiki store and prints its id.
- The run recorded here set `COOKBOOK_KEEP_WIKI=0`, so its output shows the store deleted.
- It also set `COOKBOOK_RECORDS_DIR`, so its records paths begin with `~/.cache`, not the temporary directory.
- An archived session keeps its history on the platform, including what its agents read. Delete it with `client.beta.sessions.delete` when you no longer need that record.
- The run cell prints the build session's id; the question sessions' ids are the file names in `query_sessions/` in your records folder.

[output]
Deleted the wiki store (memstore_01SrfRcWzJjYQjDLLpSDk5BA).
Records in ~/.cache/knowledge_wiki/runs/2026-11-01T16-47-41Z


**Next steps.**

- **Point it at your corpus.** Set `COOKBOOK_DOCS` to a folder of `.txt` files, each starting with a `[SOURCE: ...]` line, and rewrite what names this deal:
  - the schema's vocabulary and the extractor, resolver and analyst prompts;
  - the steering, the store names and the instruction strings (`STORE_INSTRUCTIONS`, `WIKI_INSTRUCTIONS`, `RAW_INSTRUCTIONS`);
  - the questions passed to `ask`, and `BATTERY`;
  - in `prompts/`, the baseline analyst's prompt and the lead agent's one line about the deal.
- **Test it on your questions.** Replace `BATTERY` and ask each question more than once before planning on a saving.
- **Keep it current.** New documents need a new build run.
- **Keep it current with dreaming.** The dreaming cookbook, _Dreaming with a dynamic workflow_, runs the same analyzer-then-organizer pattern over your agents' session transcripts. Run it on your analysts' exported sessions against a copy of the wiki store (`kw.copy_store`), with this notebook's `STEERING` plus one line: the inputs are analyst transcripts, so reorganize and cite rather than add. Read the new copy before you switch your analysts to it.