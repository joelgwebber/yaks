---
id: yaks-0f3a
title: Shard the yaks directory for GitHub's 1000-entry listing cap?
status: shorn
type: idea
priority: 4
created: '2026-11-14T11:21:03Z'
parent: yaks-48b6
tags:
- links
- git
---

Deferred from [yaks-1151](/yaks/yaks/11/yaks-1151.md) (Joel, 2026-11-14): reconsider later.

GitHub's web listing truncates a directory at 1,000 entries ("4,185 entries were omitted" on nodejs/node). Direct links to files still work, and the farm branch has no code search to lose. This farm's `yaks/yaks/` holds 881 files.

Sharding by id prefix (`<herd>/yaks/<2 hex>/<id>.md`) keeps a yak's path stable for life, but since links store paths (the stored yak-link decision) it is another link rewrite, so weigh it before the next schema bump rather than after. Alternatives: a generated index page (clashes with "any index is derived"), or nothing.

Revisit when a farm passes about 800 yaks in one directory and someone browses it on the web.

#### 2026-12-01T00:50:24Z

*herd-unify*

Fixed by schema 11 ([yaks-48b6](/yaks/yaks/48/yaks-48b6.md)): yak files are sharded by id prefix, `<herd>/yaks/<s1>/<id>.md`. On this farm after the migration `yaks/yaks/` lists 252 entries (at most 256 shards, growing ids add a level) and the fullest shard holds 14 files, far under GitHub's 1,000-entry cap.

#### 2026-12-01T00:50:25Z

*herd-unify · kind: move · from: hairy · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-12-01T00:50:25Z

*herd-unify · kind: change · section: none*

No user-facing change.
