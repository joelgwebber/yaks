# yaks migrate rehearsal on COPIES of the real farm (schema 11 -> 12)

Binary: `./target/release/yaks` built from this checkout (`yaks-adb5` work tree). The real farm was never touched.

**Copy A** (the faithful one): `git clone --branch yaks --single-branch "$(yaks path)"`, origin removed, so history (and so pinned links) is kept. HEAD `a03e2115` (`yaks: updated yaks-adb5`). **Copy B** (the brief's recipe): `git archive HEAD | tar -x` into a fresh repo; same counts, see the end.

## --dry-run (copy A)

```
would migrate (schema 11 -> schema 12):
  sources by month: 50 source file(s) and 11 director(ies) to move into sources/YYYY/MM/ (git renames, no content change)
  source links: 129 reference(s) in 29 file(s) to move to sources/YYYY/MM/
0 yak file(s) to rewrite (dry run: nothing written; re-run without --dry-run)
```

## real run (copy A)

```
migrated (schema 11 -> schema 12):
  sources by month: 50 source file(s) and 11 director(ies) moved into sources/YYYY/MM/ (git renames, no content change; commit aced5476)
  source links: 129 reference(s) in 29 file(s) moved to sources/YYYY/MM/; commit 1d852ffd
0 yak file(s) rewritten; the migration is committed (3 commit(s), each marked Mechanical: aced5476 1d852ffd 1a6992bc)
```

## the three commits

```
1a6992bc yaks: migrate the farm to schema 12
Yaks-Actor: src12-1
Mechanical: migrate

1d852ffd yaks: schema 12 links: 129 source reference(s) at sources/YYYY/MM/ (29 file(s))
Yaks-Actor: src12-1
Mechanical: migrate

aced5476 yaks: file the sources by month, schema 12 (50 file(s), 11 director(ies) to sources/YYYY/MM/; no content change)
Yaks-Actor: src12-1
Mechanical: migrate

```

## the move is pure renames: `git show -M --name-status --format= HEAD~2 | cut -f1 | sort | uniq -c`

```
 233 R100
```

## the links commit touches only modified files: `git show --name-status --format= HEAD~1 | cut -f1 | sort | uniq -c`

```
  29 M
```

## re-run

```
nothing to migrate: the farm is on schema 12
```

## citations and links survive

`yaks check` (installed schema-11 yaks before, this build after, `YAKS_NO_INDEX=1`): `diff` of the two outputs is empty. Same for `yaks doctor`. The before/after lines:

```
Found 19 findings:
Found 19 findings:
uncited-source findings before: 0, after: 0
Found 3 farm-integrity issues:
Found 3 farm-integrity issues:
  yaks-5250:L1: (/sessions/2026/11/claude-2026-11-10-1653-personal-agent-protocol-sources-browser.md) no such file in the farm
```

The one broken link in both is a session-note path unrelated to sources. The pinned flat link in yaks-c955 (`...manifesto-2.png@33f5db7f`) is not rewritten and resolves through git.

## sample of the link rewrite (`git show HEAD~1 -- doks/research/no-ai-slop-manifesto.md`)

```diff
-[The source](/sources/2026-11-21-7a2e5a46-no-ai-slop-a-manifesto-aie-code-summit-2026.md) is short. It values outcomes over output, understanding over speed, our own thinking over a model's first draft, better work over easier work, and im
+[The source](/sources/2026/11/2026-11-21-7a2e5a46-no-ai-slop-a-manifesto-aie-code-summit-2026.md) is short. It values outcomes over output, understanding over speed, our own thinking over a model's first draft, better work over easier work
```

## copy B (archive, no history)

```
would migrate (schema 11 -> schema 12):
  sources by month: 50 source file(s) and 11 director(ies) to move into sources/YYYY/MM/ (git renames, no content change)
  source links: 129 reference(s) in 29 file(s) to move to sources/YYYY/MM/
0 yak file(s) to rewrite (dry run: nothing written; re-run without --dry-run)

migrated (schema 11 -> schema 12):
  sources by month: 50 source file(s) and 11 director(ies) moved into sources/YYYY/MM/ (git renames, no content change; commit 1d00e14)
  source links: 129 reference(s) in 29 file(s) moved to sources/YYYY/MM/; commit 4e1d841
0 yak file(s) rewritten; the migration is committed (3 commit(s), each marked Mechanical: 1d00e14 4e1d841 88ed7eb)
```

On copy B `doctor` reports one more broken link than before: the pinned `@33f5db7f` link, because that copy has no commit 33f5db7f. On the real farm it exists (`git cat-file -e 33f5db7f:./sources/2026-11-05-0272f64e-proton-engineering-manifesto-page-2-of-3/manifesto-2.png` succeeds), as copy A shows.
