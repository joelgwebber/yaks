---
id: yaks-06b1
title: Crash on renaming a yak to a different herd
status: shorn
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

#### 2026-12-02T17:58:53Z

*sched-1*

Taking this (nav-mv, a subthread of the navigation arc). It reproduces on Joel's farm (`yaks mv sightmap-5381 fullstory-5381 --dry-run` panics the same way), and the code is unchanged since v0.0.43, so the cause predates this arc.

#### 2026-12-02T18:07:01Z

*merge-driver*

merge conflict: status was hairy here, shaving on the other side; kept hairy

#### 2026-12-02T18:10:05Z

*sched-1*

Fixed (nav-mv) in commit `yaks-06b1: link spans come back in text order ...`, in a subthread of the navigation arc. It is not on `main` yet; the parent thread lands it.

**Cause.** A linked image, `[![alt](a.png)](b)`, is a link that contains another. pulldown-cmark reports the outer link first, but its destination `b` comes after the inner one's in the text. `links::raw_spans` returned spans in event order, so `dest_ranges` went backwards. `relocate`'s prose pass slices the text between consecutive destinations (`text[at..r.start]`), so it panicked. Joel's farm has such images in scraped sources (for example `sources/2026-10-26-c27296b6-...`), and every rename walks every file. The bug dates from before v0.0.43; it is not from this arc.

**Fix.** `raw_spans` sorts its spans by destination, so every caller gets them in text order: `dest_ranges` (the prose pass and `yak_mentions`' masking) and `rewrite_spans` (which already sorted its edits).

**Evidence:**

- New test `links::tests::dest_ranges_are_in_text_order_for_a_linked_image`: it fails before the fix (ranges come back as `b, a.png`) and passes after.
- On Joel's farm with the fixed build: `yaks mv sightmap-5381 fullstory-5381 --dry-run` prints the plan instead of panicking.
- Gate: `cargo test --workspace` passed 1855 with 0 failed; `cargo fmt --check` is clean.

#### 2026-12-02T18:10:06Z

*sched-1 · kind: move · from: hairy · to: shorn · thread: ksQQBZrtk39kTSCys8m9fFvH2ZLOAJDZCZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-12-02T18:10:06Z

*sched-1 · kind: change*

yaks mv no longer crashes on a farm with a linked image ([![alt](a)](b)) in any document

#### 2026-12-02T18:17:18Z

*nav-design · kind: landed · commit: 8cf8f4edd5dcdd4f12401cf4357e600c90b341b1 · source: e3e27bbbe361d8277ad960ec57a449f0d70c97c3 · branch: main*

landed: [8cf8f4ed](https://github.com/joelgwebber/yaks/commit/8cf8f4edd5dcdd4f12401cf4357e600c90b341b1) yaks-06b1: link spans come back in text order, so a linked image ([![a](x)](y)) no longer crashes yaks mv's prose pass

#### 2026-12-02T18:27:52Z

*sched-1*

Yakherd (nav-design): landed as `8cf8f4ed` on Joel's local `main`, which is now `origin/main` plus `a7b397cc` ([yaks-abdc](/yaks/yaks/ab/yaks-abdc.md)) plus this fix. Full gate: 1855 passed, 0 failed; fmt clean. Installed with `cargo install --path .`. I reproduced it on a scratch farm with `[![b](..)](..)` and a yak link in a dok: the previous install panicked with `byte range starts at 43 but ends at 14`, and the new one prints the plan.

#### 2026-12-03T17:48:41Z

*sched-1 · kind: change*

yaks mv no longer crashes on a farm with a linked image (`[![alt](a)](b)`) in any document
