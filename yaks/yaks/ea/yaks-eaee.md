---
id: yaks-eaee
title: attachment promote fails with No such file or directory on a file inside an attached directory
status: shaving
type: bug
priority: 2
created: '2026-12-21T19:59:41Z'
tags:
- cli
- links
---

Found on hearth with v0.0.48 (follow-up to [yaks-c55a](/yaks/yaks/c5/yaks-c55a.md)), reproduced on a clone of hearth-webber:

```text
$ yaks attachment promote family/doks/properties/400-summerhour hoa/Governing/AOI.pdf
Error: No such file or directory (os error 2)
```

`Farm::promote_of` and `promote_doc_attachment` copy the attachment to `$TMPDIR/yaks-promote-<pid>/<name>` before `sources::add`, and `<name>` is `hoa/Governing/AOI.pdf`, whose parent directories were never created. After removal only the top attachment directory is cleaned when empty, so emptied sub-directories (`hoa/Governing/`) stay behind.

Also seen: an agent passed the absolute path that `attachment list -r` printed as FILE, and was refused.

Fix: copy to the file's base name (the source's title is the base name too), remove emptied directories up to the attachment directory, accept an absolute path inside the owner's attachment directory as FILE, and say plainly when FILE names an attached directory (promote takes one file).

#### 2026-12-21T19:59:50Z

*attach-lead · kind: move · from: hairy · to: shaving · thread: ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMMhRpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
