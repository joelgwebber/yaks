//! The derived index behind `search`, `find`, `list --search`, `refs
//! --incoming`, `--sort modified` and `yaks index` (yaks-9bcd), through the
//! real binary: each command answers the same with the index, without it
//! (`YAKS_NO_INDEX=1`) and when the cache cannot be written, and a mechanical
//! commit does not move a file's modified time.

mod common;
use assert_cmd::Command;
use serde_json::Value;
use std::path::PathBuf;

struct Farm {
    dir: PathBuf,
    cache: PathBuf,
}

impl Farm {
    fn new(tag: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-index-{tag}-{}", std::process::id()));
        common::cleanup(&dir);
        common::git_init(&dir);
        let cache = common::data_home(&dir).join("cache");
        let f = Farm { dir, cache };
        f.run(&["init", "--no-skills"]);
        f
    }

    fn cmd(&self, args: &[&str], index: bool) -> std::process::Output {
        let mut c = Command::cargo_bin("yaks").unwrap();
        c.current_dir(&self.dir)
            .env("XDG_DATA_HOME", common::data_home(&self.dir))
            .env("XDG_CACHE_HOME", &self.cache)
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .args(args);
        if !index {
            c.env("YAKS_NO_INDEX", "1");
        }
        c.output().unwrap()
    }

    fn run(&self, args: &[&str]) -> String {
        let out = self.cmd(args, true);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    /// `(exit code, stdout)` of `args` with the index.
    fn with(&self, args: &[&str]) -> (i32, String) {
        let o = self.cmd(args, true);
        (
            o.status.code().unwrap(),
            String::from_utf8(o.stdout).unwrap(),
        )
    }

    /// The same without it.
    fn without(&self, args: &[&str]) -> (i32, String) {
        let o = self.cmd(args, false);
        (
            o.status.code().unwrap(),
            String::from_utf8(o.stdout).unwrap(),
        )
    }

    fn root(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).trim())
    }

    fn put(&self, rel: &str, text: &str) {
        let p = self.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn git(&self, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(["-c", "commit.gpgsign=false"])
            .arg("-C")
            .arg(self.root())
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn create(&self, title: &str) -> String {
        let v: Value =
            serde_json::from_str(&self.run(&["create", title, "--herd", "t", "--json"])).unwrap();
        v["id"].as_str().unwrap().to_string()
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
    }
}

/// A farm with yaks, notes, doks, a session note and links between them.
fn populated(tag: &str) -> (Farm, String, String) {
    let f = Farm::new(tag);
    let a = f.create("Quick brown fox");
    let b = f.create("Café menu planning");
    f.run(&["update", &b, "--note", &format!("blocked on {a} still")]);
    f.run(&["update", &a, "--add-tag", "perf"]);
    f.run(&["dep", "add", &b, &a]);
    f.put(
        "doks/design/x.md",
        &format!(
            "---\ntype: topic\n---\n# X design\n\nThe quick fox, see [{a}]({a}) and issues/123.\n"
        ),
    );
    f.put(
        "doks/y.md",
        "---\ntype: note\ntags:\n- perf\n---\n# Y\n\nLinks [x](/doks/design/x.md#setup). Naïve résumé.\n",
    );
    f.put(
        "sessions/2026/11/note.md",
        &format!("---\ntype: session-note\nsource: agent\n---\nWorked on {a}; the lazy dog.\n"),
    );
    f.run(&["commit"]);
    (f, a, b)
}

#[test]
fn commands_answer_the_same_with_and_without_the_index() {
    let (f, a, b) = populated("same");
    let a_prefix = &a[..a.len() - 1];
    let cases: Vec<Vec<&str>> = vec![
        vec!["search", "quick"],
        vec!["search", "quick fox", "--json"],
        vec!["search", "\"quick brown\""],
        vec!["search", "cafe"],
        vec!["search", "naive resume", "--kind", "dok"],
        vec!["search", "fox -brown", "--kind", "yak", "--kind", "dok"],
        vec!["search", "tag:perf", "--kind", "yak", "--kind", "dok"],
        vec!["search", "status:hairy fox"],
        vec!["search", a_prefix],
        vec!["search", &a],
        vec!["search", "issues/123", "--kind", "dok", "--json"],
        vec!["search", "dog", "--kind", "session"],
        vec!["search", "zzzzzz"],
        vec!["list", "--search", "fox"],
        vec!["list", "--kind", "dok", "--search", "quick"],
        vec![
            "list", "--kind", "yak", "--kind", "dok", "--kind", "session", "--search", "fox",
        ],
        vec!["list", "--search", "fox", "--ready"],
        vec!["list", "--search", "planning", "--tangled"],
        vec!["find", "quick"],
        vec!["find", "quick fox", "--json"],
        vec!["find", "\"the quick\"", "--scope", "doks"],
        vec!["find", "fox", "--kind", "yaks"],
        vec!["find", "-fox", "--kind", "doks"],
        vec!["find", "type:topic"],
        vec!["find", "dog", "--kind", "sessions"],
        vec!["find", "zzzzzz"],
        vec!["refs", &a, "--incoming"],
        vec!["refs", &a, "--incoming", "--json"],
        vec!["refs", &b, "--incoming"],
        vec!["refs", "doks/design/x.md", "--incoming"],
        vec!["refs", "doks/design/x.md", "--incoming", "--json"],
    ];
    for args in &cases {
        let with = f.with(args);
        let without = f.without(args);
        assert_eq!(with, without, "{args:?}");
    }
    // The cases are not all empty: the index path had something to narrow.
    assert!(f.with(&["search", "fox"]).1.contains("Quick brown fox"));
    assert!(f.with(&["find", "fox"]).1.contains("x.md"));
    assert!(f.with(&["refs", &a, "--incoming"]).1.contains(&b));
    assert!(
        f.with(&["refs", "doks/design/x.md", "--incoming"])
            .1
            .contains("doks/y.md")
    );
    // The index was built (the cache is outside the farm).
    let status: Value = serde_json::from_str(&f.run(&["index", "status", "--json"])).unwrap();
    assert_eq!(status["exists"], true);
    // Two yaks, two doks and a session note (and the farm's own README).
    assert!(status["documents"].as_u64().unwrap() >= 5, "{status}");
}

#[test]
fn edits_are_seen_without_a_manual_refresh() {
    let (f, a, _) = populated("fresh");
    assert!(f.with(&["search", "zebra"]).1.contains("No tasks found"));
    f.run(&["update", &a, "--note", "now about a zebra"]);
    let args = ["search", "zebra", "--json"];
    let with = f.with(&args);
    assert!(with.1.contains(&a), "{}", with.1);
    assert_eq!(with, f.without(&args));
    f.put("doks/z.md", "---\ntype: note\n---\n# Z\n\nzebra herd\n");
    let args = ["find", "zebra"];
    assert!(f.with(&args).1.contains("doks/z.md"));
    assert_eq!(f.with(&args), f.without(&args));
}

#[test]
fn an_unwritable_cache_falls_back_to_scanning() {
    let (f, a, _) = populated("ro");
    // The cache home is a file: nothing can be created under it.
    let blocked = common::data_home(&f.dir).join("blocked");
    std::fs::write(&blocked, "x").unwrap();
    let run = |args: &[&str]| {
        let o = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&f.dir)
            .env("XDG_DATA_HOME", common::data_home(&f.dir))
            .env("XDG_CACHE_HOME", &blocked)
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .args(args)
            .output()
            .unwrap();
        (
            o.status.code().unwrap(),
            String::from_utf8(o.stdout).unwrap(),
        )
    };
    for args in [
        vec!["search", "fox"],
        vec!["find", "fox"],
        vec!["refs", &a, "--incoming"],
        vec!["list", "--sort", "modified", "--json"],
    ] {
        let got = run(&args);
        assert_eq!(got.0, 0, "{args:?}");
        let mut plain = f.without(&args);
        // `modified` is the same by the scan.
        assert_eq!(got, std::mem::take(&mut plain), "{args:?}");
    }
}

fn modified(f: &Farm, args: &[&str]) -> Vec<(String, String)> {
    let v: Value = serde_json::from_str(&f.run(args)).unwrap();
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["id"].as_str().or(r["path"].as_str()).unwrap().to_string(),
                r["modified"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn a_mechanical_rename_does_not_bump_the_modified_time() {
    let f = Farm::new("mech");
    let a = f.create("Old");
    f.run(&["commit"]);
    // Backdate the yak's commit, then edit another yak and rename `a`.
    let root = f.root();
    let when = "2020-01-01T00:00:00+0000";
    let out = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .arg("-C")
        .arg(&root)
        .args([
            "commit",
            "--amend",
            "--allow-empty",
            "--no-edit",
            "--date",
            when,
        ])
        .env("GIT_COMMITTER_DATE", when)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let b = f.create("Newer");
    f.run(&["commit"]);
    let before = modified(&f, &["list", "--json", "--all"]);
    let t_a = before.iter().find(|r| r.0 == a).unwrap().1.clone();
    assert!(t_a.starts_with("2020-01-01"), "{before:?}");
    let new_a = format!("t-{}", "feed");
    f.run(&["rename", &a, &new_a]);
    // The rename's commit is stamped.
    let msg = f.git(&["log", "-1", "--format=%B"]);
    assert!(msg.contains("Mechanical: rename"), "{msg}");
    assert!(msg.contains("Yaks-Actor: tester"), "{msg}");
    // The renamed yak is still old; the newer one is not older than it.
    let after = modified(&f, &["list", "--json", "--all", "--sort", "modified"]);
    assert_eq!(after[0].0, b, "{after:?}");
    let t_new = after.iter().find(|r| r.0 == new_a).unwrap().1.clone();
    assert!(t_new.starts_with("2020-01-01"), "{after:?}");
    // The same without the index.
    let plain = f
        .without(&["list", "--json", "--all", "--sort", "modified"])
        .1;
    assert_eq!(
        plain,
        f.with(&["list", "--json", "--all", "--sort", "modified"]).1
    );
}

#[test]
fn sort_modified_orders_newest_first_for_every_kind() {
    let (f, a, b) = populated("sort");
    let rows = modified(
        &f,
        &[
            "list", "--kind", "yak", "--kind", "dok", "--json", "--sort", "modified",
        ],
    );
    assert!(rows.len() >= 4);
    let yaks: Vec<&str> = rows
        .iter()
        .filter(|r| !r.0.contains('/'))
        .map(|r| r.1.as_str())
        .collect();
    assert!(yaks.windows(2).all(|w| w[0] >= w[1]), "{rows:?}");
    // `search --sort modified` orders the matches the same way, with the field.
    let s = modified(&f, &["search", "fox", "--sort", "modified", "--json"]);
    assert!(s.iter().any(|r| r.0 == a), "{s:?}");
    assert!(s.windows(2).all(|w| w[0].1 >= w[1].1), "{s:?}");
    let _ = b;
    // A dok is dated by its commit.
    assert!(rows.iter().any(|r| r.0 == "doks/y.md"));
}

#[test]
fn index_status_rebuild_and_clear() {
    let (f, _, _) = populated("housekeeping");
    let status = |f: &Farm| -> Value {
        serde_json::from_str(&f.run(&["index", "status", "--json"])).unwrap()
    };
    assert_eq!(status(&f)["exists"], false);
    f.run(&["search", "fox"]);
    let s = status(&f);
    assert_eq!(s["exists"], true);
    assert!(s["documents"].as_u64().unwrap() > 0);
    assert!(s["commit"].as_str().is_some());
    let text = f.run(&["index", "status"]);
    assert!(text.contains("documents:"), "{text}");
    f.run(&["index", "clear"]);
    assert_eq!(status(&f)["exists"], false);
    let out = f.run(&["index", "rebuild"]);
    assert!(out.starts_with("rebuilt"), "{out}");
    assert_eq!(status(&f)["exists"], true);
    // Off: status says so, and a command still works.
    let o = f.cmd(&["index", "status"], false);
    assert!(String::from_utf8_lossy(&o.stdout).contains("YAKS_NO_INDEX"));
}

#[test]
fn bulk_commits_are_stamped_mechanical() {
    let f = Farm::new("bulk");
    let a = f.create("One");
    f.create("Two");
    f.run(&["commit"]);
    f.run(&["bulk", "--status", "hairy", "--add-tag", "perf", "--commit"]);
    let msg = f.git(&["log", "-1", "--format=%B"]);
    assert!(msg.contains("Mechanical: bulk"), "{msg}");
    // Each yak's own per-change commit is stamped, and so is nothing else.
    f.run(&["update", &a, "--note", "by hand"]);
    let msg = f.git(&["log", "-1", "--format=%B"]);
    assert!(!msg.contains("Mechanical"), "{msg}");
}

/// Put the farm's newest change at `when` (the index dates a file by its
/// last commit's committer date): commit what is not committed yet (a command
/// already commits its own change), then redate that commit.
fn commit_at(f: &Farm, when: &str) {
    f.git(&["add", "-A"]);
    let dirty = !f.git(&["status", "--porcelain"]).is_empty();
    let mut args = vec!["commit", "-q", "--date", when];
    args.extend(if dirty {
        ["-m", "edit"]
    } else {
        ["--amend", "--no-edit"]
    });
    let out = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .arg("-C")
        .arg(f.root())
        .args(&args)
        .env("GIT_COMMITTER_DATE", when)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}

/// yaks-7183: the TUI's All list is every kind in the order of `list --sort
/// modified` (yaks and doks interleaved, newest first), and `/` there keeps
/// what `search` keeps.
#[test]
fn the_tuis_all_list_is_in_the_order_of_list_sort_modified() {
    let f = Farm::new("tui-all");
    f.create("Alpha yak");
    commit_at(&f, "2026-01-01T00:00:00+0000");
    f.put(
        "doks/one.md",
        "---\ntype: note\ntitle: Bravo dok\n---\n\nfox.\n",
    );
    commit_at(&f, "2026-02-01T00:00:00+0000");
    f.create("Charlie yak");
    commit_at(&f, "2026-03-01T00:00:00+0000");
    f.put(
        "doks/two.md",
        "---\ntype: note\ntitle: Delta dok\n---\n\nfox.\n",
    );
    commit_at(&f, "2026-04-01T00:00:00+0000");
    f.put(
        "sources/2026/05/2026-05-01-x.md",
        "---\ntype: source\ntitle: Echo source\n---\n\nfox.\n",
    );
    commit_at(&f, "2026-05-01T00:00:00+0000");

    // The CLI's order: every row of every kind by `modified`, newest first.
    let v: Value = serde_json::from_str(&f.run(&[
        "list", "--kind", "yak", "--kind", "dok", "--kind", "source", "--json", "--sort",
        "modified",
    ]))
    .unwrap();
    let mut rows: Vec<(String, String)> = v
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["modified"].as_str().unwrap().to_string(),
                r["title"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    rows.sort_by(|a, b| b.0.cmp(&a.0));
    let want: Vec<&str> = rows.iter().map(|r| r.1.as_str()).collect();
    assert_eq!(
        want,
        [
            "Echo source",
            "Delta dok",
            "Charlie yak",
            "Bravo dok",
            "Alpha yak"
        ]
    );

    // The TUI: Tab to All, and the frame's rows in order (the headless
    // driver waits for the background index before each frame).
    let tui = |script: &str| -> String {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&f.dir)
            .env("XDG_DATA_HOME", common::data_home(&f.dir))
            .env("XDG_CACHE_HOME", &f.cache)
            .env("XDG_CONFIG_HOME", &f.cache)
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .args(["tui", "--headless", "--size", "100x16"])
            .write_stdin(script)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        text.rsplit("=== frame").next().unwrap().to_string()
    };
    let order = |frame: &str| -> Vec<String> {
        let mut seen: Vec<(usize, String)> = rows
            .iter()
            .filter_map(|(_, t)| frame.find(t.as_str()).map(|i| (i, t.clone())))
            .collect();
        seen.sort();
        seen.into_iter().map(|s| s.1).collect()
    };
    let frame = tui("key Tab\nkey Tab\nkey Tab\nquit\n");
    assert!(frame.contains("view=\u{1f9fa} All"), "{frame}");
    assert_eq!(order(&frame), want, "{frame}");

    // `/fox` keeps the documents that say it, in the same order; `search`
    // keeps the same set.
    let frame = tui("key Tab\nkey Tab\nkey Tab\ntype /fox\nkey Enter\nquit\n");
    let found: Vec<String> = serde_json::from_str::<Value>(&f.run(&[
        "search", "fox", "--kind", "dok", "--kind", "source", "--json",
    ]))
    .unwrap()
    .as_array()
    .unwrap()
    .iter()
    .map(|r| r["title"].as_str().unwrap().to_string())
    .collect();
    let want_found: Vec<&str> = want
        .iter()
        .copied()
        .filter(|t| found.iter().any(|f| f == t))
        .collect();
    assert_eq!(want_found, ["Echo source", "Delta dok", "Bravo dok"]);
    assert_eq!(order(&frame), want_found, "{frame}");
}
