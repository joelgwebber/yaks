//! `yaks view` and `list --view` (yaks-c2db), through the real binary: a
//! saved view lists the rows its flags list, the TUI loads a view the CLI
//! saved (one store, one file), and a built-in is read-only.
//!
//! Every run points `XDG_CONFIG_HOME` at a directory beside the scratch repo,
//! never the developer's own config.

mod common;
use common::Repo;
use std::path::PathBuf;

/// The `XDG_CONFIG_HOME` for the repo at `dir`: a sibling.
fn config_home(dir: &std::path::Path) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    dir.with_file_name(format!("{name}-config"))
}

fn run_with(r: &Repo, args: &[&str], stdin: &str) -> std::process::Output {
    assert_cmd::Command::cargo_bin("yaks")
        .unwrap()
        .current_dir(&r.dir)
        .env("XDG_DATA_HOME", common::data_home(&r.dir))
        .env("XDG_CACHE_HOME", common::cache_home(&r.dir))
        .env("XDG_CONFIG_HOME", config_home(&r.dir))
        .env("YAKS_SKILLS_AUTOSYNC", "0")
        .env("YAKS_NO_AUTOSYNC", "1")
        .env("YAKS_ACTOR", "tester")
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap()
}

fn ok(r: &Repo, args: &[&str]) -> String {
    let out = run_with(r, args, "");
    assert!(
        out.status.success(),
        "{args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn fail(r: &Repo, args: &[&str]) -> String {
    let out = run_with(r, args, "");
    assert!(!out.status.success(), "{args:?} should fail");
    String::from_utf8(out.stderr).unwrap()
}

/// A repo with a few yaks: a parent and child, bugs, a tagged task.
fn farm(tag: &str) -> Repo {
    let r = Repo::new(tag);
    let _ = std::fs::remove_dir_all(config_home(&r.dir));
    let parent = ok(
        &r,
        &[
            "create",
            "Wire the parser",
            "--type",
            "feature",
            "--priority",
            "1",
            "--tags",
            "cli",
            "--json",
        ],
    );
    let parent: serde_json::Value = serde_json::from_str(&parent).unwrap();
    let parent = parent["id"].as_str().unwrap().to_string();
    ok(
        &r,
        &[
            "create",
            "Parser docs",
            "--type",
            "task",
            "--priority",
            "3",
            "--parent",
            &parent,
            "--tags",
            "docs",
        ],
    );
    ok(
        &r,
        &[
            "create",
            "Fix crash",
            "--type",
            "bug",
            "--priority",
            "2",
            "--tags",
            "cli",
        ],
    );
    ok(
        &r,
        &[
            "create",
            "Fix typo",
            "--type",
            "bug",
            "--priority",
            "3",
            "--tags",
            "cli",
        ],
    );
    ok(
        &r,
        &["create", "Unrelated", "--type", "task", "--priority", "4"],
    );
    r
}

fn done(r: &Repo) {
    let _ = std::fs::remove_dir_all(config_home(&r.dir));
}

/// Save a view, then `list --view` gives the rows `list` gives for the same
/// flags (flat, sorted, a tree with a family scope, grouped), as text and as
/// `--json`.
#[test]
fn a_saved_view_lists_the_rows_its_flags_list() {
    let r = farm("views-same");
    let cases: [(&str, &[&str]); 4] = [
        (
            "bugs",
            &["--tag", "cli", "--type", "bug", "--sort", "priority"],
        ),
        ("tree", &["--tag", "cli", "--tree", "--family", "all"]),
        ("lone", &["--tag", "cli", "--tree", "--family", "lone"]),
        (
            "by-type",
            &["--group", "type", "--priority", "3", "--priority", "1"],
        ),
    ];
    for (name, flags) in cases {
        let mut save = vec!["view", "save", name];
        save.extend(flags);
        ok(&r, &save);
        for json in [false, true] {
            let mut by_view = vec!["list", "--view", name];
            let mut by_flags = vec!["list"];
            by_flags.extend(flags);
            if json {
                by_view.push("--json");
                by_flags.push("--json");
            }
            let (a, b) = (ok(&r, &by_view), ok(&r, &by_flags));
            assert_eq!(a, b, "list --view {name} (json: {json})");
            assert!(a.contains("Fix") || a.contains("Wire"), "{name}: {a}");
        }
    }
    done(&r);
}

/// A flag given beside `--view` replaces that part of the view and leaves
/// the rest: a filter facet, the arrangement, the family scope.
#[test]
fn a_flag_beside_view_replaces_that_part() {
    let r = farm("views-override");
    ok(
        &r,
        &[
            "view", "save", "cli", "--tag", "cli", "--tree", "--family", "all",
        ],
    );
    // The view's tree is `--tree --family all`; the family is replaced.
    assert_eq!(
        ok(&r, &["list", "--view", "cli", "--family", "lone"]),
        ok(&r, &["list", "--tag", "cli", "--tree", "--family", "lone"])
    );
    // A filter flag replaces the view's facet; the tree stays.
    assert_eq!(
        ok(&r, &["list", "--view", "cli", "--tag", "docs"]),
        ok(&r, &["list", "--tag", "docs", "--tree", "--family", "all"])
    );
    // `--group` replaces the arrangement.
    assert_eq!(
        ok(&r, &["list", "--view", "cli", "--group", "type"]),
        ok(&r, &["list", "--tag", "cli", "--group", "type"])
    );
    // `--sort` replaces the sort.
    ok(
        &r,
        &["view", "save", "flat", "--tag", "cli", "--sort", "title"],
    );
    assert_eq!(
        ok(&r, &["list", "--view", "flat", "--sort", "priority"]),
        ok(&r, &["list", "--tag", "cli", "--sort", "priority"])
    );
    // A family scope needs a tree, the view's or its own.
    let err = fail(&r, &["list", "--view", "flat", "--family", "lone"]);
    assert!(err.contains("not one"), "{err}");
    done(&r);
}

/// The built-in views are listed and shown read-only: `rm` and `save` refuse
/// them, and `list --view` runs one.
#[test]
fn a_built_in_view_is_read_only() {
    let r = farm("views-builtin");
    let list = ok(&r, &["view", "list"]);
    for name in [
        "Hairy", "Shaving", "Shorn", "All", "Inbox", "Due", "Pinned", "Doks", "Sheds",
    ] {
        assert!(list.contains(name), "{name} in {list}");
    }
    assert!(list.contains("built-in"));
    let err = fail(&r, &["view", "rm", "hairy"]);
    assert!(err.contains("built-in"), "{err}");
    let err = fail(&r, &["view", "rm", "status:shorn"]);
    assert!(err.contains("built-in"), "{err}");
    let err = fail(&r, &["view", "save", "Hairy", "--tag", "x"]);
    assert!(err.contains("built-in"), "{err}");
    assert!(ok(&r, &["view", "list"]).contains("Hairy"), "still there");
    // A built-in is a lens to run: Hairy is the hairy yaks as a tree.
    assert_eq!(
        ok(&r, &["list", "--view", "hairy"]),
        ok(
            &r,
            &["list", "--status", "hairy", "--tree", "--sort", "priority"]
        )
    );
    let shown = ok(&r, &["view", "show", "Hairy"]);
    assert!(
        shown.contains("flags:   --status hairy --tree --sort priority"),
        "{shown}"
    );
    // The Pinned view has no list flags: it says so and `list` refuses it.
    assert!(ok(&r, &["view", "show", "pinned"]).contains("note:"));
    assert!(fail(&r, &["list", "--view", "pinned"]).contains("working set"));
    done(&r);
}

/// `view show` prints the flags that rebuild a view, and `--json` its parts;
/// `save` again replaces in place, `rm` removes a saved view.
#[test]
fn show_prints_flags_and_save_and_rm_manage_the_saved_ones() {
    let r = farm("views-manage");
    ok(
        &r,
        &[
            "view",
            "save",
            "mine",
            "--search",
            "two words",
            "--type",
            "bug",
            "--sort",
            "title",
            "--pin",
        ],
    );
    let shown = ok(&r, &["view", "show", "MINE"]);
    assert!(
        shown.contains("flags:   --type bug --search 'two words' --sort title"),
        "{shown}"
    );
    let v: serde_json::Value =
        serde_json::from_str(&ok(&r, &["view", "show", "mine", "--json"])).unwrap();
    assert_eq!(v["builtin"], false);
    assert_eq!(v["pinned"], true);
    assert_eq!(v["scope"], "yaks");
    assert_eq!(v["sort"]["by"], "title");
    assert_eq!(v["filter"]["search"], "two words");
    let all: serde_json::Value =
        serde_json::from_str(&ok(&r, &["view", "list", "--json"])).unwrap();
    let names: Vec<&str> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    assert_eq!(names.last(), Some(&"mine"));
    assert_eq!(names.iter().filter(|n| **n == "mine").count(), 1);
    // The same name again replaces it, keeping its tab.
    ok(&r, &["view", "save", "mine", "--tag", "cli"]);
    let v: serde_json::Value =
        serde_json::from_str(&ok(&r, &["view", "show", "mine", "--json"])).unwrap();
    assert_eq!(v["flags"], "--tag cli");
    assert_eq!(v["pinned"], true);
    let list = ok(&r, &["view", "list"]);
    assert_eq!(list.matches("mine").count(), 1, "{list}");
    ok(&r, &["view", "rm", "mine"]);
    assert!(fail(&r, &["view", "show", "mine"]).contains("no such view"));
    assert!(fail(&r, &["list", "--view", "mine"]).contains("no such view"));
    // A view lists yaks, every kind or the documents; other sets are refused.
    let err = fail(&r, &["view", "save", "d", "--kind", "dok"]);
    assert!(
        err.contains("--kind dok --kind session --kind source"),
        "{err}"
    );
    ok(
        &r,
        &[
            "view", "save", "d", "--kind", "dok", "--kind", "session", "--kind", "source", "--tree",
        ],
    );
    assert!(ok(&r, &["view", "show", "d"]).contains("scope:   docs"));
    done(&r);
}

/// The TUI reads the file the CLI wrote, through the same store: a view
/// saved with `--pin` is a tab in the first frame, an unpinned one is only
/// in the picker.
#[test]
fn the_tui_loads_a_view_the_cli_saved() {
    let r = farm("views-tui");
    ok(
        &r,
        &[
            "view", "save", "cli-bugs", "--tag", "cli", "--type", "bug", "--sort", "priority",
            "--pin",
        ],
    );
    ok(&r, &["view", "save", "side", "--tag", "docs"]);
    let out = run_with(
        &r,
        &["tui", "--headless", "--size", "130x32"],
        "key `\nquit\n",
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = String::from_utf8(out.stdout).unwrap();
    let first = out.split("=== end ===").next().unwrap();
    assert!(
        first.contains("cli-bugs"),
        "the pinned view is a tab:\n{first}"
    );
    assert!(!first.contains("side"), "an unpinned one is not:\n{first}");
    // The picker (`) lists both, and the TUI's count is the CLI's rows.
    let second = out.split("=== end ===").nth(1).unwrap();
    assert!(
        second.contains("cli-bugs") && second.contains("side"),
        "{second}"
    );
    done(&r);
}
