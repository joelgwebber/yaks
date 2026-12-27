---
type: source
title: 'Agent Client Protocol: Terminals (client-hosted terminals embedded in tool calls)'
description: Saved copy of https://agentclientprotocol.com/protocol/terminals
media_type: text/markdown
size: 3426
sha256: 35154f7f94dd393f7aeba347e506b0edd600d1b4d461393805df364ae6ad1ddf
sources:
  - id: web
    resource: https://agentclientprotocol.com/protocol/terminals
    last_modified: 2026-12-27T18:12:48Z
    retrieved: 2026-12-27T18:13:04Z
generated: {by: pi-yaks, at: 2026-12-27T18:13:04Z}
---

Terminals - Agent Client Protocol

## Checking support

{
  "jsonrpc": "2.0",
  "id": 0,
  "method": "initialize",
  "params": {
    "protocolVersion": 1,
    "clientCapabilities": {
      "terminal": true
    }
  }
}

## Executing commands

{
  "jsonrpc": "2.0",
  "id": 5,
  "method": "terminal/create",
  "params": {
    "sessionId": "sess_abc123def456",
    "command": "npm",
    "args": ["test", "--coverage"],
    "env": [
      {
        "name": "NODE_ENV",
        "value": "test"
      }
    ],
    "cwd": "/home/user/project",
    "outputByteLimit": 1048576
  }
}

- name : The environment variable name

- value : The environment variable value

{
  "jsonrpc": "2.0",
  "id": 5,
  "result": {
    "terminalId": "term_xyz789"
  }
}

## Embedding in tool calls

{
  "jsonrpc": "2.0",
  "method": "session/update",
  "params": {
    "sessionId": "sess_abc123def456",
    "update": {
      "sessionUpdate": "tool_call",
      "toolCallId": "call_002",
      "title": "Running tests",
      "kind": "execute",
      "status": "in_progress",
      "content": [
        {
          "type": "terminal",
          "terminalId": "term_xyz789"
        }
      ]
    }
  }
}

## Getting output

{
  "jsonrpc": "2.0",
  "id": 6,
  "method": "terminal/output",
  "params": {
    "sessionId": "sess_abc123def456",
    "terminalId": "term_xyz789"
  }
}

{
  "jsonrpc": "2.0",
  "id": 6,
  "result": {
    "output": "Running tests...\n✓ All tests passed (42 total)\n",
    "truncated": false,
    "exitStatus": {
      "exitCode": 0,
      "signal": null
    }
  }
}

- exitCode : The process exit code (may be null)

- signal : The signal that terminated the process (may be null)

## Waiting for exit

{
  "jsonrpc": "2.0",
  "id": 7,
  "method": "terminal/wait_for_exit",
  "params": {
    "sessionId": "sess_abc123def456",
    "terminalId": "term_xyz789"
  }
}

{
  "jsonrpc": "2.0",
  "id": 7,
  "result": {
    "exitCode": 0,
    "signal": null
  }
}

## Killing commands

{
  "jsonrpc": "2.0",
  "id": 8,
  "method": "terminal/kill",
  "params": {
    "sessionId": "sess_abc123def456",
    "terminalId": "term_xyz789"
  }
}

- terminal/output to get the final output

- terminal/wait_for_exit to get the exit status

### Building a timeout

- Create a terminal with terminal/create

- Start a timer for the desired timeout duration

- Concurrently wait for either the timer to expire or terminal/wait_for_exit to return

- If the timer expires first: Call terminal/kill to terminate the command Call terminal/output to retrieve any final output Include the output in the response to the model

- Call terminal/kill to terminate the command

- Call terminal/output to retrieve any final output

- Include the output in the response to the model

- Call terminal/release when done

## Releasing terminals

{
  "jsonrpc": "2.0",
  "id": 9,
  "method": "terminal/release",
  "params": {
    "sessionId": "sess_abc123def456",
    "terminalId": "term_xyz789"
  }
}

## Security

- Clients SHOULD require cwd to be inside the session’s root set and apply their own permission policy to the full command , args , and env . Clients that approve commands automatically SHOULD include env in what the policy matches.

- Clients SHOULD display terminal/output with terminal control sequences neutralized, so that it cannot write the clipboard, send input or query responses, or open links without user action.

Was this page helpful?
