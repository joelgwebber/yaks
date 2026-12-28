//! What a writer stores (yaks-ca59), through the real binary: a bare yak id is
//! the path a markdown host can follow, and a pinned farm link is the host URL
//! at that commit when the farm has a recognised host remote and is not
//! private. Read back, both still resolve.

mod common;
use assert_cmd::Command;
use std::path::PathBuf;

/// Yak `id`'s file from the farm root at schema 11, `<herd>/yaks/<s1>/<id>.md`
/// (the shard: the first two digits of a 4- or 5-digit id).
fn yp(id: &str) -> String {
    let (h, tail) = id.split_once('-').unwrap();
    format!("{h}/yaks/{}/{id}.md", &tail[..2])
}

struct Farm {
    dir: PathBuf,
}

impl Farm {
    fn new(tag: &str, remote: Option<&str>) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-stored-{tag}-{}", std::process::id()));
        common::cleanup(&dir);
        common::git_init(&dir);
        let f = Farm { dir };
        if let Some(r) = remote {
            f.git(&["remote", "add", "origin", r]);
        }
        f.run(&["init", "--no-skills"]);
        f
    }

    fn git(&self, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(&self.dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn cmd(&self, args: &[&str], stdin: Option<&str>) -> std::process::Output {
        let mut c = Command::cargo_bin("yaks").unwrap();
        c.current_dir(&self.dir)
            .env("XDG_DATA_HOME", common::data_home(&self.dir))
            .env("XDG_CACHE_HOME", common::data_home(&self.dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .env_remove("DELTA_CURRENT_THREAD_ID")
            .env_remove("PI_SESSION_ID")
            .env_remove("YAKS_THREAD")
            .args(args);
        if let Some(s) = stdin {
            c.write_stdin(s);
        }
        c.output().unwrap()
    }

    fn run(&self, args: &[&str]) -> String {
        self.run_in(args, None)
    }

    fn run_in(&self, args: &[&str], stdin: Option<&str>) -> String {
        let out = self.cmd(args, stdin);
        assert!(
            out.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn farm_dir(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).trim())
    }

    /// The farm branch's HEAD: a commit the farm has.
    fn sha(&self) -> String {
        let out = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(self.farm_dir())
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn create(&self, args: &[&str]) -> String {
        let mut a = vec!["create", "A yak", "--herd", "yaks", "--json"];
        a.extend_from_slice(args);
        let v: serde_json::Value = serde_json::from_str(&self.run(&a)).unwrap();
        v["id"].as_str().unwrap().to_string()
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.farm_dir().join(rel)).unwrap()
    }

    fn yak(&self, id: &str) -> String {
        self.read(&yp(id))
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
    }
}

const REMOTE: &str = "git@github.com:o/r.git";

/// The text every writer is given: a bare yak, a note of it, a pinned image
/// and a pinned page with a heading, and a code span that must stay as typed.
/// `root` is where a farm path starts: empty in a yak (relative to the farm
/// root), `/` in a dok (whose relative links are relative to itself).
fn text_at(root: &str, id: &str, sha: &str) -> String {
    format!(
        "[b]({id}) [n]({id}#2026-11-04T22:13:03Z) ![s]({root}doks/x/s.png@{sha}) \
         [d]({root}doks/x.md@{sha}#top) `[c]({id})`"
    )
}

fn text(id: &str, sha: &str) -> String {
    text_at("", id, sha)
}

fn dok_text(id: &str, sha: &str) -> String {
    text_at("/", id, sha)
}

fn canonical(id: &str, sha: &str) -> String {
    format!(
        "[b](/{p}) [n](/{p}#2026-11-04t221303z) \
         ![s](https://github.com/o/r/raw/{sha}/doks/x/s.png) \
         [d](https://github.com/o/r/blob/{sha}/doks/x.md#top) `[c]({id})`",
        p = yp(id)
    )
}

#[test]
fn create_and_update_store_links_a_host_can_follow() {
    let f = Farm::new("yaks", Some(REMOTE));
    let first = f.create(&[]);
    let sha = f.sha();
    let id = f.create(&["--description", &text(&first, &sha)]);
    assert!(
        f.yak(&id).contains(&canonical(&first, &sha)),
        "{}",
        f.yak(&id)
    );

    // A note, and a description edit, the same way.
    f.run(&["update", &id, "--note", &text(&first, &sha)]);
    assert_eq!(f.yak(&id).matches(&canonical(&first, &sha)).count(), 2);
    // A description edit replaces the description and keeps the note (yaks-2c10):
    // the new description and the old note each hold the link.
    f.run(&["update", &id, "--description", &text(&first, &sha)]);
    assert_eq!(f.yak(&id).matches(&canonical(&first, &sha)).count(), 2);
    // The code spans are the only bare ids left, as typed: one per text.
    assert_eq!(f.yak(&id).matches("](yaks-").count(), 2, "{}", f.yak(&id));
}

#[test]
fn dok_new_and_dok_set_store_links_a_host_can_follow() {
    let f = Farm::new("dok", Some(REMOTE));
    let id = f.create(&[]);
    let sha = f.sha();
    f.run_in(
        &["dok", "new", "doks/x.md", "--body", "-"],
        Some(&dok_text(&id, &sha)),
    );
    assert!(f.read("doks/x.md").contains(&canonical(&id, &sha)));
    f.run_in(
        &["dok", "set", "doks/x.md", "--body", "-"],
        Some(&format!("again {}", dok_text(&id, &sha))),
    );
    assert!(f.read("doks/x.md").contains(&canonical(&id, &sha)));
    f.run(&[
        "dok",
        "set",
        "doks/x.md",
        "--old",
        "again",
        "--new",
        &format!("see [y]({id})"),
    ]);
    assert!(
        f.read("doks/x.md")
            .contains(&format!("see [y](/{})", yp(&id)))
    );
}

#[test]
fn a_session_note_stores_links_a_host_can_follow() {
    let f = Farm::new("session", Some(REMOTE));
    let id = f.create(&[]);
    let sha = f.sha();
    let body = format!(
        "## Summary\n\nSaw {}.\n\n## Turns\n\n- good: it worked\n\n## Lessons\n\n- none\n",
        dok_text(&id, &sha)
    );
    let out = f.cmd(
        &["session", "note", "--title", "Links", "--body", "-"],
        Some(&body),
    );
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    // The note may be refused for its own shape; the link rule is what is
    // under test, so only a saved note is checked.
    if out.status.success() {
        let path = String::from_utf8_lossy(&out.stdout)
            .lines()
            .find_map(|l| {
                l.split_whitespace()
                    .find(|w| w.ends_with(".md"))
                    .map(String::from)
            })
            .unwrap_or_default();
        let note = std::fs::read_to_string(if path.starts_with('/') {
            PathBuf::from(&path)
        } else {
            f.farm_dir().join(&path)
        })
        .unwrap();
        assert!(note.contains(&canonical(&id, &sha)), "{note}");
    } else {
        panic!("session note refused: {stderr}");
    }
}

#[test]
fn a_farm_without_a_host_remote_keeps_the_pin_as_written() {
    for (tag, remote) in [("noremote", None), ("local", Some("/tmp/not-a-host"))] {
        let f = Farm::new(tag, remote);
        let first = f.create(&[]);
        let sha = f.sha();
        let id = f.create(&["--description", &text(&first, &sha)]);
        let body = f.yak(&id);
        // The yak is still canonicalised; the pins are as written.
        assert!(body.contains(&format!("[b](/{})", yp(&first))), "{body}");
        assert!(
            body.contains(&format!("![s](doks/x/s.png@{sha})")),
            "{body}"
        );
        assert!(
            body.contains(&format!("[d](doks/x.md@{sha}#top)")),
            "{body}"
        );
    }
}

#[test]
fn a_private_farm_keeps_the_pin_as_written() {
    let f = Farm::new("private", Some(REMOTE));
    f.run(&["private"]);
    let first = f.create(&[]);
    let sha = f.sha();
    let id = f.create(&["--description", &text(&first, &sha)]);
    let body = f.yak(&id);
    assert!(
        body.contains(&format!("![s](doks/x/s.png@{sha})")),
        "{body}"
    );
    assert!(!body.contains("github.com"), "{body}");
}

#[test]
fn the_stored_forms_read_back_and_the_old_pin_stays_readable() {
    let f = Farm::new("readback", Some(REMOTE));
    let id = f.create(&[]);
    f.run_in(&["dok", "new", "doks/x.md", "--body", "-"], Some("hello\n"));
    let sha = f.sha();
    let blob = format!("https://github.com/o/r/blob/{sha}/doks/x.md");
    let raw = format!("https://github.com/o/r/raw/{sha}/doks/x.md");
    let pinned = f.run(&["peek", &format!("doks/x.md@{sha}")]);
    assert!(pinned.contains("hello"), "{pinned}");
    // Both host forms are the same pinned farm link.
    for url in [&blob, &raw] {
        let out = f.run(&["peek", url]);
        assert_eq!(out, pinned, "{url}");
    }
    // The code and the farm share this repository: a URL at a code commit is
    // still the code's, told apart by which branch has the commit.
    std::fs::write(f.dir.join("f.txt"), "code line\n").unwrap();
    f.git(&["add", "f.txt"]);
    f.git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "-m",
        "code",
    ]);
    let code_sha = f.git(&["rev-parse", "HEAD"]);
    let code = f.run(&[
        "peek",
        &format!("https://github.com/o/r/blob/{code_sha}/f.txt"),
    ]);
    assert!(code.contains("code line"), "{code}");
    assert!(code.starts_with("── code:f.txt@"), "{code}");
    // A yak by its stored path.
    let by_path = f.run(&["peek", &format!("/{}", yp(&id))]);
    assert_eq!(by_path, f.run(&["peek", &id]));
}

#[test]
fn writing_is_idempotent() {
    let f = Farm::new("idem", Some(REMOTE));
    let first = f.create(&[]);
    let sha = f.sha();
    let id = f.create(&["--description", &canonical(&first, &sha)]);
    assert!(f.yak(&id).contains(&canonical(&first, &sha)));
}
