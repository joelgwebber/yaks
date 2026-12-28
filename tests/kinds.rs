//! The kind registry and the farm-wide tag vocabulary (yaks-362d), through the
//! real binary: `doctor` names a field with behaviour on a kind that lacks the
//! capability, schemas are applied to session notes and sources, one
//! vocabulary (`schemas/tags.md`, or the old `schemas/yak.md` map) warns for
//! every kind, `dok set --set tags=a,b` splits, and `yaks tags` prints it.

mod common;
use assert_cmd::Command;
use serde_json::Value;
use std::path::PathBuf;

struct Farm {
    dir: PathBuf,
}

impl Farm {
    fn new(tag: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-kinds-{tag}-{}", std::process::id()));
        common::cleanup(&dir);
        common::git_init(&dir);
        let f = Farm { dir };
        f.cmd(&["init", "--no-skills"]);
        f
    }

    fn cmd(&self, args: &[&str]) -> (bool, String, String) {
        let out = Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&self.dir)
            .env("XDG_DATA_HOME", common::data_home(&self.dir))
            .env("XDG_CACHE_HOME", common::data_home(&self.dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .env_remove("DELTA_CURRENT_THREAD_ID")
            .env_remove("PI_SESSION_ID")
            .env_remove("YAKS_THREAD")
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }

    /// stdout and stderr; the command must succeed.
    fn run(&self, args: &[&str]) -> (String, String) {
        let (ok, out, err) = self.cmd(args);
        assert!(ok, "{args:?} failed: {out}{err}");
        (out, err)
    }

    fn root(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).0.trim())
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root().join(rel)).unwrap()
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
    }
}

#[test]
fn doctor_names_fields_a_kind_gives_no_behaviour() {
    let f = Farm::new("inert");
    f.write(
        "doks/a.md",
        "---\ntype: note\ntitle: A\ndue: 2026-12-01\nparent: yaks-1\n---\n\nBody.\n",
    );
    f.run(&["create", "A yak", "--set", "stale_after=P6M"]);
    f.write(
        "sessions/2026/11/x-2026-11-01-0900-s.md",
        "---\ntype: session-review\ntitle: S\ndepends_on: [a]\n---\n\n## Summary\n\nx\n",
    );
    let (ok, out, _) = f.cmd(&["doctor"]);
    assert!(!ok, "{out}");
    assert!(
        out.contains(
            "doks/a.md: `due:` has behaviour only on kinds with recurrence and needs (yak)"
        ),
        "{out}"
    );
    assert!(
        out.contains("doks/a.md: `parent:` has behaviour only"),
        "{out}"
    );
    assert!(
        out.contains("`stale_after:` has behaviour only on kinds with freshness (dok, release)"),
        "{out}"
    );
    assert!(
        out.contains("sessions/2026/11/x-2026-11-01-0900-s.md: `depends_on:` has behaviour only"),
        "{out}"
    );
}

#[test]
fn schemas_apply_to_session_notes_and_sources() {
    let f = Farm::new("schemas");
    f.write(
        "schemas/session-review.md",
        "---\ntype: Dok Type\nfields:\n  actor: {type: text, required: true}\n  good: number\n---\n",
    );
    f.write(
        "schemas/source.md",
        "---\ntype: Dok Type\nfields:\n  size: number\n---\n",
    );
    f.write(
        "sessions/2026/11/x-2026-11-01-0900-s.md",
        "---\ntype: session-review\ntitle: S\ngood: lots\n---\n\n## Summary\n\nx\n",
    );
    f.write(
        "sources/2026/11/2026-11-01-aaaaaaaa.md",
        "---\ntype: source\ntitle: T\nsize: big\nmedia_type: text/plain\n---\n\nText.\n",
    );
    let (_, out, _) = f.cmd(&["doctor"]);
    assert!(
        out.contains("actor is usually set for type session-review and is missing"),
        "{out}"
    );
    assert!(out.contains("good: expected a number"), "{out}");
    assert!(
        out.contains("sources/2026/11/2026-11-01-aaaaaaaa.md: size: expected a number"),
        "{out}"
    );
    // The kind's own fields (`media_type`, `day`, ...) need no listing.
    assert!(!out.contains("does not list: media_type"), "{out}");
}

#[test]
fn one_vocabulary_warns_for_every_kind_and_dok_tags_split() {
    let f = Farm::new("vocab");
    f.write(
        "schemas/tags.md",
        "---\ntype: Dok Type\ntags:\n  cli: Commands\n  docs: Documentation\n---\n",
    );
    let (_, err) = f.run(&["dok", "new", "doks/x.md", "--set", "tags=cli,wibble"]);
    assert!(
        err.contains("tag \"wibble\" is not among this farm's known tags"),
        "{err}"
    );
    let shown = f.read("doks/x.md");
    assert!(shown.contains("tags:\n- cli\n- wibble\n"), "split: {shown}");
    let (_, err) = f.run(&["dok", "set", "doks/x.md", "--set", "tags=docs cli"]);
    assert_eq!(err, "");
    assert!(f.read("doks/x.md").contains("tags:\n- docs\n- cli\n"));
    // A yak warns from the same file.
    let (_, err) = f.run(&["create", "Y", "--tags", "nope"]);
    assert!(err.contains("tag \"nope\" is not among"), "{err}");
}

#[test]
fn the_old_yak_schema_map_is_still_read() {
    let f = Farm::new("old");
    f.write(
        "schemas/yak.md",
        "---\ntype: Dok Type\ntags:\n  ui: The TUI\n---\n",
    );
    let (_, err) = f.run(&["dok", "new", "doks/x.md", "--set", "tags=zzz"]);
    assert!(err.contains("tag \"zzz\" is not among"), "{err}");
    let out = f.run(&["tags"]).0;
    assert!(out.contains("ui   The TUI"), "{out}");
}

#[test]
fn tags_prints_the_vocabulary_with_use_counts() {
    let f = Farm::new("tags");
    f.write(
        "schemas/tags.md",
        "---\ntype: Dok Type\ntags:\n  cli: Commands\n  docs: Documentation\n---\n",
    );
    f.run(&["create", "A", "--tags", "cli,stray"]);
    f.run(&["create", "B", "--tags", "cli"]);
    f.write(
        "doks/x.md",
        "---\ntype: note\ntitle: X\ntags: [cli, stray]\n---\n\nBody.\n",
    );
    f.write(
        "sessions/2026/11/x-2026-11-01-0900-s.md",
        "---\ntype: session-review\ntitle: S\ntags: [cli]\n---\n\n## Summary\n\nx\n",
    );
    let (out, _) = f.run(&["tags"]);
    assert!(
        out.contains("cli    Commands  (2 yaks, 1 dok, 1 session)"),
        "{out}"
    );
    assert!(out.contains("docs   Documentation  (unused)"), "{out}");
    assert!(
        out.contains("In use, not in the vocabulary:\nstray  1 yak, 1 dok"),
        "{out}"
    );
    let (json, _) = f.run(&["tags", "--json"]);
    let v: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v[0]["tag"], "cli");
    assert_eq!(v[0]["yaks"], 2);
    assert_eq!(v[0]["sessions"], 1);
    assert_eq!(v[0]["known"], true);
    assert_eq!(v[2]["tag"], "stray");
    assert_eq!(v[2]["known"], false);
}

#[test]
fn doctor_flags_a_malformed_dok_tag() {
    let f = Farm::new("malformed");
    f.write(
        "doks/x.md",
        "---\ntype: note\ntitle: X\ntags: [\"a,b\"]\n---\n\nBody.\n",
    );
    let (_, out, _) = f.cmd(&["doctor"]);
    assert!(out.contains("doks/x.md has tag \"a,b\""), "{out}");
}
