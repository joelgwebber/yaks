---
id: yaks-83e6
title: 'A verify pass for flagged doks: read against the code, fix or set verified, write missing descriptions'
status: shorn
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

#### 2026-12-14T00:35:43Z

*memory-1*

Picked up (memory-1, 2026-12-14), the first of "the rest" after v0.0.46. Plan:

1. Add the verify pass to `yaks-upkeep` as its own section, from [the research](/doks/research/knowledge-management-patterns-and-measures.md#verify-pass-yaks-83e6): up to three flagged doks per tick (oldest flag first), check each claim against the code, yak notes then sources (never by re-reading the dok), rewrite localized claims with `--old/--new`, one commit per dok, `verified:` only for what was checked, a shrink guard, and a dated correction (never a silent rewrite) for research and decision doks. Joel approved the bounds and the manual-tick multiplier on [yaks-741f](/yaks/yaks/74/yaks-741f.md).
2. Make `yaks-tick` call it (replacing the tidy step's "list, don't fix" for stale and `code-moved` doks), within the bounds.
3. Run it for real on the flagged doks (20 `code-moved` lines across six doks, `knowledge-store.md` first) and report what changed, with commits, so Joel can sample and `yaks undo --by` a bad pass.

Skill text changes go through a branch and a PR, with CI as the gate, as v0.0.46 did.

#### 2026-12-14T01:20:42Z

*memory-1*

First verify pass run by hand (memory-1, 2026-12-14), then written into the skill: PR #2 (branch `verify-pass`; CI result on the PR).

**What it did.** Five doks were flagged by `code-moved`. Four had only pinned citations and are snapshots on purpose (three research doks, and `one-document-model`, a dated code inventory), so they were left alone and the case widened [yaks-78a2](/yaks/yaks/78/yaks-78a2.md). One was real drift: [knowledge-store](/doks/design/knowledge-store.md) (unpinned link). Checked against the farm's layout, `yaks --help`, the `yaks` skill's Links section and git history; fixed in 12 single-edit commits: stale yak and source paths replaced by a pointer to the CLI docs, `dok set` renamed, the link-grammar bullet made a pointer, the upkeep paragraph brought up to date (`yaks-session`, `yaks-tick`, `yaks-upkeep`; what is not built), one open question ticked, LFS date corrected from git. `verified: 2026-12-14`; two dated measurements were not re-measured and the dok's note says so.

**Net words: body 791 to 926, up.** That is the opposite of the ratchet the research recommends. The causes are the table's new "what it is" column (about +50), the expanded upkeep paragraph (+27), and an open-question note (+29). A consolidation pass on this dok ([yaks-6d26](/yaks/yaks/6d/yaks-6d26.md)) should subtract.

**Lessons that went into the skill text:** classify the flag first; check ground truth, not the dok; replace a copy of an owner's facts with a link; use `--old=...` since values that start with `- ` read as flags; compare word counts.

#### 2026-12-14T01:34:35Z

*memory-1*

Landed on `main` as d8da466c (rebase-merge of PR #2); CI run 49190720034 passed fmt, the clippy lint and the suite. Not yet in a release (v0.0.46 predates it). The pass's evidence and its first by-hand run are in the notes above.

#### 2026-12-14T01:34:35Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T01:34:35Z

*memory-1 · kind: change · section: added*

`yaks-upkeep` gains a verify pass: `yaks-tick` checks up to three flagged doks per tick against the code, the CLI and the farm, rewrites what drifted one edit per commit, and leaves dated snapshots alone.
