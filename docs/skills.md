# Skills & workflows

Skills are prose guidance that rides *on top of* the tools — the least direction
that measurably changes an agent's behavior. yaks keeps the tools unopinionated
and puts methodology in skills, so different working styles fit the same core.

Ten skills ship, and `yaks skills install` installs all of them: `yaks` and
`yaks-tracker` for any project, `yaks-working` and `yaks-coordinating` for
running several agents over one farm, `yaks-research` for research that
leaves doks and sources behind, `yaks-scheduling` for recurring yaks and
`yaks tick`, `yaks-upkeep` for reviewing session notes, reflecting on them
and tidying the doks, two small entry points a person can name, which a harness
shows as slash commands (`yaks-tick` runs a round, `yaks-session` writes the
session note), and `yaks-reference`, the exact syntax the `yaks` skill leaves out
so it stays short. There is no subset to choose.

## Where skills install

| Flags | Destination |
|---|---|
| `--dir <path>` | exactly that directory (wins over everything) |
| `--user` | `~/.agents/skills` |
| *(none)*, inside a git repo | `./.agents/skills` in the **git top-level** of the cwd — project-local, so agents working in the project find the skills and you can commit them |
| *(none)*, outside a git repo | `~/.agents/skills` (and it says so) |

`install` prints the destination it chose. In a yaks checkout the project-local
default *is* the skills source, so the source guard (below) refuses and names
`--user` / `--dir` as the way out. `yaks skills status` uses the same default
directory and flags.

This repo's own skills live in `.agents/skills/<name>/` — real files,
the single source of truth (no `skills/` directory, no symlinks; agent harnesses
such as Delta discover project skills there but skip symlinked skill dirs). What
ships is decided by the **explicit `BUNDLED` list** in `src/skills.rs`, *not* by
what sits in that directory. The list names each skill **and its files** (a skill
may be more than a `SKILL.md`: an extra file is installed with mode 0755 when its
entry says it is executable; none ships today, since the landing script became
`yaks land`), and a test fails if a bundled skill's
directory holds a file the list omits. (Four companion skills, `yaks-coordinating-team`, `-private`,
`-worktrees` and `-delta`, were folded into `yaks-coordinating`; `yaks skills
install` removes an untouched installed copy of them and `skills status` reports
any left as `retired`.)
Any other project-local skill placed in `.agents/skills/` is never embedded or
installed unless someone adds it to that list on purpose.

## Installing, updating, and staying honest

The bundled `SKILL.md` files are baked into the binary, so the shipped `yaks`
always carries the skill matching its version. Installed copies get a
**provenance stamp** in their frontmatter, under the spec's `metadata:` field:

```yaml
metadata:
  yaks-version: "0.0.9"
  yaks-digest: "a64a55994a8ee572"
  yaks-files: "run.sh=0f3c…"    # only for a skill that ships other files
```

The stamp lives in `SKILL.md`. A skill's other files (a script) carry no stamp
of their own; the stamp records their digests as written, so an untouched script
from an older yaks upgrades while one you edited is `modified` and kept. A skill
is installed, upgraded and protected as a unit, and its verdict is its most
demanding file's (`status` names the file when it isn't `SKILL.md`).

That stamp is what makes an installed skill *identifiable* rather than an
anonymous copy, so yaks can tell "the tool moved on" from "a human edited
this" instead of just clobbering. `yaks skills status` reports the verdict:

| State | Meaning | What yaks does |
|---|---|---|
| `current` | Identical to this binary's copy | nothing |
| `stale` | Untouched since install, and this yaks is newer | upgrades it (user-level automatically; a project-local one is announced, and `yaks skills install` upgrades it) |
| `adoptable` | Unstamped but identical to ours (a pre-stamp install) | adopts it (stamps it) |
| `held` | Untouched, but installed by a yaks **not older** than this one | nothing — refuses to downgrade |
| `modified` | Edited after install | nothing without `--force` |
| `unmanaged` | Unstamped and not ours — hand-written or another tool's | nothing without `--force` |
| `source` | Resolves onto a yaks checkout's own `.agents/skills/` (often via a symlink) | nothing, **even with `--force`** |

**Ordinary `yaks` commands top this up automatically.** The common failure is an
agent running against a stale skill and nobody remembering to re-run the
installer, so a normal invocation installs what's absent and upgrades what's
cleanly `stale`. It deliberately never touches `modified`, `unmanaged`, `held`,
or `source`, only ever writes `~/.agents/skills` (never a project-local
`.agents/skills`: those are files in your working tree, so they get a notice
instead, below), and writes atomically so parallel agents can't tear a file. Set
`YAKS_SKILLS_AUTOSYNC=0` to disable it, and the notice below, for CI or
sandboxes. `yaks doctor` reports anything left needing a decision.

**A stale project-local install is announced, never rewritten.** When an
ordinary command runs inside a git repo whose `./.agents/skills` holds a
`stale` skill, it prints one line to stderr:

```
note: the skills in .agents/skills are from yaks 0.0.12, this is 0.0.13: run `yaks skills install` to update them
```

(With several stale skills the version is the oldest.) `yaks skills
install` upgrades a cleanly stale skill with no `--force`, so that is the whole
fix. It is said **once per yaks version per checkout**: the version announced is
remembered in `<git-dir>/yaks-skills-notified`, in the checkout's git dir, so
nothing in the working tree changes and every clone or linked worktree is told
once. It is not printed with `--json`, for `skills` and `init` (they print their
own status), when `YAKS_SKILLS_AUTOSYNC=0`, or when the marker can't be written
(a read-only `.git`: a notice that can't be remembered would repeat). It never
fires for `modified`, `unmanaged`, `held` or `source` skills (your call), or for
an absent skill. `yaks skills status` and `yaks doctor` give the same advice in
the same words whenever you ask.

Because auto-upgrade keys on the **version**, a skills-only edit doesn't reach
users until the next release — two binaries at the same version never fight over
an install (that's the `held` rule). When iterating locally, use
`yaks skills install --force` (in a git repo add `--user` to target
`~/.agents/skills`).

> **If you develop yaks:** this repo's `.agents/skills/` *is* the source of the
> skills (and what agents working in the repo load). Symlinking
> `~/.agents/skills/yaks` at `.agents/skills/yaks` is a handy way to run the live
> skill everywhere — but it means the "installed" skill *is* the source. yaks
> detects both cases (`source`) and refuses to write into `.agents/skills/`
> directly or through a link, with or without `--force`. Without that guard, an
> older `yaks` on your `PATH` would silently revert your edits to its baked-in
> copy, which looks exactly like an authored change in `git status`.

| Skill | Use it when… |
|---|---|
| **`yaks`** | Managing tasks in a farm — the commands, the workflow, where the farm lives and when to sync. |
| **`yaks-tracker`** | Relating yaks to external issue trackers (Jira/Linear/GitHub) as a one-way roll-up projection. |
| **`yaks-working`** | Taking one yak from hairy to shorn with a legible trail. |
| **`yaks-coordinating`** | Coordinating a shared farm across parallel agents and humans, in Delta threads or git worktrees. |
| **`yaks-scheduling`** | Work that should come back on a schedule: running a round (`yaks tick`), recurring and due-dated yaks, and the rules for a skill that mirrors an outside queue (pull requests, tickets) into yaks. |
| **`yaks-research`** | Research, comparison or planning yaks that should leave knowledge behind: finding what the farm knows, saving and citing sources, writing doks and typed doks, and what belongs in `docs/` instead. |
| **`yaks-upkeep`** | Keeping a farm's knowledge in shape: reviewing session notes into doks (`yaks session promote`), reflecting across them into a lessons dok, a housekeeping pass over `yaks check`'s findings, and a verify pass that checks flagged doks against the code and rewrites what drifted, each brought back by a recurring yak or by a tick. |
| **`yaks-tick`** | The person says "tick", "run the round" or "run the upkeep round": sync, `yaks tick`, work every yak awaiting an agent, run the review and tidy backlog, sync, report. A harness shows it as the slash command `/yaks-tick`. |
| **`yaks-reference`** | The exact syntax the `yaks` skill leaves out, loaded on demand so the skill every session reads stays short: filters and `--where` queries, note metadata, the task-file format with due dates and recurring yaks, and the full link grammar (commits, directories, `yaks url`, attachments and archives, image captions and sizes). |
| **`yaks-session`** | The end of a working session, or "write the session note": the one note that ties the session's yak notes together, grades its turns and records its lessons (`yaks session note`). |

## The design test (what is a tool vs a skill)

If a thing is expressible as a CLI query or mutation over the task files, it
belongs in the **tool**. If it assumes sub-agents, worktrees, or a particular
orchestration, it belongs in a **skill**. The files and the CLI are the
contract; coordination is prose on top. A convention graduates from skill to
tool (a flag, a field, a `doctor` check) once it has earned its place.

## `yaks-working` — one yak, honestly

The per-yak discipline the other skills lean on:

- **Notes first.** Re-read a yak (freshest note first) before starting — a human
  or another agent may have added feedback or moved it.
- **One writer per yak.** Split shared work into child yaks so each has a single
  owner and a clean file scope.
- **Evidence before shear.** Don't move a yak to `shorn` without a note that
  records what was done and how it was verified (`doctor --strict` checks this).
- **Ask, don't guess.** On a decision that needs a human, `yaks ask` and hand
  back — never clear your own `needs` block.

## `yaks-coordinating` — careful parallelism

Conventions for running a small number (2–4) of agents over one farm reliably.
The load-bearing ideas, all validated by dogfooding:

- **One live farm.** With the farm on its own branch, every checkout (the
  human's, the yakherd's, each worker's) reads and writes the same farm, so
  claims, notes and asks are visible at once and no code commit carries yak
  files. The yakherd commits the farm (`yaks commit`) and syncs it (`yaks sync`).
- **Run shape: claim → fan out → land → reconcile.** The yakherd moves the
  batch's yaks to `shaving` with per-yak claim notes (owner, scope, evidence
  contract, judge), briefs one worker per yak (`yaks brief`), lands each by SHA
  (`yaks land`, one squash commit, never a merge), and regrows any yak left
  stranded in `shaving`.
- **Disjoint scope is about *types*, not just files.** A change to a shared type
  breaks the other worker at merge even across disjoint files; put it in a
  yakherd prep commit first, or keep it in one worker.
- **Human-in-the-loop through the farm.** Workers `ask` and hand back; the
  yakherd answers scope and mechanics, the human answers design forks
  (`yaks inbox`), and the worker resumes with `yaks pickup`.
- **Recovery.** A worker's work lives in its checkout, so a lost session isn't
  lost work — recover from the checkout rather than restarting.
- **Integrity.** `yaks doctor` after every landing.

## Workflows at a glance

- **Solo:** `create` → `next` → `shave` → `update --note` → `shorn`. The farm is
  durable memory; notes are how you (or an agent) remember across sessions.
- **Across machines or a team:** `yaks sync` at session start, after landings
  and before switching machines; `yaks private` keeps the farm on one machine.
  Ids may appear in commit messages (not after `yaks private`) but never in PR
  titles or external trackers (`scan-ids` guards that).
- **Parallel agents:** the yakherd drives the claim → fan-out → land →
  reconcile shape above, with `ask`/`answer`/`pickup` for decisions and `doctor`
  for integrity.
