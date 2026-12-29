//! Golden snapshot tests for read commands over a fixed fixture farm
//! (tests/fixtures/farm). Snapshots are yaks's own goldens (semantic).
//! Regenerate with: INSTA_UPDATE=always cargo test.
//! These double as assert_cmd smoke tests (yaksrs-c725).

mod common;
use assert_cmd::Command;
use std::path::PathBuf;

fn run(args: &[&str]) -> String {
    let farm = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/farm");
    // The fixture is a plain farm directory, not a farm branch: reach it the
    // way any non-branch farm is reached, through YAKS_DIR.
    let out = Command::cargo_bin("yaks")
        .unwrap()
        .current_dir(&farm)
        .env("YAKS_DIR", farm.join(".yaks"))
        // The derived index is a per-user cache: a test run never writes the
        // developer's.
        .env(
            "XDG_CACHE_HOME",
            std::env::temp_dir().join("yaksrs-cli-cache"),
        )
        // Ordinary commands top up the user's skills on startup. A test run
        // must never touch the developer's real ~/.agents/skills (it did:
        // `cargo test` was silently re-stamping them, and through a symlink,
        // the repo's own skills/ source).
        .env("YAKS_SKILLS_AUTOSYNC", "0")
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "command {args:?} failed: {:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

macro_rules! snap {
    ($name:literal, $args:expr) => {
        insta::assert_snapshot!($name, run($args))
    };
}

/// Drive the headless TUI over the fixture farm with isolated XDG dirs (so
/// persisted views/cache can't make the output machine-dependent).
///
/// The farm is run from a COPY outside any git repository: the TUI scans the
/// sheds of the checkout it runs in (yaks-9631 shows the yaks only another
/// shed has), and a scan from inside this repo would put whatever sheds the
/// machine has into the golden frames.
fn run_headless(args: &[&str], stdin: &str) -> String {
    let out = run_headless_raw(args, stdin);
    assert!(
        out.status.success(),
        "headless {args:?} failed: {:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// [`run_headless`], with the exit status and stderr left to the caller.
fn run_headless_raw(args: &[&str], stdin: &str) -> std::process::Output {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/farm");
    // One directory per call: the tests of this file run in parallel.
    static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let xdg = std::env::temp_dir().join(format!("yaksrs-headless-{}-{n}", std::process::id()));
    let farm = xdg.join("farm");
    copy_dir(&src, &farm);
    let out = Command::cargo_bin("yaks")
        .unwrap()
        .current_dir(&farm)
        .env("YAKS_DIR", farm.join(".yaks"))
        .env("XDG_CONFIG_HOME", &xdg)
        .env("XDG_CACHE_HOME", &xdg)
        .env("YAKS_SKILLS_AUTOSYNC", "0")
        .args(args)
        .write_stdin(stdin)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&xdg);
    out
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

#[test]
fn headless_session() {
    // Initial frame + one cursor move; deterministic under isolated XDG.
    let out = run_headless(&["tui", "--headless", "--size", "72x12"], "key j\nquit\n");
    insta::assert_snapshot!("headless_session", out);
}

/// `yaks tui --open <link>` (yaks-c701), from the real binary: the pane fills the screen with no
/// tab row, `--yak` is the same flag, and `e` brings the tabs back.
#[test]
fn tui_open_starts_on_one_yak_and_e_expands() {
    for flag in ["--open", "--yak"] {
        let out = run_headless(
            &["tui", "--headless", flag, "fix-0001", "--size", "72x12"],
            "snapshot\nkey e\nquit\n",
        );
        let frames: Vec<&str> = out.split("=== end ===").collect();
        let first: Vec<&str> = frames[0].lines().collect();
        assert!(first[0].contains("focus=detail"), "{flag}: {}", first[0]);
        assert!(
            first[1].contains("fix-0001"),
            "{flag}: the pane's header is the first row:\n{}",
            frames[0]
        );
        assert!(
            first.last().unwrap().starts_with("Esc:quit  e:expand"),
            "{flag}: the way out is the hint:\n{}",
            frames[0]
        );
        // Frame 1 is the `snapshot`, frame 2 is after `e`: the tab strip is back.
        let expanded = frames.iter().rev().nth(1).unwrap();
        assert!(
            expanded.contains("Hairy"),
            "{flag}: tabs after e:\n{expanded}"
        );
    }
}

/// `yaks tui --view <name>`: the first frame is on that view, by name or key in any case; an
/// unknown name is an error that lists the views, before anything is drawn.
#[test]
fn tui_view_starts_on_the_named_view() {
    for name in ["shorn", "Shorn", "status:shorn"] {
        let out = run_headless(
            &["tui", "--headless", "--view", name, "--size", "72x8"],
            "quit\n",
        );
        let header = out.lines().next().unwrap();
        assert!(header.contains("view=\u{1f411} Shorn"), "{name}: {header}");
    }
    let out = run_headless(&["tui", "--headless", "--size", "72x8"], "quit\n");
    assert!(
        !out.lines().next().unwrap().contains("view=\u{1f411} Shorn"),
        "Shorn is not the first tab"
    );
    let bad = run_headless_raw(&["tui", "--headless", "--view", "nope"], "quit\n");
    assert_eq!(bad.status.code(), Some(1));
    let err = String::from_utf8_lossy(&bad.stderr);
    assert!(
        err.starts_with("error: no view `nope` (views: ")
            && err.contains("inbox")
            && err.contains("shorn"),
        "{err}"
    );
    assert!(bad.stdout.is_empty(), "nothing drawn");
}

/// A yak that is not there, a URL and a path that is not there are refused in words before
/// anything is drawn: exit 1, a line on stderr, nothing on stdout.
#[test]
fn tui_open_refuses_what_it_cannot_open_before_the_terminal() {
    for (arg, said) in [
        ("fix-9999", "no such yak"),
        ("/doks/nope.md", "no such file"),
        ("https://example.com/x", "a URL"),
    ] {
        let out = run_headless_raw(&["tui", "--headless", "--open", arg], "quit\n");
        assert_eq!(out.status.code(), Some(1), "{arg}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.starts_with("error: ") && err.contains(said),
            "{arg}: {err}"
        );
        assert!(out.stdout.is_empty(), "{arg}: nothing was drawn");
    }
}

#[test]
fn headless_state_header_tracks_focus() {
    let out = run_headless(
        &["tui", "--headless", "--size", "72x12"],
        "key Enter\nquit\n",
    );
    // Entering the detail pane flips the state header's focus field.
    assert!(out.contains("focus=list"));
    assert!(out.contains("focus=detail"));
}

/// `yaks tui --embed`: the stream another program paints, from the real binary: a `hello`, a
/// styled `frame` after each action, an `exit` at the end, and no text framing.
#[test]
fn embed_stream_from_the_binary() {
    let out = run_headless(
        &["tui", "--embed", "--size", "72x12"],
        "key j\nkey Enter\nfrobnicate\nquit\n",
    );
    assert!(
        !out.contains("=== frame"),
        "text framing in the stream:\n{out}"
    );
    let v: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("not JSON ({e}): {l:?}")))
        .collect();
    let kinds: Vec<&str> = v.iter().map(|x| x["type"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        ["hello", "frame", "frame", "frame", "error", "event"]
    );
    assert_eq!(v[0]["protocol"], "toque.embed.v1");
    assert_eq!(v[1]["width"], 72);
    assert_eq!(v[1]["lines"].as_array().unwrap().len(), 12);
    assert!(v[1]["state"].as_str().unwrap().contains("focus=list"));
    assert!(
        v[3]["state"].as_str().unwrap().contains("focus=detail"),
        "Enter opens the detail"
    );
    assert!(
        v[1]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l.as_str().unwrap().contains("\u{1b}[")),
        "no styling in the first frame"
    );
    assert_eq!(v[4]["type"], "error");
    assert_eq!(v[5]["name"], "exit");
}

/// yaks-2e3d: a headless script's mouse actions reach the TUI's own mouse
/// handler. Row 0 is the tabs and row 1 a gap, so the list starts at row 2:
/// a click on its second row moves the cursor there, as `key j` does.
#[test]
fn headless_click_moves_the_cursor() {
    let out = run_headless(
        &["tui", "--headless", "--size", "72x12"],
        "click 10 3\nquit\n",
    );
    assert!(out.contains("cursor=0"), "{out}");
    assert!(
        out.contains("cursor=1"),
        "no cursor move after the click:\n{out}"
    );
}

#[test]
fn list() {
    snap!("list", &["list"]);
}
/// yaks-9c3e: `--tree` nests a yak under its parent (fix-0004 under
/// fix-0003, which is shorn: `remaining` keeps it as context, `lone` too,
/// as the ancestor rooting a match).
#[test]
fn list_tree_family() {
    snap!(
        "list_tree_remaining",
        &["list", "--tree", "--family", "remaining", "--all"]
    );
    snap!(
        "list_tree_lone_hairy",
        &["list", "--tree", "--family", "lone", "--status", "hairy"]
    );
    let json = run_untimed(&["list", "--tree", "--json", "--status", "hairy"]);
    assert!(
        json.contains("\"depth\": 1") && json.contains("\"parent\": \"fix-0003\""),
        "{json}"
    );
}
/// `--group <field>` is multi-valued: fix-0002 has two tags and is under
/// both; a yak with none is under `(none)`.
#[test]
fn list_group_tags() {
    snap!("list_group_tags", &["list", "--group", "tags", "--all"]);
    insta::assert_snapshot!(
        "list_group_tags_json",
        run_untimed(&["list", "--group", "tag", "--json", "--status", "shaving"])
    );
}
#[test]
fn list_all() {
    snap!("list_all", &["list", "--all"]);
}
#[test]
fn refs() {
    // fix-0004 points at a resolved parent (fix-0003) and dependency (fix-0002).
    snap!("refs", &["refs", "fix-0004"]);
}
#[test]
fn refs_incoming() {
    // fix-0003 is fix-0004's parent and fix-0005's dependency.
    snap!("refs_incoming", &["refs", "fix-0003", "--incoming"]);
}
#[test]
fn refs_incoming_json() {
    snap!(
        "refs_incoming_json",
        &["refs", "fix-0003", "--incoming", "--json"]
    );
}
#[test]
fn refs_incoming_none() {
    snap!("refs_incoming_none", &["refs", "fix-0006", "--incoming"]);
}
/// `args` run with every `modified` value (and a yak's `updated`, which holds
/// the same time since schema 11) replaced by `[time]`: it is a commit time of
/// the checkout this runs in, so its presence is pinned, its value is not.
fn run_untimed(args: &[&str]) -> String {
    let out: String = run(args)
        .lines()
        .map(|l| {
            let t = l.trim_start();
            let key = ["modified", "updated"]
                .into_iter()
                .find(|k| t.starts_with(&format!("\"{k}\": ")));
            match key {
                Some(k) => {
                    let comma = if t.ends_with(',') { "," } else { "" };
                    format!("{}\"{k}\": \"[time]\"{comma}\n", &l[..l.len() - t.len()])
                }
                None => format!("{l}\n"),
            }
        })
        .collect();
    out.trim_end_matches('\n').to_string()
}

#[test]
fn list_json() {
    insta::assert_snapshot!("list_json", run_untimed(&["list", "--json"]));
}
#[test]
fn list_filtered() {
    snap!(
        "list_filtered",
        &[
            "list",
            "--type",
            "feature",
            "--priority",
            "1",
            "--priority",
            "2"
        ]
    );
}
#[test]
fn next() {
    snap!("next", &["next"]);
}
#[test]
fn next_json() {
    insta::assert_snapshot!("next_json", run_untimed(&["next", "--json"]));
}
#[test]
fn tangled() {
    snap!("tangled", &["tangled"]);
}
#[test]
fn tangled_json() {
    insta::assert_snapshot!("tangled_json", run_untimed(&["tangled", "--json"]));
}
#[test]
fn search() {
    snap!("search", &["search", "child"]);
}
#[test]
fn stats() {
    snap!("stats", &["stats"]);
}
#[test]
fn stats_json() {
    snap!("stats_json", &["stats", "--json"]);
}
#[test]
fn show() {
    snap!("show", &["show", "fix-0003"]);
}
#[test]
fn show_json() {
    insta::assert_snapshot!("show_json", run_untimed(&["show", "fix-0003", "--json"]));
}
#[test]
fn parent_of() {
    snap!("parent_of", &["list", "--parent-of", "fix-0003"]);
}
#[test]
fn rollup() {
    snap!("rollup", &["rollup"]);
}
#[test]
fn rollup_json() {
    snap!("rollup_json", &["rollup", "--json"]);
}
#[test]
fn rollup_keys() {
    snap!("rollup_keys", &["rollup", "--keys"]);
}

/// `list --needs` selects only yaks blocked on a human. Uses a throwaway farm
/// built via the CLI so it never depends on the shared fixture (yaks-f81a).
#[test]
fn list_needs_filters_to_blocked() {
    let dir = std::env::temp_dir().join(format!("yaks-needs-{}", std::process::id()));
    common::cleanup(&dir);
    common::git_init(&dir);

    let cli = |args: &[&str]| -> String {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&dir)
            .env("XDG_DATA_HOME", common::data_home(&dir))
            .env("XDG_CACHE_HOME", common::cache_home(&dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "command {args:?} failed: {:?}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    // `Created <id>: <title>` -> id.
    let created_id = |out: &str| -> String {
        out.lines()
            .find_map(|l| l.strip_prefix("Created "))
            .and_then(|rest| rest.split(':').next())
            .unwrap()
            .trim()
            .to_string()
    };

    cli(&["init", "--no-skills"]);
    let blocked = created_id(&cli(&["create", "--title", "needs a decision"]));
    let free = created_id(&cli(&["create", "--title", "just work"]));

    // Block one yak on a human.
    cli(&["ask", &blocked, "--note", "which way?"]);

    // Baseline: plain list shows both.
    let all = cli(&["list"]);
    assert!(all.contains(&blocked) && all.contains(&free), "list: {all}");

    // --needs keeps only the blocked one.
    let needs = cli(&["list", "--needs"]);
    assert!(
        needs.contains(&blocked),
        "list --needs missing blocked: {needs}"
    );
    assert!(
        !needs.contains(&free),
        "list --needs leaked unblocked yak: {needs}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// Positional-title create works (not only `--title`), and `create --json`
/// emits a parseable id + on-disk path. Throwaway farm built via the CLI so it
/// never touches the shared fixture (yaks-2120).
#[test]
fn create_positional_title_and_json() {
    let dir = std::env::temp_dir().join(format!("yaks-create-{}", std::process::id()));
    common::cleanup(&dir);
    common::git_init(&dir);

    let cli = |args: &[&str]| -> String {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&dir)
            .env("XDG_DATA_HOME", common::data_home(&dir))
            .env("XDG_CACHE_HOME", common::cache_home(&dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "command {args:?} failed: {:?}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };

    cli(&["init", "--no-skills"]);

    // Bare positional title works (the stumble yaks-2120 fixes).
    let out = cli(&["create", "positional wins"]);
    let line = out.lines().find(|l| l.starts_with("Created ")).unwrap();
    assert!(line.ends_with(": positional wins"), "unexpected: {out}");
    let pos_id = line
        .strip_prefix("Created ")
        .unwrap()
        .split(':')
        .next()
        .unwrap()
        .trim();
    assert!(!pos_id.is_empty(), "empty id from positional create: {out}");

    // `create --json` emits the yak's object: `path` is farm-relative, `file`
    // the file on this machine.
    let json_out = cli(&["create", "from json", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&json_out).expect("parseable JSON");
    let id = v["id"].as_str().expect("id string");
    assert!(!id.is_empty(), "empty id in JSON: {json_out}");
    assert_eq!(v["title"], "from json");
    let path = v["path"].as_str().expect("path string");
    let file = v["file"].as_str().expect("file string");
    // `<herd>/yaks/<s1>/<id>.md` at the farm-branch root (schema 11: the
    // shard is the id's first two hex digits; the default herd here is `yak`).
    let (herd, tail) = id.split_once('-').unwrap();
    let want = format!("{herd}/yaks/{}/{id}.md", &tail[..2]);
    assert_eq!(path, want);
    assert!(
        file.ends_with(&format!("/{want}")) && !file.contains(".yaks/"),
        "file {file} should end with /{want}, with no .yaks/"
    );
    assert!(
        std::path::Path::new(file).is_file(),
        "JSON file is not a file: {file}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// `scan-ids` is the private-farm leak check: text carrying a real farm id is
/// flagged and the command exits NON-ZERO (so a pre-commit hook fails), while
/// text with only id-shaped-but-fake tokens is clean and exits zero. Runs
/// against the shared fixture farm, whose ids are `fix-000N` (yaks-d4d3).
#[test]
fn scan_ids_flags_real_ids_and_is_clean_otherwise() {
    let farm = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/farm");
    let scan = |stdin: &str| -> (bool, String) {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&farm)
            .env("YAKS_DIR", farm.join(".yaks"))
            .env("XDG_CACHE_HOME", common::shared_cache_home())
            .arg("scan-ids")
            .write_stdin(stdin)
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };

    // A real farm id (fix-0004) leaks: flagged with line:col, exits non-zero.
    let (ok, stdout) = scan("intro line\nleaked ref fix-0004 in prose\n");
    assert!(
        !ok,
        "a real id must make scan-ids exit non-zero: {stdout:?}"
    );
    assert!(
        stdout.contains("fix-0004"),
        "real id not reported: {stdout:?}"
    );
    assert!(
        stdout.contains("2:"),
        "missing line:col for the hit: {stdout:?}"
    );

    // Only id-shaped but non-existent tokens: clean, exits zero, no output.
    let (ok, stdout) = scan("fix-9999 is not real\nplainword and http://x/y\n");
    assert!(ok, "fake/non-id tokens must exit zero: {stdout:?}");
    assert!(
        stdout.trim().is_empty(),
        "clean text should print nothing: {stdout:?}"
    );

    // --json emits a parseable array carrying the found id.
    let out = Command::cargo_bin("yaks")
        .unwrap()
        .current_dir(&farm)
        .env("YAKS_DIR", farm.join(".yaks"))
        .env("XDG_CACHE_HOME", common::shared_cache_home())
        .args(["scan-ids", "--json"])
        .write_stdin("see fix-0002 here\n")
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "json mode still exits non-zero on a hit"
    );
    let v: serde_json::Value =
        serde_json::from_str(&String::from_utf8(out.stdout).unwrap()).expect("parseable JSON");
    assert_eq!(v[0]["id"], "fix-0002");
}

/// Return true when the `tags:` line of `yaks show` output contains `label`
/// as a whole word.
fn show_tags_line_has(show_out: &str, label: &str) -> bool {
    show_out
        .lines()
        .find(|l| l.starts_with("tags:"))
        .map(|l| l.split_whitespace().any(|w| w == label))
        .unwrap_or(false)
}

/// Bulk `update` applies the same edit to every id in an explicit id-list, and a
/// missing id in the batch is reported + exits non-zero while the good ids still
/// apply. Explicit id-list only; filter-driven selection is deferred (yaks-7cc8).
/// Throwaway farm built via the CLI so it never touches the shared fixture.
#[test]
fn update_bulk_and_partial_failure() {
    let dir = std::env::temp_dir().join(format!("yaks-bulkupdate-{}", std::process::id()));
    common::cleanup(&dir);
    common::git_init(&dir);

    // Raw runner: (success, stdout, stderr) so we can assert on the failure case.
    let raw = |args: &[&str]| -> (bool, String, String) {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&dir)
            .env("XDG_DATA_HOME", common::data_home(&dir))
            .env("XDG_CACHE_HOME", common::cache_home(&dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let cli = |args: &[&str]| -> String {
        let (ok, stdout, stderr) = raw(args);
        assert!(ok, "command {args:?} failed: {stderr:?}");
        stdout
    };
    let created_id = |out: &str| -> String {
        out.lines()
            .find_map(|l| l.strip_prefix("Created "))
            .and_then(|rest| rest.split(':').next())
            .unwrap()
            .trim()
            .to_string()
    };

    cli(&["init", "--no-skills"]);
    let a = created_id(&cli(&["create", "--title", "alpha"]));
    let b = created_id(&cli(&["create", "--title", "beta"]));

    // Bulk update: one edit, both ids get labeled.
    let out = cli(&["update", &a, &b, "--add-label", "x"]);
    assert!(
        out.contains(&format!("Updated {a}")),
        "a not updated: {out}"
    );
    assert!(
        out.contains(&format!("Updated {b}")),
        "b not updated: {out}"
    );
    assert!(
        show_tags_line_has(&cli(&["show", &a]), "x"),
        "a missing label x"
    );
    assert!(
        show_tags_line_has(&cli(&["show", &b]), "x"),
        "b missing label x"
    );

    // Partial failure: a good id followed by a missing id. The good id still
    // applies, the missing id is reported on stderr, and the batch exits
    // non-zero.
    let (ok, stdout, stderr) = raw(&["update", &a, "yaks-nope", "--add-label", "y"]);
    assert!(
        !ok,
        "batch with a missing id should exit non-zero: {stdout}"
    );
    assert!(
        stdout.contains(&format!("Updated {a}")),
        "good id skipped on partial failure: {stdout}"
    );
    assert!(
        stderr.contains("yaks-nope"),
        "missing id not reported: {stderr}"
    );
    assert!(
        show_tags_line_has(&cli(&["show", &a]), "y"),
        "good id not updated after partial failure"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// `yaks bulk` is filter-driven and DESTRUCTIVE-CAPABLE, so the safety model
/// (yaks-7cc8) is exercised end to end: dry-run by default changes nothing,
/// --commit applies, and both an unfiltered run and a mutation-less run refuse.
/// Throwaway farm built via the CLI so it never touches the shared fixture.
#[test]
fn bulk_dry_run_commit_and_refusals() {
    let dir = std::env::temp_dir().join(format!("yaks-bulk-{}", std::process::id()));
    common::cleanup(&dir);
    common::git_init(&dir);

    let raw = |args: &[&str]| -> (bool, String, String) {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&dir)
            .env("XDG_DATA_HOME", common::data_home(&dir))
            .env("XDG_CACHE_HOME", common::cache_home(&dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let cli = |args: &[&str]| -> String {
        let (ok, stdout, stderr) = raw(args);
        assert!(ok, "command {args:?} failed: {stderr:?}");
        stdout
    };
    let created_id = |out: &str| -> String {
        out.lines()
            .find_map(|l| l.strip_prefix("Created "))
            .and_then(|rest| rest.split(':').next())
            .unwrap()
            .trim()
            .to_string()
    };
    let show_field = |show_out: &str, field: &str| -> String {
        show_out
            .lines()
            .find(|l| l.starts_with(field))
            .map(|l| l.splitn(2, ':').nth(1).unwrap().trim().to_string())
            .unwrap_or_default()
    };

    cli(&["init", "--no-skills"]);
    // Two yaks carry label `pick`; one does not (the control that must never move).
    let a = created_id(&cli(&["create", "--title", "alpha", "--tags", "pick"]));
    let b = created_id(&cli(&["create", "--title", "beta", "--tags", "pick"]));
    let c = created_id(&cli(&["create", "--title", "gamma", "--tags", "other"]));

    // (a) Filtered DRY RUN: lists the matched set and the mutation, changes
    // nothing. Default (no --commit) must never write.
    let (ok, stdout, _) = raw(&["bulk", "--tag", "pick", "--add-tag", "sprint"]);
    assert!(ok, "dry run should exit 0: {stdout}");
    assert!(
        stdout.contains("would update 2 yaks:"),
        "dry run should preview 2 matches: {stdout}"
    );
    assert!(
        stdout.contains(&a) && stdout.contains(&b),
        "dry run missing ids: {stdout}"
    );
    assert!(
        stdout.contains("sprint"),
        "dry run should describe the mutation: {stdout}"
    );
    // Verify a matched yak is genuinely unchanged after the dry run.
    assert!(
        !show_tags_line_has(&cli(&["show", &a]), "sprint"),
        "dry run must not apply the label"
    );

    // (b) --commit actually applies to the matched set, and only that set.
    let out = cli(&[
        "bulk",
        "--tag",
        "pick",
        "--add-tag",
        "sprint",
        "--set-priority",
        "1",
        "--commit",
    ]);
    assert!(
        out.contains(&format!("Updated {a}")),
        "a not updated: {out}"
    );
    assert!(
        out.contains(&format!("Updated {b}")),
        "b not updated: {out}"
    );
    assert!(
        show_tags_line_has(&cli(&["show", &a]), "sprint"),
        "a missing sprint"
    );
    assert!(
        show_tags_line_has(&cli(&["show", &b]), "sprint"),
        "b missing sprint"
    );
    assert_eq!(
        show_field(&cli(&["show", &a]), "priority:"),
        "1",
        "a priority not set"
    );
    // The unmatched control yak is untouched.
    assert!(
        !show_tags_line_has(&cli(&["show", &c]), "sprint"),
        "unmatched yak must not be mutated"
    );

    // (c) No filter flag -> refuse (never operate on the whole farm).
    let (ok, _stdout, stderr) = raw(&["bulk", "--add-tag", "z"]);
    assert!(!ok, "unfiltered bulk must exit non-zero");
    assert!(
        stderr.contains("filter flag"),
        "unfiltered bulk should explain the refusal: {stderr}"
    );

    // (d) No mutation flag -> refuse.
    let (ok, _stdout, stderr) = raw(&["bulk", "--tag", "pick"]);
    assert!(!ok, "bulk with no mutation must exit non-zero");
    assert!(
        stderr.contains("mutation flag"),
        "mutation-less bulk should explain the refusal: {stderr}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// `yaks slaughter` refuses a parent with open descendants (naming them and
/// pointing at --family), and `--family` slaughters the open family
/// (yaks-05da). Throwaway farm built via the CLI so it never touches the
/// shared fixture.
#[test]
fn slaughter_guard_and_family() {
    let dir = std::env::temp_dir().join(format!("yaks-slaughter-{}", std::process::id()));
    common::cleanup(&dir);
    common::git_init(&dir);
    let raw = |args: &[&str]| -> (bool, String, String) {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&dir)
            .env("XDG_DATA_HOME", common::data_home(&dir))
            .env("XDG_CACHE_HOME", common::cache_home(&dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let cli = |args: &[&str]| -> String {
        let (ok, stdout, stderr) = raw(args);
        assert!(ok, "command {args:?} failed: {stderr:?}");
        stdout
    };
    let created_id = |out: &str| -> String {
        out.lines()
            .find_map(|l| l.strip_prefix("Created "))
            .and_then(|rest| rest.split(':').next())
            .unwrap()
            .trim()
            .to_string()
    };

    cli(&["init", "--no-skills"]);
    let p = created_id(&cli(&["create", "--title", "parent"]));
    let c = created_id(&cli(&["create", "--title", "child", "--parent", &p]));
    let g = created_id(&cli(&["create", "--title", "grandchild", "--parent", &c]));

    // Guard: refused, non-zero, names the descendants and the flag; nothing moves.
    let (ok, stdout, stderr) = raw(&["slaughter", &p]);
    assert!(!ok, "guarded slaughter should exit non-zero: {stdout}");
    assert!(stderr.contains("2 unfinished descendants"), "{stderr}");
    assert!(stderr.contains(&c) && stderr.contains(&g), "{stderr}");
    assert!(
        stderr.contains("--family"),
        "guard must point at --family: {stderr}"
    );
    assert!(cli(&["show", &p]).contains("Hairy"), "guard must not move");

    // --family: grandchild, child, then parent.
    let out = cli(&["slaughter", &p, "--family"]);
    assert_eq!(
        out,
        format!("Slaughtered: {g}\nSlaughtered: {c}\nSlaughtered: {p}\n")
    );
    for id in [&p, &c, &g] {
        assert!(cli(&["show", id]).contains("Dead"), "{id} not dead");
    }

    let _ = std::fs::remove_dir_all(&dir);
}

/// `attach --name` stores under a chosen (sanitized, extension-kept) name, and
/// `rename-attachment` moves the file + rewrites the body link, refusing to
/// clobber another attachment (yaks-fe19).
#[test]
fn attach_name_and_rename_attachment() {
    let dir = std::env::temp_dir().join(format!("yaks-attach-rename-{}", std::process::id()));
    common::cleanup(&dir);
    common::git_init(&dir);
    let cli = |args: &[&str]| {
        Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&dir)
            .env("XDG_DATA_HOME", common::data_home(&dir))
            .env("XDG_CACHE_HOME", common::cache_home(&dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .args(args)
            .output()
            .unwrap()
    };
    let ok = |args: &[&str]| -> String {
        let out = cli(args);
        assert!(
            out.status.success(),
            "command {args:?} failed: {:?}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    };
    ok(&["init", "--no-skills"]);
    let out = ok(&["create", "shots", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let id = v["id"].as_str().unwrap().to_string();
    let src = dir.join("paste-20260921-234927.png");
    std::fs::write(&src, b"png").unwrap();
    let src = src.to_str().unwrap();

    ok(&["attach", &id, src]);
    let out = ok(&["attach", &id, src, "--name", "login page"]);
    assert!(out.contains("attached login-page.png"), "{out}");

    let out = ok(&[
        "rename-attachment",
        &id,
        "paste-20260921-234927.png",
        "dashboard",
    ]);
    assert!(out.contains("-> dashboard.png"), "{out}");
    let farm_root = std::path::PathBuf::from(ok(&["path"]).trim());
    let (herd, tail) = id.split_once('-').unwrap();
    let arts = farm_root.join(herd).join("yaks").join(&tail[..2]).join(&id);
    assert!(arts.join("dashboard.png").is_file());
    assert!(!arts.join("paste-20260921-234927.png").exists());
    let show = ok(&["show", &id]);
    assert!(
        show.contains(&format!("![dashboard]({id}/dashboard.png)")),
        "{show}"
    );
    assert!(
        show.contains(&format!("![login-page]({id}/login-page.png)")),
        "{show}"
    );

    // Collision is refused, non-zero, and nothing moves.
    let out = cli(&["rename-attachment", &id, "dashboard.png", "login-page"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("already has an attachment named login-page.png")
    );
    assert!(arts.join("dashboard.png").is_file());

    let _ = std::fs::remove_dir_all(&dir);
}

/// Labels are normalized at every CLI entry point (yaks-7cb3): commas and
/// whitespace separate labels, empties drop, duplicates collapse in order. A
/// legacy comma tag on disk is flagged by `doctor` and re-split on the next
/// tag edit. Uses the old `--labels`/`--add-label` spellings on purpose: they
/// stay as aliases of `--tags`/`--add-tag`. Throwaway farm built via the CLI.
#[test]
fn labels_normalized_on_create_update_bulk_and_doctor() {
    let dir = std::env::temp_dir().join(format!("yaks-labelnorm-{}", std::process::id()));
    common::cleanup(&dir);
    common::git_init(&dir);
    let raw = |args: &[&str]| -> (bool, String) {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&dir)
            .env("XDG_DATA_HOME", common::data_home(&dir))
            .env("XDG_CACHE_HOME", common::cache_home(&dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .args(args)
            .output()
            .unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let cli = |args: &[&str]| -> String {
        let (ok, stdout) = raw(args);
        assert!(ok, "command {args:?} failed: {stdout}");
        stdout
    };
    let labels = |id: &str| -> Vec<String> {
        let v: serde_json::Value = serde_json::from_str(&cli(&["show", id, "--json"])).unwrap();
        v["tags"]
            .as_array()
            .map(|a| a.iter().map(|l| l.as_str().unwrap().to_string()).collect())
            .unwrap_or_default()
    };

    cli(&["init", "--no-skills"]);
    let created: serde_json::Value = serde_json::from_str(&cli(&[
        "create", "alpha", "--labels", "foo, bar", "baz,foo", "--json",
    ]))
    .unwrap();
    let a = created["id"].as_str().unwrap().to_string();
    assert_eq!(labels(&a), ["foo", "bar", "baz"]);

    cli(&[
        "update",
        &a,
        "--add-label",
        "x y",
        "--remove-label",
        "foo,baz",
    ]);
    assert_eq!(labels(&a), ["bar", "x", "y"]);

    // Bulk: the dry-run preview shows the normalized labels.
    let dry = cli(&["bulk", "--label", "bar,nope", "--add-label", "p,q"]);
    assert!(dry.contains("add tags [p, q]"), "{dry}");

    // A legacy on-disk comma label: doctor flags it (non-zero exit)...
    let path = std::path::PathBuf::from(cli(&["path", &a]).trim());
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text.replacen("- bar\n", "- ui,docs\n", 1)).unwrap();
    let (ok, out) = raw(&["doctor"]);
    assert!(!ok, "doctor should fail on a malformed label: {out}");
    assert!(out.contains("\"ui,docs\""), "{out}");
    // ...and any label edit re-splits it canonically.
    cli(&["update", &a, "--add-label", "ui"]);
    assert_eq!(labels(&a), ["ui", "docs", "x", "y"]);
    assert!(raw(&["doctor"]).0, "doctor clean after re-edit");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A schema-3 farm (status directories, the old layout) refuses to OPEN, for
/// reads too, naming the last release that can migrate it. Nothing
/// is written, and `migrate` is no longer a command.
#[test]
fn a_schema_3_farm_refuses_to_open_and_names_the_release_that_migrates_it() {
    let dir = std::env::temp_dir().join(format!("yaks-old-layout-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let farm = dir.join(".yaks");
    std::fs::create_dir_all(farm.join("shaving")).unwrap();
    std::fs::write(farm.join("schema"), "3\n").unwrap();
    std::fs::write(farm.join("config.yaml"), "herd: yak\n").unwrap();
    let old = "---\nid: yak-0001\ntitle: old\ntype: task\npriority: 3\n---\n";
    std::fs::write(farm.join("shaving/yak-0001.md"), old).unwrap();
    let cli = |args: &[&str]| {
        Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&dir)
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_DIR", dir.join(".yaks"))
            .env("XDG_CACHE_HOME", common::cache_home(&dir))
            .args(args)
            .output()
            .unwrap()
    };
    for args in [
        &["list"][..],
        &["doctor"],
        &["create", "x"],
        &["show", "yak-0001"],
    ] {
        let out = cli(args);
        assert!(!out.status.success(), "{args:?} must refuse");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("old yak layout (status directories, schema 3)")
                && err.contains("npx -y @j15r/yaks@0.0.16 migrate"),
            "{args:?}: {err}"
        );
    }
    // The `schema` marker alone says old layout; a status directory holding a
    // yak file does too, whatever `schema` says.
    std::fs::write(farm.join("schema"), "4\n").unwrap();
    let out = cli(&["list"]);
    assert!(!out.status.success(), "a yak file in a status dir refuses");
    std::fs::remove_dir_all(farm.join("shaving")).unwrap();
    std::fs::write(farm.join("schema"), "3\n").unwrap();
    assert!(
        !cli(&["list"]).status.success(),
        "schema 3 refuses even when empty"
    );
    // Nothing was written, and there is no migrate command any more.
    assert!(!farm.join("yak-0001.md").exists());
    assert!(!cli(&["migrate"]).status.success());
    // A current farm opens.
    std::fs::write(farm.join("schema"), "12\n").unwrap();
    assert!(cli(&["list"]).status.success());
    let _ = std::fs::remove_dir_all(&dir);
}
