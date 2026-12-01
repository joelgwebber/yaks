# Schema 11 rehearsal (yaks-48b6)

On a fresh clone of the real farm (`git clone "$(yaks path)" /tmp/s11-farm`, origin removed, own `XDG_CACHE_HOME`), never the real farm. Binary: `target/release/yaks` of worker `schema11-1`, base `b2b9c256`. Before-state read with the installed schema-10 `yaks`. Script: `rehearse.sh` (attached).

## `yaks migrate --dry-run`

```
would migrate (schema 10 -> schema 11):
  shards: 869 yak file(s) and 190 attachment dir(s) to move into <herd>/yaks/<s1>/ (git renames, no content change)
  yak links: 958 link(s) in 85 file(s) to move to their sharded path; 3751 bare mention(s) in 681 file(s) to make links
  sources as links: 50 `sources:`/`part_of:`/`superseded_by:` entr(ies) in 14 file(s) to write as /sources/<id>.md
  updated: retired: 869 yak(s) to lose their `updated:` line (the modified time comes from git)
0 yak file(s) to rewrite (dry run: nothing written; re-run without --dry-run)
```

## `yaks migrate`

```
migrated (schema 10 -> schema 11):
  shards: 869 yak file(s) and 190 attachment dir(s) moved into <herd>/yaks/<s1>/ (git renames, no content change; commit 394c8420)
  yak links: 958 link(s) in 85 file(s) moved to their sharded path; 3751 bare mention(s) in 681 file(s) made links; commit cef5ae9e
  sources as links: 50 `sources:`/`part_of:`/`superseded_by:` entr(ies) in 14 file(s) written as /sources/<id>.md
  updated: retired: 869 yak(s) lost their `updated:` line (the modified time comes from git)
0 yak file(s) rewritten; the migration is committed (3 commit(s), each marked Mechanical: 394c8420 cef5ae9e 6e613949)
```

`git status --short` after: empty (0 lines). A second `yaks migrate`:

```
nothing to migrate: the farm is on schema 11
```

and HEAD stays `6e613949 yaks: migrate the farm to schema 11 (sources as links, updated: retired, canonical frontmatter: 883 file(s))`, status empty.

## `git log --stat -3` (stat lines elided)

```
commit 6e61394963c58471b20f20421fef059d2c6058b4
Author: rehearsal <r@localhost>
Date:   Mon Nov 30 23:48:23 2026 +0000

    yaks: migrate the farm to schema 11 (sources as links, updated: retired, canonical frontmatter: 883 file(s))
    
    Yaks-Actor: schema11-1
    Mechanical: migrate

 885 files changed, 52 insertions(+), 921 deletions(-)

commit cef5ae9e45995c2f08b462bb61c80809298dfccb
Author: rehearsal <r@localhost>
Date:   Mon Nov 30 23:48:22 2026 +0000

    yaks: schema 11 links: 958 yak link(s) at their sharded paths, 3751 prose mention(s) as links (685 file(s))
    
    Yaks-Actor: schema11-1
    Mechanical: migrate

 685 files changed, 3360 insertions(+), 3360 deletions(-)

commit 394c84208dacce86de6eeef392c7a10e23ddee3b
Author: rehearsal <r@localhost>
Date:   Mon Nov 30 23:48:20 2026 +0000

    yaks: shard the yak files by id, schema 11 (869 file(s), 190 attachment dir(s); no content change)
    
    Yaks-Actor: schema11-1
    Mechanical: migrate

 1286 files changed, 0 insertions(+), 0 deletions(-)
```

## The move commit is pure renames

`git show -M --stat HEAD~2 | tail`:

```
 yaks/yaks/{ => fe}/yaks-fe9b/mixall-all.png                               | 0
 yaks/yaks/{ => fe}/yaks-fe9b/session.txt                                  | 0
 yaks/yaks/{ => fe}/yaks-fe9b/yak-pane.png                                 | 0
 yaks/yaks/{ => fe}/yaks-fe9b/yak.png                                      | 0
 yaks/yaks/{ => fe}/yaks-feaf.md                                           | 0
 yaks/yaks/{ => ff}/yaks-ff4c.md                                           | 0
 yaks/yaks/{ => ff}/yaks-ff8e.md                                           | 0
 yaks/yaks/{ => ff}/yaks-ffa5.md                                           | 0
 yaks/yaks/{ => ff}/yaks-ffae.md                                           | 0
 1286 files changed, 0 insertions(+), 0 deletions(-)
```

`git show -M --name-status --format= HEAD~2 | cut -f1 | sort | uniq -c`:

```
1286 R100
```

## The fields commit: everything beyond the `updated:` deletions

The canonical-writer pass changed nothing on this farm beyond the field edits (its frontmatter was already canonical): `git show -U0 HEAD`, minus `-updated:` lines, sorted and counted:

```
   3 -part_of: sources/2026-11-05-40f53e77-joseph-cox-tweet-proton-ctos-ai-manifesto.md
   3 +part_of: /sources/2026-11-05-40f53e77-joseph-cox-tweet-proton-ctos-ai-manifesto.md
   2 +11
   1 -part_of: sources/2026-11-05-ab6fc4f7-youtube-metadata-deeplearningai-spec-driven.md
   1 -part_of: sources/2026-11-05-04642f1f-yass-yet-another-spec-system-donjaimeyass-repo.md
   1 -9
   1 -10
   1 +part_of: /sources/2026-11-05-ab6fc4f7-youtube-metadata-deeplearningai-spec-driven.md
   1 +part_of: /sources/2026-11-05-04642f1f-yass-yet-another-spec-system-donjaimeyass-repo.md
```

(`schema` 10 -> 11; the `.yaks/schema` stub 9 -> 11.)

## doctor and check

Before (schema 10 binary):

```
Found 3 farm-integrity issues:

Dangling depends_on:
  yaks-5e8d depends_on yaks-0079,yaks-bdae,yaks-a041 but no such yak exists
  yaks-d262 depends_on yaks-7058,yaks-bcd4,yaks-1ebf but no such yak exists

Broken link (a farm path or attachment that does not exist, or a ../ link):
  yaks-5250:L1: (/sessions/2026/11/claude-2026-11-10-1653-personal-agent-protocol-sources-browser.md) no such file in the farm
```

After:

```
Found 3 farm-integrity issues:

Dangling depends_on:
  yaks-5e8d depends_on yaks-0079,yaks-bdae,yaks-a041 but no such yak exists
  yaks-d262 depends_on yaks-7058,yaks-bcd4,yaks-1ebf but no such yak exists

Broken link (a farm path or attachment that does not exist, or a ../ link):
  yaks-5250:L1: (/sessions/2026/11/claude-2026-11-10-1653-personal-agent-protocol-sources-browser.md) no such file in the farm
```

The same 3 findings: `yaks-5250`'s broken session link and the dangling deps of `yaks-5e8d` and `yaks-d262`. (The brief says "3 doctor issues ... `yaks-d262`'s dangling deps"; the third is `yaks-5e8d`'s, present before the migration.) `yaks check` after is identical to before once shard directories are normalised away (`diff` empty), ending:

```
note: 2 doks cite `code:` paths, not checked: no code checkout is reachable (run from one)

note: 42 release doks not checked against their yaks: no code checkout is reachable (run from one)
```

## Shards

```
shard dirs:      252
      14 yaks/yaks/bd/
      12 yaks/yaks/bc/
      11 yaks/yaks/15/
entries in yaks/yaks/:      252
```

## Counts before/after

```
## before
path links to yaks:      960
prose mentions (bare ids outside links/code, naive grep):     4844
updated: lines in yaks:      869
## after
path links to yaks:     4717
prose mentions (bare ids outside links/code, naive grep):     2253
updated: lines in yaks:        0
```

The naive grep for leftover bare `yaks-xxxx` tokens after, classified (the migration skips each of these by rule; the authority is the markdown parser, and a second `migrate` finds 0 mentions left to convert. "other" are lines this line-based classifier cannot place; a sample checked by eye were all inside code spans, e.g. `` `[S] yaks-b47b ... needs:human` ``):

```
 1586 frontmatter (titles, parent, depends_on)
  338 code span
  115 code block
   85 other
   71 not a yak id
   24 note metadata line
   23 heading
    8 old-shape note metadata (key: value)
    3 link text
```

## `list --sort modified --all`: same order

`cmp before-list.txt after-list.txt`: identical (byte for byte, all 995 rows). Top 10 after:

```
  [S] yaks-48b6  p2 task     Schema 11: sharding, growing ids, sources as links, prose mentions to links, upda
  [H] yaks-8a9d  p3 feature  Scroll minimum amount necessary to keep [n]ext search result in-view [tui]
  [N] yaks-6d18  p3 bug      Tests write index caches into the real ~/Library/Caches/yaks/index [tests]
  [H] yaks-6905  p3 task     Yak order, filter, and family consistency across sheds, inbox, starred, all [tui]
  [H] yaks-abdc  p3 idea     Reconsider design for moving among tabs while in detail mode [tui] ⚠ needs:huma
  [S] yaks-7e32  p2 design   One document model: yaks, doks, sessions and sources on one set of constructs [de
  [N] yaks-e052  p3 feature  Notes on doks: the note log as a capability any kind can switch on [doks]
  [H] yaks-4a0d  p4 idea     Validated note kinds: schemas for --meta per note kind, advisory [doks,agent]
  [N] yaks-da00  p2 feature  CLI restructure: verbs on any document, grouped help, shared flag sets, one JSON 
  [N] yaks-8d53  p3 task     CLI ergonomics for agent-driven bulk & refactor operations [cli,agent]
```

## `refs --incoming`: same set, plus the converted mentions

`yaks-7e32`: nothing lost; gained (doks whose bare mention became a link, now counted as a dok link):

```
>   dok      doks/design/farm-layout-and-links.md:L133
>   dok      doks/design/files-directories-archives.md:L118
>   dok      doks/design/knowledge-store.md:L45
>   dok      doks/design/note-format.md:L68
>   dok      doks/design/one-document-model.md:L166
>   dok      doks/design/one-document-model.md:L182
>   dok      doks/design/tui-model.md:L310
```

`yaks-3b08`: nothing lost; gained (doks whose bare mention became a link, now counted as a dok link):

```
>   dok      doks/design/one-document-model.md:L166
```

Every yak reference before is there after; the doks that only mentioned the id in prose now link it, so `refs` lists them as dok links (before, `refs --incoming` listed only the yaks that mentioned it, not the doks).

## TUI on the migrated clone

- `tui-yak.svg`: [yaks-7e32](/yaks/yaks/7e/yaks-7e32.md) detail; `Modified: 3h ago` from the index (the mechanical commits did not move it).
- `tui-yak-links.svg`: [yaks-1c89](/yaks/yaks/1c/yaks-1c89.md); `yaks-44b3`, a bare mention before, is a link.
- `tui-dok.svg`: `doks/design/one-document-model.md`; "Tracked by [yaks-7e32](/yaks/yaks/7e/yaks-7e32.md)", a bare mention before, is a link.
- `tui-all.svg`: All, newest first: the same order as `list --sort modified`.

![yak with converted links](tui-yak-links.png)

![dok](tui-dok.png)

![All](tui-all.png)

