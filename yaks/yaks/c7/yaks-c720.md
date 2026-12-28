---
id: yaks-c720
title: '`yaks context`: one read-only command that orients an agent in a farm, as JSON'
status: shorn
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

#### 2026-12-28T19:31:39Z

*pi-yaks*

Landed `yaks context` in 92c9cb23 (pushed to main; CI will run it). Gate as CI runs it: fmt, the clippy boundary lint, `cargo test --workspace --locked` = 62 binaries, 2,071 tests, 0 failed, 10 of them new (nine unit tests of the digest with a fixed clock, and `context_shape` against the real binary in tests/json_contract.rs). `context` joined the command layer in tests/architecture.rs, so the ratchet is green.

JSON contract is now 7 (a new command's shape; docs/cli.md has the row and the "contract 7" example).

What writing it against the real farm taught, which a unit test would not have: the first cut listed `next` in id order, 142 yaks with a p4 idea first, and repeated the inbox's own yaks under it and under `overdue`. Fixed: `next` leaves out what is in the inbox, sorts by priority then id, and says how many there are at each priority; the text lists a yak once; and it says how many yaks others are shaving. Result on this farm: 22 lines, 1.6 KB as text (about 450 tokens), 5 KB as JSON.

Docs updated in the same change: the clap `--help`, docs/cli.md (Coordinate table, the `context` section, the contract table), the README command table, and the `yaks` skill, whose session-start checklist (whoami, inbox, next) is now `yaks sync`, then `yaks context`.

Left alone on purpose: it never fetches or writes (the sync line says "as of the last fetch"); it does not list the notes of any yak (a digest that carried them would no longer fit a session start); `read` names only doks/lessons.md for now.

#### 2026-12-28T19:32:09Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-28T19:32:20Z

*pi-yaks · kind: change*

`yaks context` orients a session in one read-only command: the farm and where it stands against its upstream, who you are, the yaks you hold, what awaits a human or an agent, what is ready and overdue, and what to read. `--json` is JSON contract 7; the `yaks` skill's session-start checklist is now `yaks sync`, then `yaks context`.
