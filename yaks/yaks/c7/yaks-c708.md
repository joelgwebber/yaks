---
id: yaks-c708
title: 'Release doks: yaks release dok <tag> writes doks/releases/<tag>.md with a generated changes block'
status: shorn
type: feature
priority: 2
created: '2026-11-21T21:20:58Z'
updated: '2026-11-21T23:19:09Z'
parent: yaks-a4d8
depends_on:
- yaks-045c
tags:
- cli
- doks
- release
---

Decision 4 of [the changelog design](/doks/design/changelog.md#4-a-release-is-a-dok-with-a-generated-block). Kind `release` (schema: version, date, tag, range, yanked). Creates the dok or rewrites only the block between `<!-- yaks:changes -->` and `<!-- /yaks:changes -->`, grouped by section, families nested, each entry linking its yak; a yak with no change line listed by title, marked `(no change line)`. Prose outside the block is never touched. `yaks check` flags a release dok whose block is out of date. Skill: the release workflow (yaks-coordinating / RELEASING.md) writes the headlines and pins images with @<sha>.

#### 2026-11-21T22:32:10Z

*herd-files · kind: move · from: hairy · to: shaving · thread: ksQQ7I2z8nJeT6a6hDJ07WHX45LOAG9SR5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-11-21T22:32:11Z

*herd-files*

Claim (herd-files): worker rdok-1 (Sonnet), base 5d8a524c. Scope: src/release.rs (a renderer for the changes block reusing the report), `ReleaseCmd::Dok` in src/main.rs, a `release` dok schema written on first use (or via `dok define` machinery), `yaks check` flagging a stale block (src/check.rs), docs + the yaks-coordinating skill's release step + RELEASING.md. Out of scope: CHANGELOG.md ([yaks-7278](/yaks/yaks/72/yaks-7278.md)). Evidence: tests; a real `yaks release dok v0.0.40` and an unreleased one on this farm, rendered in the TUI headless. Judge: herd-files.

[rdok-dryrun-v0.0.40](yaks-c708/rdok-dryrun-v0.0.40.txt "yaks release dok v0.0.40 --dry-run on this farm")

[rdok-dryrun-v0.0.41](yaks-c708/rdok-dryrun-v0.0.41.txt "yaks release dok v0.0.41 --dry-run (unreleased: v0.0.40..HEAD)")

[rdok-tui-release-dok](yaks-c708/rdok-tui-release-dok.txt "Headless TUI frame (120x40): a release dok in the Doks tab, scratch farm")

#### 2026-11-21T23:09:58Z

*rdok-1*

Decision: derived fields. A rerun updates `range` and `tag` always, and `date` only once the version is tagged (the tag commit's day in the farm's zone; untagged: today at creation, kept afterwards). `title`, `description`, `version`, `yanked`, prose and any hand-added field are never touched. Rejected: rewriting only the block (a dok created untagged would keep a stale `range: v0.0.40..HEAD` and no `tag:` forever, and `check` compares over `range:`); rewriting every field (would clobber hand edits).

#### 2026-11-21T23:09:59Z

*rdok-1*

Decision: dok names may hold a dot inside (`doks/releases/v0.0.41.md`). `doks::path_problem` allowed only `a-z0-9-`, so the version could not be a file name. Allowed `.` inside a part (not at an edge, no `..`) for every dok rather than special-casing releases. Rejected: `v0-0-41.md` (the brief and design say `<tag>.md`; breaks `release dok <tag>` round-tripping).

#### 2026-11-21T23:10:00Z

*rdok-1*

Decision: `yaks check` compares each release dok over the `range:` it records, not over a recomputed range. A release dok with no `range:` or no block markers is skipped. Rejected: recomputing the default range (`HEAD` moves, so a tagged release's block would look stale after the next commit). A range ending `..HEAD` (an unreleased dok) is stale when more yaks land: intended, rerun it. Finding kind `stale-release`; without a code checkout, one note like the code kinds.

#### 2026-11-21T23:10:00Z

*rdok-1*

Decision: entry order within a section is oldest yak first (created, then id). Yak ids are random, and the report's id sort gave a meaningless, unstable order. Rejected: id order (random); commit order (a yak with several commits has no single position).

#### 2026-11-21T23:10:01Z

*rdok-1*

Decision: title is `<herd> <version>` when the farm declares a default herd (`yaks v0.0.41` here), else just the version. `yanked: false` is NOT written: a human adds `yanked: true` when needed; it is in the schema. A rerun on a dok with no block markers is refused, never overwritten. Nothing is written (no commit) when the dok would not change. `schemas/release.md` is written under the same lock, once.

#### 2026-11-21T23:10:02Z

*rdok-1*

Decision: shared the block's membership with `release changes` (one `report_in`, `section_order`, `top_entries`); only `block` renders. Also moved the `Repo` test harness from tests/release_changes.rs into tests/common/mod.rs so tests/release_dok.rs reuses it. Block links use the schema-9 farm-root form `/<herd>/yaks/<id>.md` (as `links::note_link` writes), so they render on GitHub.

#### 2026-11-21T23:12:49Z

*rdok-1 · kind: verify · result: pass*

verify: `cargo test -p yaks` -> PASS (exit 0)

#### 2026-11-21T23:12:55Z

*rdok-1*

Summary: yaks release dok <version> [<range>] [--dry-run] writes doks/releases/<version>.md (kind release, schema on first use, one farm commit, rerun rewrites only the block and range/tag/date); yaks check flags stale-release; docs, README, RELEASING.md and the yaks-coordinating skill updated. Gate: cargo fmt --check clean; cargo test -p yaks green (41 result lines ok); verify PASS.

#### 2026-11-21T23:12:55Z

*rdok-1 · kind: move · from: shaving · to: shorn · thread: ksQQ7I2z8nJeT6a6hDJ07WHX45LOAHeEmZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-11-21T23:12:55Z

*rdok-1 · kind: change*

`yaks release dok <version>` writes the release dok `doks/releases/<version>.md` (kind `release`) with a generated block of its changes by section, families nested and each entry linking its yak; a rerun rewrites only the block, and `yaks check` flags a release dok whose block is out of date. Dok names may now hold dots (`v0.0.41.md`).

#### 2026-11-21T23:13:21Z

*herd-files · kind: landed · commit: e1cf16c17b95e0ef6eca65075b70f6ce672be931 · source: ee9788ffdaeb5d09c73a2892a5a356dfebfe922f · branch: main*

landed: [e1cf16c1](https://github.com/joelgwebber/yaks/commit/e1cf16c17b95e0ef6eca65075b70f6ce672be931) [yaks-c708](/yaks/yaks/c7/yaks-c708.md): yaks release dok writes doks/releases/<version>.md with a generated changes block; check flags a stale block

[release-dok-frame](yaks-c708/release-dok-frame.txt "Coordinator's run: the real doks/releases/v0.0.41.md in the TUI (headlines kept across a rerun; the block's HTML comment markers show literally, filed as a follow-up)")

#### 2026-11-21T23:19:09Z

*herd-files*

Landed e1cf16c1 (herd-files) + f6494008 (docs/tui.md: dok names may hold a dot). Reproduced: `yaks release dok v0.0.41` wrote the real [/doks/releases/v0.0.41.md](/doks/releases/v0.0.41.md); I replaced the placeholder with headlines; a rerun said 'Already up to date' and kept them; `yaks check` reports no stale release. Gate on the landed tree: fmt clean, 1565 passed, 0 failed. Follow-up filed: [yaks-6554](/yaks/yaks/65/yaks-6554.md) (TUI shows the block's HTML comment markers).
