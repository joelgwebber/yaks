---
id: yaks-eaee
title: attachment promote fails with No such file or directory on a file inside an attached directory
status: shorn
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

#### 2026-12-21T20:07:45Z

*attach-lead*

Fixed in the commit above (not pushed yet).

- `promote_of` and `promote_doc_attachment` copy to the file's base name (`farm::promote_copy`), so a nested name no longer fails with `No such file or directory`; the source's title is the base name.
- `attachments::prune_emptied_dirs` removes every directory the move empties, up to the attachment directory (replacing two `read_dir` checks; `READ_DIRS` for `farm.rs` lowered 4 -> 2).
- `attachments::attachment_name_arg`: `list`'s FILE, `rename`'s old name and `promote`'s file accept the absolute path `attachment list` prints.
- Promoting an attached directory says so and names `attachment list <owner> <dir>/ -r`.

Evidence:

- New test `a_nested_attachment_promotes_by_name_or_by_its_listed_path` in `tests/attachment_list.rs`; full `cargo test -p yaks` green, `cargo fmt --check` and the clippy lint clean.
- On a fresh clone of hearth-webber, 0.0.48 fails (`Error: No such file or directory (os error 2)`); this build promotes `hoa/Governing/AOI.pdf` by name and a Board minutes PDF by its absolute path, and refuses `hoa/Board` with the directory message.
- Docs: the `promote` FILE help in `src/main.rs`, `docs/cli.md`'s attachment section.

#### 2026-12-21T20:07:45Z

*attach-lead · kind: move · from: shaving · to: shorn · thread: ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMMhRpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-21T20:07:45Z

*attach-lead · kind: change · section: fixed*

`yaks attachment promote` works on a file inside an attached directory (by `hoa/Board/x.pdf` or the absolute path `attachment list` prints) and removes the directories it empties; it used to fail with 'No such file or directory'
