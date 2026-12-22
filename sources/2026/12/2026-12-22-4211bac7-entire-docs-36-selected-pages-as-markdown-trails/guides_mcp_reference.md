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

# Entire MCP Reference

> Tools, resources, and skills for the Entire MCP server.

## Tools

All 28 tools across the nine toolsets are enabled by default on the hosted server. Tools act on Entire and return structured output. For repository, trail, and change inputs, you can use Entire URLs. Repository inputs also accept paths such as `gh/acme/widget`.

Write tools are marked as **Write** below. The server also marks `change_approve`, `change_merge`, and `api_write` as destructive so clients can use those annotations when deciding whether to prompt you.

| Toolset | Tool | What it does |
| - | - | - |
| `context` | `entire_context` | Reports which Entire account you're signed in as and whether the endpoint is global or pinned. |
| `trails` | `trail_list` | Lists trails for a project. Omit the project to see trails that involve you across projects. |
| `trails` | `trail_get` | Returns a trail's plan, its changes across repositories, their gate states, and the trail's resource URI. |
| `trails` | `trail_create` | **Write.** Creates a trail to track a plan. |
| `trails` | `trail_update` | **Write.** Updates a trail's plan. |
| `trails` | `trail_add_change` | **Write.** Opens a branch as a change on a trail, including in another repository. |
| `changes` | `change_get` | Returns a change's details and gate state. |
| `changes` | `change_wait` | Waits for a change's gates or mergeability to change. |
| `changes` | `change_update` | **Write.** Marks a change ready or draft, retargets its base branch, or renames it. |
| `changes` | `change_review` | **Write.** Restarts a stalled review. A review that hasn't appeared after ten minutes is considered stalled. |
| `changes` | `handoff_get` | Returns the plan, gates, open findings, and recent session context for continuing a change. |
| `review` | `finding_list` | Lists findings and filters by `open`, `resolved`, or `dismissed`. A separate stale flag indicates the code has moved since the finding was made. |
| `review` | `finding_resolve` | **Write.** Resolves or dismisses a finding with a reason. Dismiss a finding only when it is wrong. |
| `review` | `review_publish` | **Write.** Posts findings anchored to files and lines, with suggested patches, in one all-or-nothing call. |
| `history` | `search` | Use `kind=history` to search checkpoints, commits, and agent sessions by meaning, or `kind=code` to find exact text in repository files. |
| `history` | `checkpoint_get` | Returns checkpoint details, including the agent, model, and first prompt behind a commit. |
| `history` | `transcript_read` | Reads an agent session's transcript. |
| `history` | `history_for` | Returns the commits that changed a file, the agent sessions behind them, and a transcript URI. |
| `git` | `repo_get` | Returns repository details. |
| `git` | `file_read` | Reads a file from a repository. |
| `git` | `tree_list` | Lists files and directories in a repository. |
| `git` | `commit_list` | Lists repository commits. |
| `git` | `compare` | Compares two Git refs to show what changed. |
| `api` | `api_search` | Finds operations in the [Entire API](https://docs.entire.com/guides/api/getting-started.md). |
| `api` | `api_read` | Calls a read operation in the Entire API. |
| `merge` | `change_approve` | **Write.** Approves the change's head commit after you confirm. |
| `merge` | `change_merge` | **Write.** Merges the change after you confirm. |
| `api_write` | `api_write` | **Write.** Calls documented write operations subject to your Entire permissions. The tool blocks administrative operations for members, access grants, billing, service accounts, plugins, gates, and repository settings, even for administrators. Use `change_approve` to approve, `change_merge` to merge, and `git push` to move branches. |

See [merge and approval confirmation](https://docs.entire.com/guides/mcp/permissions-and-residency.md#merge-and-approval-confirmation) for how the server asks you to confirm those actions.

Over HTTP, `change_wait` returns within about eight seconds. While `done` is false, the agent passes the response's `cursor` as `since` on the next call. When nothing changes, the reply lists only the gates that are pending or blocking the merge.

## Resources

Tools return the URIs of these resources instead of their contents, so large records enter the agent's context only when it reads them.

| URI template | Contents |
| - | - |
| `entire://repos/{repo}/sessions/{session}/transcript{?page}` | An agent session's conversation, 40 messages a page |
| `entire://repos/{repo}/checkpoints/{checkpoint}/transcript{?page}` | The sessions behind a checkpoint |
| `entire://repos/{repo}/changes/{number}/handoff` | A change's handoff, as `handoff_get` returns it |
| `entire://trails/{forge}/{project}/{trail}` | A trail's plan and its changes |

`{repo}` is a repository ID, as tools return it.

## Skills

The server serves Entire's agent workflows as skills, using the MCP Skills extension (`io.modelcontextprotocol/skills`, beta). A client lists them with `skills/list` and loads one when a task calls for it.

| Skill | Use it for | Needs |
| - | - | - |
| `starting-work` | Checking whether an agent already tried a task, then planning it on a trail | `search`, `trail_create`, `trail_get` |
| `change-review` | Getting a change through its gates: findings, checks, and waiting. Also for reviewing someone else's change. | `change_get`, `finding_list`, `finding_resolve`, `change_wait` |
| `session-handoff` | Continuing a change another agent or session started | `handoff_get`, `transcript_read` |
| `code-history` | Learning why code is the way it is before changing it | `file_read`, `history_for`, `transcript_read` |

Each skill is also an ordinary resource at `skill://entire.com/<name>/SKILL.md`, so a client without the Skills extension can still read it.

## Client Support

| Feature | Claude Code | Codex |
| - | - | - |
| OAuth sign-in | Authenticate from `/mcp` | Run `codex mcp login entire` |
| Resources | Use an `@`-mention or ask the agent to read a resource | Ask the agent to list or read a resource |

See [Connect a Client](https://docs.entire.com/guides/mcp/connect.md) for OAuth setup in Claude.ai and ChatGPT.

## Continue With

> [card] [Use Cases](https://docs.entire.com/guides/mcp/workflows.md)
>
> See how agents combine these tools.

> [card] [Permissions and Residency](https://docs.entire.com/guides/mcp/permissions-and-residency.md)
>
> See when tools require your confirmation.
