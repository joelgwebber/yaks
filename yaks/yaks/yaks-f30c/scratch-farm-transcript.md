# yaks-f30c scratch-farm transcript: verbs on a dok

Built from the addr-1 checkout (`target/release/yaks`); farm paths shortened to `~`.

```console

$ yaks dok new doks/topics/a.md --title Topic A --body Body line.
Created doks/topics/a.md
~/.local/share/yaks/farms/addr-1-t-4362cd64/doks/topics/a.md

$ yaks create Links A --description see [a](/doks/topics/a.md)
Created yak-1b04: Links A

$ yaks show doks/topics/a.md
---
type: note
title: Topic A
created: '2026-11-30T16:03:18Z'
---

Body line.
hash: d19bc359d906

$ yaks show /doks/topics/a.md --json
{
  "path": "doks/topics/a.md",
  "hash": "d19bc359d906",
  "type": "note",
  "title": "Topic A",
  "description": null,
  "herd": null,
  "fields": {
    "type": "note",
    "title": "Topic A",
    "created": "2026-11-30T16:03:18Z"
  },
  "body": "Body line.\n"
}

$ yaks update doks/topics/a.md --title Topic A2 --add-tag cli --set owner=me
Updated doks/topics/a.md
hash: a82cde28706a

$ yaks update doks/topics/a.md --old Body line. --new Body line, edited.
Updated doks/topics/a.md
hash: 9e05e40f2ace

$ yaks update doks/topics/a.md --if-hash 000000000000 --set x=1
Error: doks/topics/a.md changed since it was read: its hash is 9e05e40f2ace, not 000000000000; nothing was written (`yaks show <path>` for the current text and hash, then redo the edit)

$ yaks update doks/topics/a.md --note hi
Error: --note is for a yak; doks/topics/a.md has no notes, priority or schedule (on a document: --set/--unset, --title, --type, --add-tag/--remove-tag, --description, --old/--new, --if-hash)

$ yaks attach doks/topics/a.md shot.png build.log
attached shot.png, build.log to doks/topics/a.md (doks/topics/a)

$ yaks attachment list doks/topics/a.md
~/.local/share/yaks/farms/addr-1-t-4362cd64/doks/topics/a/build.log
~/.local/share/yaks/farms/addr-1-t-4362cd64/doks/topics/a/shot.png

$ yaks attachment rename doks/topics/a.md shot.png login
renamed shot.png -> login.png on doks/topics/a.md (doks/topics/a/login.png); links rewritten in 1 document(s)

$ yaks attachment promote doks/topics/a.md build.log
Promoted doks/topics/a/build.log -> sources/2026-11-30-5c3d57cf-buildlog.md; links to it now point there

$ yaks attachment list doks/topics/a.md --json
[
  {
    "name": "login.png",
    "path": "~/.local/share/yaks/farms/addr-1-t-4362cd64/doks/topics/a/login.png"
  }
]

$ yaks mv doks/topics/a.md doks/topics/b.md
Moved doks/topics/a.md -> doks/topics/b.md
  yak-1b04: 1 link
  doks/topics/a.md: 1 link

$ yaks show doks/topics/b.md
---
type: note
title: Topic A2
created: '2026-11-30T16:03:18Z'
owner: me
tags:
- cli
---

Body line, edited.

![login](b/login.png)

[build](/sources/2026-11-30-5c3d57cf-buildlog.md)
hash: 900695a70136

$ yaks refs doks/topics/b.md --incoming
doks/topics/b.md  Topic A2
  yak-1b04  L1  /doks/topics/b.md

$ yaks path doks/topics/b.md
~/.local/share/yaks/farms/addr-1-t-4362cd64/doks/topics/b.md

$ yaks dok show doks/topics/b.md
---
type: note
title: Topic A2
created: '2026-11-30T16:03:18Z'
owner: me
tags:
- cli
---

Body line, edited.

![login](b/login.png)

[build](/sources/2026-11-30-5c3d57cf-buildlog.md)
hash: 900695a70136
```
