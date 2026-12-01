---
graphicle_wiki: project-wiki/1
area: store.rs
model: claude-sonnet-5-5
profile: litellm
written_at: 2026-11-22T23:50:01.721464Z
commit: 64d2ebf9261f02ac0ec019f9bd1f9d07869c5e48
sources_sha256: d78b404bf8613bf45e3e1bc0fd16d2f0f43a970eafe08268558def777218b932
---

# Store: farm discovery, farm-branch facts and note shapes

> Written by a model (claude-sonnet-5-5) from the code, docs and reviewed memories it cites, at commit 64d2ebf9261f. Check a claim against its citations before you rely on it; `graphicle wiki check` lists articles whose sources changed.

src/store.rs finds a farm's root from a git checkout, reports which branch a farm worktree is on, and reads, converts and writes the two on-disk note shapes of a yak body.

## What it does

discover_with\(\) turns a start directory into a farm root and an optional herd prefix. It honours a non-empty YAKS_DIR first, then asks git for the checkout's top level and bails with a message if there is none. It reads yaks.herd as the prefix and uses the repo named by yaks.farm if one is set, else the checkout itself. The farm root is that repo's farm-branch worktree. (`src/store.rs:124-156`)

farm_git\(\) and farm_branch\(\) answer a narrower question: is this directory the worktree of the configured farm branch, and which branch and git paths does it have. farm_branch\(\) is only the branch name taken from farm_git\(\). (`src/store.rs:559-587`, `src/store.rs:463-465`)

The note functions handle a yak body made of a description plus notes, in an old shape \(`---` then `▸ <timestamp>`\) and a new shape \(`#### <timestamp>` headings\). scan_notes\(\) finds the note starts and the shape. parse_note_head\(\) reads a note's header. format_note\(\) writes a note in a chosen shape. convert_notes\(\) rewrites an old-shape body into the new shape. (`src/tui/content.rs:1-26`, `src/store.rs:2594-2629`)

## Key parts

farm_git\(root\) gets the worktree's top, git dir and configured branch from worktree_facts. It reads the branch from the git dir's HEAD file, ignoring a `.invalid` placeholder, and falls back to `git symbolic-ref` for a detached or reftable HEAD. It canonicalises paths with a local `canon` closure. The prefix is empty when the top is the root, `<dirname>/` when the top is the root's parent, and anything else gives None. It returns a FarmGit only when the branch equals the configured one. (`src/store.rs:559-587`)

discover_with\(\) relies on git_line\(\), which runs git with -C, clears GIT_DIR and GIT_WORK_TREE, and returns trimmed non-empty stdout only on success. repo_config\(\) also uses git_line\(\) to read a config key, preferring the host repo's config when gitrepo::host_dir reports a non-alternates host, else the checkout's own. (`src/store.rs:373-384`, `src/store.rs:158-169`)

convert_notes\(body\) returns \(new_body, note_count\) and leaves the body untouched with a count of 0 unless the scan says the shape is Old. It also refuses if a non-fenced `#### <timestamp>` heading already sits in the body, or if any note's timestamp is not RFC 3339. Otherwise it rebuilds each note with parse_note_head\(\) and format_note\(NoteShape::New, ...\) and joins them under the trimmed description. (`src/store.rs:2594-2629`)

The consumers of the note primitives are markdown_lint and tui/content.rs. content::parse\(\) uses scan_notes\(\) for the description/comment split and parse_note_head\(\) for each comment's timestamp, actor and meta. content::assemble_in\(\) writes comments back through format_note\(\) in the body's own shape, dropping empty comments. (`src/tui/content.rs:51-85`, `src/tui/content.rs:95-130`)

markdown_lint::has_run_on\(\) checks store::description\(body\) and each note from store::parse_notes\(\) for soft line breaks. note_heading_in_description\(\) uses scan_notes\(\), fenced_lines\(\) and heading_ts\(\) to spot a timestamp heading that an old-shape description would swallow. (`src/markdown_lint.rs:39-44`, `src/markdown_lint.rs:52-63`)

The test helpers in store.rs are git\(\) and branch_repo\(\). git\(\) runs git in a directory with a fixed user name and email and asserts success. branch_repo\(worktree\) builds a scratch code repo with one commit and an orphan `yaks` worktree seeded via farm_at\(\). With worktree=false it removes the worktree again and returns None for it. These support the bootstrap and discovery tests. (`src/store.rs:4202-4211`, `src/store.rs:4256-4288`)

## How it connects

Farm opens through discovery: Farm::open_inner calls store::discover and passes the found root and prefix to open_root. open and open_for_migration both go through it. (`src/farm.rs:1056-1058`)

discover goes through discover_bootstrapping, which calls discover_with and branchfarm's bootstrap. init::run reaches discover_bootstrapping through ensure_shared. (`src/store.rs:124`)

The migrate area uses the note conversion. migrate::notes_new_shape \(schema 9\) is a one-line wrapper over store::convert_notes, and its doc says a body whose note headers are not timestamps comes back unchanged. (`src/migrate.rs:276-282`)

origin_identity\(\) in store.rs also uses repo_config\(\) to read remote.origin.url. (`src/store.rs:277-279`)

## Docs and memories

The `src/links.rs` header describes the same note anchor as the note's timestamp. content.rs and the lint docs refer to `/doks/design/note-format.md` for the new shape's one ambiguity. That doc is not in the pack, so the code cannot be checked against it. (`src/links.rs:14`, `src/markdown_lint.rs:46-50`)

## Open questions

- What do description\(\) at store.rs:2673 and migration_refusal\(\) at store.rs:3104 do exactly? Their bodies are not in the pack.
- What do worktree_facts, farm_repo and farm_branch_worktree check? discover_with and farm_git depend on them, but they are not shown.
- The graph lists a `canon` at store.rs:4213 near the test helpers. Is it a test helper separate from the `canon` closure inside farm_git?
- note_heading_in_description is marked dead_code, waiting on a doctor follow-up in check.rs. Is it wired in yet?

## Listed by Graphicle

This section is not written by the model.

Connected areas:

- [parse_notes](parse_notes.md): 51 graph edges
- [Farm](Farm.md): 16 graph edges
- [load](load.md): 11 graph edges
- [src-sheds.rs](src-sheds.rs.md): 7 graph edges
- [farm.rs](farm.rs.md): 6 graph edges
- [main.rs](main.rs.md): 6 graph edges
- [privatefarm.rs](privatefarm.rs.md): 5 graph edges
- [mergedriver.rs](mergedriver.rs.md): 4 graph edges
- [brief.rs](brief.rs.md): 3 graph edges
- [src-status.rs](src-status.rs.md): 3 graph edges
- [preflight.rs](preflight.rs.md): 2 graph edges
- [App_2](App_2.md): 1 graph edges
- [drafts.rs](drafts.rs.md): 1 graph edges
- [land.rs](land.rs.md): 1 graph edges
- [rows.rs](rows.rs.md): 1 graph edges
- [tests.rs](tests.rs.md): 1 graph edges

Files: `src/farm.rs`, `src/markdown_lint.rs`, `src/store.rs`
