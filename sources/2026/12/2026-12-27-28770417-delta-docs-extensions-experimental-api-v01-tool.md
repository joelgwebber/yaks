---
type: source
title: 'Delta docs: Extensions (experimental, API v0.1): tool-call review and slash commands'
description: Saved copy of https://delta.dev/docs/extensions/overview
media_type: text/markdown
size: 4852
sha256: 28770417fef80d323ba07611a7a975e4ead93c5604049eba4d68c2a350b24421
sources:
  - id: web
    resource: https://delta.dev/docs/extensions/overview
    last_modified: 2026-12-27T18:12:48Z
    retrieved: 2026-12-27T18:13:05Z
generated: {by: pi-yaks, at: 2026-12-27T18:13:05Z}
---

Extensions — Delta Docs

WARNING

Experimental — API v0.1: Delta Extensions are experimental and currently
implement API version 0.1 . The API surface and manifest fields may
introduce breaking changes before 1.0 . Every extension declares its
expected API version in package.json , and Delta rejects incompatible
versions instead of running them with broken assumptions.

Delta Extensions are JavaScript or TypeScript packages that run alongside
Delta’s agent turns on your machine. In API 0.1 , extensions can:

- Review and block tool calls before they execute — across terminal , powershell , read_file , edit_file , apply_patch , MCP tools, and every
other tool Delta runs.

- Register slash commands that appear in the desktop / menu and inject
structured context or instructions into a turn.

## Requirements and current limits

- Desktop only: Extensions run in the Delta desktop app (macOS, Linux, and
Windows). Cloud Runners and Delta on the Web do not load extensions yet.
Messages an extension already sent to a thread remain visible to all
participants in shared transcripts, including on the web.

- Node.js 22 or newer: Delta runs extensions in Node.js (using Node from PATH , or the Node Executable setting under Settings > General >
Advanced ). TypeScript ( .ts ) entry points require Node.js 22.6 or
newer , where Delta passes --experimental-strip-types automatically.

## Install an extension

### From Settings

- Open Settings > Extensions ( Cmd+, on macOS or Ctrl+, on Linux and
Windows).

- Choose Add Extension , then Install from npm… .

- Enter an npm package specifier (such as my-extension or @scope/my-extension@1.0.0 ) and choose Install .

For local extension development, choose Add Extension > Add Local Folder… and select a package folder containing a valid package.json .

### From the CLI

Use the delta extension install command:

# Install from npm (pins the exact resolved version)
delta
extension
install
@scope/my-extension
# Install a specific version
delta
extension
install
@scope/my-extension@1.0.0
# Add a local package folder for development
delta
extension
install
./path/to/my-extension
delta
extension
install
--local
my-extension
# Emit machine-readable JSON
delta
--json
extension
install
@scope/my-extension

### By asking @Delta

In a local desktop thread, you can ask @Delta to install an extension by npm
package name or local folder. Delta shows an in-thread confirmation card
naming the package or folder before downloading or enabling anything, and only
proceeds when you click Install Extension on the machine running the turn.

## Version pinning, updates, and sync

- Pinned npm versions: Installing from npm resolves and pins an exact
version in your account settings ( native.extensions ). Delta installs into an
isolated Delta-owned directory using npm install --ignore-scripts , so postinstall lifecycle scripts never run.

- Manual updates: Extensions never auto-update in the background. Choose Update beside an npm extension in Settings > Extensions (or re-run delta extension install <package> ) to install the latest version.

- Cross-machine hydration: Because your npm extension entries sync with
your account settings, another desktop machine signed in to your account
downloads the exact pinned version automatically before its next turn. Local
folder entries only exist on the machine where you added them.

- Turn boundaries: Installing, updating, enabling, disabling, or removing
an extension takes effect on the next turn attempt, never mid-turn.

## Execution model and security

- One Node process per thread: Each thread that uses extensions runs one
Node process holding the enabled extensions in settings order. The process
starts lazily when you open the / slash menu or begin a turn, keeping
in-memory state between tool calls within that thread.

- Unsandboxed permissions: Extensions run outside the terminal sandbox with
your user permissions. Only install extensions from authors you trust.

- User-only control: native.extensions is hidden from @Delta ’s settings
tool so the agent cannot read, edit, disable, or remove installed extensions
(including safety guards). The agent can request installing an extension,
which always requires explicit confirmation in the thread on the machine
running the turn.

- Fail-closed safety: If an enabled extension fails to load, targets an
incompatible API version, throws during a tool review, or exceeds the
60-second timeout, Delta blocks tool calls and displays an error banner with
a Turn Off Extension action. A broken guardrail never silently passes as
approved.

## What’s next

- Build an Extension walks through
creating, testing, and publishing a v0.1 extension package.

- API Reference (v0.1) documents the manifest
format, version compatibility rules, runtime API, and TypeScript definitions.
