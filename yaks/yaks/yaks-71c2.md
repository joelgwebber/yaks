---
id: yaks-71c2
title: Search tokenization improvements
status: shorn
type: feature
priority: 3
created: '2026-08-23T02:49:59Z'
updated: '2026-11-30T04:10:24Z'
parent: yaks-23c9
tags:
- search
---

It would be really helpful if yak searches could be a bit more contextually aware. Some examples:
- When I have a field like `source: ...github/issues/123`, it would be great if `123` matched this.
  We might also consider special forms like `source:123` that use tokenization rules to limit the scope of the search.

#### 2026-08-29T17:34:35Z

Also: multiple tokens vs n-grams, so you can clarify "this exact sequence of tokens" vs "this", "that", and "the other" dispersed throughout the text.

#### 2026-11-30T04:10:24Z

*qtree-1 · kind: move · from: hairy · to: shorn · thread: ksQQvf9tyN_TT6-lYi87QcE1GpLOAIXf0pIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shorn

#### 2026-11-30T04:10:24Z

*qtree-1 · kind: change*

search finds identifier parts (issues/123 by 123), phrases as consecutive words, and field:value scopes
