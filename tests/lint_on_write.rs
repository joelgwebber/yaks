//! Lint on write (yaks-87b1) through the real binary: every prose writer
//! prints what it found on stderr and writes the text as given, `--fix-links`
//! applies the one-answer fixes first, and `list --lint` finds the yaks that
//! already have findings.

mod common;
use assert_cmd::Command;
use std::path::PathBuf;
use std::process::Command as Std;

struct Farm {
    dir: PathBuf,
    sha: String,
}

impl Farm {
    /// `name` keeps the tests of one process apart (they run in parallel).
    fn new(name: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-lint-{name}-{}", std::process::id()));
        common::cleanup(&dir);
        common::git_init(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/main.rs"), "fn main() {}\n").unwrap();
        let git = |args: &[&str]| {
            let out = Std::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .current_dir(&dir)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap()
        };
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "code"]);
        let sha = git(&["rev-parse", "HEAD"]).trim().to_string();
        let f = Farm { dir, sha };
        f.run(&["init", "--no-skills"]);
        f
    }

    /// `(stdout, stderr)` of a command that succeeds, `stdin` fed to it.
    fn run_in(&self, stdin: &str, args: &[&str]) -> (String, String) {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&self.dir)
            .env("XDG_DATA_HOME", common::data_home(&self.dir))
            .env("XDG_CACHE_HOME", common::data_home(&self.dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .write_stdin(stdin.to_string())
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        (
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }

    fn run(&self, args: &[&str]) -> (String, String) {
        self.run_in("", args)
    }

    fn create(&self, title: &str, description: &str) -> String {
        let (out, _) = self.run(&["create", title, "--description", description, "--json"]);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        v["id"].as_str().unwrap().to_string()
    }

    fn body(&self, id: &str) -> String {
        self.run(&["show", id]).0
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
        common::cleanup(&common::data_home(&self.dir));
    }
}

#[test]
fn a_writer_prints_each_finding_with_its_fix_and_writes_the_text_as_given() {
    let f = Farm::new("writer");
    let id = f.create("Target", "clean");
    let note = format!(
        "Edit src/main.rs in {} for {id} with --flag, see src/nope.rs and deadbeef.",
        &f.sha[..9]
    );
    let (_, err) = f.run_in(&note, &["update", &id, "--note", "-"]);
    let short = &f.sha[..7];
    for want in [
        format!("warning: {id} 1:6: `src/main.rs` is a file of the code repository: link it"),
        "  → [src/main.rs](code:src/main.rs)".to_string(),
        format!("  → [{short}](commit:{})", &f.sha[..9]),
        format!("  → [{id}]({id})"),
        "  → `--flag`".to_string(),
    ] {
        assert!(err.contains(&want), "missing {want:?} in:\n{err}");
    }
    // Near-misses stay quiet: an untracked path, a hex word that is no commit.
    assert!(
        !err.contains("nope.rs") && !err.contains("deadbeef"),
        "{err}"
    );
    // Nothing is refused or changed: the note is stored as written (the yak
    // id link form aside, which only fix-links produces).
    let shown = f.body(&id);
    assert!(shown.contains("Edit src/main.rs in "), "{shown}");
    assert!(!shown.contains("[src/main.rs]"), "{shown}");
}

#[test]
fn fix_links_applies_the_one_answer_fixes_and_leaves_the_rest() {
    let f = Farm::new("fix");
    let id = f.create("Target", "clean");
    let note = format!(
        "Options: (1) a; (2) b. Edit src/main.rs at {}, per --flag.",
        &f.sha[..9]
    );
    let (_, err) = f.run_in(&note, &["update", &id, "--note", "-", "--fix-links"]);
    assert!(err.contains("fixed: "), "{err}");
    assert!(
        err.contains("warning: ") && err.contains("inline enumeration"),
        "the enumeration is only a warning: {err}"
    );
    let shown = f.body(&id);
    assert!(shown.contains("[src/main.rs](code:src/main.rs)"), "{shown}");
    assert!(
        shown.contains(&format!("[{}](commit:{})", &f.sha[..7], &f.sha[..9])),
        "{shown}"
    );
    assert!(shown.contains("`--flag`"), "{shown}");
    assert!(
        shown.contains("(1) a; (2) b"),
        "enumerations are never rewritten: {shown}"
    );
    // What it wrote is clean of fixable findings.
    let (_, err) = f.run_in("Same: src/main.rs.", &["update", &id, "--note", "-"]);
    assert!(err.contains("src/main.rs"), "{err}");
    let (out, _) = f.run(&["list", "--lint", "repo-path"]);
    assert!(
        out.contains(&id),
        "the unfixed second note still has one: {out}"
    );
}

#[test]
fn list_lint_finds_yaks_with_findings_by_kind() {
    let f = Farm::new("list");
    let clean = f.create("Clean", "all [linked](code:src/main.rs) and `--fine`");
    let path = f.create("Path", "see src/main.rs");
    let enumerated = f.create("Enumerated", "(1) one (2) two");
    let joined = f.create("Joined", "one\ntwo");

    let ids = |args: &[&str]| f.run(args).0;
    let any = ids(&["list", "--lint"]);
    assert!(!any.contains(&clean), "{any}");
    for id in [&path, &enumerated, &joined] {
        assert!(any.contains(id.as_str()), "{any}");
    }
    let only = ids(&["list", "--lint", "repo-path"]);
    assert!(
        only.contains(&path) && !only.contains(&enumerated) && !only.contains(&joined),
        "{only}"
    );
    let only = ids(&["list", "--lint", "enumeration"]);
    assert!(
        only.contains(&enumerated) && !only.contains(&path),
        "{only}"
    );
    // `--run-on` is `--lint run-on`.
    assert_eq!(
        ids(&["list", "--lint", "run-on"]),
        ids(&["list", "--run-on"])
    );
    assert!(ids(&["list", "--run-on"]).contains(&joined));
    // `check` counts, as a note, without failing.
    let (out, _) = f.run(&["check"]);
    assert!(
        out.contains("note: markdown lint: 3 findings in 3 yaks"),
        "{out}"
    );
}

#[test]
fn every_prose_writer_lints_its_text() {
    let f = Farm::new("every");
    let id = f.create("Target", "clean");
    let bare = "per src/main.rs";
    let mut seen = Vec::new();
    let mut check = |what: &str, stderr: String| {
        assert!(
            stderr.contains("`src/main.rs` is a file"),
            "{what}: {stderr}"
        );
        seen.push(what.to_string());
    };
    check("create", f.run(&["create", "T2", "--description", bare]).1);
    check(
        "update --description",
        f.run(&["update", &id, "--description", bare]).1,
    );
    check("ask", f.run(&["ask", &id, "--note", bare]).1);
    check("answer", f.run(&["answer", &id, "--note", bare]).1);
    check("request", f.run(&["request", &id, "--note", bare]).1);
    check("shorn --change", f.run(&["shorn", &id, "--change", bare]).1);
    check(
        "dok new",
        f.run(&["dok", "new", "doks/x.md", "--description", bare]).1,
    );
    check(
        "update <dok> --note",
        f.run(&["update", "doks/x.md", "--note", bare]).1,
    );
    let summary =
        format!("## Summary\n\n{bare}\n\n## Turns\n\n- good: ok\n\n## Lessons\n\n- none\n");
    check(
        "session note",
        f.run(&["session", "note", "--title", "t", "--description", &summary])
            .1,
    );
    assert_eq!(seen.len(), 9);
    // A canned request is clean prose: no warning about its own text.
    let id2 = f.create("Tidy me", "clean");
    let (_, err) = f.run(&["request", &id2, "--kind", "tidy"]);
    assert!(!err.contains("warning:"), "{err}");
}
