//! The CLI's shared flags (yaks-671c): `--as` and `--json` are global, the
//! body flag is `--description` everywhere with the old names as aliases,
//! `bulk --yes` applies, and `--path` is one filter, through the real binary.

mod common;
use common::Repo;

fn file(r: &Repo, path_args: &[&str]) -> String {
    let p = r.run(path_args);
    std::fs::read_to_string(p.trim()).unwrap()
}

/// The `Yaks-Actor` trailer of the farm's latest commit.
fn last_actor(r: &Repo) -> String {
    let farm = r.run(&["path"]);
    let out = std::process::Command::new("git")
        .args([
            "-C",
            farm.trim(),
            "log",
            "-1",
            "--format=%(trailers:key=Yaks-Actor,valueonly)",
        ])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn as_is_accepted_by_every_write_before_or_after_the_command() {
    let r = Repo::new("flags-as");
    // `dok new` and `create` took no `--as` before (yaks-b2e9).
    r.run(&[
        "--as",
        "bob",
        "dok",
        "new",
        "doks/a.md",
        "--description",
        "A.",
    ]);
    assert_eq!(last_actor(&r), "bob");
    r.run(&["dok", "new", "doks/b.md", "--as", "carol"]);
    assert_eq!(last_actor(&r), "carol");
    let id = r.create("x", "task", None);
    r.run(&["update", &id, "--note", "hi", "--as", "dave"]);
    assert!(file(&r, &["path", &id]).contains("*dave*"));
    r.run(&["--as", "erin", "shave", &id]);
    assert!(file(&r, &["path", &id]).contains("*erin \u{b7} kind: move"));
    // `brief --as NAME` still names the worker being briefed.
    let brief = r.run(&["brief", &id, "--as", "worker-9"]);
    assert!(brief.contains("YAKS_ACTOR=worker-9"), "{brief}");
    common::cleanup(&r.dir);
}

#[test]
fn json_is_global_and_refused_where_a_command_has_none() {
    let r = Repo::new("flags-json");
    let id = r.create("x", "task", None);
    // Before or after the command, where it has a JSON form.
    let v: serde_json::Value = serde_json::from_str(&r.run(&["--json", "show", &id])).unwrap();
    assert_eq!(v["id"], id.as_str());
    let out = r.cmd(&["dok", "new", "doks/a.md", "--json"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("`yaks dok new` has no JSON form yet"), "{err}");
    // Refused before anything is written.
    assert!(!r.run(&["dok", "list"]).contains("doks/a.md"));
    common::cleanup(&r.dir);
}

#[test]
fn old_flag_names_still_work_as_aliases() {
    let r = Repo::new("flags-alias");
    r.run(&["dok", "new", "doks/topics/a.md", "--body", "Old."]);
    r.run(&["dok", "set", "doks/topics/a.md", "--body", "Older."]);
    assert!(
        r.run(&["dok", "show", "doks/topics/a.md"])
            .contains("Older.")
    );
    r.run(&["dok", "new", "doks/b.md", "--description", "New."]);
    // `--prefix` (dok query) and `--scope` (find) are `--path`.
    let q = r.run(&["dok", "query", "--prefix", "doks/topics"]);
    assert!(
        q.contains("doks/topics/a.md") && !q.contains("doks/b.md"),
        "{q}"
    );
    let q = r.run(&["dok", "query", "--path", "doks/topics"]);
    assert!(
        q.contains("doks/topics/a.md") && !q.contains("doks/b.md"),
        "{q}"
    );
    let f = r.run(&["find", "older", "--scope", "doks"]);
    assert!(f.contains("doks/topics/a.md"), "{f}");
    // `bulk --commit` is `--yes`.
    let id = r.create("x", "task", None);
    let dry = r.run(&["bulk", "--status", "hairy", "--add-tag", "t1"]);
    assert!(dry.contains("pass --yes to apply"), "{dry}");
    r.run(&["bulk", "--status", "hairy", "--add-tag", "t1", "--commit"]);
    r.run(&["bulk", "--status", "hairy", "--add-tag", "t2", "--yes"]);
    let text = file(&r, &["path", &id]);
    assert!(text.contains("t1") && text.contains("t2"), "{text}");
    common::cleanup(&r.dir);
}

#[test]
fn path_keeps_whole_segments_on_every_kind() {
    let r = Repo::new("flags-path");
    r.run(&["dok", "new", "doks/topics/a.md"]);
    r.run(&["dok", "new", "doks/topicsx/b.md"]);
    let l = r.run(&["list", "--kind", "dok", "--path", "doks/topics"]);
    assert!(
        l.contains("doks/topics/a.md") && !l.contains("topicsx"),
        "{l}"
    );
    // A yak by its herd directory, or its own file.
    let id = r.create("x", "task", None);
    let herd = id.split('-').next().unwrap();
    assert!(r.run(&["list", "--path", herd]).contains(&id));
    assert!(
        r.run(&[
            "list",
            "--path",
            &format!("{herd}/yaks/{}/{id}.md", &id[herd.len() + 1..][..2])
        ])
        .contains(&id)
    );
    assert!(!r.run(&["list", "--path", "doks"]).contains(&id));
    common::cleanup(&r.dir);
}
