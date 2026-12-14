---
id: yaks-a591
title: 'shorn leaves needs: agent set, so tick lists finished yaks as awaiting an agent'
status: hairy
type: bug
priority: 3
created: '2026-12-14T18:25:11Z'
tags:
- cli
---

Found in the 2026-12-14 tick (delta-agent). [yaks-5cda](/yaks/yaks/5c/yaks-5cda.md) and [yaks-741f](/yaks/yaks/74/yaks-741f.md) were answered (`needs: agent`), then a working session moved them hairy -> shaving -> shorn without `yaks pickup`. `pickup` is the only command that clears `needs: agent` (`Farm::pickup`), so both stayed `needs: agent` while shorn, and `yaks tick` listed them under "Awaiting an agent" a day after they landed. The tick cleared them with `pickup` by hand.

Options: `shave`/`shorn` on a yak awaiting an agent clear it with an implied pickup note (the mover is taking the work); or tick and inbox leave out finished yaks that are `needs: agent` (a `needs: human` on a shorn yak still matters, [yaks-bc68](/yaks/yaks/bc/yaks-bc68.md)); or `doctor` flags it. Lean: the first, since moving an answered yak to shaving is taking it.
