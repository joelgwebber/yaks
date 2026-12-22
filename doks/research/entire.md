---
type: topic
title: 'Entire: a git forge for agents (Trails, checkpoints, search, memory, plugins), read against yaks'
created: '2026-12-22T20:56:50Z'
tags:
- research
- agent
- git
stale_after: P6M
description: What Entire builds on git (session checkpoints in refs, Trails with review agents, findings and gates, search, brain memory, dispatches, plugins), where it keeps each kind of state, and which ideas yaks takes; read before code-to-yak trailers, blame, review findings, landing approvals or plugins.
sources:
- sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails.md
- sources/2026/12/2026-12-22-69066422-entireiocli-readme-at-c211f86-entire-cli-hosting.md
---

Entire (entire.com, Thomas Dohmke's company) sells itself as "the Git forge for agent-human collaboration". This dok reads the features it builds on top of git (sessions and checkpoints, Trails, search, memory, dispatches, plugins), mostly from its documentation and its MIT-licensed CLI ([docs](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails.md), [CLI README](/sources/2026/12/2026-12-22-69066422-entireiocli-readme-at-c211f86-entire-cli-hosting.md)), and asks what yaks can learn from it. The Git server itself is covered only where it adds storage or API for those features. All numbers here (token savings, push rates, benchmark scores) are Entire's own claims, not checked.

## Summary

- **Where things live.** Entire puts *append-only provenance* in git: one ref per checkpoint, pushed with the code. It puts *mutable workflow state* (trails, findings, approvals, discussions, synced memories) in its hosted service, behind an API with webhooks. yaks keeps both kinds in git, which is why it needs the farm lock, a merge driver and id-collision fixes. Entire also moved its own checkpoints *off* a single shared branch onto one ref each, to stop concurrent writers fighting over it.
- **The best ideas for yaks** are small and fit a file-native tool: a machine-readable trailer linking each code commit to its context; `why file:line` as a one-line answer plus a pointer to the full record; review findings as anchored records whose *stale* state is separate from *resolved*; an approval pinned to the commit a person actually reviewed; a normalized protocol for harness hooks; and git-style `entire-<name>` plugins.
- **What not to take:** storing raw transcripts in the farm, a hosted semantic index, or review agents built into yaks. Entire's own docs show what transcripts cost: redaction layers, privacy modes, separate checkpoint repositories, and warnings that a public repository publishes every session.

## What Entire is, in one picture

| Feature | What it is | Where its data lives |
|---|---|---|
| Sessions and checkpoints | Agent hooks capture prompts, transcript, tool calls, files and tokens. A git hook links each commit to a checkpoint with an `Entire-Checkpoint:` trailer | Git: `refs/entire/checkpoints/<shard>/<id>`, pushed with the code (or to a separate repository, or kept local) |
| Trails | A replacement for the pull request: intent (title, description, type, priority) plus one or more *changes* (branches, possibly across repositories), review-agent scores, findings, CI checks, approvals and gates | The service (API objects, webhooks); branches in git |
| Search | Hybrid semantic and keyword search over checkpoints, commits, sessions and Trails, plus literal code search | The service's index |
| entire-graph and entire-brain | A local code graph, and a per-repository memory store fed by sessions, docs and saved rules | Local stores; brain memories optionally sync to the service over HTTP |
| Dispatches | A generated markdown summary of recent agent work across repositories | Generated on demand |
| Plugins | CLI plugins (`entire-<name>` on `$PATH`), agent integrations (`entire-agent-<name>`), and hosted service plugins (installations, tokens, webhooks, checks, findings, deployments) | Executables; the service |

## Sessions and checkpoints

Capture has two halves ([capture](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_checkpoints_capture-checkpoints.md)): agent hooks record the session, and git hooks link a commit to it with the `Entire-Checkpoint` trailer. That trailer is the only thing Entire adds to your branch; it "never adds commits to your branch". One session can produce many checkpoints (one per commit), and one checkpoint can draw on many sessions. Sub-agent transcripts roll up into the parent's next checkpoint. Imported past sessions become read-only checkpoints that are not linked to a commit. `session attach` links a missed session to the last commit after the fact, and `--review` marks a review session.

Storage ([checkpoint storage](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_checkpoints_checkpoint-storage.md)) began as one shared branch, `entire/checkpoints/v1`, sharded by the first two characters of a 12-hex id. Since CLI 0.10.0 the default is one ref per checkpoint, at `refs/entire/checkpoints/<shard>/<ULID>`, because "multiple agents can also save their work at the same time without competing to update a shared branch", and pushes stay fast as history grows. Both backends stay readable: every reader routes by the *shape* of the id (a ULID goes to the refs, hex to the branch then the refs). A switch deletes nothing, and migration is optional and runs only before the switch, "because the refs are authoritative at that point and re-importing branch snapshots could only move them backwards".

Privacy is a large part of the docs. Transcripts are pushed to the git remote, so "if that repository is public, anyone can read them". Secrets are redacted before writing, but that is "best effort". The answers are a separate private checkpoint repository, keeping checkpoints local, and `checkpoint list --outgoing` to show what the next push will upload.

**For yaks.**

- *The link from code to context.* yaks recovers it by grepping commit subjects for yak ids ([yaks-2610](/yaks/yaks/26/yaks-2610.md), `yaks commits`): about 87% of subjects here name a yak, according to [yaks-ff3c](/yaks/yaks/ff/yaks-ff3c.md). Entire makes the link a trailer written by a hook, so it is exact and machine-readable. yaks already writes trailers on *farm* commits (`Yaks-Actor`, `Mechanical:`). A `Yak: <id>` trailer on *code* commits, filled in by a `prepare-commit-msg` hook from the yak the actor is shaving, would make `yaks commits` and blame exact without storing hashes in yaks (the circularity [yaks-2610](/yaks/yaks/26/yaks-2610.md) avoided). Filed as [yaks-9f71](/yaks/yaks/9f/yaks-9f71.md).
- *One branch versus per-object refs.* Entire hit the same contention yaks handles with `farmlock` and the merge driver, and its fix only works because checkpoints are immutable blobs. Yak files are mutable, browsable markdown in a checkout, which is the farm's whole point. So this is not a case for moving yaks. It is evidence that, if an append-only kind (sources, session notes) ever becomes a contention problem, refs are a known way out. The migration rules (route by id shape, never rewrite, migrate before switching) are worth copying for any future schema change.
- *Transcripts.* yaks keeps the distilled layer (notes, session notes, doks) and a `thread:` pointer to the raw conversation ([yaks-f4ea](/yaks/yaks/f4/yaks-f4ea.md)). Entire shows what storing the raw layer in git costs. Keep the pointer, and let the harness (Delta, Claude Code, or Entire itself) own the transcript. If a repository runs Entire, a session note can cite checkpoint ids as its pointer.

## Trails, review agents, findings and gates

A Trail ([overview](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_trails_overview.md)) is "Entire's unit of work, from one intent to shipped code". It can start before any code (`trail create --no-branch` puts it in the *Planning* phase), group branches from several repositories as *changes*, stack dependent changes, and merge them in order. Its lifecycle status is just `open` or `closed`, and *phases* (planning, building, ...) are derived from the linked work. That is the same principle as yaks's tenet "keep the state machine tiny" ([yaks-3901](/yaks/yaks/39/yaks-3901.md)).

Review agents ([agents](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_trails_agents.md)) are configured jobs: a harness, model, instructions, a *signal* (a value type and a polarity, meaning whether higher is better), a trigger (on push, manual, scheduled) and path filters. Presets include Code review, Security review and Slop. Each Trail shows an agent's current run beside its last five, "because a single loop often misses a critical issue. Repeating the loops until the scores stabilize is key". The intended loop is that your coding agent reads the scores through the CLI and keeps pushing until they turn green.

Findings ([plugin findings API](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_api_plugins_trail-findings.md)) are structured records, not comments:

- each belongs to a *review* of one `head_sha`;
- each has a stable `client_id` (so a retry is idempotent), a severity, a confidence, a status (`open`, `resolved`, `dismissed`), and a required `status_reason` to resolve or dismiss it;
- each has a location at line, range, file or whole-change granularity, carrying `selected_text` so it stays attached as code moves;
- an optional `suggested_change` holds the fix;
- after a push, a finding on code that changed becomes **stale**, which "is separate from resolution": it keeps its status but drops out of the current lists.

Gates ([gates](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_trails_gates.md)) are declarative merge policy over that evidence: up to date with base, human approvals (a count, whether the author's counts, whether a push resets them), findings at or above a severity, and CI checks. Auto-merge has two rules worth noting. **Only a person can turn it on**; agents, plugins and service accounts cannot, and "a coding agent you run with your own login acts as you". It can be pinned to the reviewed commit (`expected_head_sha`, which returns 409 if the head moved). It also turns *itself off* with a named reason code when the conditions the person agreed to change: someone else pushed, the base changed, permission was lost, or it expired after 7 days.

**For yaks.** A Trail is roughly a yak (intent, notes, children for the changes) plus `verify:` (evals), `preflight` (gates) and `yaks land` (merge). yaks already has the bones, so the lessons are about shapes:

- *Findings.* [yaks-ec18](/yaks/yaks/ec/yaks-ec18.md) plans a review note kind. Entire's finding fields are a tested shape for it: severity; status with a required reason; a location carrying `selected_text`, which yaks's `code:` links and the symbol resolver ([yaks-2b9f](/yaks/yaks/2b/yaks-2b9f.md)) could anchor; and above all *stale is not resolved*. The same distinction already exists for doks (`verified:` against a pin, [yaks-6cf2](/yaks/yaks/6c/yaks-6cf2.md)).
- *Approval pinned to a commit.* "Code lands only on the human's say" is a skill rule here. Entire turns the equivalent into data: an approval recorded by a person, on a specific head, that lapses when someone else pushes. A yaks version would be an approval note carrying the sha, written by a human actor, that `yaks land` or `preflight` checks. Filed as [yaks-aeda](/yaks/yaks/ae/yaks-aeda.md). It depends on recorded authorship being reliable ([yaks-2c1c](/yaks/yaks/2c/yaks-2c1c.md)), which is the same problem Entire solves by asking "is this a person account?".
- *Eval history.* `yaks verify` records PASS/FAIL notes, so the history is already in the notes. Entire's point is to *show* the last few runs together, so a reader sees convergence rather than one green. That is a view over existing notes, not new data. Scores beyond pass/fail (a value with a polarity) only matter if yaks ever records review scores, and it should record them rather than compute them.

## The CLI's archaeology commands: blame, why, investigate

([investigate why code exists](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/learn_investigate-why-code-exists.md)) `entire blame <file> --line N` adds an attribution tag (agent, human or mixed), the agent and the checkpoint to each blamed line. `entire why src/main.js:279` answers in four lines: the line; then the tag, agent, model, checkpoint, session and commit; then the original prompt; then `Full context: entire checkpoint explain <id>`. `checkpoint explain --generate` writes an Intent/Outcome summary. `entire investigate` (a plugin) runs several agents over a seed document.

**For yaks.** That is the output shape [yaks-ff3c](/yaks/yaks/ff/yaks-ff3c.md) (`yaks blame`) should take: one screen that names the yak, its status and the decisive note, ending in the command that prints the rest. Progressive disclosure, built for an agent's context budget. The investigation flow (blame, then why, then a seed doc with the evidence, then a multi-agent read) is the archaeology workflow [yaks-64c4](/yaks/yaks/64/yaks-64c4.md) describes, and the seed doc is what a yaks research yak already is.

## Search

([search](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_search_overview.md)) Hybrid semantic and keyword search over checkpoints, commits, sessions and Trails, scoped to one repository or `--all-repos`, beside literal code search. `--json --compact` returns "a trimmed shape suited to agents", and a hit is then expanded with `checkpoint explain`. The homepage claims agents with search answered 81 of 90 history questions instead of 70, with under half the tokens. That is a vendor benchmark, but the *method* (a battery of history questions, scored with and without the tool) is the one the farm's eval yaks ([yaks-1c5c](/yaks/yaks/1c/yaks-1c5c.md)) and the knowledge-loop measures ([knowledge measures](/doks/research/knowledge-management-patterns-and-measures.md)) call for.

**For yaks.** `yaks find` and `yaks search` already cover the literal half. The lesson is the compact JSON for agents followed by a targeted expand. Semantic search needs an embedding index and a model, which is outside a single binary with a derived per-user index. A harness can bring that itself.

## entire-graph and entire-brain

([brain](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_brain_overview.md), [storage and sync](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_brain_storage-and-sync.md)) Graph is a local code graph, the same idea as Graphicle ([graphicle](/doks/research/graphicle.md)). Brain is a per-repository memory store. Memories have dotted path keys (`constraints.retry.policy`), and each keeps references to the branch, session and sources it came from. There is also a separate global store. Setup writes `.entire/agent-guide.md` and managed blocks in `AGENTS.md` and `CLAUDE.md`. The entry point for a task is `entire brain brief "<task>" --json`, which returns decisions, code locations and possible tests; `recall` and `remember` cover the rest. Extracting memories from past sessions uses a coding agent, so setup *asks first and defaults to no* (token cost, and data leaving the machine). `ENTIRE_BRAIN_NO_EGRESS=1` blocks every network call Brain controls. Sync is not git: hosted memory records go over HTTP, and the user's own commands take priority over queued background writes.

**For yaks.** Brain is the farm's doks-and-lessons loop with a different store, and it lands where the farm's memory research did ([agent memory and dreaming](/doks/research/agent-memory-dreaming.md)): memories cite their sources, and distilling sessions is an explicit, priced step. The one idea yaks lacks is a brief that starts from *a task in words* rather than a yak id. `yaks brief <id>` assembles a worker brief from one yak. A free-text form (`yaks brief "update the retry policy"`), running `yaks find` over doks, lessons and yaks and printing the few that match with their decisive lines, would serve the moment before a yak exists. Not filed; worth raising when `brief` is next touched.

## Dispatches

([dispatches](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_dispatches_overview.md)) A generated markdown update on recent agent work over chosen repositories, branches and a time window, for "a weekly engineering update", a stakeholder brief or a handoff. `--local` generates it with your own agent CLI rather than the server.

**For yaks.** The raw material already exists: `yaks log`, notes since T ([yaks-c9ee](/yaks/yaks/c9/yaks-c9ee.md)), session notes, release doks and the tick report. A dispatch is a skill-level prompt over `yaks log --since` for a family, not a command. Low priority.

## Plugins and the Agent Integration Protocol

There are three layers ([CLI plugin reference](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/cli-reference_plugin.md), [service plugins](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/guides_api_plugins_overview.md), [agent protocol lifecycle](/sources/2026/12/2026-12-22-4211bac7-entire-docs-36-selected-pages-as-markdown-trails/agents_agent-integration-protocol_lifecycle.md)):

- **CLI plugins** work like git subcommands: any `entire-<name>` on `$PATH` runs as `entire <name>`, with an index, and installs from a Git host are checked against the release's `checksums.txt`. Brain, Graph and Investigate all ship this way, so Entire's own features are plugins.
- **Agent integrations** are `entire-agent-<name>` executables that speak a small JSON protocol. `info` (startup), `detect` and `install-hooks` (enable), then on every hook `parse-hook` turns the agent's raw payload into one of a few events: SessionStart, TurnStart, TurnEnd, Compaction, SessionEnd, SubagentStart and SubagentEnd. Optional capabilities (transcript analyzer, token calculator, sub-agent awareness) unlock more calls. Each call has a 30-second timeout and no retries.
- **Service plugins** are hosted integrations installed on a project. They get short-lived tokens, webhooks (ref created, updated or deleted; change opened, updated, merged or closed; gates updated) and write APIs for checks, findings and deployments.

**For yaks.**

- *Git-style subcommands* are cheap and fit yaks: `yaks <name>` falling back to `yaks-<name>` on `$PATH` would let outside layers like Haks ([haks](/doks/research/haks-orchestration-layer.md)) or a tracker projection feel native without being bundled. Filed as [yaks-e4fa](/yaks/yaks/e4/yaks-e4fa.md).
- *Session-end hooks exist.* [yaks-2c45](/yaks/yaks/2c/yaks-2c45.md) left the session-note trigger manual because "no harness reliably offers one". Entire installs hooks with a SessionEnd event in eight agents (Claude Code, Codex, Cursor, Copilot CLI, OpenCode, Factory, Pi, Antigravity). Its docs also carry `session stop`, `doctor` and fixes for "a session stuck ACTIVE", so those hooks do not always fire. That supports a *nudge* (a SessionEnd hook that prints "this session wrote N yak notes and no session note"), not an automatic note. The protocol's event list is a ready vocabulary if yaks ever normalizes harness hooks.
- *The webhook list* is a catalogue of the events a yaks watcher ([scheduling](/doks/design/scheduling.md)) might mirror from a forge. Hosted plugins themselves are out of scope.

## Agent-facing surfaces

`entire agent-help` prints "the version written for coding agents" of the CLI's help, generated by the installed binary so it cannot drift from it. Entire also ships an MCP server (stdio and hosted) and skills. yaks reaches agents through bundled skills, the `--json` contract (`yaks api`) and the staleness nudge ([yaks-5c83](/yaks/yaks/5c/yaks-5c83.md)). `agent-help` is another answer to the version skew between skill and binary that [yaks-5c83](/yaks/yaks/5c/yaks-5c83.md) handles; yaks's bundled skills already ride with the binary, so nothing to file.

## Validation: where Entire chose what yaks chose

- A separate repository for the agent record (Entire's "checkpoint remote") is `git config yaks.farm`. Keeping it local is `yaks private` ([yaks-85bb](/yaks/yaks/85/yaks-85bb.md)).
- Shared settings plus a git-ignored personal override (`.entire/settings.json` and `.local.json`), with the merge rule per key documented, parallels the farm config cascade.
- A tiny lifecycle status with derived phases is the yaks state machine.
- Sharded storage paths are yaks's schema 11 shards.

## Open questions

- [ ] Is a Trail ever written to git (an export, a ref), or only kept in the service? The docs and API show only service objects.
- [ ] Do Entire's SessionEnd hooks fire reliably enough in Claude Code and Codex to drive a yaks session-note nudge? A test with Entire installed would answer it.
- [ ] Would an Entire user want yaks to read `Entire-Checkpoint` trailers (`yaks commits` showing the checkpoint beside the yak)? Cheap interop if anyone runs both.
