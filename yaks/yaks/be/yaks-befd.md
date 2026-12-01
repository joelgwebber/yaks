---
id: yaks-befd
title: Unified property editor across yaks/doks
status: hairy
type: feature
priority: 3
created: '2026-12-01T14:30:08Z'
parent: yaks-cdcb
tags:
- tui
- doks
---

Yaks' properties get structured editing, but doks still just get raw frontmatter with the text editor. We should unify these around a single, structured, schema-based editor UI:
- Use the same TUI editing constructs for both yaks + doks.
- Drive them by schemas as much as possible. Most of the yaks' schema is built in, but our yak.md and other schema files claim to support extension. Remember that schemas are advisory, so a mismatch shouldn't preclude editing the file, though can just fall back to plain-text value editing in the absence of a matching schema field.
- Consider whether or not to support manually-added custom fields, even *without* a governing schema.
