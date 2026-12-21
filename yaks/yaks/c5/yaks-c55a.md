---
id: yaks-c55a
title: 'Attachments: the CLI and the TUI agree on what a document''s attachments are and what names a document'
status: shorn
type: task
priority: 2
created: '2026-12-21T18:09:38Z'
tags:
- cli
- links
---

Found in hearth-webber (the dok `family/doks/properties/400-summerhour.md`, whose attachments are all under `400-summerhour/hoa/<subdir>/*.pdf`):

```text
$ yaks attachment list family/doks/properties/400-summerhour
Error: family/doks/properties/400-summerhour: not a yak id or the farm path of a document (...)
$ yaks attachment list family/doks/properties/400-summerhour.md
no attachments on family/doks/properties/400-summerhour.md
```

The TUI shows the same dok's attachments (`Attachments: 17 files`, a tree) because it lists through `crate::entries`, while `yaks attachment list` lists through its own `read_dir` walker in `src/attachments.rs` that keeps only plain files directly in the directory. Two listers, two answers.

Two children, one per divergence:

- the listing: one lister for attachments, shared by the CLI and the TUI;
- the naming: a document's path without `.md` names it, as a yak's id and a source's bare id already do.

#### 2026-12-21T18:10:03Z

*attach-lead · kind: move · from: hairy · to: shaving · child: yaks-63b4 · thread: ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMMhRpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-21T18:10:55Z

*attach-lead*

Batch (yakherd attach-lead), base `53ecd381`:

- `attlist-1` on [yaks-63b4](/yaks/yaks/63/yaks-63b4.md), model `claude-sonnet-5-5`, Delta thread `ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMMzwpIBxBCA0aLJyrhJPreUvVwLftHG`
- `addrpath-1` on [yaks-082a](/yaks/yaks/08/yaks-082a.md), model `claude-sonnet-5-5`, Delta thread `ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMM17JIBxBCA0aLJyrhJPreUvVwLftHG`

Shared surface: `src/main.rs`; `attlist-1` owns the `AttachmentAction::List` variant, `addrpath-1` the other address-argument help.

#### 2026-12-21T18:40:34Z

*attach-lead · kind: move · from: shaving · to: shorn · thread: ksQQUB5pNEcdRJOwtKtBV6z12ZLOAMMhRpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-21T18:40:34Z

*attach-lead · kind: change*

yaks attachment list shows attached directories (and -r their files), and a document's path may be given without .md
