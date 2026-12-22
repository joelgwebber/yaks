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

# Agent Sessions

> Enable Entire and automatically store your agent sessions in Git on every push.

[Entire 101 | Ep. 2: How to Create Your First Checkpoint](https://www.youtube.com/embed/ehWDtXYFZ2Y)

Entire keeps two connected records of AI-assisted work. A [session](https://docs.entire.com/glossary.md#session) is the conversation: the prompts, responses, tool calls, and file changes that happen while an agent works. A [checkpoint](https://docs.entire.com/glossary.md#checkpoint) is the individual unit of that context, saved when you commit and linked to the commit. Entire captures both automatically and stores them alongside your commits in the repository, so nothing is lost when a terminal closes or a conversation ends.

## What Is a Session?

A session is the complete record of a coding interaction between you and your AI agent. It captures:

* prompts and agent responses
* tool calls, shell commands, and file operations
* files created, modified, or deleted
* time-stamped agent and model metadata
* line attribution showing which changes came from the agent versus a human.

## Get Started

Below are helpful commands to use for sessions.

> [tab] List Sessions
>
> Use the CLI when you need to find the current session, list older sessions, or get the session ID for another command.
>
> ### Check Active Sessions
>
> Use `entire status` to see active sessions in the current repository:
>
> ```bash theme={null}
> entire status
> ```
>
> This is the fastest way to see whether Entire is capturing an agent session right now.
>
> ### Show the Current Session
>
> Use `entire session current` when you want the most relevant session for the current worktree:
>
> ```bash theme={null}
> entire session current
> ```
>
> For structured output:
>
> ```bash theme={null}
> entire session current --json
> ```
>
> ### List All Sessions
>
> Use `entire session list` to see sessions tracked by Entire, including ended sessions:
>
> ```bash theme={null}
> entire session list
> ```
>
> For automation:
>
> ```bash theme={null}
> entire session list --json
> ```
>
> ### Find a Session ID
>
> Most session commands accept a session ID:
>
> ```bash theme={null}
> entire session info SESSION_ID
> entire session stop SESSION_ID
> entire session tokens SESSION_ID
> ```
>
> Use `entire status`, `entire session current`, or `entire session list` when you need to copy that ID.

> [tab] Stop Sessions
>
> Stop a session when Entire still considers it active, but the agent run is finished or no longer relevant.
>
> ### Stop One Session
>
> Find the session ID:
>
> ```bash theme={null}
> entire status
> ```
>
> Then stop that session:
>
> ```bash theme={null}
> entire session stop SESSION_ID
> ```
>
> ### Stop All Active Sessions
>
> Use `--all` when several stale sessions are active:
>
> ```bash theme={null}
> entire session stop --all
> ```
>
> To skip confirmation:
>
> ```bash theme={null}
> entire session stop --all --force
> ```
>
> > [!WARNING]
> >
> > `entire session stop` marks sessions as ended. It does not create a checkpoint or flush pending work. Commit first when you want session context linked to code changes.

> [tab] Attach Sessions
>
> Attach a session when useful agent context exists, but Entire did not link it automatically.
>
> ### When to Attach a Session
>
> Use `entire session attach` when:
>
> * hooks were not installed when the session started
> * hooks did not fire
> * a research session should be linked to the latest commit
> * a completed agent review should be preserved as review context
>
> ### Attach a Session
>
> Attach reads an existing agent transcript, creates or updates a checkpoint, and links that context to the last commit.
>
> ```bash theme={null}
> entire session attach SESSION_ID --agent AGENT
> ```
>
> If the last commit already has an `Entire-Checkpoint` trailer, the session is added to that checkpoint. Otherwise, Entire creates a checkpoint and can amend the last commit with the trailer.
>
> ### Attach without Prompts
>
> Use `--force` when you want Entire to skip confirmation and amend the last commit:
>
> ```bash theme={null}
> entire session attach SESSION_ID --agent AGENT --force
> ```
>
> ### Attach a Review Session
>
> Use `--review` when the session was an agent review of existing work:
>
> ```bash theme={null}
> entire session attach SESSION_ID --agent codex --review
> ```
>
> If the review used specific Skills, declare them with `--skills`:
>
> ```bash theme={null}
> entire session attach SESSION_ID --agent codex --review --skills review
> ```

> [tab] Resume Sessions
>
> Resume a session when you want to continue previous agent work instead of starting from scratch.
>
> [Entire session resume picker demo](https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/81c60b93ac3402ccb8bb52b1681d9894/iframe?muted=true\&loop=true\&autoplay=true\&poster=https%3A%2F%2Fcustomer-0x5hsk8lh27fm00g.cloudflarestream.com%2F81c60b93ac3402ccb8bb52b1681d9894%2Fthumbnails%2Fthumbnail.jpg%3Ftime%3D%26height%3D600)
>
> ### Resume from the Picker
>
> Run resume with no argument to open an interactive picker of stopped sessions across worktrees:
>
> ```bash theme={null}
> entire session resume
> ```
>
> After you choose a session, Entire checks out the related branch, restores the session log if needed, and asks whether to start the agent.
>
> ### Resume from a Branch
>
> If you already know the branch, pass it directly:
>
> ```bash theme={null}
> entire session resume BRANCH
> ```
>
> Entire finds the session ID from checkpoint-linked commits on that branch.
>
> ### Force Resume from an Older Checkpoint
>
> Use `--force` when you need to resume from an older checkpoint without confirmation:
>
> ```bash theme={null}
> entire session resume BRANCH --force
> ```
>
> > [!WARNING]
> >
> > If newer commits without checkpoints exist on the branch, resume can reset Git state to the most recent commit with a checkpoint. Entire prompts before doing this unless you force it.

> [tab] Import Past Sessions
>
> Import past sessions when useful agent context exists locally, but Entire did not capture it while the work happened.
>
> [Import existing Claude Code sessions demo](https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/15376992270a4d75618e299a3fb8b1d8/iframe?muted=true\&loop=true\&autoplay=true\&poster=https%3A%2F%2Fcustomer-0x5hsk8lh27fm00g.cloudflarestream.com%2F15376992270a4d75618e299a3fb8b1d8%2Fthumbnails%2Fthumbnail.jpg%3Ftime%3D%26height%3D600)
>
> ### When to Import Past Sessions
>
> Use `entire import` when:
>
> * you enabled Entire after useful agent work already happened
> * you want past local agent sessions to become searchable in Entire
> * you want to import sessions from an agent's local transcript store
>
> | If you want to | Use |
> | - | - |
> | Bring past local agent sessions into Entire | `entire import AGENT` |
> | Link one missed session to the latest commit | [`entire session attach`](#attach-sessions) |
> | Continue working from an earlier session | [`entire session resume`](#resume-sessions) |
>
> ### Preview an Import
>
> Use `--dry-run` to see what Entire would import before writing checkpoints:
>
> ```bash theme={null}
> entire import claude-code --dry-run
> ```
>
> The preview shows how many sessions and turns Entire found, what would be imported, and what was already imported.
>
> ### Run an Import
>
> Import reads agent transcripts for the current repository, creates read-only checkpoints, and makes that history available in Entire.
>
> Run import from inside the repository whose agent history you want to bring into Entire:
>
> ```bash theme={null}
> entire import claude-code
> ```
>
> Replace `claude-code` with the agent you want to import from. Run `entire import --help` or see the [import command reference](https://docs.entire.com/cli-reference/import.md) for supported agents and flags.
>
> ### Import Specific Sessions
>
> Use `--session` when you only want to import a specific session:
>
> ```bash theme={null}
> entire import claude-code --session SESSION_ID
> ```
>
> You can repeat `--session` to import more than one session.
>
> ### Import from a Custom Transcript Path
>
> Use `--path` when the agent transcripts are stored somewhere other than the default location:
>
> ```bash theme={null}
> entire import claude-code --path TRANSCRIPT_DIRECTORY
> ```
>
> ### What Imported Sessions Become
>
> Imported sessions are stored as read-only checkpoints in your repository's [checkpoint storage](https://docs.entire.com/guides/checkpoints/checkpoint-storage.md), alongside the checkpoints Entire captures live.
>
> Imported checkpoints are:
>
> * searchable
> * explainable
> * idempotent, so re-running import skips turns that already exist
> * not linked to a Git commit
> * not rewindable

## What Is a Checkpoint?

A checkpoint is the unit of context Entire saves behind an AI-assisted change. When you or your agent commit, Entire saves the captured session context, such as the prompts, transcript, and tool calls that led to the commit, as a checkpoint and links it to that commit. Each checkpoint has an ID, and Entire adds it to the commit message with an [`Entire-Checkpoint` trailer](https://docs.entire.com/glossary#entire-checkpoint).

A single session can produce many checkpoints, one for each commit you make while it runs. A single checkpoint can also draw on more than one session when several contributed to the same change. See [How Sessions and Checkpoints Relate](#how-sessions-and-checkpoints-relate) for the common shapes.

A checkpoint stores the available context behind the change, including:

* the linked Git commit
* the agent session or sessions behind the change
* prompts and transcript
* tool activity
* changed files
* token usage, when available
* [AI attribution](#files-and-attribution) for the changed lines

## How Sessions and Checkpoints Relate

Sessions and checkpoints have a flexible relationship that mirrors how you actually work:

| Scenario | How it looks in Entire |
| - | - |
| One session, one checkpoint | Most common. You ask the agent to do something, it does the work, and you commit. |
| One checkpoint, multiple sessions | Several sessions contribute to the same change before you commit. |
| One session, multiple checkpoints | One longer session keeps going while you commit multiple checkpoints along the way. |
| Multiple sessions, multiple checkpoints | Multiple sessions and commits are linked across a larger or parallel piece of work. |

## How It Works

Once you [enable Entire](https://docs.entire.com/quickstart.md) for a repository, the [CLI](https://docs.entire.com/cli-reference) uses Git hooks and [agent hooks](https://docs.entire.com/agents/overview.md) to capture session context while you work. When you commit, Entire saves that context as a checkpoint and links it to the commit. In practice, you just work, commit, and the context follows along. See [Capture Sessions and Their Checkpoints](https://docs.entire.com/guides/checkpoints/capture-checkpoints.md) for setup details and commit-linking options.

If capture started late, hooks did not fire, or a session was useful even though it did not produce file changes, you can [attach the session](#attach-sessions) to a checkpoint after the fact.

## Why This Helps

* Resuming exactly where you left off. Pick up prior agent work from a session or a branch instead of starting over. See [Resume Sessions](#resume-sessions).
* Seeing what actually happened. Review prompts, transcripts, tool calls, and file changes for any session without guessing. See [Inspect Sessions](#inspecting-sessions).
* Tracing any commit back to the conversation that produced it. Every commit made during a session is linked to a checkpoint, so you can go from code to context easily. See [Inspect Checkpoints](https://docs.entire.com/guides/checkpoints/inspect-checkpoints.md).
* Knowing who wrote what. Line attribution shows how much of a change came from the agent versus a human. See [entire blame](https://docs.entire.com/cli-reference/blame.md).
* Recovering missed context. Attach a session after the fact if capture started late or hooks didn't start. See [Attach Sessions](#attach-sessions).
* Bringing in past work. Import agent history that predates Entire, and find prior context by meaning across past sessions. Read more on [Search](https://docs.entire.com/guides/search/overview.md).

## How Checkpoints Connect to Git

Entire stores checkpoint metadata [in your repository](https://docs.entire.com/security.md#where-your-data-lives), in its own Git ref or on the checkpoints branch depending on the [storage backend](https://docs.entire.com/guides/checkpoints/checkpoint-storage.md). Your normal Git history stays clean. Entire does not add extra commits to your working branch.

## Inspecting Sessions

You can inspect sessions both in entire.com and CLI, here's how:

> [tab] entire.com
>
> Use entire.com when you want to visually inspect what happened during an agent session and move between the session, checkpoint, and file changes.
>
> [Entire Sessions: See the Context Behind Your Code](https://www.youtube.com/embed/Lzme-rBCECw)
>
> ### Open a Session
>
> Open the checkpoint that contains the session you want to inspect, then use the session list to choose the agent work behind that checkpoint.
>
> <video autoPlay loop muted playsInline poster="/images/videos/sessions.jpg">
>   <source src="https://mintcdn.com/entire/yKSEaBtqgPAkqkkW/images/videos/sessions.mp4?fit=max&auto=format&n=yKSEaBtqgPAkqkkW&q=85&s=021c93e306afa0a6682ebe95ba9c06e8" type="video/mp4" />
> </video>
>
> Opening a session and reading its transcript.
>
> ![Sessions list inside a checkpoint](https://mintcdn.com/entire/fgG56b7zcMZgFdOf/images/session-list-dark.png?fit=max\&auto=format\&n=fgG56b7zcMZgFdOf\&q=85\&s=023ccb26cbb34308b18b4e42cf116c29)
>
> Each session row shows the agent, step count, opening prompt, and relative timestamp.
>
> ### Session Timeline
>
> The timeline shows the conversation in order, including prompts, agent responses, expandable tool calls, and runtime tags. The metadata panel summarizes the agent, model, duration, and token usage when available.
>
> ![Session timeline view](https://mintcdn.com/entire/fgG56b7zcMZgFdOf/images/session-card-dark.png?fit=max\&auto=format\&n=fgG56b7zcMZgFdOf\&q=85\&s=d0dea7f83b8bc3b1fc7ef3dbc656b735)
>
> Use timeline filters to focus on prompts, responses, intermediate steps, checkpoints, or specific tool-call types.
>
> ### Files and Attribution
>
> Files modified during a session are reviewed through the checkpoint that owns the session. When a checkpoint includes multiple sessions, the diff shows the combined change, while session details preserve the per-session context.
>
> ![Changes tab showing a file diff](https://mintcdn.com/entire/fgG56b7zcMZgFdOf/images/session-files-tab-dark.png?fit=max\&auto=format\&n=fgG56b7zcMZgFdOf\&q=85\&s=24028bad713a0600156386ebe3443aa7)
>
> Entire also calculates how much of a checkpoint came from the agent versus a human edit. Attribution helps reviewers decide when to inspect the transcript more closely.
>
> <video autoPlay loop muted playsInline>
>   <source src="https://mintcdn.com/entire/fgG56b7zcMZgFdOf/images/line-attribution-scrub.mp4?fit=max&auto=format&n=fgG56b7zcMZgFdOf&q=85&s=294a528d3e50e8dc7ccefa0eb2a9bddc" type="video/mp4" />
> </video>
>
> The breakdown can include:
>
> * agent-written lines
> * human-added, modified, or removed lines
> * agent percentage for the checkpoint or session
>
> ### Sub-Agent Sessions
>
> When an agent spawns a sub-agent, Entire records it against the parent session and materializes its transcript into the parent's next checkpoint. The session list shows the parent, so review the sub-agent's file changes through the checkpoint that owns it. entire.com does not browse sub-agent records on their own yet.
>
> [Agent Integrations](https://docs.entire.com/agents/overview.md#compare-built-in-integrations) covers which agents record which sub-agents and which roll their tokens up.

> [tab] CLI
>
> Use CLI inspection when you want session details in your terminal, need JSON for automation, or want to export raw transcript data.
>
> ### Inspect Session Metadata
>
> Inspect a specific session:
>
> ```bash theme={null}
> entire session info SESSION_ID
> ```
>
> `entire session info` shows the agent, model, status, worktree, timing, token usage, checkpoint links, and files touched.
>
> For structured output:
>
> ```bash theme={null}
> entire session info SESSION_ID --json
> ```
>
> ### Inspect the Current Session
>
> If you do not know the session ID yet, start with the current worktree:
>
> ```bash theme={null}
> entire session current
> entire session current --json
> ```
>
> ### Export Transcript Data
>
> Use `--transcript` when you need the raw agent transcript:
>
> ```bash theme={null}
> entire session current --transcript > session.jsonl
> entire session info SESSION_ID --transcript > session.jsonl
> ```
>
> Transcript format depends on the agent.
>
> ### Review Token Usage
>
> Use `entire session tokens` to inspect token usage and optimization recommendations:
>
> ```bash theme={null}
> entire session tokens
> entire session tokens SESSION_ID
> ```
>
> For compact guidance that an agent can act on:
>
> ```bash theme={null}
> entire session tokens --agent-brief
> ```
>
> See the [session command reference](https://docs.entire.com/cli-reference/session.md) for the full list of subcommands and flags.

## Continue With

> [card] [Stream Agent Sessions](https://docs.entire.com/guides/sessions/stream-sessions.md)
>
> Follow your teammates' coding agents live on entire.com before they commit or push.

> [card] [Inspect Checkpoints](https://docs.entire.com/guides/checkpoints/inspect-checkpoints.md)
>
> Open a checkpoint from the CLI or entire.com.

> [card] [Capture Sessions and Their Checkpoints](https://docs.entire.com/guides/checkpoints/capture-checkpoints.md)
>
> Control when and how Entire captures sessions and checkpoints.

> [card] [Storage Backends](https://docs.entire.com/guides/checkpoints/checkpoint-storage.md)
>
> Choose between a Git ref and the checkpoints branch.

> [card] [Search](https://docs.entire.com/guides/search/overview.md)
>
> Find prior session context by meaning.

> [card] [Make Your Agent Use Entire](https://docs.entire.com/learn/skills.md)
>
> Package session context for another agent.

> [card] [Investigate Why Code Exists](https://docs.entire.com/learn/investigate-why-code-exists.md)
>
> Use attribution and checkpoint context to investigate a surprising line.

> [card] [Troubleshooting](https://docs.entire.com/guides/sessions/troubleshooting.md)
>
> Resolve missing, stale, or unlinked sessions and checkpoints.
