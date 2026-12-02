---
id: yaks-06b1
title: Crash on renaming a yak to a different herd
status: hairy
type: bug
priority: 3
created: '2026-12-02T17:56:52Z'
tags:
- cli
---

Example (from ~/src/fs/joel):
```
> RUST_BACKTRACE=1 yaks mv sightmap-5381 fullstory-5381

thread 'main' (408180765) panicked at src/relocate.rs:426:46:
byte range starts at 770 but ends at 540
```
The full backtrace doesn't give us much more unfortunately.

#### 2026-12-02T17:56:56Z

*sched-1 · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-02T18:07:01Z

*merge-driver*

merge conflict: status was hairy here, shaving on the other side; kept hairy
