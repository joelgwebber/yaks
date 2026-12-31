//! `yaks open` (yaks-60d4) through the real binary, against fake `tmux` and `rex` on PATH that log
//! every call: what it asks the multiplexer is the whole behaviour, so the log is what is asserted.

mod common;
use common::Repo;
use serde_json::Value;
use std::path::{Path, PathBuf};

struct Rig {
    repo: Repo,
    bin: PathBuf,
    log: PathBuf,
    cfg: PathBuf,
    yak: String,
}

fn rig(tag: &str) -> Rig {
    let repo = Repo::new(&format!("open-{tag}"));
    let yak = repo.create("A yak to open", "task", None);
    let bin = repo.dir.join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let log = repo.dir.join("calls.log");
    std::fs::write(&log, "").unwrap();
    // tmux: list-panes prints $FAKE_TMUX_LIST, split-window prints a new pane id.
    std::fs::write(
        bin.join("tmux"),
        format!(
            "#!/bin/sh\necho \"tmux $*\" >> \"{}\"\ncase \"$1\" in\n  list-panes) printf '%b' \"$FAKE_TMUX_LIST\";;\n  split-window) echo '%9';;\nesac\nexit 0\n",
            log.display()
        ),
    )
    .unwrap();
    // rex: `block ls` prints $FAKE_REX_LS, `split` prints a creation result.
    std::fs::write(
        bin.join("rex"),
        format!(
            "#!/bin/sh\necho \"rex $*\" >> \"{}\"\ncase \"$1 $2\" in\n  'block ls') printf '%s' \"$FAKE_REX_LS\";;\n  split*) if [ -n \"$FAKE_REX_SPLIT_EXIT\" ]; then echo 'rex: no room' >&2; exit \"$FAKE_REX_SPLIT_EXIT\"; fi; echo '{{\"block_id\":\"block:new\"}}';;\nesac\nexit 0\n",
            log.display()
        ),
    )
    .unwrap();
    for f in ["tmux", "rex"] {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(bin.join(f), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let cfg = repo.dir.join("xdg-config");
    Rig {
        repo,
        bin,
        log,
        cfg,
        yak,
    }
}

impl Rig {
    fn config(&self, text: &str) {
        let d = self.cfg.join("yaks");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("config.yaml"), text).unwrap();
    }

    /// `yaks open ...` with the multiplexer env given; `(status, stdout, stderr)`.
    fn run(&self, env: &[(&str, &str)], args: &[&str]) -> (i32, String, String) {
        let path = format!(
            "{}:{}",
            self.bin.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut cmd = assert_cmd::Command::cargo_bin("yaks").unwrap();
        cmd.current_dir(&self.repo.dir)
            .env_remove("TMUX")
            .env_remove("TMUX_PANE")
            .env_remove("REX_BLOCK")
            .env("PATH", path)
            .env("XDG_DATA_HOME", common::data_home(&self.repo.dir))
            .env("XDG_CACHE_HOME", common::cache_home(&self.repo.dir))
            .env("XDG_CONFIG_HOME", &self.cfg)
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .args(["open"])
            .args(args);
        for (k, v) in env {
            cmd.env(k, v);
        }
        let out = cmd.output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(&self.log)
            .unwrap()
            .lines()
            .map(String::from)
            .collect()
    }

    fn clear(&self) {
        std::fs::write(&self.log, "").unwrap();
    }
}

fn exe() -> String {
    assert_cmd::cargo::cargo_bin("yaks")
        .to_string_lossy()
        .into_owned()
}

const TMUX: [(&str, &str); 2] = [("TMUX", "/tmp/tmux-1/default,1,0"), ("TMUX_PANE", "%3")];

#[test]
fn tmux_splits_beside_the_pane_it_runs_in_with_this_binary() {
    let r = rig("tmux");
    let (code, out, err) = r.run(&TMUX, &[&r.yak, "--dir", "right", "--json"]);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (
            v["placement"].as_str(),
            v["via"].as_str(),
            v["opened"].as_bool()
        ),
        (Some("split"), Some("tmux"), Some(true))
    );
    assert_eq!(
        (
            v["pane"].as_str(),
            v["reused"].as_bool(),
            v["direction"].as_str()
        ),
        (Some("%9"), Some(false), Some("right"))
    );
    assert_eq!(v["argv"], serde_json::json!(["tui", "--open", r.yak]));
    let calls = r.calls();
    assert_eq!(
        calls[0], "tmux list-panes -t %3 -F #{pane_id} #{@yaks_open}",
        "looks for its pane in Pi's own window"
    );
    let cwd = r.repo.dir.canonicalize().unwrap();
    assert_eq!(
        calls[1],
        format!(
            "tmux split-window -h -l 40% -c {} -P -F #{{pane_id}} -t %3 {} tui --open {}",
            cwd.display(),
            exe(),
            r.yak
        ),
        "beside the pane it runs in (not the active one), this very binary, this directory"
    );
    assert_eq!(
        calls[2], "tmux set-option -p -t %9 @yaks_open 1",
        "the pane is marked, so the next open finds it"
    );
}

#[test]
fn a_second_open_replaces_the_marked_pane_and_focuses_it() {
    let r = rig("reuse");
    let (code, out, err) = r.run(
        &[TMUX[0], TMUX[1], ("FAKE_TMUX_LIST", "%3 \\n%7 1\\n")],
        &[&r.yak, "--json"],
    );
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (v["reused"].as_bool(), v["pane"].as_str()),
        (Some(true), Some("%7"))
    );
    assert!(
        v["direction"].is_null(),
        "a respawned pane keeps its side, so none is reported: {v}"
    );
    let calls = r.calls();
    assert!(
        calls[1].starts_with("tmux respawn-pane -k -t %7 -c "),
        "{calls:?}"
    );
    assert!(
        calls[1].ends_with(&format!("{} tui --open {}", exe(), r.yak)),
        "{calls:?}"
    );
    assert_eq!(calls[2], "tmux select-pane -t %7");
    assert!(
        !calls.iter().any(|c| c.contains("split-window")),
        "no new split: {calls:?}"
    );
}

#[test]
fn the_config_says_whether_to_reuse_focus_and_how_big() {
    let r = rig("cfg");
    r.config("keys: standard\nopen:\n  split:\n    direction: below\n    size: 30\n    reuse: false\n    focus: false\n");
    let (code, _, err) = r.run(
        &[TMUX[0], TMUX[1], ("FAKE_TMUX_LIST", "%7 1\\n")],
        &[&r.yak],
    );
    assert_eq!(code, 0, "{err}");
    let calls = r.calls();
    assert_eq!(calls.len(), 2, "no list-panes: reuse is off: {calls:?}");
    assert!(
        calls[0].starts_with("tmux split-window -d -v -l 30% "),
        "{calls:?}"
    );
    // A flag beats the config.
    r.clear();
    let (code, _, err) = r.run(&TMUX, &[&r.yak, "--dir", "left", "--size", "55"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        r.calls()
            .iter()
            .any(|c| c.starts_with("tmux split-window -d -h -b -l 55% ")),
        "{:?}",
        r.calls()
    );
}

#[test]
fn full_is_reported_and_never_run_with_json_and_is_the_default_without_a_multiplexer() {
    let r = rig("full");
    r.config("open:\n  in: [full, split]\n");
    let (_, out, _) = r.run(&TMUX, &[&r.yak, "--json"]);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (
            v["placement"].as_str(),
            v["opened"].as_bool(),
            v["via"].is_null()
        ),
        (Some("full"), Some(false), true),
        "{out}"
    );
    assert_eq!(v["argv"], serde_json::json!(["tui", "--open", r.yak]));
    assert_eq!(
        v["exe"].as_str(),
        Some(exe().as_str()),
        "the caller runs this binary"
    );
    assert!(
        r.calls().is_empty(),
        "nothing asked of tmux: {:?}",
        r.calls()
    );
    // No config, no multiplexer: this terminal.
    let r2 = rig("bare");
    let (code, out, _) = r2.run(&[], &["inbox", "--json"]);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (code, v["placement"].as_str(), v["argv"].clone()),
        (
            0,
            Some("full"),
            serde_json::json!(["tui", "--view", "inbox"])
        )
    );
}

#[test]
fn split_with_nowhere_to_split_is_an_error_naming_the_fix() {
    let r = rig("nowhere");
    let (code, out, err) = r.run(&[], &[&r.yak, "--in", "split"]);
    assert_eq!(code, 1);
    assert!(out.is_empty(), "{out}");
    assert!(
        err.starts_with("error: no multiplexer to split") && err.contains("open.split.command"),
        "{err}"
    );
}

#[test]
fn rex_replaces_in_place_by_splitting_the_old_pane_then_closing_it() {
    let r = rig("rex");
    let ls = r#"{"blocks":[{"block_id":"block:anchor","label":"shell","window_id":"w1"},{"block_id":"block:old","label":"yaks-open","window_id":"w1"},{"block_id":"block:other","label":"yaks-open","window_id":"w2"}]}"#;
    // `--dir below` would be Pi's side if this were the first open; here the old pane keeps its own.
    let (code, out, err) = r.run(
        &[("REX_BLOCK", "block:anchor"), ("FAKE_REX_LS", ls)],
        &[&r.yak, "--dir", "below", "--json"],
    );
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (v["via"].as_str(), v["reused"].as_bool(), v["pane"].as_str()),
        (Some("rex"), Some(true), Some("block:new"))
    );
    assert!(
        v["direction"].is_null(),
        "the old pane's side is kept, none chosen: {v}"
    );
    let calls = r.calls();
    assert_eq!(calls[0], "rex block ls --json");
    let cwd = r.repo.dir.canonicalize().unwrap();
    assert_eq!(
        calls[1],
        format!(
            "rex split --split=below --ratio 50 --label yaks-open --cwd {} --json -b block:old -- {} tui --open {}",
            cwd.display(),
            exe(),
            r.yak
        ),
        "the new pane is split from the old one, not from Pi, so it lands in the old one's slot"
    );
    assert_eq!(
        calls[2], "rex block close block:old",
        "closed after the new one exists; ours, in Pi's window, and not the other window's"
    );
    assert_eq!(calls.len(), 3);
}

#[test]
fn rex_first_open_splits_pi_s_block_and_says_which_side() {
    let r = rig("rex-first");
    let ls = r#"{"blocks":[{"block_id":"block:anchor","label":"shell","window_id":"w1"}]}"#;
    let (code, out, err) = r.run(
        &[("REX_BLOCK", "block:anchor"), ("FAKE_REX_LS", ls)],
        &[&r.yak, "--dir", "right", "--json"],
    );
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (v["reused"].as_bool(), v["direction"].as_str()),
        (Some(false), Some("right"))
    );
    let calls = r.calls();
    assert!(
        calls[1].starts_with("rex split --split=right --ratio 40 ")
            && calls[1].contains(" -b block:anchor -- "),
        "{calls:?}"
    );
    assert_eq!(calls.len(), 2, "nothing to close: {calls:?}");
}

#[test]
fn rex_keeps_the_old_pane_when_the_new_split_fails() {
    let r = rig("rex-fail");
    let ls = r#"{"blocks":[{"block_id":"block:anchor","label":"shell","window_id":"w1"},{"block_id":"block:old","label":"yaks-open","window_id":"w1"}]}"#;
    let (code, _, err) = r.run(
        &[
            ("REX_BLOCK", "block:anchor"),
            ("FAKE_REX_LS", ls),
            ("FAKE_REX_SPLIT_EXIT", "1"),
        ],
        &[&r.yak, "--json"],
    );
    assert_eq!(code, 1);
    assert!(err.contains("no room"), "{err}");
    assert!(
        !r.calls().iter().any(|c| c.contains("block close")),
        "the pane that works is not closed for one that did not open: {:?}",
        r.calls()
    );
}

#[test]
fn the_persons_own_command_wins_over_tmux() {
    let r = rig("custom");
    let logfile = r.repo.dir.join("mine.log");
    r.config(&format!(
        "open:\n  split:\n    command: \"echo {{cmd}} >> {}\"\n",
        logfile.display()
    ));
    let (code, _, err) = r.run(&TMUX, &[&r.yak, "--json"]);
    assert_eq!(code, 0, "{err}");
    let said = std::fs::read_to_string(&logfile).unwrap();
    assert_eq!(said.trim(), format!("{} tui --open {}", exe(), r.yak));
    assert!(r.calls().is_empty(), "tmux was not asked: {:?}", r.calls());
}

#[test]
fn a_target_that_is_not_there_is_an_error_before_anything_opens() {
    let r = rig("bad");
    for (arg, said) in [
        ("yaks-zzzz", "no such yak"),
        ("/doks/nope.md", "no such file"),
        ("https://example.com/x", "a URL"),
    ] {
        let (code, out, err) = r.run(&TMUX, &[arg]);
        assert_eq!(code, 1, "{arg}");
        assert!(
            out.is_empty() && err.starts_with("error: ") && err.contains(said),
            "{arg}: {err}"
        );
    }
    assert!(
        r.calls().is_empty(),
        "no split was opened for any of them: {:?}",
        r.calls()
    );
}

#[test]
fn views_are_recognised_by_name_and_overdue_is_due() {
    let r = rig("views");
    for (word, key) in [
        ("inbox", "inbox"),
        ("Shaving", "status:shaving"),
        ("overdue", "due"),
    ] {
        let (_, out, err) = r.run(&[], &[word, "--json"]);
        let v: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{word}: {e}: {err}"));
        assert_eq!(
            v["argv"],
            serde_json::json!(["tui", "--view", key]),
            "{word}"
        );
    }
}

#[test]
fn dry_run_decides_and_checks_but_changes_nothing() {
    let r = rig("dry");
    let (code, out, _) = r.run(&TMUX, &[&r.yak, "--dry-run", "--json"]);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (
            code,
            v["placement"].as_str(),
            v["via"].as_str(),
            v["opened"].as_bool()
        ),
        (0, Some("split"), Some("tmux"), Some(false))
    );
    assert!(r.calls().is_empty(), "{:?}", r.calls());
    let (_, text, _) = r.run(&TMUX, &["--dry-run"]);
    assert!(text.starts_with("would open in a tmux split"), "{text}");
}

#[test]
fn bad_flags_and_a_bad_config_are_said_not_swallowed() {
    let r = rig("flags");
    for (args, said) in [
        (vec!["--in", "sideways"], "--in takes split or full"),
        (vec!["--dir", "up-ish"], "--dir takes auto"),
        (vec!["--size", "5"], "--size is a percent"),
    ] {
        let (code, _, err) = r.run(&TMUX, &args);
        assert_eq!(code, 1);
        assert!(err.contains(said), "{args:?}: {err}");
    }
    r.config("open:\n  split:\n    size: 999\n");
    let (code, out, err) = r.run(&[], &["--json"]);
    assert_eq!(
        code, 0,
        "a bad value is a warning, the default stands: {err}"
    );
    assert!(
        err.contains("warning:") && err.contains("open.split.size"),
        "{err}"
    );
    assert!(serde_json::from_str::<Value>(&out).is_ok());
    let _ = Path::new("");
}
