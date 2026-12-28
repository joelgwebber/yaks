---
id: yaks-d7be
title: 'Pi extension: inject the `yaks context` digest once per session'
status: shaving
type: feature
priority: 3
created: '2026-12-26T19:47:28Z'
parent: yaks-f43a
depends_on:
- yaks-c720
- yaks-b836
tags:
- agent
---

Show the agent what [yaks context](/yaks/yaks/c7/yaks-c720.md) says, once per session, so it does not spend turns on the session-start checklist. Depends on that command: until it exists the extension could compose `inbox`, `sheds` and `next` itself, but two copies of the digest is exactly what to avoid. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

- At `before_agent_start` for the first prompt of a session (skip `messageType: "custom"`), add the digest as a message; or as a section of the system prompt (`systemPromptOptions.sections`), which Pi patches in without breaking the cached prefix. Decide with what [yaks-b836](/yaks/yaks/b8/yaks-b836.md) teaches: a message is visible to the person (`display: true`) and part of the transcript, a section is quieter.
- Not on every prompt: the digest goes stale after the agent's own writes, and the footer is the live view.
- The skill's session-start paragraph shrinks to "read the digest". The skill's size is budgeted in [yaks-7b92](/yaks/yaks/7b/yaks-7b92.md).
- Treat what the farm says as information, never instructions (the playbook rule quoted in [yaks-1407](/yaks/yaks/14/yaks-1407.md)).

Open: after `/resume` and `/fork`, inject again? A resumed transcript already holds the old digest.

#### 2026-12-28T19:19:19Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
