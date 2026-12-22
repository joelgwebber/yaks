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

# Report findings on trails

> Publish review findings on a trail's code, and resolve them as they're fixed.

Use `findings:write` to report issues on a trail's diff and resolve them when fixed. To block merges, [register with the Findings gate](#count-toward-the-findings-gate).

> [!NOTE]
>
> Trail findings are experimental. Field names may change before the contract is final.

## What you need

* **`findings:write`**, on your plugin's installation token. Add it in your [plugin settings](https://docs.entire.com/guides/api/plugins/register.md#plugin-settings). It also lets you read findings, but grants no repository read or push access.
* **`contents:read`**, to read the code you're reviewing and receive [trail events](https://docs.entire.com/guides/api/plugins/webhooks.md#what-you-need). The token you write findings with doesn't need it.
* **An access token scoped to the repository** for writing findings. [Mint it](https://docs.entire.com/guides/api/plugins/act-for-an-installation.md#mint-an-access-token) with this body:

  ```json theme={null}
  {"repository_id": "repo_01M3...", "permissions": {"findings": "write"}}
  ```

Send every call below to the repository's [`api_base_url`](https://docs.entire.com/guides/api/regions-and-routing), under `/api/v1`, with the access token as bearer token. Trails must be enabled on the repository.

## Start a review

Findings belong to a review. [Start one](https://docs.entire.com/api-reference/trails/trail-reviews/start-a-code-review-repo_id-addressing.md) for the commit you analyzed:

```http theme={null}
POST /api/v1/repos/{repo_id}/trails/{number}/reviews
Content-Type: application/json
Idempotency-Key: scan-4f2a9c1e

{"head_sha": "4f2a9c1e..."}
```

Pass the full 40-character `head_sha` you scanned. Omitted `head_sha` and `base_sha` default to the trail's current commits. Save the `review_id` from the `201` response.

## Publish findings

[Publish your findings](https://docs.entire.com/api-reference/trails/trail-reviews/atomically-publish-review-comments-and-summary-repo_id-addressing.md) on the review, with an optional summary:

```http theme={null}
POST /api/v1/repos/{repo_id}/trails/{number}/reviews/{review_id}/comments
Content-Type: application/json
Idempotency-Key: scan-4f2a9c1e-publish

{
  "summary": "1 high-severity issue in 12 files scanned.",
  "comments": [{
    "client_id": "sql-injection:api/users.go:42",
    "body": "User input reaches this query unescaped. Use a parameterized query.",
    "severity": "high",
    "confidence": 0.9,
    "location": {
      "granularity": "line",
      "file_path": "api/users.go",
      "start_line": 42,
      "selected_text": "db.Query(\"SELECT * FROM users WHERE id = \" + id)"
    }
  }]
}
```

Each batch is atomic. By default, publishing completes the review. If the scan found nothing, send `{"comments": []}`.

* **Multiple batches:** Send `"conclusion": "in_progress"` on all but the last. Wait for each response. Findings count immediately.
* **Failed scan:** Send `{"conclusion": "failure"}` without comments. Start a new review to retry.

| Field | Required | Notes |
| :- | :- | :- |
| `comments` | No | Up to 100 findings. Must be absent or empty with `failure`. |
| `conclusion` | No | `success` (the default), `in_progress` or `failure`. |
| `summary` | No | Your review's overall summary, in Markdown. `null` clears it. |
| `client_id` | Yes | Your stable ID for the finding, unique in the request, up to 255 characters. |
| `body` | No | The finding, in Markdown, up to 65,536 characters. |
| `severity` | No | `high`, `medium` or `low`. |
| `confidence` | No | A number from 0 to 1. |
| `status` | No | `open` (the default), `resolved` or `dismissed`. |
| `status_reason` | No | Why the finding was resolved or dismissed, up to 4,096 characters. |
| `location` | Yes | Where the finding applies. See below. |
| `suggested_change` | No | A proposed fix. `change_type` is `unified_diff`, `file_replacement`, `json_patch` or `manual_instruction`. |

`location.granularity` decides what else `location` needs:

| `granularity` | Also requires |
| :- | :- |
| `line` | `file_path`, `start_line` (from 1) and `selected_text`, the text on that line. |
| `range` | The same, plus `end_line`, no less than `start_line`. |
| `file` | `file_path`. |
| `whole_change` | Nothing. |

`start_column`, `end_column`, `nearby_text` and `language` are optional. `selected_text` and `nearby_text` help keep a finding attached to its code as the trail changes.

The response lists results in request order. Save each `comment.id` with its `client_id` to resolve the finding later.

## Retry safely

Use a new `Idempotency-Key` for each review start and each batch. Retry the same request with the same key and body. Reusing a `client_id` within a review returns the existing finding if the payload matches, or `409` if it differs.

## Keep findings current

[Update a finding](https://docs.entire.com/api-reference/trails/trail-reviews/update-a-review-comment-repo_id-addressing.md) when its state changes, such as when a later push fixes it:

```http theme={null}
PATCH /api/v1/repos/{repo_id}/trails/{number}/reviews/{review_id}/comments/{comment_id}
Content-Type: application/json

{"status": "resolved", "status_reason": "Fixed in 9b7d3e0: the query is now parameterized."}
```

Send only the fields you're changing: `body`, `severity`, `confidence`, `status` or `status_reason`. Moving a finding to `resolved` or `dismissed` requires a non-empty `status_reason`. Set `status` back to `open` to reopen it.

When someone pushes new code, start a new review for the new head rather than adding to an earlier one. A finding tied to code that has since changed can become stale. It keeps its status, but lists of current findings leave it out.

## Read findings

[List the trail's findings](https://docs.entire.com/api-reference/trails/trail-reviews/list-all-review-comments-for-a-trail-repo_id-addressing.md) with `GET /api/v1/repos/{repo_id}/trails/{number}/reviews/comments`. The list includes other reviewers' findings, so match on your stored `review_id` to find yours.

By default it returns current findings that aren't dismissed. Filter with `?status=`, `?severity=` and `?stale=current|stale|any`. While the response has a `next_cursor`, pass it back as `?cursor=` for the next page.

## Count toward the Findings gate

Plugin findings are informational until you register. In the repository's primary region, use an installation token with `findings:write` or `contents:write`:

```http theme={null}
PUT /api/v1/repos/{repo_id}/trails/gates/findings/contribution
Content-Type: application/json

{"initial_paths": ["api/**", "go.mod"]}
```

`initial_paths` accepts up to 32 repository-relative globs, or `[]` for every change. Use the returned `paths`, `optional`, and `min_severity` (if set). Repeat calls preserve the owner's settings. Registration doesn't enable a disabled gate.

The [Findings gate](https://docs.entire.com/guides/trails/gates.md#findings) waits for the latest review of each matching push unless the owner makes it optional. Required reviews show an error on failure or after 15 minutes without completion. A clean review doesn't clear earlier findings.

Keep any equivalent [CI check](https://docs.entire.com/guides/api/plugins/report-checks.md) until you've verified the gate on a live trail.

## What findings:write doesn't cover

* Changing findings on a review another installation or a person started. Those return `404`.
* Approving a trail.

## Errors

Errors are `application/problem+json`. For errors when minting the token, see [Access repositories](https://docs.entire.com/guides/api/plugins/act-for-an-installation.md#errors).

| Status and detail | Meaning |
| :- | :- |
| `403 no publish access to repo` | Starting a review or publishing findings without `findings:write` on this repository. The same answer covers a repository that doesn't exist. |
| `403 no findings write access to repo` | Updating a finding without `findings:write`. |
| `403 Requires a plugin installation token` | Use an installation token to register with the gate. |
| `404 repository not found` | Trails aren't enabled on the repository. |
| `404 Review not found` | The review doesn't belong to this trail, or another installation or a person started it. |
| `404 Review comment not found` | The finding doesn't exist on this review, or it's on a review you didn't start. |
| `409 review comments batch failed atomically` | A finding couldn't be stored, such as a reused `client_id` with a different payload. Nothing in the request was saved. |
| `409 findings contributor limit reached` | The repository's Findings gate already has the maximum number of contributors. |
| `409 Idempotency-Key already used with a different request body` | Use a new key for a different request. |
| `409 request in flight, retry shortly` | A request with the same `Idempotency-Key` is still running. Retry it unchanged. |
| `409 Change comparison moved while starting the review; retry` | Someone pushed while you started the review. Retry. |
| `400` | A field is invalid or a `location` is missing a required field. The `detail` names which. |
