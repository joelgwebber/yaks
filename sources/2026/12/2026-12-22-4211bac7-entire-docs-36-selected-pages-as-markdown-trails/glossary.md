---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://docs.entire.com/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://docs.entire.com/llms.txt
> Use this file to discover all available pages before exploring further.

# Glossary

> The vocabulary Entire uses across the CLI, the web interface, and this documentation.

35 terms

| Glossary term | Definition |
| - | - |
| **Agent** | An AI coding assistant connected to Entire, such as [Antigravity CLI](https://docs.entire.com/agents/antigravity.md), [Claude Code](https://docs.entire.com/agents/claude-code.md), [Codex](https://docs.entire.com/agents/codex.md), [Copilot CLI](https://docs.entire.com/agents/copilot-cli.md), [Cursor](https://docs.entire.com/agents/cursor.md), [Factory](https://docs.entire.com/agents/factory-droid.md), [OpenCode](https://docs.entire.com/agents/opencode.md), or [Pi](https://docs.entire.com/agents/pi.md). On entire.com, a project Agent is also a review job with a trigger, a model, and a signal. See [Agents](https://docs.entire.com/guides/trails/agents.md). |
| **Agent run** | One execution of an agent inside a session. Entire compares your work before each run with the agent's changes so line attribution can stay accurate. |
| **Checkpoint** | A save point for your work. Entire creates checkpoints around agent activity and links committed ones to Git commits. |
| **Checkpoint ID** | The identifier for a checkpoint, shown in the CLI and entire.com. The format follows the [storage backend](#checkpoint-storage-backend): ref-based storage, the default, uses a 26-character time-sortable ULID such as `01KVBJCWYA4YW6J5M9GP655HZN`; branch-based storage uses 12 hexadecimal characters such as `8a513f56ed70`. |
| **Checkpoint linking** | The connection between a Git commit and the Entire checkpoint that captured the session context behind it. |
| **Checkpoint ref** | The Git ref that holds one checkpoint under the ref-based backend, at `refs/entire/checkpoints/<shard>/<id>`. List them with `git for-each-ref refs/entire/checkpoints/`. |
| **Checkpoint remote** | A Git remote that holds checkpoint metadata separately from your code remote. By default, Entire pushes checkpoint metadata to your code remote. |
| **Checkpoint storage backend** | How Git organizes checkpoints in your repository. `git-refs` writes one [checkpoint ref](#checkpoint-ref) per checkpoint and is the default for repositories enabled with CLI 0.10.0 or later. `git-branch` writes all of them to the [checkpoints branch](#checkpoints-branch). See [Session Storage](https://docs.entire.com/guides/checkpoints/checkpoint-storage.md). |
| **Checkpoints branch** | The Git branch where Entire stores checkpoint and session metadata under the branch-based backend. Entire names the branch `entire/checkpoints/v1`. |
| **Code Search** | A literal search over the text of tracked files on a repository's indexed branch, returning the files and lines that contain a match. Run `entire search --code`, or open the **Code** tab in entire.com. |
| **Commit trailer** | Structured metadata that Entire appends to a Git commit message. On your own commits, Entire adds only the [`Entire-Checkpoint`](#entire-checkpoint) trailer. |
| **Committed checkpoint** | A checkpoint that Entire has linked to a Git commit and written to checkpoint storage. |
| **Dispatch** | A markdown summary of recent agent work across one or more repositories, branches, and time windows. |
| **Entire CLI** | The command line tool that records sessions, creates checkpoints, links commits, and syncs metadata. |
| **entire.com** | The web interface for searching and browsing repositories, sessions, checkpoints, dispatches, and agent activity captured by Entire. |
| **Entire Repository** | A Git repository that EntireDB serves. Entire can host the repository or connect it to an upstream GitHub repository through one or more mirror placements. |
| **Entire-Checkpoint** | A commit trailer that records the checkpoint ID associated with a commit. |
| **Finding** | A single issue a review [Agent](https://docs.entire.com/guides/trails/agents.md) or [runner](https://docs.entire.com/glossary.md#runner) raises against a branch or [trail](https://docs.entire.com/glossary.md#trail), such as a bug, a regression, or a missing test. When the repository's Findings [gate](https://docs.entire.com/guides/trails/gates.md) is on, open findings at or above its severity threshold block the change from merging until you resolve or dismiss each one. |
| **Line attribution** | Entire's calculation of how many changed lines in a commit came from the agent and how many came from a human. |
| **Metadata** | Structured data Entire records about sessions and checkpoints, including timestamps, agent type, token usage, attribution, and configuration. |
| **Mirror** | A copy of a repository on Entire's Git network in a region of your choice. A GitHub repository mirror keeps GitHub as the upstream while Entire serves Git traffic through one or more regional placements. A regional mirror of a repository hosted on Entire forwards pushes to the repository's primary region. See [Repositories](https://docs.entire.com/guides/repositories/repository.md). |
| **Mirror placement** | A copy of a repository on one EntireDB cluster: a GitHub-backed mirror, or a regional replica of a repository hosted on Entire. Each placement has its own cluster, status, and `entire://` URL. |
| **Nested session** | A child session created when an agent spawns another agent or sub-agent during the same body of work. |
| **Plugin** | An executable named `entire-<name>` on your `$PATH` that adds a command to the Entire CLI. Running `entire <name>` dispatches to it. Distinct from a [skill](https://docs.entire.com/glossary.md#skill), which teaches an agent to use Entire in natural language. |
| **Repository object** | The control-plane record that identifies an Entire Repository and stores metadata such as its owning project, visibility, and placement information. The `entire repo` commands manage these objects. |
| **Runner** | A config-driven job that runs an AI coding agent in an isolated cloud sandbox against a branch or [trail](https://docs.entire.com/glossary.md#trail). You define runners per repository in `.entire/runners/`. They produce automated review comments, summaries, scores, and findings. Project [Agents](https://docs.entire.com/guides/trails/agents.md), configured on entire.com, are the newer way to review changes and run beside runners. |
| **Search** | Entire's search over every indexed repository you can access, covering both [semantic search](#semantic-search) and [Code Search](#code-search) so one query returns the code and the work behind it. See the [Search overview](https://docs.entire.com/guides/search/overview.md). |
| **Semantic search** | A search over indexed Entire history that matches by phrase, meaning, or agent context rather than by exact words, returning related commits and sessions. Its literal counterpart is [Code Search](#code-search). |
| **Session** | A complete interaction with an AI coding agent from start to finish. Sessions include prompts, responses, code changes, checkpoints, token usage, metadata, and line attribution. |
| **Session context** | The prompts, responses, tool activity, code changes, and metadata that explain what happened during a session. |
| **Shadow branch** | A temporary local branch that holds checkpoints during active sessions. Entire names shadow branches like `entire/<commit>-<worktree>` and does not push them to remote repositories. |
| **Skill** | A reusable workflow that helps an agent use Entire history, checkpoints, and session context for a specific task. |
| **Token usage** | Counts of input tokens, output tokens, cache creation tokens, cache reads, and API calls recorded for a checkpoint or session. |
| **Trail** | Entire's unit of work, from one intent to shipped code. A trail can span several repositories. Each branch you link to a trail is a [change](https://docs.entire.com/cli-reference/trail.md#trails-and-changes) with its own review requirements. Changes that depend on each other can [merge as a stack](https://docs.entire.com/guides/trails/stacked-changes.md#merge-a-stack). A trail groups that intent, the [checkpoints](https://docs.entire.com/glossary.md#checkpoint) recorded along the way, and a rolled-up summary and report. Teams review the trail instead of the raw diff. |
| **Worktree ID** | An opaque identifier Entire puts in a shadow branch name to tell active worktrees apart. |

No glossary terms match your filter.
