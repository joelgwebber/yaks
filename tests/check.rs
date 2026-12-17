//! `yaks check` through the real binary (yaks-c0ac): stale doks, uncited
//! sources, kinds that look alike, doks with no description (yaks-2755), and `doctor`'s link, schema, conflict and
//! dok findings, as text and JSON, with the exit code.

mod common;
use assert_cmd::Command;
use serde_json::Value;
use std::path::PathBuf;

struct Farm {
    dir: PathBuf,
}

impl Farm {
    fn new(tag: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-check-{tag}-{}", std::process::id()));
        common::cleanup(&dir);
        common::git_init(&dir);
        let f = Farm { dir };
        f.run(&["init", "--no-skills"]);
        f
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::cargo_bin("yaks").unwrap();
        c.current_dir(&self.dir)
            .env("XDG_DATA_HOME", common::data_home(&self.dir))
            .env("XDG_CACHE_HOME", common::data_home(&self.dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .args(args);
        c
    }

    fn run(&self, args: &[&str]) -> String {
        let out = self.cmd(args).output().unwrap();
        assert!(
            out.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    /// Run `check` and return its exit code with stdout.
    fn check(&self, args: &[&str]) -> (i32, String) {
        let mut a = vec!["check"];
        a.extend_from_slice(args);
        let out = self.cmd(&a).output().unwrap();
        (
            out.status.code().unwrap(),
            String::from_utf8(out.stdout).unwrap(),
        )
    }

    fn root(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).trim())
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Save `text` as a source and return its `sources/<name>` stem (its file
    /// is `<stem>.md`, the id `check` reports).
    fn source(&self, name: &str, text: &str, extra: &[&str]) -> String {
        let file = self.dir.join(name);
        std::fs::write(&file, text).unwrap();
        let mut a = vec!["source", "add", file.to_str().unwrap()];
        a.extend_from_slice(extra);
        let out = self.run(&a);
        let path = out.trim().rsplit(' ').next().unwrap().to_string();
        path.strip_suffix(".md").unwrap().to_string()
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
    }
}

fn kinds(json: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(json).unwrap();
    v.as_array()
        .unwrap()
        .iter()
        .map(|f| f["kind"].as_str().unwrap().to_string())
        .collect()
}

fn finding<'a>(v: &'a Value, kind: &str) -> Vec<&'a Value> {
    v.as_array()
        .unwrap()
        .iter()
        .filter(|f| f["kind"] == kind)
        .collect()
}

#[test]
fn a_clean_farm_exits_zero() {
    let f = Farm::new("clean");
    f.write(
        "doks/a.md",
        "---\ntype: note\ntitle: A\ndescription: d.\n---\n\nFine.\n",
    );
    let (code, out) = f.check(&[]);
    assert_eq!(
        (code, out.as_str()),
        (0, "All clear: nothing to check up on.\n")
    );
    let (code, out) = f.check(&["--json"]);
    assert_eq!((code, out.trim()), (0, "[]"));
}

#[test]
fn every_kind_of_finding_is_reported_with_exit_one() {
    let f = Farm::new("all");
    // stale: a date in the past (its own), and a schema duration counted from
    // `verified:`.
    f.write(
        "doks/old.md",
        "---\ntype: note\ntitle: Old\ndescription: d.\nstale_after: 2020-01-01\n---\n\nOld.\n",
    );
    f.write(
        "doks/fresh.md",
        "---\ntype: note\ntitle: Fresh\ndescription: d.\nstale_after: 2999-01-01\n---\n\nFresh.\n",
    );
    f.write(
        "schemas/recipe.md",
        "---\ntype: Dok Type\ntitle: Recipe\nstale_after: P6M\n---\n",
    );
    f.write(
        "doks/soup.md",
        "---\ntype: recipe\ntitle: Soup\ndescription: d.\nverified: 2020-03-01\n---\n\nSoup.\n",
    );
    f.write(
        "doks/stew.md",
        "---\ntype: recipe\ntitle: Stew\ndescription: d.\nverified: 2999-03-01\n---\n\nStew.\n",
    );
    // uncited: one source with nothing citing it, one cited by a dok.
    let lone = f.source("lone.md", "# Lone\n", &[]);
    let used = f.source("used.md", "# Used\n", &[]);
    f.write(
        "doks/cites.md",
        &format!("---\ntype: note\ntitle: Cites\ndescription: d.\nsources:\n  - {used}.md\n---\n\nSee it.\n"),
    );
    // similar kinds: `project` and `projects`.
    f.write(
        "doks/p1.md",
        "---\ntype: project\ntitle: P1\ndescription: d.\n---\n",
    );
    f.write(
        "doks/p2.md",
        "---\ntype: projects\ntitle: P2\ndescription: d.\n---\n",
    );
    // no description: a dok with none, one with an empty one; a session note
    // and a schema, with none, are not doks and not listed.
    f.write("doks/bare.md", "---\ntype: note\ntitle: Bare\n---\n");
    f.write(
        "doks/blank.md",
        "---\ntype: note\ntitle: Blank\ndescription:\n---\n",
    );
    f.write(
        "sessions/2026-01-01-x.md",
        "---\ntype: session\ntitle: S\n---\n\nNo description.\n",
    );
    // doctor's: a broken link, a dok without a title, a merge conflict.
    f.write(
        "doks/links.md",
        "---\ntype: note\ntitle: Links\ndescription: d.\n---\n\nSee [gone](/doks/missing.md).\n",
    );
    f.write(
        "doks/untitled.md",
        "---\ntype: note\ndescription: d.\n---\n\nNo title.\n",
    );
    f.write(
        "doks/clash.md",
        "---\ntype: note\ntitle: Clash\ndescription: d.\n---\n\n<<<<<<< here\nours\n=======\ntheirs\n>>>>>>> other side\n",
    );

    let (code, json) = f.check(&["--json"]);
    assert_eq!(code, 1, "{json}");
    assert_eq!(
        kinds(&json),
        [
            "dok-problem",
            "broken-link",
            "merge-conflict",
            "stale",
            "stale",
            "uncited",
            "similar-kinds",
            "no-description",
            "no-description"
        ],
        "{json}"
    );
    let v: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(finding(&v, "dok-problem")[0]["ids"][0], "doks/untitled.md");
    assert_eq!(finding(&v, "broken-link")[0]["ids"][0], "doks/links.md");
    assert_eq!(finding(&v, "merge-conflict")[0]["ids"][0], "doks/clash.md");
    let stale = finding(&v, "stale");
    assert_eq!(stale[0]["ids"][0], "doks/old.md");
    assert_eq!(
        stale[0]["message"],
        "doks/old.md was due to be checked by 2020-01-01"
    );
    assert_eq!(stale[1]["ids"][0], "doks/soup.md");
    assert_eq!(
        stale[1]["message"],
        "doks/soup.md was verified 2020-03-01; its type asks for a re-check by 2020-09-01"
    );
    let uncited = finding(&v, "uncited");
    assert_eq!(uncited[0]["ids"][0], lone.as_str());
    assert!(
        !json.contains(&format!("{used}\"")),
        "cited source listed: {json}"
    );
    let similar = &finding(&v, "similar-kinds")[0];
    assert_eq!(similar["ids"], serde_json::json!(["project", "projects"]));
    assert_eq!(
        similar["message"],
        "these look like the same kind of dok: `project` (1 dok), `projects` (1 dok)"
    );

    let nodesc = finding(&v, "no-description");
    assert_eq!(nodesc[0]["ids"], serde_json::json!(["doks/bare.md"]));
    assert_eq!(nodesc[1]["ids"], serde_json::json!(["doks/blank.md"]));
    assert_eq!(
        nodesc[0]["message"],
        "doks/bare.md has no description: (one sentence on when to read it)"
    );

    // The text report groups by kind and says how many.
    let (code, text) = f.check(&[]);
    assert_eq!(code, 1);
    assert!(text.starts_with("Found 9 findings:\n"), "{text}");
    for needle in [
        "Stale dok",
        "Uncited source",
        "Similar kinds",
        "Dok with no description",
        "Broken link",
        "Merge conflict",
        "Dok problem",
        "doks/old.md was due to be checked by 2020-01-01",
    ] {
        assert!(text.contains(needle), "{needle} missing from:\n{text}");
    }
}

#[test]
fn a_source_and_its_parts_count_as_one_and_marks_keep_it_off_the_list() {
    let f = Farm::new("parts");
    let whole = f.source("whole.md", "# Whole\n", &[]);
    let part_of = format!("{whole}.md");
    let shot = f.source("shot.md", "# Shot\n", &["--part-of", &part_of]);
    let (_, json) = f.check(&["--json"]);
    let v: Value = serde_json::from_str(&json).unwrap();
    let u = finding(&v, "uncited");
    assert_eq!(u.len(), 1, "{json}");
    assert_eq!(u[0]["ids"][0], whole.as_str());
    assert!(
        u[0]["message"].as_str().unwrap().contains("1 part"),
        "{json}"
    );

    // Citing only the part cites the whole.
    f.write(
        "doks/c.md",
        &format!("---\ntype: note\ntitle: C\ndescription: d.\n---\n\n![shot](/{shot}.md)\n"),
    );
    let (code, out) = f.check(&[]);
    assert_eq!(
        (code, out.as_str()),
        (0, "All clear: nothing to check up on.\n")
    );

    // A mark in the source's file keeps an otherwise uncited source off the list.
    let marked = f.source("marked.md", "# Marked\n", &[]);
    assert_eq!(f.check(&["--json"]).0, 1);
    let note = f.root().join(format!("{marked}.md"));
    let text = std::fs::read_to_string(&note).unwrap();
    std::fs::write(
        &note,
        text.replacen(
            "type: source\n",
            "type: source\nuncited: kept on purpose\n",
            1,
        ),
    )
    .unwrap();
    assert_eq!(f.check(&["--json"]).0, 0);
}

#[test]
fn a_dok_with_no_verified_date_counts_from_its_last_commit() {
    let f = Farm::new("commit");
    f.write(
        "schemas/howto.md",
        "---\ntype: Dok Type\ntitle: Howto\nstale_after: P1Y\n---\n",
    );
    f.write(
        "doks/h.md",
        "---\ntype: howto\ntitle: H\ndescription: d.\n---\n\nSteps.\n",
    );
    // Not committed yet: no history, so the dok is skipped.
    assert_eq!(f.check(&[]).0, 0);
    let out = f
        .cmd(&["commit", "-m", "old"])
        .env("GIT_COMMITTER_DATE", "2020-02-03T12:00:00Z")
        .env("GIT_AUTHOR_DATE", "2020-02-03T12:00:00Z")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let (code, out) = f.check(&[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains(
            "doks/h.md was last changed 2020-02-03; its type asks for a re-check by 2021-02-03"
        ),
        "{out}"
    );
}

#[test]
fn source_mark_sets_and_clears_what_check_honours() {
    let f = Farm::new("mark");
    let kept = f.source("kept.md", "# Kept\n", &[]);
    let old = f.source("old.md", "# Old\n", &[]);
    let new = f.source("new.md", "# New\n", &[]);
    let cite = format!("---\ntype: note\ntitle: C\ndescription: d.\n---\n\nSee [it](/{new}.md).\n");
    f.write("doks/c.md", &cite);
    // `kept` and `old` are listed.
    let v: Value = serde_json::from_str(&f.check(&["--json"]).1).unwrap();
    assert_eq!(finding(&v, "uncited").len(), 2);

    // `--uncited` takes the bare id, `--superseded-by` a path.
    let id = kept.rsplit('/').next().unwrap();
    let out = f.run(&["source", "mark", id, "--uncited", "kept: a reference"]);
    assert!(out.contains(&format!("{kept}.md")), "{out}");
    f.run(&[
        "source",
        "mark",
        &old,
        "--superseded-by",
        &format!("{new}.md"),
    ]);
    assert_eq!(f.check(&[]).0, 0);
    let text = std::fs::read_to_string(f.root().join(format!("{kept}.md"))).unwrap();
    assert!(text.contains("\nuncited: 'kept: a reference'\n"), "{text}");
    let text = std::fs::read_to_string(f.root().join(format!("{old}.md"))).unwrap();
    assert!(
        text.contains(&format!("superseded_by: /{new}.md\n")),
        "{text}"
    );
    // The rest of the file is as it was.
    assert!(
        text.contains("type: source\n") && text.ends_with("---\n\n# Old\n"),
        "{text}"
    );

    // One mark at a time: a new one replaces the old; marking again is a no-op.
    f.run(&["source", "mark", &old, "--uncited", "no longer superseded"]);
    let text = std::fs::read_to_string(f.root().join(format!("{old}.md"))).unwrap();
    assert!(!text.contains("superseded_by"), "{text}");
    let out = f.run(&["source", "mark", &old, "--uncited", "no longer superseded"]);
    assert!(out.starts_with("No changes"), "{out}");

    // `--clear` brings both back onto the list.
    f.run(&["source", "mark", &kept, "--clear"]);
    f.run(&["source", "mark", &old, "--clear"]);
    let v: Value = serde_json::from_str(&f.check(&["--json"]).1).unwrap();
    assert_eq!(finding(&v, "uncited").len(), 2);
}

#[test]
fn source_mark_refuses_what_it_cannot_honour() {
    let f = Farm::new("markbad");
    let a = f.source("a.md", "# A\n", &[]);
    let before = std::fs::read_to_string(f.root().join(format!("{a}.md"))).unwrap();
    let fails = |args: &[&str]| {
        let out = f.cmd(args).output().unwrap();
        assert!(!out.status.success(), "{args:?} should fail");
        String::from_utf8(out.stderr).unwrap()
    };
    assert!(
        fails(&[
            "source",
            "mark",
            "sources/2026/01/2026-01-01-00000000",
            "--clear"
        ])
        .contains("no such source")
    );
    assert!(
        fails(&["source", "mark", &a, "--superseded-by", "sources/nope.md"])
            .contains("--superseded-by")
    );
    assert!(fails(&["source", "mark", &a, "--superseded-by", &a]).contains("itself"));
    assert!(fails(&["source", "mark", &a, "--uncited", "  "]).contains("reason"));
    assert!(fails(&["source", "mark", &a]).contains("--uncited"));
    assert!(fails(&["source", "mark", &a, "--clear", "--uncited", "x"]).contains("cannot be used"));
    let after = std::fs::read_to_string(f.root().join(format!("{a}.md"))).unwrap();
    assert_eq!(before, after);
}

/// Commit `file` (new content each time) in the checkout at `dir` on `date`.
fn code_commit(dir: &std::path::Path, file: &str, date: &str) {
    let p = dir.join(file);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    let mut text = std::fs::read_to_string(&p).unwrap_or_default();
    text.push_str(date);
    text.push('\n');
    std::fs::write(&p, text).unwrap();
    for args in [vec!["add", "-A"], vec!["commit", "-q", "-m", file]] {
        let out = std::process::Command::new("git")
            .current_dir(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(&args)
            .env("GIT_COMMITTER_DATE", date)
            .env("GIT_AUTHOR_DATE", date)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    }
}

#[test]
fn a_dok_citing_code_that_moved_since_its_last_commit_is_a_finding() {
    let f = Farm::new("code-moved");
    code_commit(&f.dir, "src/a.rs", "2020-01-01T00:00:00Z");
    f.write(
        "doks/c.md",
        "---\ntype: note\ntitle: C\ndescription: d.\n---\n\nSee [a](code:src/a.rs#L1) and [gone](code:src/none.rs).\n",
    );
    let out = f
        .cmd(&["commit", "-m", "dok"])
        .env("GIT_COMMITTER_DATE", "2020-02-01T12:00:00Z")
        .env("GIT_AUTHOR_DATE", "2020-02-01T12:00:00Z")
        .output()
        .unwrap();
    assert!(out.status.success());
    // `none.rs` never existed: gone. `a.rs` has not moved since the dok.
    let (code, text) = f.check(&["--json"]);
    assert_eq!(code, 1, "{text}");
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(kinds(&text), ["code-gone"], "{text}");
    assert_eq!(
        finding(&v, "code-gone")[0]["ids"],
        serde_json::json!(["doks/c.md", "code:src/none.rs"])
    );

    code_commit(&f.dir, "src/a.rs", "2020-03-01T00:00:00Z");
    code_commit(&f.dir, "src/a.rs", "2020-03-02T00:00:00Z");
    let (code, text) = f.check(&[]);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.contains("doks/c.md cites code:src/a.rs: 2 commits to it since the dok's last commit on 2020-02-01"),
        "{text}"
    );
    assert!(text.contains("verified=<date>"), "{text}");

    // `verified:` after the code last moved clears it, and `check` is quiet.
    f.run(&["dok", "set", "doks/c.md", "--set", "verified=2020-03-02"]);
    f.write(
        "doks/c.md",
        &std::fs::read_to_string(f.root().join("doks/c.md"))
            .unwrap()
            .replace(" and [gone](code:src/none.rs)", ""),
    );
    let (code, text) = f.check(&[]);
    assert_eq!(
        (code, text.as_str()),
        (0, "All clear: nothing to check up on.\n")
    );
}

/// A `code:` directory link is checked the way a file link is (yaks-93dd): a
/// directory that is gone is `code-gone`, and one the code has moved on in is
/// `code-moved`; a pinned one names a commit and is left alone.
#[test]
fn a_dok_citing_a_code_directory_that_is_gone_is_a_finding() {
    let f = Farm::new("code-dir");
    code_commit(&f.dir, "src/a.rs", "2020-01-01T00:00:00Z");
    f.write(
        "doks/c.md",
        "---\ntype: note\ntitle: C\ndescription: d.\n---\n\nSee [src](code:src/), [none](code:nope/) and [old](code:nope/@abcdef1).\n",
    );
    let out = f
        .cmd(&["commit", "-m", "dok"])
        .env("GIT_COMMITTER_DATE", "2020-02-01T12:00:00Z")
        .env("GIT_AUTHOR_DATE", "2020-02-01T12:00:00Z")
        .output()
        .unwrap();
    assert!(out.status.success());
    let (code, text) = f.check(&["--json"]);
    assert_eq!(code, 1, "{text}");
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(kinds(&text), ["code-gone"], "{text}");
    assert_eq!(
        finding(&v, "code-gone")[0]["ids"],
        serde_json::json!(["doks/c.md", "code:nope/"])
    );
    // A directory the code has changed since the dok was written moved.
    code_commit(&f.dir, "src/a.rs", "2020-03-01T00:00:00Z");
    let (_, text) = f.check(&[]);
    assert!(
        text.contains("doks/c.md cites code:src/: 1 commit to it since the dok's last commit"),
        "{text}"
    );
    // A file where the link says directory is as gone as no path at all.
    f.write(
        "doks/c.md",
        "---\ntype: note\ntitle: C\ndescription: d.\n---\n\nSee [a](code:src/a.rs/).\n",
    );
    let (_, text) = f.check(&[]);
    assert!(
        text.contains("cites code:src/a.rs/, which is gone"),
        "{text}"
    );
}

/// A source file carries a readable slug (yaks-7729): `uncited` keys a
/// source by its `<date>-<sha8>` id, so a citation of the slugged path, of
/// the bare id, and of a `part_of` parent all count.
#[test]
fn uncited_reads_a_slugged_source_by_its_id() {
    let f = Farm::new("slugged");
    let named = f.source("named.md", "# Named\n", &["--title", "A Named Page"]);
    let bare = f.source("bare.md", "# Bare\n", &["--title", "Cited By Bare Id"]);
    let lone = f.source("lone.md", "# Lone\n", &["--title", "Nobody Cites Me"]);
    assert!(named.ends_with("-a-named-page"), "{named}");
    assert!(lone.ends_with("-nobody-cites-me"), "{lone}");
    let bare_month = &bare[..bare.rfind('/').unwrap()];
    let bare_id = &bare.rsplit('/').next().unwrap()[..19];
    f.write(
        "doks/cites.md",
        &format!(
            "---\ntype: note\ntitle: Cites\ndescription: d.\nsources:\n  - {named}.md\n---\n\nAlso [it](/{bare_month}/{bare_id}.md).\n"
        ),
    );
    let (_, json) = f.check(&["--json"]);
    let v: Value = serde_json::from_str(&json).unwrap();
    let uncited = finding(&v, "uncited");
    assert_eq!(uncited.len(), 1, "{json}");
    assert_eq!(uncited[0]["ids"][0], lone.as_str(), "{json}");
}
