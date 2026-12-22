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

# Entire MCP Server

> Give any MCP-capable agent access to your trails, changes, findings, history, and agent transcripts on Entire.

The Entire MCP server lets your agent work with trails, review changes, and look up the history behind code. It works with clients that support [MCP](https://modelcontextprotocol.io) OAuth, including Claude Code, Codex, ChatGPT, and Claude.ai.

[Connect your client](https://docs.entire.com/guides/mcp/connect.md) to the global endpoint or a jurisdiction-pinned endpoint. The [use cases](https://docs.entire.com/guides/mcp/workflows.md) show what you can ask your agent to do, including how to review a change from a web client without a local checkout.

Agent history, transcripts, and session context in handoffs are available for work captured by the hooks installed by [`entire enable`](https://docs.entire.com/cli-reference/enable).

## How It Fits Together

The server offers three kinds of things to your agent:

* **[Tools](https://docs.entire.com/guides/mcp/reference.md#tools):** 28 tools across nine toolsets, all enabled by default on the hosted server. Every tool acts only on Entire and returns typed output.
* **[Resources](https://docs.entire.com/guides/mcp/reference.md#resources):** Large records, such as transcripts and handoffs, are returned as URIs. They enter the agent's context only when it reads them.
* **[Skills](https://docs.entire.com/guides/mcp/reference.md#skills):** Entire's agent workflows, such as starting work, getting a change through review, and continuing a handoff, which the agent loads when a task calls for them.

Tools act with your [Entire permissions](https://docs.entire.com/guides/mcp/permissions-and-residency.md).

## Continue With

> [card] [Connect a Client](https://docs.entire.com/guides/mcp/connect.md)
>
> Add the server to Claude Code, Codex, or another MCP client.

> [card] [Use Cases](https://docs.entire.com/guides/mcp/workflows.md)
>
> See what agents can do with the server.

> [card] [Permissions and Residency](https://docs.entire.com/guides/mcp/permissions-and-residency.md)
>
> Understand permissions, confirmation, and where the server sends requests.

> [card] [Reference](https://docs.entire.com/guides/mcp/reference.md)
>
> Browse every tool, resource, and skill.
