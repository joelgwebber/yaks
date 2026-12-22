---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://docs.entire.com/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://docs.entire.com/llms.txt
> Use this file to discover all available pages before exploring further.

# Security & Privacy

> Where your data lives, which redaction layers run before each write, when data leaves your machine, and how to report security issues

Entire writes AI session transcripts and checkpoint metadata into your own Git repository, and redacts them before each write. This page covers the trust boundaries, every location Entire writes to or transmits, and which redaction layers cover each one.

> [!NOTE]
>
> We verified the checkpoint storage and redaction behavior on this page against **Entire CLI 0.10.2**, except for secret scanner selection, which first appears in `v0.10.3-nightly.202608210613.680d64782`, and PII detection, which we verified against **Entire CLI 0.14.1**. Run `entire version` to check what you have installed. For settings, see [Privacy and Redaction](https://docs.entire.com/guides/configuration/privacy-and-redaction.md) and [Session Storage](https://docs.entire.com/guides/checkpoints/checkpoint-storage.md).

## Where Your Data Lives

The Entire CLI writes checkpoints to your local Git repository. They stay there until you push or otherwise share the checkpoint refs or branch. Which Git objects hold them depends on the storage backend.

| Location | Holds | Scope |
| - | - | - |
| `refs/entire/checkpoints/<shard>/<id>` | One ref per checkpoint, carrying that checkpoint's redacted metadata and transcripts. The default for repositories enabled with CLI 0.10.0 or later | Local until you push |
| `entire/checkpoints/v1` | A single branch carrying every checkpoint, used by repositories enabled before CLI 0.10.0 and by anyone who passes `--checkpoint-backend branch` | Local until you push |
| `entire/<commit>-<worktree>` | Shadow branches: working storage during a live session, including **raw, unredacted snapshots of your working tree** | Local. Entire does not push these |
| `.entire/` | Settings, redaction rule packs, diagnostic logs, and local runtime state | Local. Most of it is gitignored |
| Your own commits | An `Entire-Checkpoint` trailer naming the checkpoint ID | Available to readers of the remote after you push |

Both backends store checkpoint data in the same repository as your code unless you configure a [separate checkpoint repository](https://docs.entire.com/guides/checkpoints/store-checkpoints-in-another-repo.md). To see or change which backend a repository uses, read `checkpoints.primary.type` in `.entire/settings.json` or pass `--checkpoint-backend` to [`entire configure`](https://docs.entire.com/cli-reference/configure).

Anyone with access to your repository can read the checkpoints in it. If your repository is public, so are they. [`entire checkpoint delete`](https://docs.entire.com/cli-reference/checkpoint#checkpoint-delete) removes a checkpoint locally and from its remotes, but other checkpoints from the same session still carry the full transcript.

> [!WARNING]
>
> Treat redaction as a safety net rather than a guarantee. For customer data, internal credentials, or regulated material, use a **private** repository.

## Data Residency

When you push checkpoint data to a repository hosted on Entire or Entire syncs it from an authorized GitHub repository, Entire receives the checkpoint data as stored in Git. For indexed repositories, Entire's semantic search indexes user prompts and assistant prose from those checkpoints. Each indexed chunk is stored with the commit message, touched file paths, branch, author, and commit SHA. Entire sends the indexed text to Cohere to generate embeddings, and stores the embeddings and chunk text in Turbopuffer. See the [Subprocessors](https://entire.com/subprocessors) page for the providers Entire uses, and [What Is Indexed and When](https://docs.entire.com/guides/search/what-is-indexed.md) for coverage.

| Location | What Entire stores there |
| - | - |
| Repository clusters | Each placement of the repository stores a copy of the code and any checkpoints it hosts. A repository can have placements beyond the clusters you select. See [GitHub Mirrors](#github-mirrors). |
| Processing region | The region where Entire processes the repository. It holds the repository's semantic search index and activity. |
| Account's home jurisdiction | A regional service (cell) stores account activity metadata: repository and checkpoint IDs, commit SHAs, timestamps, the agent name, session IDs and counts, token counts, lines added and removed, files changed, tool usage counts, the names of the skills and MCP servers used, and up to three labels per checkpoint, which a model picks from a fixed set. Skill and MCP server names are strings you choose. The activity data forwarded to this cell excludes source code, prompts, and transcripts. |

Repository hosting and your account's home jurisdiction are set independently, so a repository's placements can be in a different region from your account activity summaries.

Hosting regions include the United States, European Union, United Kingdom, India, Singapore, Australia, and Brazil. Run [`entire cluster list`](https://docs.entire.com/cli-reference/cluster#cluster-list) for the current list or see [Choose Data Residency](https://docs.entire.com/guides/repositories/mirrors-in-entire-com.md#choose-data-residency) to select a mirror region.

Standard signup routes you to a home jurisdiction automatically, based on the IP location of your first sign-in: Entire matches your country first, then your continent, and falls back to the US. Entire sets it at account creation, and there is no self-service way to change it later. If you sign up while traveling or through a VPN, your account stays in the jurisdiction of that location.

Run [`entire auth status`](https://docs.entire.com/cli-reference/auth#auth-status) to see your home jurisdiction, shown in the `jurisdiction` row. The core API also returns it as `global.homeJurisdiction` in `entire api /api/v1/me`. The top-level `jurisdiction` field in that response is a different value: the core that answered the request, not your account's home.

For details on how Entire handles personal information, see the [Privacy Policy](https://entire.com/privacy).

### GitHub Mirrors

Entire processes GitHub mirrors in the US, whichever cluster you choose. When you mirror a repository to a cluster outside the US, Entire also adds a US placement. The mirror's code and checkpoints are stored in both regions, and its search index and repository activity live in the US. Cohere also generates search embeddings in the US. The output of `entire repo mirror add` lists only the cluster you chose. To see every placement, run:

```bash theme={null}
entire repo view gh/<owner>/<repo> --json | jq '[.placements[].jurisdiction]'
```

You can't remove the US placement while the mirror has a placement on another cluster, because those placements depend on it. [`entire repo mirror remove`](https://docs.entire.com/cli-reference/repo#entire-repo-mirror-remove) refuses it with `this placement holds data that this repo's mirrors on other clusters depend on`. Remove the other placements first. A GitHub mirror can't be hosted outside the US only.

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for a security vulnerability.

> [card] [Email security@entire.io](mailto:security@entire.io)
>
> Report security vulnerabilities directly. We acknowledge within 48 hours and aim to resolve criticals within 90 days. Full disclosure policy below.

> [accordion] Threat Model and Boundaries
>
> Entire is a local development tool that writes to your repository. The protections here assume an attacker who reads your repository, not one who already controls your machine.
>
> **What redaction is for.** It reduces the chance that a credential or a piece of personal data that entered an agent conversation gets committed and pushed. It runs on transcript and metadata content before Entire writes it to a Git object.
>
> **What redaction does not do:**
>
> * **It does not protect a repository from the people who can read it.** Anyone with read access reads every checkpoint in it.
> * **It does not scan your source code.** Redaction covers what Entire writes, not what you commit. A hardcoded secret in a tracked file reaches the remote through your own commit.
> * **It does not defend against a compromised machine.** An attacker running code as you can read the raw agent transcripts, your Git credentials, and everything under `.entire/` before redaction runs.
> * **It does not catch every secret.** Detection is pattern- and entropy-based. See **Limitations of Redaction** below.
>
> **Who can read what:**
>
> | Party | Reads | Through |
> | - | - | - |
> | Anyone with read access to your repository | Redacted checkpoints, your code, and commit trailers | Normal Git access |
> | Anyone with read access to the checkpoint repository | Redacted checkpoints only, when you configure a separate [checkpoint remote](https://docs.entire.com/guides/checkpoints/store-checkpoints-in-another-repo.md) | Normal Git access |
> | entire.com | The repositories you authorize, and the checkpoints in them | The [Entire GitHub App](https://docs.entire.com/guides/repositories/github-app-access.md) for GitHub repositories, and Entire's own Git servers for repositories on Entire. Both read the same redacted content anyone else with repository access reads |
> | Your summary provider | The compacted transcript for one checkpoint, redacted first, and only when you run `entire checkpoint explain --generate` | An outbound call to the configured provider |
> | PostHog | Command names, flag names, and a hashed machine ID, unless you opt out | Anonymous CLI analytics |
>
> For local checkpoint capture, the CLI writes session data to Git on your machine. To turn off automatic checkpoint pushes, see [Keep Checkpoints Local](https://docs.entire.com/guides/checkpoints/keep-checkpoints-local.md), or run `entire configure --checkpoint-push-policy manual` to push checkpoints only when you choose. When Entire hosts or syncs the checkpoints you share, its servers receive them as described in [Data Residency](#data-residency).

> [accordion] Data Storage Details
>
> **Checkpoint storage holds metadata, not source code.** A checkpoint carries `prompt.txt`, `full.jsonl`, `transcript.jsonl`, `metadata.json`, `checkpoint.json`, and an optional `assets/` subtree. Metadata records the paths a session touched, in `files_touched`, and not their contents.
>
> **Shadow branches hold unredacted source.** Shadow branches are the one place Entire writes your source files rather than metadata. Metadata written to a shadow branch goes through the same redaction pipeline as a committed checkpoint, but **code-file snapshots are raw blobs of your working tree**, so a hardcoded secret in a tracked file appears in them verbatim. Gitignored files such as `.env` are filtered out of those snapshots as a partial defense. Entire does not push shadow branches and deletes them after a successful push once the session ends cleanly. Do not push one manually.
>
> **Two redaction passes for metadata.** Entire redacts metadata on the shadow-branch write and again at condensation time, when the session rolls into checkpoint storage. The metadata that lands in checkpoint storage, local or pushed, has been through redaction.
>
> **`RedactedBytes` type guarantee.** The redact package returns a typed wrapper, and the checkpoint stores accept only that type. A code path that tried to write unredacted transcript bytes would fail to compile rather than fail at runtime.
>
> **Commit trailers.** Entire adds one trailer to your own commits:
>
> ```
> Entire-Checkpoint: 01J9ZQ8F7K3M2N5P6R8T9V0W1X
> ```
>
> The value is a checkpoint ID, either a 12-character hex string or a 26-character ULID. It carries no prompt content and no file content. A ULID encodes the millisecond Entire created the checkpoint, so the trailer discloses commit timing to anyone who can read the commit message. The trailer stays in your history after you push, and you can delete the line before committing if you do not want the commit linked.
>
> **Remote URL redaction in logs.** When a fetch or push fails, error messages and `.entire/logs/` entries strip passwords from URLs, for example `https://user:****@github.com`, so credentials stay out of local log files.

> [accordion] What Redaction Covers
>
> Redaction covers the content Entire writes into checkpoint storage. It does not cover everything Entire touches.
>
> | Content | Written to | Redaction applied | Reaches a remote |
> | - | - | - | - |
> | Prompts and transcripts (`prompt.txt`, `full.jsonl`, `transcript.jsonl`) | Checkpoint storage | Layers 1 through 8, plus the OpenAI Privacy Filter at push time on the branch backend | Yes, on push |
> | Checkpoint metadata (`metadata.json`, `checkpoint.json`) | Checkpoint storage | Layers 1 through 8. The structural-field skip rules exempt file paths and ID fields, so `files_touched` paths are stored as written | Yes, on push |
> | Externalized image assets (`assets/`) | Checkpoint storage | **None.** Every layer skips the assets subtree | Yes, on push, when `redaction.externalize_images` is on |
> | Inline base64 images left in a transcript | Checkpoint storage | **None.** The JSONL skip rules exclude objects whose `type` starts with `image` or equals `base64` | Yes, on push |
> | Source-file snapshots | Shadow branch | **None.** Raw working-tree blobs, minus gitignored paths | No, unless you push the shadow branch yourself |
> | Raw agent session files, for example `~/.claude/projects/<slug>/*.jsonl` | Your agent's own directory | **None.** Entire reads these files and does not rewrite them, because the agent is writing to them concurrently | No |
> | Diagnostic logs (`.entire/logs/entire.log`) | Local, gitignored | Not redacted, but the CLI logs metadata only (IDs, ref names, counts, and timings) and strips passwords from remote URLs | No |
> | `Entire-Checkpoint` trailer | Your own commits | Not applicable. The value is an ID | Yes, on push |

> [accordion] Redaction Layers
>
> Nine layers run in this order. Layers 1 through 8 use regexes, entropy scoring, or structural validation during condensation. Layer 9 calls a local model at push time.
>
> > [!NOTE]
> >
> > CLI 0.10.2 uses Betterleaks for layer 2. Scanner selection first appears in `v0.10.3-nightly.202608210613.680d64782`.
>
> | # | Layer | Runs | Replacement |
> | - | - | - | - |
> | 1 | **Entropy scoring.** Alphanumeric runs of 10 or more characters whose Shannon entropy exceeds 4.5 | On every write | `REDACTED` |
> | 2 | **Secret pattern matching.** Entire runs one or both configured scanner engines: [Betterleaks](https://github.com/betterleaks/betterleaks), which covers several hundred known secret formats, and [goredact](https://github.com/lastpersonlabs/goredact), which validates a smaller set of provider and contextual token shapes | On every write, with at least one scanner enabled | `REDACTED` |
> | 3 | **Provider token prefixes.** Deterministic prefix rules for low-entropy credential formats the first two layers miss in isolation, such as Supabase `sb_secret_` and `sbp_` | On every write | `REDACTED` |
> | 4 | **Credentialed URIs.** URLs embedding a password, such as `postgres://user:pass@host/db` or `redis://:pass@host/0`, redacted as a unit | On every write | `REDACTED` |
> | 5 | **Database connection strings.** JDBC URIs, database URLs, Postgres keyword DSNs, and semicolon-delimited connection strings. A string with a real password is redacted whole, because a partial fragment can still expose sensitive material | On every write | `REDACTED` |
> | 6 | **User-defined rules.** Your inline rules and rule packs | When configured | `REDACTED` |
> | 7 | **Bounded credential values.** Assignments whose key names a credential, such as `DB_PASSWORD` or `PGPASSWORD`. Inside JSON, a generic `password` key is redacted when the surrounding object also carries a host-like and a user-like field. The key survives; the value does not | On every write | `REDACTED` |
> | 8 | **PII detection.** Email, phone numbers in North American or `+` international format, US, Italian, Spanish, French, and German street lines, and IP addresses | When configured | `[REDACTED_EMAIL]` and similar |
> | 9 | **OpenAI Privacy Filter.** A token-classification model that catches names and other personal data regex misses | When configured, at push time, on the branch backend | Category tokens |
>
> Layers 1, 3, 4, 5, and 7 run on every checkpoint write and have no setting that turns them off. Layer 2 always runs at least one scanner. Layers 6, 8, and 9 run only when you configure them.
>
> **Secret scanner engines.** Betterleaks runs by default and provides broader format coverage. goredact is off by default and uses validators such as token length or checksum checks to improve precision. You can run either engine or both.
>
> Entire reads scanner selection only from the committed `.entire/settings.json` file. It ignores scanner keys in `.entire/settings.local.json` and logs a warning because scanner choice changes the checkpoint content shared with everyone who reads the repository history.
>
> Entire refuses to load settings when both scanners are off. If goredact is the only active scanner and it fails during a scan, Entire stops the checkpoint write. If Betterleaks is also active, Entire completes the write with Betterleaks coverage. See [Secret Scanner Engines](https://docs.entire.com/guides/configuration/privacy-and-redaction.md#secret-scanner-engines) for configuration.
>
> **Avoiding over-redaction.** Entire skips fields where a match is more likely to be noise than a secret: fields named `signature`, keys ending in `id` or `ids`, structural path fields (`filepath`, `file_path`, `cwd`, `root`, `directory`, `dir`, and `path`), and objects whose `type` starts with `image` or equals `base64`.
>
> It also leaves placeholders alone. Entire matches placeholders exactly (`changeme`, `example`, `placeholder`, `your_password`, `your_secret`, and prior `REDACTED` markers) and by shape: shell expansions such as `${DB_PASSWORD}`, bracketed names such as `<password>`, and mask runs of three or more `*`, `x`, `.`, or `-`. A connection string whose password is a placeholder survives intact.
>
> These skips trade detection coverage for a lower false-positive rate. A secret parked in a `path` field or inside a base64 blob is not redacted.

> [accordion] User-Defined Redaction
>
> User-defined rules add a regex layer for strings the built-in detectors do not know: internal token formats, project codenames, customer names, or any other pattern you would rather keep out of session archives.
>
> Rules use [Go RE2 syntax](https://pkg.go.dev/regexp/syntax), so lookarounds and backreferences are unavailable. Matches become the bare `REDACTED` token. Labels serve diagnostics only.
>
> You can supply rules two ways, both configured in [Privacy and Redaction](https://docs.entire.com/guides/configuration/privacy-and-redaction.md#user-defined-redaction):
>
> * **Inline rules** under `redaction.custom_redactions`, for a handful of patterns.
> * **Rule packs**, YAML or JSON files under `.entire/redactors/`, for reusable sets. A pack declares `name` matching its filename stem, a `version`, and one or more `rules`, each with an `id` and a `regex`.
>
> **Self-tests.** A rule may declare `samples` with `{ input, redacted }` expectations. Entire checks them when it loads the pack and logs a warning on a mismatch, which catches typos without disabling the rule. Entire logs an invalid regex and skips that rule rather than crashing the redactor.
>
> **When rules take effect.** On the next CLI or hook invocation. No reload command exists.
>
> **Personal rules.** Put packs you do not want to share under `.entire/redactors/local/`, which `entire enable` keeps gitignored, so a codename or a customer reference does not become shared repository configuration.

> [accordion] PII Redaction (Optional)
>
> PII redaction runs as layer 8, in addition to secret detection. It is off by default.
>
> | Category | Default once PII is enabled | Replacement |
> | - | - | - |
> | `email` | On | `[REDACTED_EMAIL]` |
> | `phone` (North American formats, and international numbers written with `+` and a country code) | On | `[REDACTED_PHONE]` |
> | `address` (US, Italian, Spanish, French, and German street lines) | Off, because it produces more false positives | `[REDACTED_ADDRESS]` |
> | `ip` (IPv4 and IPv6 addresses that look in use, such as private addresses or `deploy@10.1.2.3`) | On | `[REDACTED_IP]` |
>
> **Email allowlist.** Bot and CI addresses stay readable, because they appear in nearly every transcript and identify no one: `noreply@*`, `actions@*`, `*@users.noreply.github.com`, and `*@noreply.github.com`.
>
> **Custom patterns.** You can add your own patterns under `custom_patterns`, where the label becomes part of the token. A pattern named `employee_id` produces `[REDACTED_EMPLOYEE_ID]`.
>
> A custom pattern that reveals an internal ID format is itself sensitive. Put those in `.entire/settings.local.json`, which stays out of Git, rather than in the committed `.entire/settings.json`. See [PII redaction](https://docs.entire.com/guides/configuration/privacy-and-redaction.md#pii-redaction) for the settings.

> [accordion] OpenAI Privacy Filter (Optional)
>
> The [OpenAI Privacy Filter](https://github.com/openai/privacy-filter) (`opf`) is a 1.5B-parameter token-classification model that finds names, addresses, account numbers, and other personal data the regex layers miss. It runs as layer 9, and it is off by default.
>
> > [!WARNING]
> >
> > **OPF applies to the branch backend.** The pre-push rewrite operates on `entire/checkpoints/v1`. Repositories on the ref-based backend, which is the default for repositories enabled with CLI 0.10.0 or later, push checkpoints without the OPF pass. Check `checkpoints.primary.type` before relying on OPF.
>
> **When it runs.** OPF runs at push time, not at commit time. Local commits stay on the eight regex layers, so per-commit latency is unchanged. During `git push`, the pre-push hook re-reads each unpushed checkpoint commit, runs the model over its content, and writes new commits carrying an `Entire-OPF-Applied: true` trailer. The local ref fast-forwards to the rewritten tip, and those commits are what reach the remote. The original commits become unreachable and are swept by `git gc`.
>
> Two consequences follow. The remote sees only OPF-redacted content once OPF is enabled, and local-only commits carry eight-layer redaction until the moment you push. If you never push, OPF never runs.
>
> **The pre-push prompt.** When OPF is enabled and your terminal is interactive, the hook asks before running:
>
> ```
> Run OpenAI Privacy Filter on these checkpoints?
> Adds ~30s but redacts names/PII the regex layers can't catch.
> Ctrl-C to cancel the push.
>
>   > Yes     run OPF this push
>     No      skip OPF, push as-is
>     Always  run OPF on every push from now on
> ```
>
> **Yes** runs OPF for this push. **No** skips it, and the eight-layer content reaches the remote. **Always** runs OPF and writes `prompt_default: "always"` to `.entire/settings.local.json` so later pushes stop asking. **Ctrl-C** aborts the push, and no refs reach the remote.
>
> Without a TTY, which covers CI and scripted pushes, Entire skips the prompt and runs OPF, printing a progress line to stderr so the wait is visible.
>
> **The `ENTIRE_OPF` override.** `ENTIRE_OPF` beats both the setting and the prompt, for a single push. The decision resolves in this order: `ENTIRE_OPF`, then `prompt_default` in settings, then the prompt, then the non-interactive default of running.
>
> ```bash theme={null}
> ENTIRE_OPF=no git push
> ```
>
> `ENTIRE_OPF=no` skips OPF for that push. `ENTIRE_OPF=yes` runs it without asking. Use `no` when CI pushes from a machine with no `opf` installed, or for a one-off push while you fix a broken install.
>
> **Failures abort the push.** If `opf` is missing from `$PATH`, fails to start, or times out, the rewrite aborts the push with `OPF runtime failed; aborting push`. Nothing reaches the remote. Enabling OPF states that you do not want unredacted content leaving the machine, so falling back to eight-layer redaction silently would break that contract.
>
> Enabling OPF with no category selected fails the same way. Entire cannot tag commits as OPF-applied without a scan, so the push aborts with a configuration error instead. Enable a category, set `enabled: false`, or pass `ENTIRE_OPF=no`.
>
> The rewrite also refuses to run when it would rewrite history it does not own. It aborts if local checkpoints have diverged from the remote, if a first push exceeds the bootstrap commit cap, if the batch exceeds the inference byte cap, or if another worktree moves the ref mid-rewrite. See [OpenAI Privacy Filter](https://docs.entire.com/guides/configuration/privacy-and-redaction.md#openai-privacy-filter) for the caps and their overrides.
>
> **`command` is local-only, and the file must be untracked.** `command` names the binary Entire executes during `git push`, so whoever controls that string controls what runs on your machine. Entire honors it only when it is genuinely yours:
>
> 1. It has to come from `.entire/settings.local.json`, not the committed `.entire/settings.json`.
> 2. That file has to be **untracked**, meaning absent from both the Git index and `HEAD`.
>
> The second check carries the weight. A filename proves nothing on its own, because `.gitignore` does not apply to an already-tracked path: `git add -f .entire/settings.local.json` commits the file, and a fresh clone materializes it with the committed content. A pull request that pairs a `command` with a payload would then execute on every machine that checks the branch out, and a JSON settings diff does not read as executable to a reviewer.
>
> The rule covers the whole file. A tracked `.entire/settings.local.json` is ignored entirely, because it arrived with the repository rather than belonging to your clone, and Entire tells you to run `git rm --cached .entire/settings.local.json`. Settings still load from the project file, so a committed local-settings file cannot break the repository.
>
> Entire logs a rejected `command` to `.entire/logs/entire.log`, and OPF falls back to resolving `opf` on `$PATH`. If that binary is missing, the push fails closed rather than shipping content you believed OPF had scanned. Everything else in the OPF block, including `enabled`, `categories`, `timeout_seconds`, and `prompt_default`, works from the shared project file.
>
> **Content OPF did not reach.** Several local locations retain content that predates the OPF pass. This matters if your threat model extends past what reaches the remote.
>
> | Location | Redaction level | Lifetime |
> | - | - | - |
> | Raw agent session files | None | Until your agent deletes them |
> | Shadow branches | Eight layers | Deleted after the next successful push, once the session ends cleanly |
> | Unreachable objects from the rewrite | Eight layers | Until `git gc --prune`, which defaults to two weeks |
> | Reflog for the checkpoint ref | Eight-layer tips | `gc.reflogExpire`, which defaults to 90 days |
>
> To clear the unreachable objects sooner:
>
> ```bash theme={null}
> git reflog expire --expire-unreachable=now refs/heads/entire/checkpoints/v1 && git gc --prune=now
> ```
>
> This is I/O-heavy on a large repository, so Entire does not run it for you.

> [accordion] Externalized Images
>
> Agents inline base64 images into their transcripts. Redaction skips those objects, so an image reaches checkpoint storage as-is either way. What `redaction.externalize_images` changes is where the bytes sit.
>
> With externalization on, Entire lifts each inline image out of the transcript into the checkpoint's `assets/` store and leaves a placeholder in its place:
>
> ```
> entire-asset:assets/img-4f3a2b1c9d8e7f60.png
> ```
>
> The placeholder is deliberately low-entropy so the entropy layer does not flag it, and it names the asset path so an agent reading the stored transcript still knows an image was there. `assets/manifest.json` indexes the store. Restore re-injects the images byte-exactly whether or not the flag is on, and Entire refuses to externalize any image whose bytes do not re-encode to the original base64 string.
>
> **Nothing redacts the assets subtree.** Every regex layer skips it, and the OPF rewrite copies it through verbatim, because byte-redacting an image would corrupt it. An image holding a credential, a customer record, or a screenshot of a dashboard reaches the remote intact, whether it sits inline in the transcript or in `assets/`.
>
> Externalization is off by default. Turning it on keeps large binary blobs out of the transcript files, which makes transcripts cheaper to read and diff. It does not add or remove any redaction coverage. See [Externalized images](https://docs.entire.com/guides/configuration/privacy-and-redaction.md#externalized-images) for the setting.

> [accordion] Limitations of Redaction
>
> * **Detection is best-effort.** Short passwords and predictable tokens carry too little entropy and match no known pattern.
> * **Phone and address coverage is locale-specific.** The built-in phone pattern detects North American formats, and other numbers only when written in international format with `+` and a country code. National formats without the `+` (`020 7946 0958`), `00` prefixes, and bare or dotted 10-digit numbers are not detected. Address redaction covers US, Italian, Spanish, French, and German street lines, and replaces the street line only, so city, state, and ZIP or postal codes can remain. A French street line can also take words that follow it on the same line. Add [custom PII patterns](https://docs.entire.com/guides/configuration/privacy-and-redaction.md#pii-redaction) for the formats you need to cover.
> * **Filenames and binary data go unscanned.** A secret in a filename, a binary file, or a deeply nested structure may go undetected.
> * **Skip rules can hide secrets.** The structural-field and image skip rules avoid false positives at the cost of coverage, so a secret in a `path` field or a base64 blob survives.
> * **Assets are not scanned at all.** See **Externalized Images** above.
> * **You own your custom rules.** Entire logs and skips an invalid regex in `custom_redactions`, a rule pack, or `custom_patterns`. It does not check that your rules catch what you meant them to catch.
> * **Source snapshots are not covered.** Custom rules and every other layer apply to transcript, prompt, and checkpoint metadata. Shadow branches still carry raw source.
> * **Review what you push.** Redaction reduces exposure; it does not certify a checkpoint as safe to publish.

> [accordion] External Services and Data Egress
>
> The CLI runs locally. It reaches the network in these cases:
>
> | When | Where | What Entire sends | Redacted |
> | - | - | - | - |
> | `git push` on an Entire-enabled repository | Your Git remote | Redacted checkpoints, alongside your code | Yes, before the data reached the ref |
> | `git push` with a [checkpoint remote](https://docs.entire.com/guides/checkpoints/store-checkpoints-in-another-repo.md) configured | The separate checkpoint repository | Redacted checkpoints only | Yes |
> | `entire checkpoint explain --generate` | The provider set by `summary_generation.provider`, typically the agent that ran the session | The compacted transcript for the checkpoint being summarized | Yes, redaction runs before the transcript reaches the provider |
> | Telemetry, unless you opt out | PostHog at `eu.i.posthog.com` | Command name, agent name, flag names, CLI version, OS and architecture, Git version, and a hashed machine ID | Not applicable. No transcript or code content is sent |
> | GitHub authentication during setup flows that touch GitHub | GitHub | Delegated to the `gh` CLI. Entire stores no GitHub credentials of its own | Not applicable |
> | `entire plugin install` and `entire plugin search` | The plugin's forge and the plugin index | Nothing beyond the request itself | Not applicable |
>
> Entire pushes checkpoint data only when `strategy_options.push_sessions` is true, which is the default. Set it to `false` to [keep checkpoints local](https://docs.entire.com/guides/checkpoints/keep-checkpoints-local.md).

> [accordion] Executables Entire Runs
>
> Entire runs third-party binaries in two situations, and both give the binary your user's privileges.
>
> **CLI plugins.** `entire <name>` runs `entire-<name>` when the built-in commands do not match. The CLI resolves the name against `$PATH`, and at startup it prepends a managed directory to `$PATH`:
>
> ```
> $ENTIRE_PLUGIN_DIR/bin           # override
> $XDG_DATA_HOME/entire/plugins/bin
> ~/.local/share/entire/plugins/bin
> ```
>
> `entire plugin install` downloads release binaries into that directory. Two properties bound the download:
>
> * **The CLI requires HTTPS.** It refuses plaintext HTTP for anything off-machine, because the asset and the `checksums.txt` that authenticates it share an origin, so an attacker who can rewrite one can rewrite the other.
> * **Entire verifies checksums by default.** It fetches the release's `checksums.txt`, selects the asset for your platform from it, and verifies the digest. It refuses a release that publishes no checksums. `--allow-unverified` overrides this and installs bytes that nothing authenticates.
>
> Neither property tells you the code is trustworthy. A verified download of a malicious plugin is still a malicious plugin, and prepending the managed directory to `$PATH` means an installed plugin also shadows same-named binaries elsewhere on your path. Install plugins you trust, audit what `entire plugin list` reports, and see the [`entire plugin` reference](https://docs.entire.com/cli-reference/plugin#checksum-verification) for the complete verification behavior.
>
> **Agent integrations.** An `entire-agent-<name>` executable integrates a coding agent that Entire does not ship with. The CLI invokes it during agent sessions, and it can read and write the same files as the CLI. Discovery is off by default behind the `external_agents` setting, which Entire reads only from the untracked `.entire/settings.local.json`. Naming an integration with `entire agent add` or `entire enable --agent` runs that one executable and turns the setting on. The interactive agent picker in `entire enable` and `entire agent` also runs every `entire-agent-*` executable on your `$PATH` to list it, whatever the setting says. See the [Agent Integration Protocol](https://docs.entire.com/agents/agent-integration-protocol/overview.md).
>
> **Environment filtering.** Entire does not hand a plugin your whole environment. It passes an allowlist covering OS plumbing, locale, terminal and color variables, CI detection, proxies, and `SSH_AUTH_SOCK`, plus the `ENTIRE_*` variables the CLI sets. Credential-shaped variables such as `AWS_*`, `GITHUB_TOKEN`, and `OPENAI_API_KEY` do not pass through.
>
> This is defense in depth rather than a sandbox. A plugin runs as you and can read anything under `$HOME`, including the credentials the allowlist withheld.

> [accordion] Checkpoint Commit Signing
>
> Entire signs checkpoint commits with the GPG or SSH key already configured for your regular commits, when three conditions hold:
>
> 1. `commit.gpgsign = true` in your global or system Git config.
> 2. A supported signer is available: GPG by default, or SSH with `gpg.format = ssh` and a running `ssh-agent`.
> 3. `sign_checkpoint_commits` is `true`, which is the default when the setting is absent.
>
> **Best-effort behavior.** Signing does not block a commit. If the signer is unavailable, fails, or waits on a hardware token touch you did not give, Entire creates the commit **unsigned** and logs a warning to `.entire/logs/`. This keeps CI runs and automated checkpoint saves from losing data.
>
> To opt out, see [Checkpoint commit signing](https://docs.entire.com/guides/configuration/privacy-and-redaction.md#checkpoint-commit-signing). Opting out does not change how your own commits are signed.

> [accordion] Telemetry and Analytics
>
> Once you opt in, the CLI sends anonymous usage analytics to PostHog at `eu.i.posthog.com`, under the event name `cli_command_executed`.
>
> **What's captured per command:**
>
> * Command name, for example `entire enable` or `entire checkpoint explain`
> * Selected agent name, or `auto`
> * Whether Entire is enabled in the current repository
> * CLI version
> * OS and architecture, for example `darwin/arm64`
> * Installed Git version, when it can be determined
> * Names of flags passed, **not** their values
>
> **What's not captured:** flag values, prompt text, transcripts, file paths, repository identifiers, GitHub usernames, source code, and IP-derived location. The PostHog client sets `DisableGeoIP: true`.
>
> **DistinctID** is a hashed machine identifier derived from `machineid.ProtectedID`: stable per machine, not directly mappable to a person.
>
> **Opt out (any one of):**
>
> * Pass `--telemetry=false` on commands that accept it.
> * Set `"telemetry": false` in `.entire/settings.json` or `.entire/settings.local.json`.
> * Set the env var `ENTIRE_TELEMETRY_OPTOUT=1`.
>
> The first run of `entire enable` or `entire configure` asks for telemetry consent interactively, with Yes as the default answer, and `--yes` accepts it. Declining sets the setting to `false`. While the setting is unset, nothing is sent.

> [accordion] Recommendations
>
> * **Use a private repository for sensitive work.** This is the shortest path to containment, and it does not depend on redaction catching anything.
> * **Keep sensitive files out of agent context.** Content that never enters a transcript cannot leak through one.
> * **Read your checkpoints before the first push.** Run [`entire checkpoint explain`](https://docs.entire.com/cli-reference/checkpoint), or inspect the refs directly, the same review you would give any branch about to go public.
> * **Enable PII redaction when your agents see customer data.** It is off by default.
> * **Check whether OPF covers your backend** before you rely on it. See the warning under **OpenAI Privacy Filter (Optional)** above.

> [accordion] Vulnerability Disclosure (Full Policy)
>
> **Reporting.** Email [security@entire.io](mailto:security@entire.io). **Do not** open a public GitHub issue for a security vulnerability.
>
> **Include in your report:**
>
> * A clear description of the vulnerability.
> * The impact, meaning what an attacker could achieve.
> * Detailed steps to reproduce.
> * Affected CLI versions if known.
> * A suggested fix if you have one (optional).
>
> **What to expect:**
>
> * Acknowledgment of receipt within 48 hours.
> * Progress updates as we investigate.
> * Resolution within 90 days for critical vulnerabilities.
>
> **Confidentiality.** We keep all reports confidential and will not share your information with third parties without your consent, except where the law requires it.
>
> **Scope.** The CLI (`entire`), official Entire GitHub repositories, and entire.com services.
>
> **Out of scope** (report upstream or treat as bug reports):
>
> * Issues in third-party dependencies.
> * Social engineering attacks.
> * Denial of service that requires local access to trigger.
> * Issues that cannot be exploited without direct access to the user's machine.
>
> **Bug reports vs security advisories.** We reserve security advisories for confirmed vulnerabilities that a remote or non-local actor can exploit. Because the CLI is primarily a local development tool, we track regular-expression performance issues (ReDoS) on local execution, resource exhaustion that requires local access, and issues that cannot be exploited without direct machine access as **bug reports**. File those at [github.com/entireio/cli/issues](https://github.com/entireio/cli/issues).
