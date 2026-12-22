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

# Stream Agent Sessions

> Stream a coding agent's session to entire.com and follow your teammates' work as it happens.

Entire Stream is an Entire CLI plugin that lets teammates follow an agent's work live on entire.com, before anyone commits or pushes. It reads the agent's session data as you work and uses the same transcript format as Entire checkpoints. Streaming requires no agent hooks or changes to the agent's settings.

## Install Entire Stream

You need Git, [Entire CLI 0.13.5 or later](https://docs.entire.com/installation.md), and a supported agent installed locally. Your checkout must have a GitHub `origin` remote, and the repository must already be [mirrored to Entire](https://docs.entire.com/guides/repositories/mirrors.md). Run `entire repo view --json` from the checkout and confirm that it reports a `repoId`.

Sign in, install the plugin from the index, and confirm its version:

```bash theme={null}
entire login
entire plugin install stream
entire stream version
```

Entire Stream supports macOS, Linux, and Windows on AMD64 and ARM64. Run `entire plugin upgrade stream` to update an index installation or `entire plugin remove stream` to uninstall it. Released builds also check for upgrades in the background when you launch an agent, at most once per hour.

### Install a Release Manually

Download the archive for your platform and `checksums.txt` from [Entire Stream releases](https://github.com/entireio/entire-stream/releases). Compare the archive's SHA-256 hash with its entry in `checksums.txt`. On macOS or Linux, extract `entire-stream` from the `.tar.gz` archive. On Windows, extract `entire-stream.exe` from the `.zip` archive.

Put the binary in a permanent folder and run `entire plugin install PATH_TO_BINARY`, replacing `PATH_TO_BINARY` with its actual path. Entire links to that file. To update a manual installation, repeat these steps with the new release. See [Install a Plugin](https://docs.entire.com/cli-reference/plugin.md#install-a-plugin) for local installation options.

## Start and Watch a Live Session

From your checkout, launch your agent through the plugin. For example, to start Claude Code:

```bash theme={null}
entire stream claude
```

Use any of the [supported agents](#supported-agents) in place of `claude`. To pass options to the agent itself, add them after `--`, as in `entire stream claude -- --model opus`. Quitting the agent normally closes the stream.

From another terminal in the checkout, run **`entire stream list --live`** to see active streams for the repository. To share your live transcript, copy the live link from the session log at **`.entire/tmp/logs/<agent>-<session-id>.log`**. Use **`entire stream list`** to find the session ID or check its delivery status.

[Stream Agent Sessions](https://customer-0x5hsk8lh27fm00g.cloudflarestream.com/66137e4a23f730900e7c639efc06633e/iframe)

### Supported Agents

Entire Stream supports Claude Code (`claude`), Codex (`codex`), OpenCode (`opencode`), Pi (`pi`), Cursor CLI (`cursor`), and Factory AI Droid (`droid`). For agent setup, see [Agent Integrations](https://docs.entire.com/agents/overview.md#compare-built-in-integrations).

## Resume a Session and Stream It

Run `entire stream list` to find sessions already streamed from this checkout, or `entire stream list --unstreamed` to find local sessions that have never streamed. Quit the agent if it is still running, then pass the agent name and session ID together, as shown below.

```bash theme={null}
entire stream codex:SESSION_ID
```

To resume the most recent session, pass the agent's resume option after `--`:

| Agent | Resume the most recent session |
| - | - |
| Claude Code, OpenCode, Pi, and Cursor CLI | `--continue`, as in `entire stream claude -- --continue` |
| Codex | `entire stream codex -- resume --last` |
| Factory AI Droid | `entire stream droid -- --resume --last` |

Entire Stream requires a session ID or a most-recent option when resuming. It rejects interactive session pickers before the agent starts.

Resuming an interrupted stream picks up from the last event that Entire acknowledged. Resuming a session whose stream already closed starts a new stream and sends the conversation from the beginning.

## What Entire Sends and Who Can See It

The plugin sends the transcript and model for sessions you launch through `entire stream`. Claude Code subagents appear as child sessions linked to the parent. With experimental file tracking, the plugin also sends the paths the agent edited.

People with repository write access can watch teammates' live sessions. People with read access can watch only their own. For mirrored repositories, [GitHub controls repository access](https://docs.entire.com/guides/repositories/mirror-access-and-permissions.md).

> [!NOTE]
>
> Entire redacts transcript entries locally before upload. Built-in rules look for common token formats, high-entropy strings, URL passwords, connection strings, and credentials written as key-value pairs. Streaming uses these rules without repository-specific redaction settings from `.entire/settings.json`. If redaction fails, the stream stops before sending the affected entry.

## Check for Overlapping Edits

Experimental file tracking lets you see whether a teammate's live session has edited a file you plan to change. Claude Code, Codex, OpenCode, and Pi report paths from successful calls to their supported edit tools. Edits made through shell commands or formatters fall outside file tracking. Cursor CLI and Factory AI Droid currently stream the transcript without reporting edited paths.

Run the first command to check a specific path, or omit the path to check your working tree's changed files:

```bash theme={null}
entire stream list --live --touching src/retry.go
entire stream list --live --touching
```

You can pass multiple paths (up to 100), using absolute paths inside the checkout or paths relative to the current directory. A directory argument matches only that exact path. The filter requires server support for experimental file tracking. Use it before committing or pushing.

### Have Agents Check Before They Edit

Run `entire stream init-agents` from the checkout to install the experimental instructions for your agents. It writes `.entire/stream-guide.md` and adds a managed block to `AGENTS.md` and `CLAUDE.md`. Rerunning the command refreshes the guide and preserves your instructions outside those blocks.

Review and commit the changes to share the instructions with your team. The guide asks agents to check live sessions at the start of a task and before editing, then ask before proceeding if a teammate's session has already edited the same file. You can also ask directly, for example, “Is a teammate's live session editing `src/retry.go`?”

## Command Reference

| Command | What it does |
| - | - |
| `entire stream <agent> [-- agent-args]` | Launch an agent in the current checkout and stream its session. |
| `entire stream <agent>:<session-id> [-- agent-args]` | Resume a specific local session and stream it. |
| `entire stream list` | List streamed sessions for this checkout, newest first, with their delivery status. Runs without signing in. |
| `entire stream list --unstreamed` | List local agent sessions in this checkout that have never streamed. |
| `entire stream list --live [--touching [paths]] [--json]` | List the repository's live sessions. Use `--json` for structured output or experimental `--touching` to filter by edited paths. |
| `entire stream agent-guide` | Print the experimental instructions for checking live edits. |
| `entire stream init-agents [--pi] [--remove]` | Install or remove the experimental instructions and optional Pi extension. |
| `entire stream version` | Print the plugin version and build commit when available. |
| `entire stream agent-help [command] [--json]` | Print command help for agents, optionally as JSON. |

Run `entire stream <command> -h` for a command's flags. Use `--context NAME` on agent commands and `list --live`, or set `ENTIRE_CONTEXT` to choose a saved Entire login.

## Troubleshoot Streams

### A Session Is Missing

Run `entire stream version` to check that the plugin is installed. Confirm that you launched the agent through Entire Stream, that `origin` points to GitHub, and that `entire repo view --json` reports a `repoId` for your login. If the agent started outside the plugin, quit it and [resume it through Entire Stream](#resume-a-session-and-stream-it). Some agents create their session records only after the conversation starts, so send a prompt and wait for the first response before checking the list again.

### A Stream Stops or Falls Behind

Entire Stream keeps the terminal clear while the agent runs. After the agent exits, the plugin prints delivery totals, closure status, and any problems it detected. While the agent is running, `entire stream list` shows whether the streamer is running or stopped, which events Entire has acknowledged, and whether the server is behind. The session log records the target, live link, retries, upload errors, and plugin version for each run. Include the affected run's plugin version and relevant log lines when reporting an issue.

The plugin retries temporary network and server failures. If a crash or termination interrupts the stream, reopen the same session with `entire stream <agent>:<session-id>` to continue from the last acknowledgment.

Quitting the agent normally closes the stream automatically. If you press Ctrl+C once during shutdown, the plugin still attempts to close the stream. A second, separate press can interrupt shutdown and leave the stream open for resumption. If Codex is still finishing a turn in the background, the first press can end the plugin's wait for that turn. Resume the session to stream the remaining output.

The plugin stores runtime files under `.entire/tmp/` outside Git, including stream state in `streams/`, logs in `logs/`, and redacted session logs for Codex and OpenCode.

### The Agent Cannot Find Its Configuration or API Key

The CLI forwards a limited set of environment variables to plugins. If your agent depends on a shell variable for its configuration directory or API key, add the variable name to `ENTIRE_PLUGIN_ENV` for that launch. For example:

```bash theme={null}
ENTIRE_PLUGIN_ENV='CODEX_HOME,OPENAI_API_KEY' entire stream codex
```

For Claude Code, forward `CLAUDE_CONFIG_DIR` when you use a custom location. See the [plugin reference](https://docs.entire.com/cli-reference/plugin.md#managed-directory) for how environment forwarding works.

## Limitations

* Transcript size: The live view marks text, thinking, tool input strings, and tool output that the plugin truncates at 256 KiB. If an inline image would push its message above 1 MiB, the plugin leaves the image out and sends the text. The plugin skips individual transcript lines larger than 64 MiB. At the 32 MiB per-session limit, streaming stops while the agent keeps running, and viewers can still see the events already delivered. A captured checkpoint retains the full record.
* Codex updates: Viewers see the text of each step after Codex finishes and saves it. Command output appears only after the command finishes, so a long-running command can leave the live view idle.
* Switching sessions: Commands such as `/clear`, `/resume`, `/new`, and `/fork` can switch conversations inside a running agent. To stream the new conversation, quit the agent and resume it through `entire stream`.
* Local sessions: Only one streamer can run for a given session at a time. Separate sessions in the same checkout can stream in parallel. Cursor support covers Cursor CLI sessions.
* Idle sessions: An open session disappears from the live list after an hour without new events and remains reachable by ID.
