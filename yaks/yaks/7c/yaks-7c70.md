---
id: yaks-7c70
title: Release v0.0.52
status: shorn
type: task
priority: 2
created: '2026-12-29T22:48:30Z'
tags:
- release
---

Cut v0.0.52 by RELEASING.md: change lines checked, release dok, version bump in Cargo.toml and npm/yaks/package.json, CHANGELOG.md regenerated, gate, tag, publish, verify. First release to run the workflow's new GitHub Release job (yaks-12ef) and the first to publish the Pi gallery keyword (yaks-3ef8).

#### 2026-12-29T22:48:30Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-29T23:23:11Z

*pi-yaks*

v0.0.52 is out: tag v0.0.52 on 66b08adb (the release commit 24ac80e0 plus the test-only fix yaks-56c8, since CI on the release commit failed on a 1-in-70 flake). Workflow run 52632923615: test, five builds, publish and github-release all green first time. Verified from outside: six packages at 0.0.52 with provenance (one took ~8 minutes to appear), the GitHub Release (Latest, body = changelog section), pi install into an empty agent dir, the published binary (yaks 0.0.52, contract 7). Open from this release: the gallery listing (yaks-3ef8).

#### 2026-12-29T23:23:12Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T23:23:12Z

*pi-yaks · kind: change · section: none*

No user-facing change.
