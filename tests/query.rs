//! The one query tree through the real binary (yaks-23c9): `--where` on yaks
//! and doks, `list --kind`, `search` (matcher, ranking, frontmatter, dead
//! yaks), `bulk --kind dok`, `session list --since`, and the dotted-key error.

mod common;
use assert_cmd::Command;
use serde_json::Value;
use std::path::PathBuf;

struct Farm {
    dir: PathBuf,
}

impl Farm {
    fn new(tag: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-query-{tag}-{}", std::process::id()));
        common::cleanup(&dir);
        common::git_init(&dir);
        let f = Farm { dir };
        f.run(&["init", "--no-skills"]);
        f
    }

    fn cmd(&self, args: &[&str]) -> std::process::Output {
        Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&self.dir)
            .env("XDG_DATA_HOME", common::data_home(&self.dir))
            .env("XDG_CACHE_HOME", common::data_home(&self.dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .args(args)
            .output()
            .unwrap()
    }

    fn run(&self, args: &[&str]) -> String {
        let out = self.cmd(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn fails(&self, args: &[&str]) -> String {
        let out = self.cmd(args);
        assert!(!out.status.success(), "{args:?} should fail");
        String::from_utf8(out.stderr).unwrap()
    }

    fn json(&self, args: &[&str]) -> Vec<Value> {
        let mut a = args.to_vec();
        a.push("--json");
        serde_json::from_str::<Value>(&self.run(&a))
            .unwrap()
            .as_array()
            .unwrap()
            .clone()
    }

    /// The `id` (a yak) or `path` (a document) of each row.
    fn keys(&self, args: &[&str]) -> Vec<String> {
        self.json(args)
            .iter()
            .map(|v| {
                v.get("id")
                    .or(v.get("path"))
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect()
    }

    fn create(&self, title: &str, args: &[&str]) -> String {
        let mut a = vec!["create", title, "--json"];
        a.extend_from_slice(args);
        let v: Value = serde_json::from_str(&self.run(&a)).unwrap();
        v["id"].as_str().unwrap().to_string()
    }

    fn put(&self, rel: &str, text: &str) {
        let p = PathBuf::from(self.run(&["path"]).trim()).join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
    }
}

/// Two yaks, a dead one, two doks and two session notes.
fn stocked(tag: &str) -> (Farm, [String; 3]) {
    let f = Farm::new(tag);
    let cafe = f.create(
        "Menu for the café",
        &[
            "--tags",
            "TUI",
            "--priority",
            "1",
            "--source",
            "https://github.com/o/r/issues/123",
            "--description",
            "The renderer panics when the\nnew row wraps.",
        ],
    );
    let rank = f.create("Search ranking", &["--tags", "ui-design"]);
    let dead = f.create("Old search idea", &[]);
    f.run(&["update", &rank, "--set", "due=2026-12-01"]);
    f.run(&["slaughter", &dead]);
    f.put(
        "doks/heat.md",
        "---\ntype: appliance\ntitle: Heat pump\nrenews: 2026-11-30\ntags: [home, hvac]\nengagement:\n  coop: 93\n---\n\nCafé notes about the search.\n",
    );
    f.put(
        "doks/topics/vec.md",
        "---\ntype: topic\ntitle: Vector search\nrenews: 2027-02-01\n---\n\nIndexes.\n",
    );
    f.put(
        "sessions/2026/11/a-20.md",
        "---\ntype: session\nsource: agent\nactor: a\nday: 2026-11-20\n---\n\n## Summary\nx\n",
    );
    f.put(
        "sessions/2026/11/b-28.md",
        "---\ntype: session\nsource: agent\nactor: b\nday: 2026-11-28\n---\n\n## Summary\ny\n",
    );
    (f, [cafe, rank, dead])
}

#[test]
fn where_takes_every_operator_on_yak_fields() {
    let (f, [cafe, rank, _]) = stocked("where");
    assert_eq!(f.keys(&["list", "--where", "priority=<2"]), [cafe.clone()]);
    assert_eq!(f.keys(&["list", "--where", "priority=>=2"]), [rank.clone()]);
    assert_eq!(
        f.keys(&["list", "--where", "tags=tui"]),
        [cafe.clone()],
        "folded"
    );
    assert_eq!(f.keys(&["list", "--where", "tag=~design"]), [rank.clone()]);
    assert_eq!(
        f.keys(&["list", "--where", "due=<2027-01-01"]),
        [rank.clone()]
    );
    assert_eq!(f.keys(&["list", "--where", "due="]), [cafe.clone()]);
    assert_eq!(f.keys(&["list", "--where", "tags=!tui"]), [rank.clone()]);
    assert_eq!(
        f.keys(&[
            "list",
            "--where",
            "source=~issues/123",
            "--where",
            "priority=1"
        ]),
        [cafe.clone()]
    );
    // The flag shorthand is the same predicate: `--tag TUI` finds `tui` too.
    assert_eq!(f.keys(&["list", "--tag", "tui"]), [cafe]);
    // A dotted key is an error, not an empty result (yaks-dca5).
    let e = f.fails(&["list", "--where", "engagement.coop=>90"]);
    assert!(e.contains("fields are flat"), "{e}");
    assert!(
        f.fails(&["list", "--where", "novalue"])
            .contains("key=value")
    );
}

#[test]
fn list_kind_lists_any_kind_through_the_same_flags() {
    let (f, [cafe, ..]) = stocked("kind");
    assert_eq!(
        f.keys(&["list", "--kind", "dok", "--where", "renews=<2026-12-01"]),
        ["doks/heat.md"]
    );
    assert_eq!(
        f.keys(&["list", "--kind", "dok", "--type", "topic"]),
        ["doks/topics/vec.md"]
    );
    assert_eq!(
        f.keys(&["list", "--kind", "doks", "--tag", "HVAC"]),
        ["doks/heat.md"]
    );
    assert_eq!(
        f.keys(&["list", "--kind", "yak,dok", "--search", "cafe"]),
        [cafe.as_str(), "doks/heat.md"]
    );
    let sessions = f.json(&["list", "--kind", "session"]);
    assert_eq!(sessions.len(), 2);
    assert!(sessions.iter().all(|s| s["kind"] == "session"));
    // A yak relation never holds for a dok.
    assert!(f.keys(&["list", "--kind", "dok", "--ready"]).is_empty());
    assert!(f.fails(&["list", "--kind", "bogus"]).contains("--kind"));
    let text = f.run(&["list", "--kind", "dok"]);
    assert!(
        // One row (yaks-60ad): path, type, title, tags; unpadded when piped.
        text.contains("  doks/heat.md  appliance  Heat pump  #home #hvac"),
        "{text}"
    );
}

#[test]
fn dok_query_where_is_the_same_tree() {
    let (f, _) = stocked("dokq");
    assert_eq!(
        f.keys(&["dok", "query", "--where", "type=APPLIANCE"]),
        ["doks/heat.md"]
    );
    assert_eq!(
        f.keys(&[
            "dok",
            "query",
            "--type",
            "topic",
            "--where",
            "renews=>2027-01-01"
        ]),
        ["doks/topics/vec.md"]
    );
    let e = f.fails(&["dok", "query", "--where", "engagement.coop=>90"]);
    assert!(e.contains("fields are flat"), "{e}");
    // A map field has no scalar value: `key=` matches, `~` does not.
    assert!(
        f.keys(&["dok", "query", "--where", "engagement=~coop"])
            .is_empty()
    );
}

#[test]
fn search_runs_the_matcher_ranks_and_sees_frontmatter_and_dead_yaks() {
    let (f, [cafe, rank, dead]) = stocked("search");
    assert_eq!(f.keys(&["search", "cafe"]), [cafe.clone()], "accents fold");
    assert_eq!(
        f.keys(&["search", "123"]),
        [cafe.clone()],
        "source: is searched"
    );
    assert_eq!(f.keys(&["search", "source:123"]), [cafe.clone()]);
    assert_eq!(
        f.keys(&["search", "\"when the new row\""]),
        [cafe.clone()],
        "a phrase across a line break"
    );
    assert!(
        f.keys(&["search", "earch"]).is_empty(),
        "no match inside a word"
    );
    assert!(
        f.keys(&["search", "tag:ui"]).is_empty(),
        "a tag scope is equality"
    );
    assert_eq!(f.keys(&["search", "tag:ui-design"]), [rank.clone()]);
    // Dead yaks are found (a lookup), and `-status:dead` drops them.
    let both = f.keys(&["search", "search"]);
    assert!(both.contains(&dead) && both.contains(&rank), "{both:?}");
    assert_eq!(f.keys(&["search", "search -status:dead"]), [rank.clone()]);
    // The id ranks first, ahead of a yak that only mentions it.
    let other = f.create("Follow-up", &["--description", &format!("after {cafe}")]);
    assert_eq!(f.keys(&["search", &cafe]), [cafe.clone(), other]);
    // Other kinds with --kind, yaks first.
    assert_eq!(
        f.keys(&["search", "cafe", "--kind", "yak", "--kind", "dok"]),
        [cafe.as_str(), "doks/heat.md"]
    );
}

#[test]
fn bulk_edits_doks_and_sets_any_yak_field() {
    let (f, [cafe, ..]) = stocked("bulk");
    let dry = f.run(&[
        "bulk",
        "--kind",
        "dok",
        "--type",
        "appliance",
        "--add-tag",
        "warranty",
    ]);
    assert!(
        dry.contains("would update 1 doks") && dry.contains("doks/heat.md"),
        "{dry}"
    );
    assert!(
        f.keys(&["list", "--kind", "dok", "--tag", "warranty"])
            .is_empty()
    );
    f.run(&[
        "bulk",
        "--kind",
        "dok",
        "--type",
        "appliance",
        "--add-tag",
        "warranty",
        "--remove-tag",
        "home",
        "--set",
        "vendor=acme",
        "--commit",
    ]);
    assert_eq!(
        f.keys(&[
            "list",
            "--kind",
            "dok",
            "--where",
            "tags=warranty",
            "--where",
            "vendor=acme",
            "--where",
            "tags=!home"
        ]),
        ["doks/heat.md"]
    );
    // Yaks: `--set`/`--unset` for any non-built-in key.
    f.run(&["bulk", "--tag", "tui", "--set", "area=menu", "--commit"]);
    assert_eq!(f.keys(&["list", "--where", "area=menu"]), [cafe]);
    assert!(
        f.fails(&["bulk", "--tag", "tui", "--set", "status=shorn"])
            .contains("built-in")
    );
    assert!(
        f.fails(&[
            "bulk", "--kind", "session", "--where", "actor=a", "--set", "x=1"
        ])
        .contains("yaks' to write")
    );
    assert!(
        f.fails(&[
            "bulk",
            "--kind",
            "dok",
            "--type",
            "topic",
            "--set-priority",
            "1"
        ])
        .contains("yak edits")
    );
}

#[test]
fn session_list_since_and_where() {
    let (f, _) = stocked("sessions");
    let since = f.keys(&["session", "list", "--since", "2026-11-25"]);
    assert_eq!(since, ["sessions/2026/11/b-28.md"]);
    assert_eq!(
        f.keys(&["session", "list", "--where", "actor=a"]),
        ["sessions/2026/11/a-20.md"]
    );
    assert_eq!(
        f.keys(&["session", "list", "--since", "2026-11-01"]).len(),
        2
    );
    assert!(
        f.fails(&["session", "list", "--since", "soon"])
            .contains("--since")
    );
}
