# Releasing yaks

`yaks` ships as a single static binary. Two distribution paths:

## npm (primary; esbuild/Biome-style)

A thin `@j15r/yaks` launcher package declares one prebuilt binary per
platform as `optionalDependencies` (each `@j15r/yaks-<os>-<arch>`); npm
installs only the one matching the host's os/cpu, and `bin/yaks.js` execs it.
Users get it via `npm i -g @j15r/yaks` (command stays `yaks`) or
`npx @j15r/yaks`.

### Before tagging: check the change lines

`yaks release changes --check` (in the code checkout) lists the yaks the
release's commits name, grouped by change line, and exits 1 when a shorn yak
has no change line (`--no-change` counts as one). Fix the gaps with
`yaks update <id> --note "<line>" --meta kind=change`, then bump and tag. The
default range is the last `v*` tag to `HEAD` (`git config yaks.releaseTags`
changes the glob).

### Before tagging: write the release dok

`yaks release dok <version>` (e.g. `v0.0.41`; the tag need not exist yet)
writes `doks/releases/<version>.md` in the farm: a `release` dok with the
version, date and range, a placeholder for the headlines, and the changes block
between `<!-- yaks:changes -->` and `<!-- /yaks:changes -->` (`--dry-run` prints
it). Replace the placeholder with what matters in this release, with a
screenshot pinned as `@<sha>`. Rerunning it after a change line is corrected
rewrites only the block; `yaks check` lists a release dok whose block is out of
date. Any actor may publish the farm (`yaks sync`), often.

### Before tagging: try the build locally

`cargo install --path .` installs the tree you are about to tag into
`~/.cargo/bin` (put it ahead of npm's bin directory on your `PATH` if you also
have the npm package). Run it against a real farm before you push the tag; the
manual workflow run below covers the other platforms.

### Automated (primary): the `release` workflow

`.github/workflows/release.yml` does the whole thing:

- **Push a tag `vX.Y.Z`** -> it runs the tests, matrix-builds all five target
  binaries, assembles `dist/npm/*` via `build-npm.mjs`, publishes every
  package to npm, and then creates the **GitHub Release** for the tag, its body
  the tag's section of `CHANGELOG.md` (see "Version bump" below).
- **Run it manually** (Actions -> release -> Run workflow) -> identical pipeline
  but ends in `npm publish --dry-run`: nothing is published, no auth needed. Use
  this to exercise the full cross-platform build before you tag. It publishes
  (as a dry run) the version in `Cargo.toml`, and npm refuses to publish over a
  version that already exists, even with `--dry-run`: run it on the release commit
  (after the bump), or expect `You cannot publish over the previously published
  versions` from its last step, which is not a defect.

The workflow enforces version lockstep: the tag (minus `v`) must equal both
`Cargo.toml`'s version and `npm/yaks/package.json`'s version, and `CHANGELOG.md`
must have a section for the tag, or it fails before publishing. So the
steady-state release ritual is: bump those two and regenerate the changelog
(below), commit, push `main` and wait for CI, then `git tag -a vX.Y.Z -m "yaks
vX.Y.Z" && git push origin vX.Y.Z`.

**A job that fails or is cancelled is rerun, not re-tagged.** GitHub sometimes
cancels the macOS builds after 15 minutes without a runner (v0.0.51 needed three
reruns), and a loaded runner can fail one test (the flaky ones are tracked in the
farm). `gh run rerun <run id> --failed` continues the same run; `publish` only
starts once every build is green, so nothing is half-published. After the
publish the registry takes a few minutes to show the new version everywhere, and
`npm view` can serve a stale answer from the local cache: check with
`--prefer-online`, and do not trust a stale `npm view` as a failed release.

The six packages do not appear together: for v0.0.52 the launcher and four platform
packages were visible within a minute, and `@j15r/yaks-linux-arm64` about eight minutes
after the publish job's `+ @j15r/yaks-linux-arm64@X` line said it was published. Until they
all are, `npx @j15r/yaks@X` fails, with `ETARGET` or with `platform package
"@j15r/yaks-<os>-<arch>" is not installed` (npm resolved the launcher before the platform
package could be found), and npm caches that. So verify the release from outside: for each of
the six, `curl -s https://registry.npmjs.org/@j15r%2f<name>/<version>` must return the
version's document (not `version not found`); then install into a clean place, not through a
cached `npx` (`pi install npm:@j15r/yaks@X` into a scratch `--agent-dir`, or `npm i` in an
empty directory), and run `yaks --version`.

### Auth: npm Trusted Publishing (OIDC), no stored token

The publish job requests an OIDC token (`permissions: id-token: write`) and lets
the npm CLI exchange it for a one-shot publish credential — so steady-state
releases need **no npm token at all**, and get provenance attestations for free
(public repo + public package). Requirements the workflow already meets: npm
>= 11.5.1 (we `npm i -g npm@latest`), Node >= 22 (we use 24), GitHub-hosted
runners, and each package's `repository.url` matching the GitHub repo.

Trusted publishing is configured **per package** on npmjs.com
(Package -> Settings -> Trusted Publisher -> GitHub Actions):

- Organization or user: `joelgwebber`
- Repository: `yaks`
- Workflow filename: `release.yml` (filename only, with the extension)
- Environment: leave blank

We publish six packages, so this is done six times — for `@j15r/yaks`
and each `@j15r/yaks-<os>-<arch>`.

### First release is a bootstrap (one-time token)

Trusted publishing can only be configured on a package that **already exists**,
and only CI can build all five platform binaries — so the very first publish
can't use OIDC. Bootstrap it once:

1. Create a granular npm token (publish rights to the `@j15r` scope;
   "bypass 2FA" is required for CI use). Add it as the **`NPM_TOKEN`** repo
   secret (Settings -> Secrets and variables -> Actions).
2. Tag `vX.Y.Z` and push it. OIDC isn't configured yet, so npm falls back to the
   token and publishes all six packages, creating them.
3. Configure a trusted publisher on each of the six packages (fields above).
4. **Delete the `NPM_TOKEN` secret** and revoke the token. From now on every
   tagged release publishes via OIDC with no stored secret.

(Optional hardening, once trusted publishers are set: on each package's Settings
-> Publishing access, choose "Require two-factor authentication and disallow
tokens" — OIDC keeps working.)

### Manual (fallback)

1. Build release binaries for each target into `artifacts/<rust-target-triple>/yaks[.exe]`
   (the targets are listed in `scripts/build-npm.mjs`).
2. `node scripts/build-npm.mjs <version>` — assembles `dist/npm/*` (launcher +
   per-platform packages, versions matched).
3. Publish: `for d in dist/npm/*/; do (cd "$d" && npm publish --access public); done`
   (dist dir names are flat — `yaks`, `yaks-<os>-<arch>` — so this glob works;
   the scoped names live inside each `package.json`, and `--access public` is
   required for scoped packages.)

Sanity test the launcher without publishing:
- `node npm/yaks/test-mapping.mjs` (host→package mapping + deps consistency)
- Place a host binary at `npm/yaks/node_modules/<host-pkg>/bin/yaks` and run
  `node npm/yaks/bin/yaks.js list`.

## cargo-dist (optional: GitHub Releases + shell/brew installers)

For tag-driven GitHub Releases with shell/powershell/homebrew installers, use
cargo-dist ("dist") as a separate, additive path:
1. `cargo install cargo-dist` (or `dist`).
2. `dist init` — pick targets + installers; this generates/validates
   `dist-workspace.toml` and its own release workflow.
3. Cut a release by pushing a `v<version>` tag.

Not set up yet; run `dist init` if/when you want those installers.

## A release that bumps the farm schema

A schema bump ships with a `yaks migrate` fixup list (`src/migrate.rs`), and
every command but `migrate` refuses a farm on the old schema. Once a migrated
farm is synced, every machine still on an older yaks is refused it ("newer
than this yaks supports"), and a running `yaks tui` that pulls it goes
read-only. So a human picks the moment (agents never migrate; the skills say
to ask), and it goes in this order:

1. Release the new binary.
2. Set `min_version: <that release>` in the farm's `config.yaml` and
   `yaks sync`: every older yaks now warns, naming the upgrade command.
3. Upgrade every machine (cloud runners' setup scripts included).
4. From one machine: `yaks migrate --dry-run` (per-fixup counts),
   `yaks migrate`, `yaks doctor`, a second `yaks migrate` (it must say
   `nothing to migrate`), then one commit of just the migration
   (`yaks commit -m "yaks: migrate the farm to schema <N>"`) and `yaks sync`.
5. Restart every running `yaks tui`.

## Version bump

Keep `Cargo.toml`, `npm/yaks/package.json`, and the tag in lockstep.

Regenerate the changelog in the same commit as the bump, from the code
checkout: `yaks release changelog -o CHANGELOG.md`. It is a projection of the
farm's release doks (a Keep a Changelog file for the checked-out branch: the
release tags `HEAD` reaches, newest first, with an `Unreleased` section, or the
release about to be cut when its dok exists and ends at `HEAD`). Never edit it
by hand; fix the release dok or the change line and regenerate. Farm links in it
are web URLs only when the farm branch is pushed, so run `yaks sync` first, or
the links drop to plain text (stderr says so).

## The GitHub Release

Every tag gets a GitHub Release, its body one release's section of the changelog:
what the repository's "Latest release" badge and the releases feed show. It has
no assets: npm carries the binaries. The `release` workflow's last job makes it,
from the `## [vX.Y.Z]` section of `CHANGELOG.md` in the tagged commit (the same
text as `yaks release changelog --release vX.Y.Z`, which needs the farm and so
is not used in CI), and edits it if it exists. That is why the release commit
must carry the regenerated changelog: the workflow refuses a tag without the
section, before it publishes anything.

By hand, if the job failed or a release predates it:

```sh
yaks sync   # farm links in the body are web URLs only once the farm is pushed
yaks release changelog --release vX.Y.Z > /tmp/notes.md
gh release create vX.Y.Z --verify-tag --title "yaks vX.Y.Z" --notes-file /tmp/notes.md --latest
```

