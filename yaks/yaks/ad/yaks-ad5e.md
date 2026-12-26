---
id: yaks-ad5e
title: 'Pi extension: leave the yaks skills out of the catalog where there is no farm'
status: dead
type: idea
priority: 3
created: '2026-12-26T20:24:26Z'
parent: yaks-f43a
tags:
- agent
- skills
---

The yaks skills are installed in `~/.agents/skills`, so all ten sit in the skill catalog of every Pi session in every repo, whether or not there is a farm; the catalog descriptions were measured at about 3 KB in [yaks-113d](/yaks/yaks/11/yaks-113d.md). The extension already knows whether the directory has a farm.

`@srobroek/pi-beads-enforcer` does this for its own skill and tools where there is no store: a `before_agent_start` handler splices the skill out of `event.systemPromptOptions.skills`, and a tool's `prepareLoadout` hook returns `hiddenDeclarations`. Details and line references in [Pi extensions in our area](/doks/research/pi-extension-landscape.md#3-hide-what-a-directory-does-not-need). Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

## Questions

- A person may want a yaks skill in a repo that has no farm yet (to `yaks init` one). Hide only the workflow skills and leave `yaks`, so the first command is still discoverable? Or hide all and rely on the user to ask?
- Measure first: the bytes the catalog entries cost per request, in a repo without a farm, from a real session (Pi's startup `[Skills]` list shows what is loaded).
- Hiding works only while the extension is loaded, so a session without it is unchanged.

#### 2026-12-26T22:09:34Z

*pi-yaks*

Decision (Joel, 2026-12-26): not worth the complexity. He organizes where the yaks skills are installed himself, and does not want anything too clever with skills, which are becoming standard across harnesses. Slaughtered, not deleted: `yaks revive yaks-ad5e` brings it back if the catalog cost ever shows up in a measurement.

#### 2026-12-26T22:09:35Z

*pi-yaks · kind: move · from: hairy · to: dead*

moved: hairy -> dead
