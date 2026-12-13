---
id: yaks-b0c7
title: yaks check cannot replay on revisions before a schema bump, which limits measuring the loop from history
status: hairy
type: task
priority: 4
created: '2026-12-13T23:45:05Z'
parent: yaks-89d1
tags:
- cli
---

From the research worker (km-research, 2026-12-10): `yaks check` refuses on farm revisions older than the schema bump of 2026-12-03, so "findings by kind at the last round" cannot be recomputed for earlier points; they have to be computed from files at a revision with throwaway scripts, or read from each round's shear note. [yaks-89d1](/yaks/yaks/89/yaks-89d1.md) wants exactly that series. Decide in that work whether the measures block pastes its own count into the shear note (a series that needs no replay) or whether `check` learns to read an older layout read-only. Lean: paste the count; it needs no new code beyond the report.
