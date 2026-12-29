---
id: yaks-74b8
title: 'RELEASING.md: npx can fail with ETARGET for minutes after a publish; check the registry with curl first'
status: shorn
type: task
priority: 4
created: '2026-12-09T03:40:07Z'
tags:
- docs
- release
---

From the 2026-11-10 release session ([session](/sessions/2026/11/herd-unlock-2026-11-10-2300-model-choice-guidance-and-the-0-0-36.md)): `npx @j15r/yaks@<new>` failed with `ETARGET` for a few minutes after a successful publish (a cached packument). `--prefer-online` or waiting fixed it. `RELEASING.md` has no step for verifying the publish; add one line saying to check the registry with `curl` (or `npm view`) before calling a release broken.

Found while reviewing session notes (the weekly review yak). Not in `docs/` or the skills, so a code-repo change; landing is the human's call.

#### 2026-12-29T23:22:45Z

*pi-yaks*

Done in the RELEASING.md commit above, with what v0.0.52 added: the failure can also read 'platform package is not installed', and one package took about eight minutes. The doc now says to curl each of the six version documents and install into a clean place.

#### 2026-12-29T23:22:46Z

*pi-yaks · kind: move · from: hairy · to: shorn*

moved: hairy -> shorn

#### 2026-12-29T23:22:46Z

*pi-yaks · kind: change · section: none*

No user-facing change.
