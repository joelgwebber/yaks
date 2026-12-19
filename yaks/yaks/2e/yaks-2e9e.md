---
id: yaks-2e9e
title: 'Skills: one link table and ''take the fix the warning prints'', in place of the Links bullets'
status: shorn
type: task
priority: 3
created: '2026-12-17T03:14:08Z'
parent: yaks-50df
depends_on:
- yaks-87b1
tags:
- skills
---

Section 5 of [the plan](/doks/design/writing-links.md#5-skills). Once the lint warns on write ([yaks-87b1](/yaks/yaks/87/yaks-87b1.md)), the `yaks` skill's Links bullets become one table ("what you mention → what you write": yak, note, dok, source, session, code file or directory, commit, another farm's yak or file, a path on one machine) and one sentence: yaks warns on stderr when a reference is left bare; apply the fix it prints, or `--fix-links`. Exact grammar stays in `yaks-reference`; the brief's notes line shrinks to match. Check with a cheap-model cold read of the skill files.

#### 2026-12-17T06:01:39Z

*herd-links · kind: move · from: hairy · to: shaving · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-17T06:04:15Z

*herd-links*

Draft in the yakherd's tree (not committed; lands after [yaks-33ef](/yaks/yaks/33/yaks-33ef.md) and [yaks-1588](/yaks/yaks/15/yaks-1588.md) so it names what they built): the `yaks` skill's Links bullets became one table plus "yaks checks what you wrote"; the details moved to `yaks-reference`'s "Links in full".

Cold read by a scout (only the two files, ten scenarios from the sightkick note) answered the commit, directory, neighbour, backtick and results cases correctly. It found, and the draft now fixes:

- the worked "This:" example itself had a bare commit and a bare id;
- fence versus backticks was ambiguous (now: a block is fenced, inline is backticks, a findable thing is a link);
- no row for a whole repo file or a source's short form, no word on the leading `/` or the heading slug;
- the chat-link rule lived only in `yaks-reference`;
- no way to correct an enumeration in a stored note (now: edit that note's text in the file, headers untouched);
- what `3:8` means, and that `--fix-links` in place covers only the latest note.

Still open for landing: the neighbour-config example in `yaks-reference` once `neighbors-1` fixes the syntax, and `--all-notes` if `fixstored-1` names it differently.

#### 2026-12-19T17:54:43Z

*herd-links*

Landed as `931b2cec` with the batch-2 gate green (full suite, fmt, clippy git lint). The table names the forms [yaks-33ef](/yaks/yaks/33/yaks-33ef.md) and [yaks-1588](/yaks/yaks/15/yaks-1588.md) built, including `--all-notes` and the `neighbors:` example in `yaks-reference`.

#### 2026-12-19T17:54:45Z

*herd-links · kind: move · from: shaving · to: shorn · thread: ksQQ8iQyel9uQUCsCtZ7ZfdsppLOALZVBpIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-19T17:54:45Z

*herd-links · kind: change*

The yaks skill's link guidance is one table of what to write for each thing you mention, plus how to act on the lint's warnings
