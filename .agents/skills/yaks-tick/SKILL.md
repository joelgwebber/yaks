---
name: yaks-tick
description: "Use when the person says \"tick\", \"yaks tick\", \"run the round\", \"run the upkeep round\" or \"do the weekly round\": runs one scheduling round (`yaks tick`), works every yak awaiting an agent (the review, reflection and tidy upkeep yaks among them), and reports what it did and what waits on the person."
---

# Tick: run a round and work what woke

One command from the person, one round. `yaks tick` reopens what is due and says who has to act; this skill is the agent's half: do the work it woke, then say what is left. Nothing runs on a clock (the `yaks-scheduling` skill): the round happens when the person says so, or an agent's own scheduler does.

## The round

1. **Sync, then tick.** `yaks sync` (pull what other machines wrote; a private farm never pushes), then `yaks tick`. Read the report: what regrew, what is overdue or due soon, the inbox, stale claims, the `yaks check` count. If your harness says to run only read-only commands, `yaks tick --dry-run` prints the same report and writes nothing.
2. **Work each yak under *Awaiting an agent*, oldest due first.** `yaks pickup <id> --note "what I'll do"`, do what its description says, note the result, `yaks shorn <id>`. The upkeep yaks point at sections of the `yaks-upkeep` skill (review, reflection, housekeeping): load it and follow the section. A recurring yak regrows by itself next round.
3. **Do the upkeep that shouldn't wait for a weekly clock**, whether or not its yak woke, so one tick leaves the knowledge in shape:
   - `yaks session list --unreviewed` lists notes: run the review ("Reviewing session notes" in `yaks-upkeep`), a batch of eight at a time, at most three batches a tick. If the review yak is also awaiting you, that is the same work: do it once and shear the yak with the account.
   - `yaks check` has findings an agent may act on: run the housekeeping pass, once.
   - Reflection needs a window of new notes to say anything, so it runs when its yak woke, not on every tick.
4. **Sync again** when you are done (`yaks sync`), so the next machine sees it.
5. **Report in a few lines:** what you worked and where the account lives, what is waiting on the person (asks, the yaks awaiting `needs: human`), anything held or left (a backlog that three batches did not clear, findings you left alone and why).

## Rules

- Never answer a yak awaiting a human, and never snooze, slaughter or reparent what you didn't create.
- A yak whose description is unclear or asks for a judgement that is the person's: `yaks ask` it and move on; don't guess.
- Don't write a session note here. The session that talks with the person writes one at its end (`yaks-session`).
- A tick is bounded work. When a batch limit stops you, say so in the report; the next tick continues.
