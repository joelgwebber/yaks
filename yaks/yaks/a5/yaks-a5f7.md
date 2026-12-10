---
id: yaks-a5f7
title: 'Consolidation: one home per concept; orphan, overlap and dangling-mention findings (after research)'
status: hairy
type: task
priority: 3
created: '2026-12-10T21:06:13Z'
parent: yaks-5f7e
depends_on:
- yaks-59fe
tags:
- skills
- doks
- cli
---

Joel (2026-12-10): done properly, consolidation should leave less overlap, not more, because each concept gets one "main" place to live. Evidence to test first, in [the research child](/yaks/yaks/59/yaks-59fe.md).

Today `yaks check` finds broken links, stale doks, uncited sources and look-alike kinds. It cannot see: a dok nothing links to (orphan); two doks about the same thing (overlap); a prose mention of a yak, dok or term that should be a link; a fact stated in three places.

## Sketch (to be confirmed or replaced by the research)

- Model-free findings in `src/check.rs`: **orphan** (no incoming links from doks, yaks or skills; derived from the index), **overlap candidates** (shared tags and shared `sources:` citations, title similarity), **repeated claims** only if a cheap signal exists.
- A consolidation pass in the tick round: for each finding, pick the main home (the dok that already has the history and the citations), move text there, leave a one-line link behind elsewhere, and cite the session or yak that explains the move. The `yaks mv` and link rewriting already keep links alive.
- Guard against the map as large as the empire: a finding when a dok is larger than the material it cites, or restates a source instead of claiming and citing.
- Respect Joel's decision (2026-12-01): no generated wiki in the farm; the user's own agent edits doks through the normal commands.

Open: whether "see also" links are worth adding automatically, or only on a consolidation. Lean: only as part of a consolidation, with a reason.
