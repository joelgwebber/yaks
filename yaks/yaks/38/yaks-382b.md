---
id: yaks-382b
title: Give explicit markdown formatting guidance in skills
status: shorn
type: bug
priority: 1
created: '2026-10-05T22:10:36Z'
updated: '2026-10-27T01:20:37Z'
parent: yaks-e9de
depends_on:
- yaks-649d
tags:
- markdown
- skills
---

I keep seeing massive chunks of md pasted into a single-line description, making it nigh-unreadable. This may be a byproduct of agents working through the CLI. We should give explicit guidance on markdown formatting, and ensure that it follows the constructs we actually implement in markdown rendering.

#### 2026-10-05T22:26:45Z

*Joel Webber*

Possibly related: [yaks-c53a](/yaks/yaks/c5/yaks-c53a.md)

#### 2026-10-10T20:06:05Z

*delta-lead*

Concrete case for the guidance (2026-10-10, see the failure-mode note on [yaks-c53a](/yaks/yaks/c5/yaks-c53a.md)): the markdown-guidance work here should also say HOW to pass a body, not only how to format it. The one rule: never put a note or description body inside `$( )` or a double-quoted argument. Use `--note - <<'EOF'` (heredoc piped on stdin) or `--note-file PATH`. In a quoted argument or `$(cat <<EOF)`, backticks and `$` in the body can execute (a worker's note ran `top`, which hung its terminal for 10 minutes, and `yaks discover`, whose output ended up in the note).

Where it must appear: the yaks skill (Writing notes and descriptions) already says to pass multi-line text on stdin or from a file; add the explicit "never `$( )`" line there, in `yaks brief`'s output (src/brief.rs, the multi-line notes sentence), and in the coordinating skill's worker brief template. Today the brief says "piped on stdin (`--note - <<'EOF'` ... `EOF`), never as one long argument", which a worker followed in letter and still wrapped in `$(cat ...)`.

#### 2026-10-17T04:26:52Z

*delta-lead*

Folded into [yaks-e9de](/yaks/yaks/e9/yaks-e9de.md) (2026-10-17). The guidance must teach CommonMark semantics, now the decision: a single newline does not break a line, so put each item on a list line or separate paragraphs with a blank line, fence code and pasted output. Also replace the skill's "What the TUI styles / does not style" list (it describes the old per-line highlighter) once the renderer core [yaks-649d](/yaks/yaks/64/yaks-649d.md) lands, and keep the "never put a body in `$( )`" rule from the note above.

#### 2026-10-17T05:16:12Z

*delta-lead*

moved: hairy -> shaving

#### 2026-10-17T05:16:44Z

*delta-lead*

Done (delta-lead):

- The yaks skill's "Writing notes and descriptions" teaches the CommonMark newline rule and lists what the TUI renders (47d5d5e).
- It also says never to put a body inside `$( )` or a double-quoted argument.
- `yaks brief` (src/brief.rs) carries both rules, so every worker brief the coordinating skills paste does too.

Evidence: `cargo test --release` green, including the embedded-skills tests; `yaks brief` output checked.

#### 2026-10-17T05:16:47Z

*delta-lead*

verify: `cargo test -p yaks skills` -> PASS (exit 0)

#### 2026-10-17T05:16:47Z

*delta-lead*

moved: shaving -> shorn