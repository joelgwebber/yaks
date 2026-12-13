---
id: yaks-64c4
title: 'Yak archaeology: fast retrieval of past reasoning & provenance stitching'
status: hairy
type: idea
priority: 4
created: '2026-09-09T00:38:19Z'
depends_on:
- yaks-9bcd
tags:
- cli
- search
---

Umbrella/holding-pen (no concrete design yet) for making it fast for humans AND agents to do yak archaeology: find past reasoning, reconstruct the history/provenance of a change, idea, decision, or architecture, and stitch a narrative across yaks + git.

Motivating context: the 'parking' discussion. Dead/ yaks (decided-against or abandoned) carry real research output; today they're RECOVERABLE ('list --all' includes dead, 'show <id>' reads any state, 'revive' resurrects) but not easily DISCOVERABLE (which dead yak holds the reasoning I want?) or STITCHABLE. So dead-invisibility is 'both': a FEATURE that dead is hidden from default 'list'/'next' (out of sight is the point for terminal work), and a latent GAP that there's no search/stitch to make burial non-lossy. Candidate sub-ideas, NONE committed:
1. keyword search -> candidate set across ALL states incl. dead (maybe existing affordances + a --include-dead/--all-aware search);
2. provenance stitching — build on 'yaks commits' (file-follow) plus a 'git blame'-equivalent that maps a code line/decision back to the yak(s) that produced it (long-standing idea; the circular-dependency of stamping commit hashes onto yaks is why we anchor on the file-follow, not a stored hash);
3. one-view lineage of a yak (parent/children/refs/commits/notes).

PARKING PRINCIPLE this reframes (candidate skill nudge, not built): dead = terminal archive, not a black hole; record the decision + rationale as a note BEFORE slaughter (a dead yak is only worth keeping if it carries its conclusion — a trigger can't fire from the grave); deferred-but-live work stays hairy (it needs to resurface). 

Don't rabbit-hole now; this yak just holds the concept so the parked/dead visibility question has a home.

#### 2026-10-12T21:49:52Z

*Joel Webber*

moved: shaving -> hairy

#### 2026-10-27T22:29:32Z

*delta:Check for `.yaks` file repo redirect sup*

Case study (2026-10-27, for [yaks-a99f](/yaks/yaks/a9/yaks-a99f.md)): Joel asked "do we still support an in-tree `.yaks/`, and did we lose the pointer file in the move to branch farms?" Getting the answer took about 8 tool calls. Notes for whoever builds this:

**What worked**

- Grepping the yak files directly (`grep -liE "farm.branch|retire|deprecat" $(yaks path)/yaks/yaks/*.md`), then printing `status:` and `title:` per hit. That gave a usable candidate list in one pass. `yaks search` would have needed a separate query per term, and it hides dead yaks.
- Shorn umbrella yaks carry the narrative. [yaks-6a34](/yaks/yaks/6a/yaks-6a34.md)'s verdict note and [yaks-b048](/yaks/yaks/b0/yaks-b048.md)'s "Done" note listed their children and landing SHAs, so one `cat` of each rebuilt the story.
- **The landing SHA in a note was the key that linked the yak to git.** `git show f615cfb --stat` showed that "drop the in-tree farm" changed skills and docs only, not code. That gap was the real answer, and no yak said it outright.

**What was missing**

- **What a design deferred.** [yaks-73f4](/yaks/yaks/73/yaks-73f4.md)'s design note deferred "named farms per team via a pointer `branch:` key", and no yak was ever filed for it. Only reading the full note surfaced it. A query that finds "Deferred to…" lines with no matching yak would catch this.
- **Scope of a retirement.** Nothing records which surfaces a "retire X" change touched and which it left alone (here: skills yes; `init` defaults, discovery, README no). The SHA plus `--stat` reconstructs it, but only when someone thinks to look.
- **Retirement vs code.** A "retired" concept that is still live in code (`Mode::Team` in `src/init.rs`, `brief.rs`, `preflight.rs`) can only be found by grepping the code against the yak's claim. A check like "this yak says retired; these symbols still exist" would be a useful archaeology primitive.
- `cut -c1-N` on yak files was needed to keep descriptions readable. The one-paragraph body style of older yaks ([yaks-64c4](/yaks/yaks/64/yaks-64c4.md) itself) is hard to skim.

#### 2026-11-22T00:15:09Z

*herd-files*

From the changelog backfill ([yaks-3696](/yaks/yaks/36/yaks-3696.md), 2026-11-22): releases are now a chronological spine. `doks/releases/vX.md` exists for every tag, and `yaks release changes <tag>` computes any release's yaks from its commits. Lessons for archaeology:

- The release yaks were the only narrative for most old releases, and half of them ([yaks-3479](/yaks/yaks/34/yaks-3479.md), [yaks-7faf](/yaks/yaks/7f/yaks-7faf.md) and others) hold nothing but the bump. Headlines lived in descriptions when they existed at all.
- Membership from commit messages works back to v0.0.5 (about 87% of commits name a yak), so "which release shipped yak X" is answerable for almost the whole history. A yak→release lookup is the next primitive ([yaks-bda5](/yaks/yaks/bd/yaks-bda5.md) wants it).
- Yak titles alone make a skimmable changelog for old releases: 527 undescribed entries read fine as titles. The change line matters most for titles that drifted from what shipped.

#### 2026-12-01T16:17:17Z

*graphicle-eval*

From [the Graphicle research](/doks/research/graphicle.md#archaeology-yaks-64c4) (yaks-925b): Graphicle has nothing for provenance (its memory is captured sessions and reviewed notes). Git does: `git log -s -L <range>:<path>` plus the yak ids in commit subjects gives the yaks behind a function in ~30 ms. Filed as [yaks-ff3c](/yaks/yaks/ff/yaks-ff3c.md) (`yaks blame`), on the symbol resolver [yaks-2b9f](/yaks/yaks/2b/yaks-2b9f.md).

#### 2026-12-04T14:56:21Z

*herd-backrefs · kind: move · from: hairy · to: shaving · child: yaks-bda5 · thread: ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJma45IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-04T14:59:17Z

*herd-backrefs*

Batch (herd-backrefs, 2026-12-04), base f798f00d (v0.0.44). Alongside yaks-fb02 (TUI backrefs):

- `tuirefs-1`, yaks-fb02, claude-sonnet-5-5, thread ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJmlRZIBxBCA0aLJyrhJPreUvVwLftHG
- `dokrefs-1`, yaks-bda5, claude-sonnet-5-5, thread ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJmnnpIBxBCA0aLJyrhJPreUvVwLftHG

#### 2026-12-04T16:46:40Z

*herd-backrefs · kind: move · from: shaving · to: hairy · thread: ksQQ9ozrNQ5FQ0qCd5zilEcDWZLOAJma45IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> hairy

#### 2026-12-13T20:31:03Z

*tick-1*

Prior art for item 2, from the [2026-12-08 Trama survey](/sessions/2026/12/research-2026-12-08-2101-research-what-trama-does-and-what-yaks.md) (the report lives only in that thread; no dok): Trama records decisions with the file paths they touch and looks them up before an agent edits a file (`trama decisions --path`), and flags a record whose source thread has moved on as stale. That session's own caveat: its "yaks has no path-scoped lookup" claim rested on the docs, not `src/`. The nearest thing here is `code:` citations in doks plus `yaks check`'s code-moved finding, which run the other way (dok to code, not code to decision).
