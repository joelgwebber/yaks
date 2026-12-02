---
id: yaks-60ad
title: Consistent yak/dok row rendering
status: shaving
type: task
priority: 3
created: '2026-12-01T14:34:05Z'
parent: yaks-cdcb
depends_on:
- yaks-9c3e
tags:
- tui
- cli
- doks
---

Examples - yak:
```
potemkin-9033 p3 task     🐑 Poppy protocol core: signing and verifying Session JWTs, delegations and client assertions (shared/poppy)  #poppy
```

dok:
```
Agent-first Voyager: design (draft)             topic    #agent-first #voyager #design  potemkin/doks/design/voyager-agent-first.md
```

This poses a little bit of a design challenge -- They both have keys and titles, but a yak's key is guaranteed to be short (even a large herd is unlikely to get beyond 24-bit ids), while some of the dok ids can be fairly long slugs, making it somewhat difficult to shove at the front of the row like yaks do.

They do at least share many of the basic fields in common -- id, title, type, tag; yaks also have status/priority, but those are short. But the id remains the tricky one for doks. We could solve part of this with an explicit directory hierarchy, as discussed in [yaks-0fa8](/yaks/yaks/0f/yaks-0fa8.md), which would at least get individual doks down to their slugs, which could also be truncated. But some (eg, source `30ba3d99-personal-agent-protocol-draft-04-operations-text.md`) are still quite long. So I think we'd really need a better truncation mechanism. Some ideas on that front:
- Internal truncation so that:
  `verna-end-of-feature-discovery.md` becomes something like
  `verna...overy.md` rather than
  `verna-end-...`.
- Use the unicode ellipsis to get a couple of cells back.
- Make them type-aware, so that we can special-case hashing. Eg:
  `sources/2026-11-10-30ba3d99-personal-agent-protocol-draft-04-operations-text.md` becomes
  `personal...text.md`
- Consider dynamically sizing ids based on content. But this is tricky because:
  in a lazily-rendered tree, we won't *know* all the id widths in advance, and
  it can look pretty weird to have the whole thing jump around as you scroll
  (maybe not terrible, but worth being careful about).

#### 2026-12-02T21:17:15Z

*sched-1 · kind: move · from: hairy · to: shaving · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAIqr6pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
