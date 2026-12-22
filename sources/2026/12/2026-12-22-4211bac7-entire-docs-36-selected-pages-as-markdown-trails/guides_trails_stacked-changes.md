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

# Stacked Changes

> Split work into smaller changes that you can review and merge in order.

All changes in an Entire stack must belong to the same trail and repository. Each change above the bottom one uses the branch below it as its base so you can review each change on its own. A trail can still group changes from several repositories.

In repositories hosted on Entire, a change can track the branch of a change on another trail as its base. `entire trail update-branch` can still bring in commits from that base branch. To stack those changes, add them to the same trail.

## Create a Stack

For a repository hosted on Entire, create each branch from its base and push it. Open a trail, select **Add change** from the actions menu, and choose the repository, base branch, and head branch. Then add a change per branch.

For example, to split a feature into a data model, an API, and a UI, add these changes from bottom to top like this:

| Change | Base branch | Head branch |
| - | - | - |
| Data model | `main` | `feature/model` |
| API | `feature/model` | `feature/api` |
| UI | `feature/api` | `feature/ui` |

Use the branch where you want the work to land as the base of the bottom change. Entire builds the stack from the base and head branches you select. With Entire CLI v0.13.7 or later, you can ask your coding agent to set up the stack using the same branch relationships.

```text theme={null}
Create a stacked trail for account recovery. Put the data model on top of main, the API on top of the data model, and the UI on top of the API. Keep each layer in its own change on the same trail.
```

For the CLI steps, see [Link a Branch](https://docs.entire.com/guides/trails/overview.md#link-a-branch). Set `--base` to the branch immediately below each change in the stack.

> [!NOTE]
>
> If you mirror a GitHub repository, create the stack in GitHub. Entire shows the stack from GitHub.

## Review a Stack

In the trail sidebar, if you see `1/3`, it means the change is first in a stack of three. Open the stack menu to see each change in order, check its status, and switch between changes. Each diff shows what the change adds or removes compared with its base branch.

Draft changes can appear in a stack. Before you merge, mark each draft that the merge includes ready for review and check that every included change passes its [gates](https://docs.entire.com/guides/trails/gates.md).

## Merge a Stack

Open the change you want to merge and select **Merge stack**. Entire checks the gates on that change and every change below it. If a gate blocks the merge, Entire stops and shows what to fix.

[Merge a stack in Entire](https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/730d42b74269d9aa10e93450ce064312/iframe)

Entire merges the included changes into the base branch of the bottom change. In the example above, merging the API change sends the data model and API to `main`, but the UI change stays open.

To follow these steps in a repository hosted on Entire, use [Entire CLI v0.13.7](https://github.com/entireio/cli/releases/tag/v0.13.7) or later.

1. List the changes in the stack from bottom to top. Replace `et/acme` with your project. Replace `app/3` with your repository name and change number.

   ```bash theme={null}
   entire trail stack app/3 --project et/acme
   ```

   If the CLI reports “not in a stack,” the number in the message identifies the project trail. Keep using the change selector (such as `app/3`) and check that all the changes you want to stack belong to that trail.

2. Preview the merge. The report shows which changes will merge, where they will land, and what might block them. The command exits with a nonzero status if a check fails or it can't read the stack.

   ```bash theme={null}
   entire trail merge app/3 --project et/acme --dry-run
   ```

3. Merge when all changes are ready. The result shows which changes merged and where they landed. With `--json`, `mergedTrails` lists the change numbers from bottom to top, and `mergedBase` gives the branch they landed on.

   ```bash theme={null}
   entire trail merge app/3 --project et/acme
   ```

For repositories hosted on Entire, the repository setting controls whether Entire deletes remote branches after a merge. Use `--delete-branch` or `--no-delete-branch` to override it for every change in the merge. Before deleting a branch, Entire tries to move any open change that uses it as its base to the branch where the stack merged. If Entire can't move a change or delete the branch, it keeps the branch, but the merge still succeeds. GitHub controls branch deletion for repositories you mirror from GitHub.

In repositories hosted on Entire, you can also turn on auto-merge for each change in a stack. Entire merges them one at a time, bottom first. See [Auto-Merge in a Stack](https://docs.entire.com/guides/trails/gates.md#auto-merge-in-a-stack).

## Resolve Stack Blockers

* If a lower branch has new commits: Update the branch above it from its base. Repeat for each branch up the stack. For repositories hosted on Entire, the merge checks that each branch contains the latest commits from the branch below it.
* If a change is a draft or fails a gate: Mark the change ready for review and fix any blocking findings, failed checks, or missing approvals. Resolve any merge conflicts. If you have permission to use `--force`, it bypasses gates only on the change you select. Entire records the bypass, and the changes below still need to pass their gates.
* If someone closed a change before merging it: Reopen the change if you still need it, or choose a new base for the change that depends on it.

> [!NOTE]
>
> In repositories hosted on Entire, the stack ends at a fork, where two or more changes use the same base branch. A stack merge can include up to 32 changes.
