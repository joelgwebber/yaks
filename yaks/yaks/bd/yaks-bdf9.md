---
id: yaks-bdf9
title: 'Design: commit hashes in yaks, now that the farm has its own branch'
status: shorn
type: idea
priority: 2
created: '2026-10-31T15:18:15Z'
updated: '2026-10-31T17:12:33Z'
parent: yaks-039b
tags:
- git
- design
---

`yaks-2610` chose not to store commit hashes in yaks because, with the farm on `main`, recording a hash was itself a commit (circular). A branch farm removes that: writing a sha into a yak changes only the farm branch.

## Found while exploring: `yaks commits` is broken on branch farms

`Farm::commits` in `src/farm.rs` runs `git log --grep=<id>` and `--follow` in the farm root, which is the farm branch's worktree. So it lists `yaks: shorn …` farm commits and misses the code.

Example: `yaks commits yaks-e5fb` lists four farm commits, while the real code commit `e99754d` on `main` is not there. This needs fixing regardless of the rest.

## What recorded hashes would buy

- **Landing record.** `yaks land` already makes one squash commit with a `Squashed-from:` trailer; it could note the landed sha (and the worker sha) on the yak automatically.
- **Private farms.** They must keep ids out of commit messages, so grepping messages can never link them. A sha recorded in the yak is the only link that works there.
- **`yaks commits`** reads recorded shas first, falling back to grepping the code repo (not the farm).
- **Checkpoints for remote visibility** (sibling design yak): a worker's pushed branch and head sha.

## Caveats and open questions

- Worker shas die on squash or rebase; only the landed sha is durable. Record both, and mark which is which?
- Frontmatter (`landed: [sha]`) vs a note event vs both (see the structured comments design).
- Relation to `yaks-d695` (PRs field): the same "where is this yak's code" family of fields.

#### 2026-10-31T15:18:27Z

*delta:Cloud Runners*

The `yaks commits` bug found here is filed separately as [yaks-7a11](/yaks/yaks/7a/yaks-7a11.md), so it can be fixed now, independent of this design.

#### 2026-10-31T15:56:38Z

*delta:Cloud Runners*

Decision (Joel, 2026-10-31): store commit shas in yaks.

- `yaks land` records the landed sha (and the worker's sha) on the yak automatically.
- Workers also leave their branch commits in comments as they go (the convention in `yaks-a3fc`).
- For private farms the recorded sha is the only link from yak to code, and that's acceptable.
- Where the fields live (frontmatter vs note metadata) follows `yaks-6a11`, settled first.

#### 2026-10-31T16:17:15Z

*yakherd*

moved: hairy -> shaving

#### 2026-10-31T17:12:33Z

*yakherd*

Done: `yaks-7a11` (commits greps the code repo), `yaks-735a` (land records `kind: landed` with commit and source; `--yak` for private farms; commits reads recorded shas first), `yaks-4728` (recorded branches). Dogfooded: every landing in the `yaks-039b` family has a landed note (by hand before `7e4a014`, automatic after).

#### 2026-10-31T17:12:33Z

*yakherd*

kind: move
from: shaving
to: shorn
---

moved: shaving -> shorn