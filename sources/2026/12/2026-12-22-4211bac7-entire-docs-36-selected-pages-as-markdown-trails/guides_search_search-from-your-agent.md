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

# Use Search with Your Coding Agent

> Ask your coding agent to search past work and indexed source code instead of running the queries yourself.

After you install the `search` Skill, ask your coding agent to find past work or locate text in indexed source files in your own words.

Describe what you are looking for, and the Skill chooses the appropriate search, reviews the results, and summarizes the most relevant matches.

## Before You Start

Install the Skill in the environment where your agent runs, and [log in to Entire](https://docs.entire.com/cli-reference/login.md) there:

```shell theme={null}
npx skills add https://github.com/entireio/skills --skill search
```

Install version 0.7.2 or later of the [Entire Skills collection](https://github.com/entireio/skills). From that version the Skill widens a search past the current repository on its own, so your agent can find work in a repository it has never cloned.

> [!NOTE]
>
> The CLI can install a smaller helper that runs `entire search --json` instead. Pass `--search-skill` to [`entire agent add`](https://docs.entire.com/cli-reference/agent), which scaffolds it for one selected agent. That helper handles a hit from another repository, and it does not escalate to `--all-repos` on its own the way the Skill does. See [Install CLI Managed Helpers](https://docs.entire.com/learn/skills-overview.md#install-cli-managed-helpers) for the agents it supports.

## See Search in Action

[Search Skill demo](https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/4ff2b738a2634b5fb1a7e8c92d15bb60/iframe?loop=true\&autoplay=true\&poster=https%3A%2F%2Fcustomer-0x5hsk8lh27fm00g.cloudflarestream.com%2F4ff2b738a2634b5fb1a7e8c92d15bb60%2Fthumbnails%2Fthumbnail.jpg%3Ftime%3D%26height%3D600)

## What You Can Ask

Run your agent from the repository you want to search.

The examples below assume your agent is running from a local clone of the [Entire CLI repository](https://github.com/entireio/cli).

Unlike a query you type into Search directly, requests to your agent can be phrased as instructions, and the Skill translates them into effective search queries for you.

| Goal | Example prompt | Search mode |
| - | - | - |
| Find a past decision, feature, or bug | how did we decide to make history import explicit when enabling Entire? | Semantic search |
| Find text in source code | find where the `--import-history` option is implemented | Code Search |
| Find precedent in a repository you have not cloned | have we hit this rate-limit error in any of our services before? | Semantic search, widened past the current repository |

> [!TIP]
>
> In clients that expose installed Skills as slash commands, you can also invoke the Skill directly with `/search`, followed by what you want to find.

## What Happens After You Ask

The Skill summarizes the most relevant matches. For past work it answers from each hit's title, snippet, and files touched, and it opens a checkpoint transcript when the top hits are ambiguous or you ask for detail. For source code it returns file paths and matching snippets. Ask a follow-up question to explore a particular result.

A session records what someone decided at the time, not what the code does now. Have your agent confirm that the code it cites still matches the session it found.

## When Search Is Not Needed

When you already know the file and the change is in front of you, let your agent read the working tree directly. Search covers work that is already pushed and indexed.

## Continue With

> [card] [Search in the CLI](https://docs.entire.com/guides/search/search-in-cli.md)
>
> Run semantic search or Code Search yourself.

> [card] [Make Your Agent Use Entire](https://docs.entire.com/learn/skills.md)
>
> Install Skills and learn the main agent workflows.

> [card] [Search Troubleshooting](https://docs.entire.com/guides/search/troubleshooting.md)
>
> Fix login, scope, and agent adoption problems.
