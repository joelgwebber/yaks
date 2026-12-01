---
id: yaks-e2b6
title: 'migrate 10: links to a source''s removed original file are left broken'
status: shaving
type: bug
priority: 2
created: '2026-11-29T21:56:21Z'
tags:
- links
- doks
---

Found on the household farm (hearth-webber, hearth-ab55): after the schema-10 migration, `yaks doctor` reported 99 broken links of the form `/sources/<id>/<Original-Name>.md`.

Cause, in `src/migrate10.rs`: when a source's original is markdown or plain text and identical to `extracted.md`, `plan` deletes the original (`remove.push(f)`) and the text becomes `sources/<id>.md`. But `rewrite_ref` only rewrites `source.md`, `extracted.md` and `files/...`. A link to the original's own name falls through to `_ => return None`, so it is left pointing at a deleted file.

Fix: record each removed original's name on its `Ref`, and rewrite `sources/<name>/<that file>[#frag]` to `sources/<name>.md[#frag]`. Add a test next to `references_follow_and_pins_and_code_stay`. The farm was repaired by hand in hearth-webber 42d6813 (99 links in 6 doks).

#### 2026-12-01T00:50:39Z

*herd-unify · kind: move · from: hairy · to: shaving · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAHx7AZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving
