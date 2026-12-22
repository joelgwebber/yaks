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

# Investigate Why Code Exists

> Trace code history with entire blame, entire why, and entire investigate.

Use this tutorial when you find surprising code and need to know whether it is intentional, who changed it, and what context should be preserved before you refactor.

In this tutorial, you will use `entire blame`, `entire why`, and `entire investigate` to answer:

> Why does `/leaderboard` open the leaderboard directly instead of going through the game menu?

## Prerequisites

Before you start, make sure you have:

* [Git installed](https://docs.entire.com/installation.md)
* [Entire installed](https://docs.entire.com/installation.md)
* Entire 0.7.7 or higher
* At least one [supported AI agent](https://docs.entire.com/agents/overview.md) configured

## Set Up the Repo

Planetfall is a sample game repo with a rich history of [checkpoints](https://docs.entire.com/guides/sessions/overview.md#what-is-a-checkpoint). Clone it to get started:

```bash theme={null}
git clone https://github.com/blackgirlbytes/planetfall-seed-signalkit.git
cd planetfall-seed-signalkit
```

## Scenario

You are new to the codebase, and you have been asked to clean up the leaderboard experience. While browsing the app, you notice there are two ways to open the leaderboard: players can click **Leaderboard** from the game menu, but `/leaderboard` also opens the leaderboard directly.

Before changing either path, you need to know whether the direct route is intentional or leftover routing code.

The code below handles the direct `/leaderboard` route:

```text src/main.js:278-281 theme={null}
278  if (isLeaderboardRoute) {
279    document.body.classList.add("leaderboard-route");
280    showTitleLeaderboard();
281  } else if (!requestedView && !params.get("level") && !endShortcut) {
```

## Trace the Attribution

Before deciding whether the direct route is duplicate routing code, start with the code history.

[Entire blame demo](https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/ab2d696d319f2f9d1643c9e57f8132a2/iframe?muted=true\&loop=true\&autoplay=true\&poster=https%3A%2F%2Fcustomer-0x5hsk8lh27fm00g.cloudflarestream.com%2Fab2d696d319f2f9d1643c9e57f8132a2%2Fthumbnails%2Fthumbnail.jpg%3Ftime%3D%26height%3D600)

To find out why `/leaderboard` opens the leaderboard directly, run [`entire blame`](https://docs.entire.com/cli-reference/blame) for line `279`, where the app switches into the standalone leaderboard route:

```bash theme={null}
entire blame src/main.js --line 279
```

The output shows that line `279` last changed in a mixed-attribution commit labeled `[MX]`, meaning the commit included both agent-attributed and human-attributed changes:

```text theme={null}
Line  Tag   Agent  Author          Checkpoint    Content
279   [MX]  Codex  blackgirlbytes  bfc2c1df9e4b  document.body.classList.add("leaderboard-route");
```

The direct route points to a checkpointed commit. Next, find out why the change was made.

## Find the Reason

Run [`entire why`](https://docs.entire.com/cli-reference/why) on line `279`:

```bash theme={null}
entire why src/main.js:279
```

The output gives you a brief overview of the line's history, including the checkpoint, session, commit, and original prompt:

```text theme={null}
Line 279 in src/main.js
    document.body.classList.add("leaderboard-route");

[MX] by Codex - gpt-5.5 - checkpoint bfc2c1df9e4b - session 019edf9f - commit 35cdcfb6
Prompt: "we want to be able to go the route /leaderboard and it renders the leaderboard there"

Full context: entire checkpoint explain bfc2c1df9e4b
```

The output also suggests a follow-up command. Run [`entire checkpoint explain`](https://docs.entire.com/cli-reference/checkpoint#checkpoint-explain) with `--generate` to get the checkpoint's intent and outcome:

```bash theme={null}
entire checkpoint explain bfc2c1df9e4b --generate
```

You should see an explanation like this:

```text theme={null}
## Intent

Add a direct browser route /leaderboard that renders the existing leaderboard
experience without requiring navigation through the title menu.

## Outcome

Implemented the /leaderboard route by patching main.js to detect the path and
boot directly into leaderboard mode, adding CSS for standalone overlay behavior,
and adding vercel.json with SPA rewrite rules.
```

## Investigate the Decision

You learned why the route was added, but you still need to understand how the current code supports that decision. Use [`entire investigate`](https://docs.entire.com/cli-reference/investigate) to inspect the route, the menu path, and the leaderboard panel together.

Create a short seed doc with the evidence you found:

```bash theme={null}
cat > leaderboard-route-investigation.md <<'EOF'
# Investigation: direct leaderboard route

Question:
Why does /leaderboard open the leaderboard directly instead of going through the game menu?

Evidence:
- src/main.js opens the leaderboard directly when the path is /leaderboard.
- entire blame ties src/main.js:279 to a mixed-attribution commit with a checkpoint.
- entire why points src/main.js:279 to the direct leaderboard route work.

Please inspect src/main.js, src/titleScreen.js, and src/leaderboardPanel.js.
Explain why the direct /leaderboard route exists, what user or demo workflow it supports,
and what should be preserved if we refactor the leaderboard.
EOF
```

`entire investigate` ships as a plugin. Install it first:

```bash theme={null}
entire plugin install investigate
```

Run the investigation:

```bash theme={null}
entire investigate leaderboard-route-investigation.md --max-turns 1
```

On first run, Entire may ask which agents should participate. Pick the agents configured for your Entire setup.

> [!NOTE]
>
> `entire investigate` is experimental and ships as the [entire-investigate plugin](https://docs.entire.com/cli-reference/investigate.md). Copy any old `investigate` settings object into `.entire/investigate.local.json`; a legacy block in `.entire/settings.json` is ignored.

## Read the Findings

Browse saved investigations:

```bash theme={null}
entire investigate --findings
```

Then print a run:

```bash theme={null}
entire investigate show RUN_ID
```

In this example, `entire investigate` found that the direct route was intentional:

```text theme={null}
## Findings

### 1. The Direct Route Is Intentional

src/main.js normalizes the path and sets:

  isLeaderboardRoute = normalizedPath === "/leaderboard"

At boot, the app checks that route before showing the title screen:

  if (isLeaderboardRoute) {
    document.body.classList.add("leaderboard-route");
    showTitleLeaderboard();
  } else if (!requestedView && !params.get("level") && !endShortcut) {
    titleScreen.show();
  }

When the path is /leaderboard, the title screen's show() is never called.
The panel opens directly. The checkpoint intent says the route should render
the existing leaderboard experience without requiring navigation through the
title menu.
```

You started with a surprising line of code, traced who changed it, found the checkpoint context, and used `entire investigate` to confirm what the route supports. Now you know `/leaderboard` is intentional and what behavior to preserve before refactoring it.

## Troubleshooting

> [accordion] Unknown Command "blame" or "why"
>
> [Update Entire](https://docs.entire.com/installation.md#install-and-update-entire). Make sure you are on Entire 0.7.7 or higher.

> [accordion] entire blame Does Not Show a Checkpoint
>
> The sample repo uses [branch-based storage](https://docs.entire.com/guides/checkpoints/checkpoint-storage.md#branch-based-storage), so its checkpoints live on the `entire/checkpoints/v1` branch. Run `git branch -r | grep 'entire/checkpoints/v1'` to confirm the remote checkpoint branch is present. Repositories that use the default ref-based storage have no such branch.

> [accordion] entire why Says No Checkpoint Is Linked
>
> That can be a valid result. Some lines come from commits that were not linked to Entire session context. Use Git history, tests, and `entire investigate` to continue from there.

> [accordion] entire investigate Asks Me to Configure Agents
>
> That is expected on first run. Pick the agents configured for your Entire setup. You can re-open the picker later with `entire investigate --edit`.

## Continue With

> [card] [Search Past Work and Code](https://docs.entire.com/learn/search-past-agent-work.md)
>
> Search checkpoints and sessions by meaning, phrase, or prior context.

> [card] [checkpoint Command Reference](https://docs.entire.com/cli-reference/checkpoint.md)
>
> List, explain, search, and inspect checkpoints from the CLI.
