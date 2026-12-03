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

#### 2026-12-03T02:40:25Z

*sched-1 · kind: ask · needs: human*

asked: needs human

Scope question before building (yakherd `nav-design`). This is the last big piece under [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md), and it's about editing more than navigation. The navigation arc is otherwise done.

Today:

- A yak's header fields get pickers (`S`, `P`, `Y`, `T`, `D`, `R`, `H`) and the create/edit form.
- A dok's frontmatter is raw text in the full-file editor.
- The rows already share one field renderer (`detail::field_rows`, from [yaks-fe9b](/yaks/yaks/fe/yaks-fe9b.md)), so the read side is unified and the edit side is not.

Proposal: one field editor driven by the kind's schema (`schemas/<kind>.md` and the yak's built-in fields).

- Each field row is editable in place: `E` on it, or Enter.
- The schema picks the widget: enum → picker; `tags` → the tag picker; `link` → the `#` picker filtered by kind; date → the date input `Z` uses; anything else → a one-line text field.
- With no schema field it falls back to plain text, since schemas are advisory.
- `+` adds a custom field, and removing one is an empty value.
- Yaks keep their picker keys, which become shortcuts into the same editor.

Questions:

1. **Run it as its own arc**, a new top-level yak with a short design dok, and close [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md) without it? Lean: yes. It touches editors, forms and schemas, not the lens, and [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md) has delivered what it set out to.
2. **Custom fields without a schema:** allow adding them from the TUI? Lean: yes, as plain text, since the CLI's `--set key=value` already allows it.

#### 2026-12-03T04:29:43Z

*sched-1 · kind: answer · needs: agent*

1. Oh yeah, that's no problem. It got lumped into this arc a bit by accident.
2. Agreed, I think that's important.

#### 2026-12-03T04:32:41Z

*sched-1 · kind: pickup*

picked up

Joel agreed: its own arc, and custom fields without a schema are allowed. Graduating it to the top level (nav-design).

#### 2026-12-03T04:32:50Z

*sched-1*

Graduated from [yaks-cdcb](/yaks/yaks/cd/yaks-cdcb.md) to the top level (Joel, 2026-12-03: 'it got lumped into this arc a bit by accident'). Decided: its own arc, and custom fields without a governing schema can be added from the TUI as plain text. The proposal in the ask above is the starting design: write it up as `doks/design/property-editor.md` when this is picked up.
