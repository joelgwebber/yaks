---
id: yaks-3ef8
title: 'Pi extension: the gallery keyword, a changelog for Pi''s update notice, and a check of the published package'
status: shaving
type: task
priority: 3
created: '2026-12-28T16:42:56Z'
parent: yaks-f43a
tags:
- agent
- release
---

The Pi extension ships inside `@j15r/yaks` as of 0.0.51 ([yaks-5af4](/yaks/yaks/5a/yaks-5af4.md)), installed with `pi install npm:@j15r/yaks`. Two things the packaging decision left open:

- **The `pi-package` keyword.** It lists a package in Pi's public gallery (pi.dev/packages). Not added: it puts the whole launcher package, binary and all, in a gallery of extensions, and it is a public listing. Decide whether to list it, and whether the extension wants a package of its own (a thin `@j15r/yaks-pi`) so the listing is just the extension.
- **A changelog for Pi's update notice.** Pi shows a package's changelog after an update, from `CHANGELOG.md` at the package root or `pi.changelogPath`; yaks's changelog is a projection of the farm's release doks and is not in the npm package. Point `pi.changelogPath` at a Pi-shaped excerpt, or leave the notice empty.

Also check on the published package: that `pi install npm:@j15r/yaks` loads the extension from the registry (it was tried from a local path, and from the tarball layout).

#### 2026-12-28T18:38:22Z

*pi-yaks*

The third item (check the published package) is done as part of v0.0.51: `pi install npm:@j15r/yaks@0.0.51` from the registry works, and the extension runs from the installed package (see [yaks-5af4](/yaks/yaks/5a/yaks-5af4.md)). Left: the gallery keyword (decide whether the whole launcher package, binary and all, belongs in Pi's gallery, or whether the extension wants a thin package of its own) and a changelog for Pi's update notice.

#### 2026-12-28T19:04:18Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving
