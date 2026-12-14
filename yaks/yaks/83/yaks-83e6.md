---
id: yaks-83e6
title: 'A verify pass for flagged doks: read against the code, fix or set verified, write missing descriptions'
status: shaving
type: task
priority: 2
created: '2026-12-10T21:06:12Z'
parent: yaks-5f7e
tags:
- skills
- doks
---

Nothing owns re-checking a dok that `yaks check` flags. `yaks-upkeep`'s Housekeeping forbids rewriting prose and says to set `verified:` only if you re-checked, so a flagged dok stays flagged forever. In the first tidy round nine `code-moved` lines across four doks and six doks with no `description:` were left alone for exactly that reason.

Joel decided (2026-12-10): an agent may rewrite a dok's prose in this pass, since every write is a commit.

## Proposal

A bounded step in the tick round: take up to N flagged doks per round (stale, `code-moved`, `code-gone`, no description), oldest flag first. For each, read it against the code or sources it claims about; fix what drifted, then `yaks dok set <path> --set verified=<date>`; or leave it with a short note on the round's yak saying why. Writing a missing `description:` is the same pass.

Rules to settle in the work:

- What a verify pass may change: claims, examples, layout tables, links. What it must not: a decision record's decision, a research dok's account of what was read on a date (those are snapshots; edit only to mark a correction, dated).
- Commit each dok on its own with the agent's name, so `yaks undo --by` can reverse a bad pass.
- Rewrites should shrink toward the main home rather than restate it (see the consolidation child): where a claim is already in `docs/` or a skill, replace the copy with a link.
- Housekeeping's "don't rewrite prose" stays for the plain tidy; the verify pass is a separate named section in `yaks-upkeep`, so the narrow tidy rules keep working.

Skill change, so bring the text to Joel as an ask when picked up.

#### 2026-12-14T00:35:43Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving
