---
id: yaks-a591
title: 'shorn leaves needs: agent set, so tick lists finished yaks as awaiting an agent'
status: shorn
type: bug
priority: 3
created: '2026-12-14T18:25:11Z'
tags:
- cli
---

Found in the 2026-12-14 tick (delta-agent). [yaks-5cda](/yaks/yaks/5c/yaks-5cda.md) and [yaks-741f](/yaks/yaks/74/yaks-741f.md) were answered (`needs: agent`), then a working session moved them hairy -> shaving -> shorn without `yaks pickup`. `pickup` is the only command that clears `needs: agent` (`Farm::pickup`), so both stayed `needs: agent` while shorn, and `yaks tick` listed them under "Awaiting an agent" a day after they landed. The tick cleared them with `pickup` by hand.

Options: `shave`/`shorn` on a yak awaiting an agent clear it with an implied pickup note (the mover is taking the work); or tick and inbox leave out finished yaks that are `needs: agent` (a `needs: human` on a shorn yak still matters, [yaks-bc68](/yaks/yaks/bc/yaks-bc68.md)); or `doctor` flags it. Lean: the first, since moving an answered yak to shaving is taking it.

#### 2026-12-14T23:07:01Z

*memory-1 · kind: move · from: hairy · to: shaving · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: hairy -> shaving

#### 2026-12-14T23:14:37Z

*memory-1 · kind: move · from: shaving · to: shorn · thread: ksQQobtw8z0aRtm7OxvMZr8p4JLOAE33iJIBxBCg_8DSgeNASrgoPHtnOl5O*

moved: shaving -> shorn

#### 2026-12-14T23:14:37Z

*memory-1 · kind: change · section: fixed*

Moving a yak that awaits an agent (`needs: agent`) to shaving or shorn now clears it with a `picked up` note, so `yaks tick` and the inbox stop listing finished yaks as awaiting an agent.
