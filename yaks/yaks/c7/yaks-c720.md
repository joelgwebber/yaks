---
id: yaks-c720
title: '`yaks context`: one read-only command that orients an agent in a farm, as JSON'
status: shaving
type: feature
priority: 2
created: '2026-12-26T19:47:11Z'
parent: yaks-f43a
tags:
- cli
- agent
---

One read-only command that orients an agent in a farm: one JSON document, and a short text form. This is the orientation-command half of [yaks-1407](/yaks/yaks/14/yaks-1407.md); that yak's getting-started page stays there. It is filed in this family because a Pi extension is the first consumer, but it is harness-neutral: a session-start hook in any harness, a Delta brief or a wrapper script reads the same document. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

**Why.** The `yaks` skill's session-start checklist is five or six round trips (check the version, name yourself, `sync`, read `lessons.md`, `inbox --for agent`, `next`) that the farm can answer in one. By the design test in `docs/skills.md`, a thing expressible as a CLI query belongs in the tool, not in prose.

## Proposed contents

- the farm: path, branch, herds, sync state (ahead, behind, last fetch, uncommitted)
- the actor and why (`yaks whoami`'s answer), with the "name nobody else uses" warning as a field, not stderr noise
- this actor's claims: its shaving yaks, with the time of the freshest note
- the inbox: counts, and the rows awaiting an agent (answered or requested)
- the next few ready yaks (`yaks next`), and what is overdue
- pointers, not bodies: `lessons.md`, and any per-farm agent instructions dok ([yaks-7cd1](/yaks/yaks/7c/yaks-7cd1.md) wants a place for those), as links to `peek`
- `api`: version and contract, so a harness checks once

Every part is derivable from `path`, `whoami`, `status`, `inbox`, `sheds`, `next` and `api`. The work is one pass over the farm and one stable shape.

## Open (carried from yaks-1407)

- A new command, or `whoami --json` grown? Lean: new. `whoami` answers "who am I", and its name warnings are a different job.
- The name: `context` (what to load into a session) or `orient` (yaks-1407's word). Lean: `context`.
- A size budget for the text form (a screenful, a few hundred tokens), tied to the always-loaded budget in [yaks-7b92](/yaks/yaks/7b/yaks-7b92.md): this output should replace boilerplate in [AGENTS.md](code:AGENTS.md) and the skill, not add to it.

## Done when

It is a contract shape: `CONTRACT` bumped in `src/json.rs`, a row in the JSON contract table of `docs/cli.md`, a test in `tests/json_contract.rs`; `--help` and the `yaks` skill's session-start step updated in the same change (the repo's docs-and-help rule). Evidence: the command's output on this farm and on a scratch farm, attached.

#### 2026-12-26T22:21:42Z

*pi-yaks*

Now possible: "this actor's claims" in the digest. With [yaks-3217](/yaks/yaks/32/yaks-3217.md) each Pi session is its own actor, so `yaks sheds` can already say which yaks a session is shaving (its `working` list; diagnostic, not a contract today), and a promoted `context` shape can give that to a footer or an above-editor widget as "the yaks I am on", with the family around it.

#### 2026-12-26T22:49:36Z

*Joel Webber*

Related: yaks-5d41 suggests showing recent edits/comments, rather than entire yaks, in the sheds output. This may work better for the Pi integration's purposes.

#### 2026-12-28T19:06:57Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
