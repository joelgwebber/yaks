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

# Entire-Generated Files

> Decide which Entire-generated files belong in Git and which should stay on your machine.

Entire creates a small set of repository files for configuration, redaction rules, diagnostics, and local runtime state.

Commit files that define shared project behavior. Keep personal overrides, logs, temporary files, and machine-local state out of Git.

## Commit or Keep Local

| Path | Commit? | Use for |
| - | - | - |
| `.entire/settings.json` | Yes, when Entire is part of the project | Shared project settings, such as checkpoint storage, team redaction rules, and default repository behavior |
| `.entire/.gitignore` | Yes | Keeping local Entire files out of normal commits |
| `.entire/redactors/` | Yes, for shared rule packs | Team redaction rules that should apply to everyone working in the repository |
| `.entire/settings.local.json` | No | Personal overrides, debug logging, private rules, and machine-specific settings |
| `.entire/redactors/local/` | No | Personal redaction rule packs |
| `.entire/logs/` | No | Local diagnostic logs |
| `.entire/tmp/` | No | Temporary runtime files |
| `.entire/metadata/` | No | Local metadata generated while Entire runs |
| `.entire/runners/` | Yes | Trail runner configs for this repository. See [`entire runner`](https://docs.entire.com/cli-reference/runner) |
| `.entire/agent-guide.md` | Yes | Agent workflow guide written by Graph setup. See [Set Up Graph](https://docs.entire.com/guides/graph/set-up-graph.md) |
| `.entire/worktrees/` | No | Worktrees created by `entire trail checkout --worktree`. Entire adds this path to your repository's root `.gitignore` when there is one |
| `.entire/investigate.local.json` | No | Settings for the `entire investigate` plugin |
| `.git/entire-sessions/` | No | Local session state. Lives in the Git directory, outside the working tree |

If you are trying Entire locally before adopting it for the project, keep `.entire/settings.json` local until the team decides to share Entire configuration.

## Files Stored Elsewhere

Checkpoint data is not committed from your working tree. Entire stores checkpoint metadata in Git refs under `refs/entire/checkpoints/`, or on the `entire/checkpoints/v1` branch for repositories on the branch backend, in your code repository or in a configured checkpoint remote. See [Where your data lives](https://docs.entire.com/security.md#where-your-data-lives).

Entire has no global settings file. Clone preferences saved by `entire review` setup live at `.git/entire/preferences.json`.

Agent hook files live in agent-specific folders, such as `.agents/`, `.claude/`, `.codex/`, and `.cursor/`.
