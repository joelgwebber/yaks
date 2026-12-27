---
type: source
title: 'MCP Apps: interactive UIs in sandboxed iframes, a JSON-RPC dialect (overview)'
description: Saved copy of https://modelcontextprotocol.io/extensions/apps/overview
media_type: text/markdown
size: 3699
sha256: d1cea41af39fffe45bde727224cb53fe227af702fe4390bd6db985d0a514769e
sources:
  - id: web
    resource: https://modelcontextprotocol.io/extensions/apps/overview
    last_modified: 2026-12-27T18:12:48Z
    retrieved: 2026-12-27T18:13:05Z
generated: {by: pi-yaks, at: 2026-12-27T18:13:05Z}
---

MCP Apps - Model Context Protocol

Excalidraw MCP App, running in Claude

## Why not just build a web app?

- Context preservation. The app lives inside the conversation. Users don’t
switch tabs, lose their place, or wonder which chat thread had that dashboard.
The UI is right there, alongside the discussion that led to it.

- Bidirectional data flow. Your app can call any tool on the MCP server, and
the host can push fresh results to your app. A standalone web app would need its
own API, authentication, and state management. MCP Apps get this via existing
MCP patterns.

- Integration with the host’s capabilities . The app can delegate actions to the host, which can then invoke the capabilities and tools the user has already connected (subject to user consent). Instead of every app implementing and maintaining direct integrations (e.g., email providers), the app can request an outcome (like “schedule this meeting”), and the host routes it through the user’s existing connected capabilities.

- Security guarantees. MCP Apps run in a sandboxed iframe controlled by the
host. They can’t access the parent page, steal cookies, or escape their
container. This means hosts can safely render third-party apps without trusting
the server author completely.

## How MCP Apps work

- UI preloading : The tool description includes a _meta.ui.resourceUri field pointing to a ui:// resource. The host can preload this resource before
the tool is even called, enabling features like streaming tool inputs to the
app.

- Resource fetch : The host fetches the UI resource from the server. This
resource contains an HTML page, often bundled with its JavaScript and CSS for
simplicity. Apps can also load external scripts and resources from origins
specified in _meta.ui.csp .

- Sandboxed rendering : Web hosts typically render the HTML inside a
sandboxed iframe within the conversation. The sandbox restricts the app’s access to the parent
page, ensuring security. The resource’s _meta.ui object can include permissions to request additional capabilities (e.g., microphone, camera)
and csp to control what external origins the app can load resources from.

- Bidirectional communication : The app and host communicate through a
JSON-RPC protocol that forms its own dialect of MCP. Some requests and
notifications are shared with the core MCP protocol (e.g., tools/call ), some
are similar (e.g., ui/initialize ), and most are new with a ui/ method name
prefix. The app can request tool calls, send messages, update the model’s
context, and receive data from the host.

## When to use MCP Apps

## Security model

## Framework support

## Client support

- Use a framework : The @mcp-ui/client package provides React components for rendering and interacting with MCP Apps
views in your host application. See the MCP-UI documentation for usage details.

- Build on AppBridge : The SDK includes an App Bridge module that handles rendering apps in sandboxed iframes, message passing, tool
call proxying, and security policy enforcement. The basic-host example shows how to integrate it.

## Examples

- 3D and visualization : map-server (CesiumJS globe), threejs-server (Three.js scenes), shadertoy-server (shader effects)

- Data exploration : cohort-heatmap-server , customer-segmentation-server , wiki-explorer-server

- Business applications : scenario-modeler-server , budget-allocator-server

- Media : pdf-server , video-resource-server , sheet-music-server , say-server (text-to-speech)

- Utilities : qr-server , system-monitor-server , transcript-server (speech-to-text)

- Starter templates : React , Vue , Svelte , Preact , Solid , vanilla JavaScript

Was this page helpful?
