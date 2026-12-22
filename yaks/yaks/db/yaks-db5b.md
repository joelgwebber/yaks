---
id: yaks-db5b
title: 'Neighbour links: one farm listing on App, a hint without refused keys, links inside a neighbour''s documents'
status: shaving
type: task
priority: 3
created: '2026-12-22T02:55:04Z'
parent: yaks-50df
tags:
- tui
- links
verify: cargo test -p yaks
---

Left over from landing [yaks-38ed](/yaks/yaks/38/yaks-38ed.md) and [yaks-ad4c](/yaks/yaks/ad/yaks-ad4c.md), which ran in parallel:

- `App` has two handles on this machine's farms: `neighbor_farms` (a `OnceCell<Farms>`, loaded when a neighbour link is followed) and `farms_base` (an `Option<PathBuf>` test seam; completion lists the farms again on every picker open). Make it one: completion reads the same cached listing, and tests set the base once.
- On a neighbour's document the bottom hint still offers `E edit` and `O take out`, which refuse there; drop them from the hint for that view.
- Links written inside a neighbour's documents (`/doks/x.md`, a yak id of its own) are not followed from the pane; following them needs the openers to take the neighbour's roots. The TUI peek pane and a neighbour's images do not read locally either.

#### 2026-12-22T03:09:28Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
