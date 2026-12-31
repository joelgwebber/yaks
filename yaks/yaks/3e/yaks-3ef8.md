---
id: yaks-3ef8
title: 'Pi extension: the gallery keyword, a changelog for Pi''s update notice, and a check of the published package'
status: shorn
type: task
priority: 3
created: '2026-12-28T16:42:56Z'
parent: yaks-f43a
tags:
- agent
- release
- pi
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

#### 2026-12-28T19:06:56Z

*pi-yaks*

Committed ([0d525661](commit:0d525661)); it takes effect on the next publish (the gallery lists a package by the keyword in a published version). Left out on purpose: a changelog for Pi's update notice. Pi parses `## [x.y.z]` headings and ours are `## [vX.Y.Z]`, so it finds 0 entries in our CHANGELOG.md; a notice would need a re-shaped copy in the package, for little. Also left: the gallery's optional preview image (`pi.image`), for you to choose. Closing this after the next release shows up in the gallery.

#### 2026-12-28T21:19:38Z

*pi-yaks*

How the gallery picks a package up (checked 2026-12-28): Pi's docs say only that the `pi-package` keyword "makes an npm package eligible for discovery" in https://pi.dev/packages. The page shows npm download counts and "3 days ago" on each entry, and npm's own keyword search (`registry.npmjs.org/-/v1/search?text=keywords:pi-package`) returns 16,122 packages and finds pi-subagents, so it is a keyword-driven index over npm metadata. Nothing to submit. The keyword is in the package.json from 0d525661 but not in any published version (0.0.51 predates it), so the package appears after the next publish.

Not known: how often the gallery re-indexes. After the next release, search pi.dev/packages for `@j15r/yaks` (it will not be on the front page, which is ordered by downloads) and close this yak when it is there.

#### 2026-12-29T23:23:10Z

*pi-yaks*

Published in v0.0.52 (run 52632923615): `@j15r/yaks@0.0.52` carries the keywords (`pi-package` first), the `pi.extensions` manifest, the author with jgw@pobox.com, `bugs` with the email, the homepage, and a provenance attestation (all read back from the registry, not from the workflow log). `npm search` returns it with `pi-package`, which is the whole eligibility rule Pi's docs give. `pi install npm:@j15r/yaks@0.0.52` into an empty agent dir installs the extension and pulls the darwin-arm64 binary package; the extension runs there (footer, `/yaks ... --in pane` opening a real split).

Not yet seen: a listing on https://pi.dev/packages (a search for yaks at about 15 minutes after the publish found nothing; the page may render client-side, so a plain fetch proves little). Their indexing delay is unknown. Leave this open until the package is findable there; then close it. The two optional pieces stay unchosen: the gallery's `pi.image` preview, and a changelog for Pi's update notice (Pi parses `## [x.y.z]` headings, ours are `## [vX.Y.Z]`).

#### 2026-12-30T16:08:19Z

*pi-yaks*

2026-12-30: still no listing found. pi.dev/packages has no API we can query (`/api/packages` answers 'reserved for future features') and the page is 60 KB of markup; npm search returns @j15r/yaks 0.0.52 with pi-package. Unchanged: leave open until it is findable there.

#### 2026-12-31T02:49:47Z

*Joel Webber · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-31T02:49:47Z

*Joel Webber · kind: change*

Finished: Pi extension: the gallery keyword, a changelog for Pi's update notice, and a check of the published package
