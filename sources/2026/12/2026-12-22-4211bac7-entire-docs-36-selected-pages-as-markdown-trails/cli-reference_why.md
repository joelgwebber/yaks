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

# why

> Explain the commit, checkpoint, prompt, and session behind a file or line.

Explain the captured context behind a file or line.

```bash theme={null}
entire why FILE[:LINE] [flags]
```

Use `entire why` when you want to jump from a file or specific line to the commit, checkpoint, prompt, and session behind it.

## Flags

| Flag | Description |
| - | - |
| `--line LINE` | Explain a specific line, for example `12`. This is the same as `FILE:12`. |
| `--json` | Output explanation as JSON |

## Examples

```bash theme={null}
entire why overview.mdx
entire why overview.mdx:12
entire why overview.mdx --line 12
entire why overview.mdx:12 --json
```

## Continue With

> [card] [Investigate Why Code Exists](https://docs.entire.com/learn/investigate-why-code-exists.md)
>
> Use `entire why` in a full provenance investigation.

> [card] [checkpoint explain](https://docs.entire.com/cli-reference/checkpoint.md#checkpoint-explain)
>
> Inspect the full checkpoint context.
