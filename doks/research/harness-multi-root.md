---
type: topic
title: Which open-source agent harnesses handle several directories natively? (Gemini CLI, Qwen Code, Codex, opencode and others)
created: '2027-01-01T21:30:27Z'
tags:
- research
- agent
description: 'Read before choosing or switching a coding-agent harness for multi-repository work: what Gemini CLI, Qwen Code, Codex, opencode, Vibe, Goose, Cline and others actually do with several directories, with file-level evidence.'
---

Which open-source coding-agent harnesses handle a session over several directories or repositories natively, instead of leaving it to
an extension? Asked after [pi-multi-farm](/doks/design/pi-multi-farm.md) found that Pi keeps one directory per session and that its
maintainer's answer to "add directories" is "do it as an extension". Method: shallow clones at the dates and commits below, read with
`git grep`; GitHub issues, discussions and PRs read through `gh`; docs fetched. **Nothing was installed or run**, so every "the model
is told" below is from code.

## The answer

| Harness | Licence, stars | Add directories in the CLI/TUI | Model told | Instructions (`AGENTS.md` etc.) from the extra dirs | ACP `additionalDirectories` | A plugin can see the roots | Maintainers |
|---|---|---|---|---|---|---|---|
| **Gemini CLI** (`google-gemini/gemini-cli`, 4b0312c, 2026-12-30) | Apache-2.0, 110k | `--include-directories`, `/directory add` and `show`; core `WorkspaceContext` with `addDirectory`, `setDirectories` and **`onDirectoriesChanged`** | **Yes**: the environment context lists every "Workspace Directories" entry and each folder structure | **Yes**: `GEMINI.md` memory is discovered across every workspace directory (trusted folders) | **No**: the ACP server advertises only `close` | **MCP servers**: `roots/list` answers *all* dirs and `notifications/roots/list_changed` fires on change. Hooks get `cwd` only; the SDK exposes nothing | Shipped in core (mid-2025); IDE multi-root closed completed |
| **Qwen Code** (`QwenLM/qwen-code`, a Gemini fork, f9b7b78b) | Apache-2.0, 32k | As Gemini, plus runtime **`/add-dir`** with a trust selector | As Gemini (inherited) | As Gemini | **Yes** in the new `packages/harness` server (new, resume, load, fork; advertises the capability); the older `acp-integration` does not | As Gemini (inherited; not separately run) | Fast-moving; two ACP code paths in flux |
| **Codex CLI** (`openai/codex`, cfbdbdc, 2026-12-28) | Apache-2.0, 141k | `--add-dir` at startup only. App-server protocol: **thread-scoped `workspace_roots`**, replaceable on thread start/resume/fork and per turn, returned in responses; permission profiles name `:workspace_roots` | **Yes**: a permission-message template takes `Roots: {{ roots }}` | **No**: `AGENTS.md` walks up from cwd only | No native ACP (an external adapter) | Through the app-server protocol only; MCP `ListRoots` is routed through a request path, answer not checked | `/add-dir` mid-session (#11747, 58 👍) and "Multi-repo support" (#11956, 57 👍) open, **no maintainer replies**; per-repo `AGENTS.md` (#38065, #38372) open; the VS Code team is integrating the app-server and asks for multi-root discovery |
| **opencode** (`anomalyco/opencode`, 02b2f38c, 2027-01-01) | MIT, 239k | **None in the TUI/CLI.** ACP `additionalDirectories` becomes session metadata plus `external_directory` allow-rules, copied to child sessions. An experimental `cd` tool (flag `devices`) moves the session cwd and loads that directory's `AGENTS.md` | **No**: the environment block names one working directory | Only for a `cd` target | **Yes**, natively (`opencode acp`; advertises the capability) | Not found; the list is session metadata under `opencode.acp.additionalDirectories`. MCP roots: one (its directory) | #1543 (152 👍): a maintainer said in Oct 2025 "one of the features that we want + need" and "the main question is the UX"; **closed NOT_PLANNED Apr 2026**. The Desktop request (#61218) is open with no reply. A Rust CLI is in preview |
| **Mistral Vibe** (`mistralai/mistral-vibe`, 62b3b08) | Apache-2.0, 5.9k | `--add-dir`; `workspace_roots` feeds its sandbox and session projection | Not checked | Not checked | Forwards the field but does **not** advertise the capability | Not found | Not checked |
| **Goose** (`aaif-goose/goose`, 9bbd813) | Apache-2.0, 58k | **No.** `additionalDirectories` appears only in a generated ACP schema and generated TS types | n/a | n/a | Schema only, no handling found | MCP roots: one (`working_directory`) | One multi-root request (#12816), closed |
| **Cline** (`cline/cline`, 9989d14) | Apache-2.0, 72k | VS Code extension: multi-root workspaces. **CLI: `isMultiRoot: false` hard-coded** | n/a | n/a | No | Its hook payload has a `workspaceRoots` list, which the CLI fills with the cwd alone | Multi-root toggle was removed and re-requested in VS Code (#10214) |
| **Crush** (`charmbracelet/crush`, 0d54aac) | **Functional Source License** (not OSI open source), 30k | None found | n/a | n/a | No | No | No request found |
| **Aider** (`Aider-AI/aider`, 5dc9490, last commit 2026-05-22) | Apache-2.0, 51k | None by design (one git repo) | n/a | n/a | No | No | "Adding multiple repos to chat" (#339) open since Nov 2023 |
| **OpenHands**, **Continue**, **Kilo Code** | MIT / Apache / MIT | Nothing found in the CLI code (Kilo is an older opencode fork) | | | No | No | Not examined beyond the code search |

**Closed source, for reference.** *Claude Code*: `--add-dir`, `/add-dir`, `permissions.additionalDirectories`, `/cd`, and a **`DirectoryAdded`
hook event** (fired on `/add-dir` or the SDK's `register_repo_root`, with `directory` and `source`; startup `--add-dir` directories are
"covered by `SessionStart`"). *GitHub Copilot CLI* (the repo is a changelog and installer): `/add-dir`, `--add-dir`, `/list-dirs`,
folder access saved across `/clear`, `/new`, `/resume` and `/restart`. *T3 Code* is a desktop, web and mobile control plane (its `t3`
command starts a server and opens the web app), not a TUI, but an ACP **client**: its Claude adapter maps `--add-dir` into `additionalDirectories`.

## Why Delta fits Claude Code and not Pi

Delta's plugins cover exactly two harnesses (`delta-plugins/pi` and `zed-industries/delta-claude`). The Claude plugin is built on the
harness's own primitives: it **subscribes to the `DirectoryAdded` hook** (`hooks/register.tsx:287`) so that accepting `/add-dir`
*automatically adds that checkout to the Delta thread*, and when a thread is joined in Desktop it prints the `/add-dir` command to run for
each worktree. Its README notes that startup `--add-dir` is not recorded. Pi has neither a native add-dir nor an event, so the Pi plugin
keeps its own list behind `/delta-attach`, invisible to the agent and to other extensions (see pi-multi-farm). Delta's multi-repository
design assumes a harness where adding a directory is a native, observable act.

## What it means

- Of the open-source harnesses with a real CLI/TUI, **Gemini CLI** (and Qwen Code) is the one that treats several directories as a core
  concept end to end: one observable root set, told to the model, instructions from every root, tools that span them, and MCP roots for
  every root. **Codex** has the most complete *protocol* (settable thread roots, sandbox, model told) but lacks mid-session add, per-root
  instructions and maintainer engagement. **opencode** wants it and has the ACP plumbing, but nothing a TUI user can do and a closed
  NOT_PLANNED on its biggest thread.
- None of the open-source ones gives a *plugin* the list with a change event, except through MCP roots on Gemini. Claude Code's `DirectoryAdded`
  hook is the only first-class answer, and it is closed source.
- For yaks, MCP `roots/list` is a harness-independent way to learn the roots (every root on Gemini, one on opencode, Goose and Pi).

## Not verified

- Nothing was run: no harness was installed, so persistence across resume, the actual prompt text and the TUI behaviour are from code and docs.
- Gemini's ACP and hooks were read at one commit; Gemini's `/directory` persistence across `--resume` was not checked.
- Vibe's model-facing text and instruction loading, Kilo, OpenHands and Continue were only screened with code search.
- Codex's `Roots: {{ roots }}` template was seen, not the rendered message.
- Star counts and dates are GitHub's on 2027-01-01.
