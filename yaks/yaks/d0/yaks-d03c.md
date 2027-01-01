---
id: yaks-d03c
title: 'Pi integration: Deal with multiple farms'
status: shaving
type: feature
priority: 3
created: '2026-12-31T17:09:00Z'
tags:
- pi
---

I'm noticing a few cases where the pi integration doesn't seem to be multi-farm aware:
- Auto-completion
- /yaks opens only a single farm
- Yak updates only pull from a single farm

Open questions:
- How does the Pi extension know about farms? Is that just the cwd, or is there metadata in its environment it uses?
- Does Pi itself have an affordance for multiple "projects" or source repos mapped into a thread?
- What does the Delta plugin do when you `/delta-attach` a new project? Is this reflected in Pi's native environment?

#### 2026-12-31T17:11:05Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-31T17:17:01Z

*pi-yaks*

Research done; findings and a proposal are in /doks/design/pi-multi-farm.md. Short answers to this yak's questions:
1. the extension knows farms only through ctx.cwd and git discovery, so it is off in a workspace folder (verified in real Pi in ~/src/fs/subtext);
2. Pi has no multi-project affordance: one directory per session, never changed, plus tool_call events whose path args show which repos the agent touches;
3. /delta-attach records the repo in Delta's own state and leaves Pi's cwd alone; nothing reaches other extensions (no event, no env, only the thread URL in the transcript), and an extension command cannot be observed via the input event.

Proposal: farms in play = cwd's farm + farms under a workspace cwd + farms the agent touches + an explicit list, every read as YAKS_DIR=<farm_path>; no yaks change is required for a first cut. Needs Joel's five decisions (see the dok) and, to settle Delta's joined-thread behavior, one run of the probe at target/pi-research/multi-farm/probe.ts beside delta-pi. Nothing implemented.

#### 2027-01-01T18:35:06Z

*Joel Webber*

Related [design dok](doks/design/pi-multi-farm.md).

#### 2027-01-01T19:44:38Z

*pi-yaks*

Wider research done (Joel's four questions): answers and the restructured proposal are in /doks/design/pi-multi-farm.md, with three sources saved. Headlines: (1) nothing tells the agent attached repos exist, and Pi never loads AGENTS.md or skills from a child or sibling, so it works in them blind; (2) /delta-detach with no argument is the list command; (3) five patterns exist (add-dir, virtual cwd, session hop, repo-as-tool-argument, peer session per repo), none standard; (4) multi-agent extensions converge on worktree isolation of one repo and one session per directory, none spans several repos in one session. The standard-shaped answer is ACP's Completed RFD additionalDirectories (cwd primary + ordered list), matching Claude Code, Codex, Gemini, MCP roots; Pi and Delta use none of it. Recommendation: option B (one primary farm + an 'elsewhere' attention segment + open any farm's yak by id + name other farms to the agent) on a small roots module, plus two upstream asks. Waiting on Joel.

#### 2027-01-01T20:26:34Z

*pi-yaks*

Probe run (real Pi + delta-pi, throwaway repos, private share, cleaned up) and upstream survey done; everything is in /doks/design/pi-multi-farm.md ('Update 2027-01-01'). Key facts: (1) attaching changes nothing Pi-visible: the system prompt is the same size before/after and the agent says it cannot tell which repos are attached; ctx.cwd never moves; only 'delta worktree list --json' (machine-wide) changes. (2) A joined multi-repo thread gives cwd = ~/Library/Application Support/delta/thread-mounts/<id> holding SYMLINKS to linked git worktrees (<repo>/.delta/worktrees/<id>/<name>); yaks resolves the same farm from them, but a checkout-table match fails and a readdir scan must follow symlinks. (3) Pi does not speak ACP; its 'agent' in ACP is the third-party svkozak/pi-acp, and the adapters handle additionalDirectories three different ways (ignore / prompt-only / full in-process confinement), none publishing the list. (4) Nothing in Pi's tracker asks for additional directories; the maintainer declined native ACP twice (#175, PR #836; discussion #4444 open with no reply) and says context/skills additions belong in extensions. Plan: a pi.events convention among the packages that own a list, core only later. Waiting on Joel.

#### 2027-01-01T21:30:41Z

*pi-yaks*

Harness survey (Joel's 'has anyone not punted?'): /doks/research/harness-multi-root.md. Gemini CLI (and fork Qwen Code) treat several directories as a core concept end to end (observable root set, told to the model, GEMINI.md from every root, MCP roots for all); Codex has the most complete protocol (thread-scoped workspace_roots) but no mid-session add or per-root instructions and silent maintainers; opencode has ACP plumbing only (its 152-thumb thread closed NOT_PLANNED). Delta's own Claude Code plugin is built on Claude Code's /add-dir + DirectoryAdded hook, which Pi lacks: that is why Pi fits Delta poorly. Nothing was run; all from code and docs.
