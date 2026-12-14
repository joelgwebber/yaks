---
name: yaks-tick
description: "Use when the person says \"tick\", \"yaks tick\", \"run the round\", \"run the upkeep round\" or \"do the weekly round\": runs one scheduling round (`yaks tick`), works every yak awaiting an agent (the review, reflection and tidy upkeep yaks among them), and reports what it did and what waits on the person."
---

# Tick: run a round and work what woke

One command from the person, one round. `yaks tick` reopens what is due and says who has to act; this skill is the agent's half: do the work it woke, then say what is left. Nothing runs on a clock (the `yaks-scheduling` skill): the round happens when the person says so, or an agent's own scheduler does.

## The round

1. **Sync, then tick.** `yaks sync` (pull what other machines wrote; a private farm never pushes), then `yaks tick`. Read the report: what regrew, what is overdue or due soon, the inbox, stale claims, the `yaks check` count, the unreviewed session notes, and the actors with yak notes but no session note (say them in the report; never write a note for someone else's session, and write your own at the end). If your harness says to run only read-only commands, `yaks tick --dry-run` prints the same report and writes nothing.
2. **Work each round yak under *Awaiting an agent*, oldest due first.** `yaks pickup <id> --note "what I'll do"`, do what its description says, note the result, `yaks shorn <id>`. The upkeep yaks point at sections of the `yaks-upkeep` skill (review, reflection, housekeeping): load it and follow the section. A recurring yak regrows by itself next round.
   - **Round work** is a recurring yak (upkeep, feedback collection), a chore, or a small answered ask: do it now.
   - **Build work** is a feature, or an answered ask that rewrites several skill files or `AGENTS.md` and needs a branch and a gate: not a tick's job. Leave it awaiting, and say in the report that it needs a working session and what blocks it. Don't pick it up and leave it half done.
3. **Do the upkeep that shouldn't wait for a weekly clock**, whether or not its yak woke, so one tick leaves the knowledge in shape. Each pass has a bound in items, so a tick never runs for long unasked (a **manual** tick, below, raises each to three times):
   - **Review:** `yaks session list --unreviewed` lists notes: run the review ("Reviewing session notes" in `yaks-upkeep`) on at most **eight**, oldest first. If the review yak is also awaiting you, that is the same work: do it once and shear the yak with the account.
   - **Housekeeping:** `yaks check` has findings an agent may act on: run the pass, once.
   - **Verify:** `yaks check` flags doks as stale or `code-moved`: run the verify pass ("Verifying flagged doks" in `yaks-upkeep`) on at most **three**, oldest flag first. It rewrites prose, with each edit its own commit; list the doks you rewrote in the report so the person can sample them.
   - **Reflection** runs on signal, not the clock: it is due when **three or more** session notes were written since the last round (`yaks session list --since <the day after it>`), or any turn in them was `partial` or `failed`. Otherwise say "reflection: not due" in the report and move on. The window of any pass is since that pass's last round (its last shear note); a round that failed keeps its window.
   - **A manual tick** is one where the person asked for more ("tick hard", "consolidate", "now's a good time to reflect"): raise review and verify to three times their bounds, and run any pass they named even when its signal says not due.
4. **Sync again** when you are done (`yaks sync`), so the next machine sees it.
5. **Report in a few lines:** what you worked and where the account lives, what is waiting on the person (asks, the yaks awaiting `needs: human`), anything held or left (a backlog the bounds did not clear, findings you left alone and why, "reflection: not due").

## Rules

- Never answer a yak awaiting a human, and never snooze, slaughter or reparent what you didn't create.
- A yak whose description is unclear or asks for a judgement that is the person's: `yaks ask` it and move on; don't guess.
- **Name yourself with `YAKS_ACTOR=<name>` on every command, from the first.** In the person's own checkout, don't run `yaks whoami --set`: it writes `yaks.actor` into that checkout's git config, where it stays after you leave and stamps the person's own writes with your name (it did, twice). Where `whoami --set` is refused (a sandbox), `YAKS_ACTOR` is the only way; an unnamed write carries the harness's name.
- **A round the person started is a working session: end it with the session note** (`yaks-session`), unless another thread already writes one for this work (a delegated worker writes none). The yak accounts carry the detail; the note grades the turns and records what to do differently.
- A tick is bounded work. When a batch limit stops you, say so in the report; the next tick continues.
