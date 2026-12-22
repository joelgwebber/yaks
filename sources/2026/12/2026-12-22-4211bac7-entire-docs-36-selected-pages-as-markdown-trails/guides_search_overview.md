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

# Search Overview

> Query the code across your repositories and the commits, sessions, and agent work that produced it.

[Why is our code like this? Agentic Search on Entire](https://www.youtube.com/embed/_KbttuMF-pE)

Agentic Search answers questions about your code and the work that produced it. One query returns the commits and sessions behind a change alongside the matching code.

Search runs on a dual engine:

* **Semantic search** matches meaning and keywords across commits and sessions, surfacing the reasoning behind a change.
* **Code Search** finds literal text such as function names, error messages, and configuration keys. It matches the text literally. When you open a matching file in entire.com, the code viewer lists the file's definitions and shows where each one is used.

[entire.com](https://docs.entire.com/guides/search/search-in-entire-com.md) searches every repository you can access. The [Entire CLI](https://docs.entire.com/guides/search/search-in-cli.md) starts with the current repository and widens with `--repo` or `--all-repos`.

Search reads Entire's indexes, not your local working tree. See [What Is Indexed and When](https://docs.entire.com/guides/search/what-is-indexed.md) for what it covers and when new work shows up.

[https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/de5901e4fdd843fa7fd64f3598709505/iframe?muted=true\&preload=true\&loop=true\&autoplay=true\&poster=https%3A%2F%2Fcustomer-0x5hsk8lh27fm00g.cloudflarestream.com%2Fde5901e4fdd843fa7fd64f3598709505%2Fthumbnails%2Fthumbnail.jpg%3Ftime%3D%26height%3D600\&controls=false](https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/de5901e4fdd843fa7fd64f3598709505/iframe?muted=true\&preload=true\&loop=true\&autoplay=true\&poster=https%3A%2F%2Fcustomer-0x5hsk8lh27fm00g.cloudflarestream.com%2Fde5901e4fdd843fa7fd64f3598709505%2Fthumbnails%2Fthumbnail.jpg%3Ftime%3D%26height%3D600\&controls=false)

## Benefits of Using Search

* Ask why code is the way it is and get the commit, session, and prompt behind it, not just the lines that changed.
* Find precedent in repositories your agent has never cloned.
* Answer in fewer turns than cloning and grepping take, leaving more context window for the task.
* Find literal source text across your repositories in one query.

We benchmarked those claims. On nine engineering-history questions from our own repositories, run ten times each, an agent with Search answered 81 of 90 correctly. The same agent working from full Git history and the GitHub CLI answered 70 of 90, using more than twice the tokens and twice the steps.

These questions come from our own history rather than a public corpus. The harness, tasks, grading, and per-run results are at [entireio/searchmark](https://github.com/entireio/searchmark), so you can rerun it against your own organization.

## How to Use Search

| Surface | Semantic search | Code Search |
| - | - | - |
| [entire.com](https://docs.entire.com/guides/search/search-in-entire-com.md) | Use the [**Commits** and **Sessions**](https://docs.entire.com/guides/search/search-in-entire-com.md#review-results) tabs. | Use the **Code** tab. |
| [Entire CLI](https://docs.entire.com/guides/search/search-in-cli.md) | Run `entire search "QUERY"`. | Run `entire search --code "TEXT"`. |

See [Use Search with Your Coding Agent](https://docs.entire.com/guides/search/search-from-your-agent.md) for the Skill that runs these queries on your agent's behalf.

To find the intent behind past work and the changes that matched your query, search Trails from the [CLI](https://docs.entire.com/guides/search/search-in-cli.md#find-trails) or [Entire MCP server](https://docs.entire.com/guides/mcp/workflows.md#find-past-trails).

## Continue With

> [card] [Search in entire.com](https://docs.entire.com/guides/search/search-in-entire-com.md)
>
> Use semantic search and Code Search from the Search page.

> [card] [Search in the CLI](https://docs.entire.com/guides/search/search-in-cli.md)
>
> Search past work or indexed code from your terminal.

> [card] [Use Search with Your Coding Agent](https://docs.entire.com/guides/search/search-from-your-agent.md)
>
> Let an agent find relevant commits and sessions.

> [card] [Search Past Work and Code](https://docs.entire.com/learn/search-past-agent-work.md)
>
> Practice both kinds of search with one guided tutorial.

> [card] [What Is Indexed and When](https://docs.entire.com/guides/search/what-is-indexed.md)
>
> Check what Search can find and when new work becomes available.

> [card] [Search Troubleshooting](https://docs.entire.com/guides/search/troubleshooting.md)
>
> Fix login, indexing, scope, and query issues.
