---
id: yaks-7b92
title: 'The always-loaded set: define it, give it a budget, check it (after research)'
status: hairy
type: task
priority: 3
created: '2026-12-10T21:06:13Z'
parent: yaks-5f7e
depends_on:
- yaks-59fe
tags:
- skills
- cli
---

Joel (2026-12-10): a limited always-loaded set is reasonable per what he has read; let the research choose the shape.

Today only `lessons.md` has a budget (about 50 lines). What an agent reads at every session start, measured on 2026-12-09: `AGENTS.md` 225 lines, 12.9 KB; the `yaks` skill 274 lines, 32 KB (the article's example caps its index at 25 KB); `yaks-upkeep` now 152 lines. Claude Code loads the first 200 lines or 25 KB of `MEMORY.md`. No AI Slop proposes a word budget on skills as a test ([yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) item 4, "every addition argues for a subtraction").

Decide, from the research: which files are the always-loaded set per harness (what loads at start versus on demand); the budget for each; whether the budget is a test (hard) or a `yaks check` finding (advice), the open question in the No AI Slop dok; and what demotes text out (a link to a dok or section loaded on demand). Then build the check. Fold in No AI Slop's item 4 rather than doing it twice.

#### 2026-12-10T21:16:27Z

*memory-1*

Data point (2026-12-10): the `yaks` skill is now 44.5 KB, 322 lines (was 32 KB on 2026-12-09, measured earlier in the thread against `main` at v0.0.35, so the growth is partly version drift). Always-loaded budget decisions should start from the v0.0.45 sizes: `yaks` 44.5 KB, `yaks-coordinating` 18.9 KB, `yaks-research` 16.3 KB, `yaks-upkeep` 11.8 KB.

#### 2026-12-13T20:38:12Z

*tick-1*

Proposal 4 of [the No AI Slop findings](/doks/research/no-ai-slop-manifesto.md#what-yaks-could-do) (a word budget on the bundled skills) is this yak, as its description already says; Joel confirmed on [yaks-a1dc](/yaks/yaks/a1/yaks-a1dc.md) (2026-12-13), and chose the budget numbers and the advisory check on [yaks-113d](/yaks/yaks/11/yaks-113d.md).
