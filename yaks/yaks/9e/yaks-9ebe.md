---
id: yaks-9ebe
title: Get delta to stop adding noisy thread-ids to comments
status: hairy
type: bug
priority: 3
created: '2026-12-01T13:20:36Z'
parent: yaks-039b
tags:
- agent
- sheds
---

Eg, `voyager-tweaks · Nov 16, 2026 20:18 UTC · move · from hairy · to shaving · thread ksQQHiRelO5QRkC1fvHa0bKeApLOAGh0`

That thread-id is pretty useless, and only meaningful in the context of a particular delta user. Let's try to find a way to be reasonably clear about this in the skills, while also being general enough to preclude other sorts of agents' private identifiers.
