---
id: yaks-5af4
title: 'Pi extension: where it lives and how it ships (this repo, its own repo, or personal)'
status: shorn
type: task
priority: 3
created: '2026-12-26T19:46:52Z'
parent: yaks-f43a
tags:
- agent
- release
---

Where the Pi extension lives and how it reaches a user. The first slice goes in `integrations/pi/` in this repo so it is reviewable; this is the question of whether that stays. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

## Options

- **A. In this repo, shipped from the same release.** `integrations/pi/` with a `package.json` carrying a `pi.extensions` manifest, published with the `@j15r/yaks` npm packages (or as its own `@j15r/yaks-pi`) and installed with `pi install npm:...` (Pi's `packages` setting). The contract number from `yaks api` is the coupling between extension and CLI, so one release train keeps them honest.
- **B. Its own repository.** Free of the Rust gates and the release workflow; costs a second place to keep in step with the contract.
- **C. Personal only.** `~/.pi/agent/extensions/yaks/` on one machine; nothing ships. Fine for exploring, wrong if anyone else uses Pi with yaks.

**Lean:** A, unpublished until the first slice has taught us something. The extension checks `yaks api --json` and says so when the CLI is older than it needs, the way the skills already announce an upgrade.

## Not yet read

Pi's `docs/packages.md`: how a package declares extensions and skills, and whether one could also carry the yaks skills, which `yaks skills install` writes to `~/.agents/skills` today.

#### 2026-12-26T19:48:37Z

*pi-yaks · kind: ask · needs: human*

asked: needs human

Where should the Pi extension live and ship? It does not block the first slice, which starts in `integrations/pi/` in this repo; this decides whether that stays.

- **A.** In this repo, shipped from the same release (a Pi package published with the `@j15r/yaks` packages, or as `@j15r/yaks-pi`).
- **B.** Its own repository.
- **C.** Personal only, in `~/.pi/agent/extensions/yaks/`; nothing ships.

**My lean: A**, unpublished until the first slice has taught us something: the `yaks api` contract number couples extension and CLI, so one release train keeps them honest. The reasoning and what I have not yet read (Pi's `docs/packages.md`) are in the description.

#### 2026-12-26T19:53:02Z

*Joel Webber · kind: answer · needs: agent*

Agreed on (A) -- let's do the simplest thing that connects it to the existing yaks packages.

#### 2026-12-26T19:59:04Z

*pi-yaks · kind: pickup*

picked up

Joel chose A: the simplest thing that connects the extension to the existing yaks packages.

#### 2026-12-26T19:59:05Z

*pi-yaks*

Decision (Joel, 2026-12-26): **A**, in this repo and shipped from the same release, "the simplest thing that connects it to the existing yaks packages". Rejected: its own repository (a second place to keep in step with the `yaks api` contract) and personal-only (nothing ships).

Shape: the extension lives in the `@j15r/yaks` npm package itself. `npm/yaks/` gains `extensions/yaks.ts`, a `pi.extensions` manifest in its `package.json` and `extensions/` in its `files`, so `pi install npm:@j15r/yaks` installs the launcher and the extension together, and the release workflow's version lockstep covers it with no new package. Not added yet: the `pi-package` keyword, which would list the package in Pi's public gallery; that waits until the first slice has taught us something.

The first slice, [yaks-b836](/yaks/yaks/b8/yaks-b836.md), does this wiring. What stays open here: the release workflow's packaging of `extensions/` (check `scripts/build-npm.mjs`), a changelog for Pi's update notice, and the keyword.

#### 2026-12-26T20:25:03Z

*pi-yaks*

Two options for the version coupling, from [the survey](/doks/research/pi-extension-landscape.md#6-version-coupling): `pi-dogsled` requires the binary's version to equal the extension's, exactly; ours checks the `yaks api` contract number, which is looser and is what yaks promises harnesses. And since the extension ships in the launcher package, it could run its sibling `bin/yaks.js` (the same version by construction) instead of the first `yaks` on `PATH`; the cost is that a person's own `cargo install` build would not be the one the footer reads. No change made; decide when it matters.

#### 2026-12-28T18:38:21Z

*pi-yaks · commit: 7a9ddc251e4478a24a5461befd6058d7e903cd30*

Shipped as decided (A): the extension rides in the `@j15r/yaks` launcher package. **Released as v0.0.51** (tag on `7a9ddc25`; the CI and release runs are green after reruns): the launcher tarball on npm holds `bin/yaks.js`, the five `extensions/` files and the `pi` manifest, with provenance attestations, and its platform packages are pinned to 0.0.51.

Verified from the **registry**, not a path: `npm i @j15r/yaks@0.0.51` in a scratch directory gives a working `yaks 0.0.51`; `pi install npm:@j15r/yaks@0.0.51` into an isolated Pi lists `@j15r/yaks@0.0.51:yaks.ts`, and that Pi showed the footer, opened `/yaks-view`, took a key and closed it.

What stays open from the decision lives in [yaks-3ef8](/yaks/yaks/3e/yaks-3ef8.md): the `pi-package` gallery keyword and a changelog for Pi's update notice.

#### 2026-12-28T18:38:22Z

*pi-yaks · kind: move · from: hairy · to: shorn*

moved: hairy -> shorn

#### 2026-12-28T18:38:22Z

*pi-yaks · kind: change · section: none*

No user-facing change.
