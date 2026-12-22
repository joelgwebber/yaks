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

# Gates

> Configure the requirements a Trail must satisfy before it can merge.

## What Are Gates?

Gates are merge requirements for a Trail. They bring branch freshness, human review, findings, and CI checks into one place so your team can see what is satisfied, pending, or blocking a merge.

While [Agents](https://docs.entire.com/guides/trails/agents.md) produce automated evaluations, Gates apply your repository's merge policy to the relevant evidence, including unresolved review findings and check results.

## Configure Gates

With repository admin permission:

1. Open your repository in entire.com.
2. Select **Settings** then **Gates**.
3. Turn on **Enable gates**.
4. Enable the Gates that you need for your repository.
5. Configure the requirements for each enabled gate.
6. Choose who may bypass a blocking gate.

Start with the requirements your team already uses for pull requests. Before making **Findings** blocking, check which [Agents](https://docs.entire.com/guides/trails/agents.md) and plugins will review your changes.

[Configure Gates](https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/fa86858d668db71f2eab5aed5b29fb35/iframe)

### Up to Date

This gate checks whether the Trail's branch is current with its base branch. You need to configure whether to allow a clean merge when the branch is behind. Use a blocking requirement when your team needs changes evaluated against the latest base before merging.

### Human Review

This gate evaluates approvals submitted on the Trail. Configure:

* The minimum number of approvals.
* Whether the Trail author's approval counts.
* Whether new pushes reset existing approvals.

For example, require one approval, exclude the author, and reset approvals after a push when changes should receive a fresh review.

### Findings

Open findings block merges at or above the minimum severity: `high` (default), `medium`, or `low`. You can override it per agent or [registered plugin](https://docs.entire.com/guides/api/plugins/trail-findings.md#count-toward-the-findings-gate). Findings without a severity always block.

For plugins, set paths to choose which changes need a review, or leave them empty for all changes. Turning off **Wait for review** skips the wait. Neither setting clears blocking findings: they persist across pushes until resolved or dismissed.

<video autoPlay loop muted playsInline poster="/images/videos/gates-blocked-by-findings.jpg">
  <source src="https://mintcdn.com/entire/yKSEaBtqgPAkqkkW/images/videos/gates-blocked-by-findings.mp4?fit=max&auto=format&n=yKSEaBtqgPAkqkkW&q=85&s=7a2bef8cf250d79d6a6ae2c74e7ece29" type="video/mp4" />
</video>

A Trail blocked from merging by unresolved agent findings.

### Checks

This gate evaluates CI checks that GitHub reports on the Trail's head commit, so it is available only on GitHub mirrors. It doesn't use GitHub's branch protection rules. Choose either:

* No names, so every reported check must succeed.
* Specific check names you want to require.

Configure the checks your team needs before merging, such as its existing test and build checks. For CI plugins, and for repositories hosted on Entire, see [CI checks](https://docs.entire.com/guides/ci/checks.md).

## Review Gate Status on a Trail

Open the Trail's Gates section to see which requirements have passed and which are pending or blocking. Address the underlying requirement: update the branch, get an approval, handle findings, or investigate failing CI checks.

<video autoPlay loop muted playsInline poster="/images/videos/findings-inline-to-fix.jpg">
  <source src="https://mintcdn.com/entire/yKSEaBtqgPAkqkkW/images/videos/findings-inline-to-fix.mp4?fit=max&auto=format&n=yKSEaBtqgPAkqkkW&q=85&s=36c234cf22a3b587c4c2109c582b7752" type="video/mp4" />
</video>

Opening a finding in the diff, pushing a fix, and the gate clearing.

Select **Approve** when your review is complete. Once all blocking gates pass, select **Merge**. On a repository hosted on Entire, you can also turn on [Auto-Merge](#auto-merge) while the change is waiting on its gates.

<video autoPlay loop muted playsInline poster="/images/videos/trail-merge.jpg">
  <source src="https://mintcdn.com/entire/yKSEaBtqgPAkqkkW/images/videos/trail-merge.mp4?fit=max&auto=format&n=yKSEaBtqgPAkqkkW&q=85&s=fa61fc178857fc18b283da87f2c8f232" type="video/mp4" />
</video>

Merging a Trail once every gate passes.

If a blocking gate needs to be bypassed, only a person permitted by the repository's bypass configuration can do so. Every bypass is recorded on the Trail.

## Auto-Merge

When auto-merge is on for a change, Entire merges the change once every blocking gate passes. Entire merges it on behalf of the person who turned auto-merge on. Your gates decide which approvals, findings, and checks the change needs. Auto-merge never bypasses a gate.

Auto-merge works in repositories hosted on Entire. It isn't available for repositories mirrored from GitHub yet.

### Set the Repository Policy

You need repository admin permission to set the auto-merge policy.

1. Open the repository's **Settings** tab and select **Gates**.
2. Configure at least one blocking gate.
3. Under **Auto-merge**, choose a policy for **Auto-merge trail changes**.

| Policy | Behavior |
| - | - |
| **Off** | Changes require a manual merge. This is the default. Switching to **Off** from a different value turns auto-merge off on every change in the repository. |
| **Allowed** | Changes start with auto-merge off. A repository member with push permission can turn it on for a change. |
| **On** | Changes created by a person start with auto-merge on, and merge when all blocking gates pass by default. |

![Repository Gates settings with the Auto-merge menu open, showing Off, Allowed, and On](https://mintcdn.com/entire/LaCUYbBkv7hgygye/images/trails-auto-merge-settings.png?fit=max\&auto=format\&n=LaCUYbBkv7hgygye\&q=85\&s=553c1aedfe01cbd61b3ccf2710bc1433)

With **On**, the **Add change** dialog shows **Merge automatically when gates pass**, already selected. Clear it to create the change with auto-merge off. Changes you create with `entire trail create` or `entire trail link`, or that your coding agent creates with your login, also start with auto-merge on.

### Turn Auto-Merge On or Off for a Change

To turn it on, open the change, open the menu next to **Merge**, and select **Auto-merge**. The menu offers it while the change is waiting on its gates, is a draft, or has conflicts. The change then shows **Will merge automatically when ready** and who turned auto-merge on.

To turn auto-merge on, you need push access to the repository and a person account, and the change must be open and have a branch.

To turn it off, select **Cancel auto-merge** at any time. Anyone who can push to the repository can turn it off.

Auto-merge lasts 7 days from when it was turned on. After that it turns itself off, and you can turn it on again.

You can still merge by hand. Once the gates pass, **Merge** is in the menu next to **Cancel auto-merge**.

### When Entire Merges

Entire monitors changes with auto-merge on and merges a change when all of these are true:

* The change is open and ready for review, not a draft.
* Every blocking gate passes on the change's latest commit.
* The branch has no conflicts with its base.
* No change below it in a [stack](https://docs.entire.com/guides/trails/stacked-changes.md) is still open or a draft.

Until then, auto-merge waits. A failing gate, a conflict, or a draft doesn't turn it off.

Auto-merge doesn't need an approval by itself. To require one, make the **Human Review** gate blocking. If that gate resets approvals after a push, every push means the change waits for a new approval.

Auto-merge merges as soon as the blocking gates pass, so check that they cover what you need. For example, a [CI plugin gate](https://docs.entire.com/guides/ci/checks.md) with no **Required checks** doesn't block while no build has reported, so auto-merge can merge before CI has run. Set **Required checks** on that gate, or make another gate blocking, such as **Human Review**.

### Auto-Merge in a Stack

Auto-merge merges one change at a time. It waits until every change below has merged, then merges its own change into the base it has at that point.

When a lower change merges and Entire deletes its branch, Entire moves the change above onto the branch the lower change merged into, and auto-merge stays on. If the repository keeps branches after a merge, the change above isn't moved, and its auto-merge turns off with "Turned off because the change below closed without this change moving onto its branch." To avoid this, turn on deleting branches after a merge, or merge the stack by hand with [Merge stack](https://docs.entire.com/guides/trails/stacked-changes.md#merge-a-stack).

### Why Auto-Merge Turned Itself Off

Auto-merge turns itself off for a change when merging would no longer be what the person who turned it on agreed to. The change shows why, and the change's activity lists the event. Turn auto-merge on again once you have checked the change; it does not turn itself back on.

A merge, by hand or automatic, also ends auto-merge.

| The change shows | Reason code | What to do |
| - | - | - |
| Auto-merge turned off by *name*. | `requested` | Someone turned it off. |
| Auto-merge was turned off for this repository. | `policy_disabled` | A repository admin set the policy to **Off**. |
| Turned off because gates were turned off for this repository. | `gates_disabled` | Turn gates back on in **Settings → Gates**. |
| Turned off because no blocking gate is left. | `no_blocking_gate` | Make at least one gate blocking. |
| Auto-merge turned off: change closed (in the activity) | `closed` | Reopen the change if you still need it. |
| Turned off because the base branch changed. | `base_changed` | Check the change against its new base. |
| Turned off because the branch changed. | `branch_changed` | Check the change's new branch. |
| Turned off because someone else pushed to the branch. | `pushed_by_other` | Review the new commits. Your own pushes keep auto-merge on. |
| Turned off because a push couldn't be confirmed as coming from whoever turned it on. | `push_unverified` | Review the latest commits. |
| Turned off because whoever turned it on lost push permission. | `permission_lost` | Someone who can push turns it on again. |
| Turned off because the merge was refused: *detail* | `merge_refused` | Fix what the detail names, such as a deleted branch. |
| Turned off because the change below closed without this change moving onto its branch. | `stack_not_moved` | Change the base to where the change below merged. See [Auto-Merge in a Stack](#auto-merge-in-a-stack). |
| Turned off because it expired. | `token_expired` | Auto-merge lasts 7 days. Turn it on again. |

### Agents and Plugins

Only a person can turn auto-merge on. Entire agents, automations, plugins, and service accounts can't, and changes they create start with auto-merge off, even when the repository's policy is **On**. A coding agent you run with your own login acts as you, so the rules for a person apply to it.

A plugin installation token with `contents:write` on the repository can turn auto-merge off for a change, by sending `auto_merge: false` to the [change update endpoint](https://docs.entire.com/api-reference/trails/trails/update-a-changes-metadata-by-repo-id.md).

### Use the API or MCP

The [change update endpoint](https://docs.entire.com/api-reference/trails/trails/update-a-changes-metadata-by-repo-id.md) accepts `auto_merge: true` or `auto_merge: false` in its JSON body. To enable it only for the commit you reviewed, send `auto_merge` as an object with `enabled: true` and `expected_head_sha` set to that commit. The API returns `409` if the head has moved.

With the [Entire MCP server](https://docs.entire.com/guides/mcp/connect.md), you can ask your agent to turn auto-merge on or off for a specific change. Include the change URL so the agent can identify it.
