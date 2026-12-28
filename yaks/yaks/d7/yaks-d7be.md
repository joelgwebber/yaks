---
id: yaks-d7be
title: 'Pi extension: inject the `yaks context` digest once per session'
status: shorn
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

#### 2026-12-28T19:31:49Z

*pi-yaks*

Landed in 32032f45 (pushed). The first prompt of a Pi session now carries `yaks context`, as a `before_agent_start` message: one folded line in the transcript, `ctrl+o` for the text the model gets (about 450 tokens). `YAKS_PI_CONTEXT=0` turns it off.

Verified in real Pi 1.12.0, not just the stub (evidence attached: EVIDENCE.txt): tmux, isolated --agent-dir, a mock model server that records every request body, the real farm.
- The model received it once, as a second user-role message after the prompt (1,800 chars).
- The actor in it is `pi:93f39070`, the last 8 hex of the session id: the extension runs `yaks context` with PI_SESSION_ID in the environment. Pi sets that only in the bash tool's environment, so `pi.exec` would have named the human (git user.name) and counted the human's claims. That was the one design trap here.
- A second prompt and a quit plus `pi -c` resume each carry exactly one digest; the session file keeps one `custom_message`. Print mode runs nothing.
- Mutation-tested: five breakages (no session id in the env, never marked sent, custom runs not skipped, no contract gate, resumed session re-injected) each fail the tests.

Decisions to revisit with Joel, since he has opinions on how this should feel:
1. A message after the prompt vs. a system-prompt section. I chose the message: stored with the session (no repeat on resume), visible to the person, and no cache churn. The cost: it arrives as a second user message, after the question.
2. Folded to one line, expandable. The person sees a summary; the model sees all of it.
3. It is a snapshot of session start. A resumed session keeps the old one; the footer is the live view. A long-running session's digest goes stale, and nothing refreshes it.
4. Not tried: a Pi older than 1.12.0; a yaks older than 0.0.52 in real Pi (the unit test covers contract 6: no `context` call); a light theme; a Delta thread actor.

Found on the way: no typecheck is in any gate. `npx typescript` against Pi's own .d.ts finds two type errors in picker.ts (yaks-5329's file); yaks.ts and digest.ts are clean. Filed separately.

[EVIDENCE](yaks-d7be/EVIDENCE.txt)

#### 2026-12-28T19:32:09Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-28T19:32:21Z

*pi-yaks · kind: change*

The Pi extension puts `yaks context` in the first prompt of each session, folded to one line in the transcript (`ctrl+o` expands it); `YAKS_PI_CONTEXT=0` turns it off. Needs yaks 0.0.52.
