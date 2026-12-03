//! Verbs on any address (yaks-f30c): `show`, `update`, `mv`, `refs`, `path`,
//! `attach` and `attachment list|rename|promote` take a yak id or a farm
//! document's path, through the real binary; each kind's refusals, and the old
//! spellings (`dok show`, `dok set`, `rename`, `rename-attachment`,
//! `promote`, `attachment <id>`) still work.

mod common;
use assert_cmd::Command;
use serde_json::Value;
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

const SESSION: &str = "sessions/2026/11/tester-2026-11-27-1200-s.md";
const SOURCE: &str = "sources/2026/11/2026-11-27-abcd1234-s.md";
const SOURCE_ID: &str = "sources/2026/11/2026-11-27-abcd1234";

impl Farm {
    fn new(tag: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-addr-{tag}-{}", std::process::id()));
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
            "{args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn fails(&self, args: &[&str]) -> String {
        let out = self.cmd(args);
        assert!(!out.status.success(), "{args:?} should fail");
        String::from_utf8(out.stderr).unwrap()
    }

    fn root(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).trim())
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root().join(rel)).unwrap()
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn create(&self, title: &str, extra: &[&str]) -> String {
        let mut a = vec!["create", title, "--json"];
        a.extend_from_slice(extra);
        let v: Value = serde_json::from_str(&self.run(&a)).unwrap();
        v["id"].as_str().unwrap().to_string()
    }

    /// A dok, a session note and a source, each linked from a yak.
    fn every_kind(&self) -> String {
        self.run(&["dok", "new", "doks/a.md", "--title", "A", "--body", "Body."]);
        self.write(
            SESSION,
            "---\ntype: session-review\ntitle: S\nsource: session-note\n---\n\n## Summary\n\nx\n",
        );
        self.write(SOURCE, "---\ntype: source\ntitle: Src\n---\n\ntext\n");
        self.create(
            "Links",
            &[
                "--description",
                &format!("[a](/doks/a.md) [s](/{SESSION}) [r](/{SOURCE_ID})"),
            ],
        )
    }

    fn file(&self, name: &str) -> String {
        let p = self.dir.join(name);
        std::fs::write(&p, name).unwrap();
        p.to_string_lossy().into_owned()
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
    }
}

fn has(text: &str, want: &str) {
    assert!(text.contains(want), "missing {want:?} in:\n{text}");
}

#[test]
fn show_path_and_refs_take_every_kind() {
    let f = Farm::new("read");
    let y = f.every_kind();
    let root = f.root();
    // Each document by its farm path; the source by its bare id too.
    for (arg, rel, title) in [
        ("doks/a.md", "doks/a.md", "A"),
        ("/doks/a.md", "doks/a.md", "A"),
        (SESSION, SESSION, "S"),
        (SOURCE_ID, SOURCE, "Src"),
    ] {
        let out = f.cmd(&["show", arg]);
        assert!(out.status.success(), "show {arg}");
        has(
            &String::from_utf8_lossy(&out.stdout),
            &format!("title: {title}"),
        );
        has(&String::from_utf8_lossy(&out.stderr), "hash: ");
        let v: Value = serde_json::from_str(&f.run(&["show", arg, "--json"])).unwrap();
        assert_eq!(v["path"], rel, "{arg}");
        assert_eq!(v["title"], title);
        assert_eq!(v["hash"].as_str().unwrap().len(), 12);
        assert_eq!(
            f.run(&["path", arg]).trim(),
            root.join(rel).to_string_lossy()
        );
        let incoming = f.run(&["refs", arg, "--incoming"]);
        has(&incoming, &y);
    }
    // A yak by its id and by its file.
    let yak_file = format!("/{}", yp(&y));
    has(&f.run(&["show", &yak_file]), "title:    Links");
    has(&f.run(&["refs", &yak_file]), &format!("{y}  Links"));
    assert_eq!(
        f.run(&["path", &y, "doks/a.md"]).lines().count(),
        2,
        "ids and paths mix"
    );
    // A missing document, and a path no kind owns.
    has(&f.fails(&["show", "doks/none.md"]), "no dok doks/none.md");
    has(&f.fails(&["path", "doks/none.md"]), "no such document");
    has(
        &f.fails(&["show", "schemas/yak.md"]),
        "not a yak id or the farm path of a document",
    );
    // The old spelling.
    let out = f.cmd(&["dok", "show", "doks/a.md"]);
    assert!(out.status.success());
    has(&String::from_utf8_lossy(&out.stdout), "title: A");
}

#[test]
fn update_on_a_dok_is_dok_set() {
    let f = Farm::new("update");
    f.every_kind();
    has(
        &f.run(&[
            "update",
            "doks/a.md",
            "--title",
            "A2",
            "--type",
            "topic",
            "--add-tag",
            "cli",
            "--set",
            "owner=me",
        ]),
        "Updated doks/a.md",
    );
    let text = f.read("doks/a.md");
    for want in ["title: A2", "type: topic", "- cli", "owner: me", "Body."] {
        has(&text, want);
    }
    f.run(&["update", "doks/a.md", "--old", "Body.", "--new", "Edited."]);
    has(&f.read("doks/a.md"), "Edited.");
    // `--description` is the whole body of a dok; the hash chains.
    let out = f.run(&["update", "doks/a.md", "--description", "New body."]);
    let hash = out.lines().find_map(|l| l.strip_prefix("hash: ")).unwrap();
    f.run(&[
        "update",
        "doks/a.md",
        "--if-hash",
        hash,
        "--unset",
        "owner",
        "--remove-tag",
        "cli",
    ]);
    let text = f.read("doks/a.md");
    assert!(
        !text.contains("owner") && !text.contains("Edited."),
        "{text}"
    );
    has(&text, "New body.");
    has(
        &f.fails(&["update", "doks/a.md", "--if-hash", hash, "--set", "x=1"]),
        "changed since it was read",
    );
    // The old spelling.
    has(
        &f.run(&["dok", "set", "doks/a.md", "--body", "Via dok set."]),
        "hash: ",
    );
    has(&f.read("doks/a.md"), "Via dok set.");
}

#[test]
fn update_refuses_flags_of_the_other_kind() {
    let f = Farm::new("refuse");
    let y = f.every_kind();
    for flags in [
        &["--priority", "1"][..],
        &["--due", "+1d"],
        &["--pr", "https://x/pull/1"],
    ] {
        let mut a = vec!["update", "doks/a.md"];
        a.extend_from_slice(flags);
        has(&f.fails(&a), &format!("{} is for a yak", flags[0]));
    }
    has(
        &f.fails(&["update", &y, "--old", "a", "--new", "b"]),
        "--old, --new are for a dok, not a yak",
    );
    has(
        &f.fails(&["update", &y, "--if-hash", "abc"]),
        "--if-hash is for a dok",
    );
    has(
        &f.fails(&["update", SESSION, "--set", "x=1"]),
        "a session note is written by yaks",
    );
    // A session note has no note log; a dok has (`tests/dok_notes.rs`).
    has(
        &f.fails(&["update", SESSION, "--note", "x"]),
        "a session note is written by yaks",
    );
    has(
        &f.fails(&["update", SOURCE_ID, "--set", "x=1"]),
        "`source set` corrects its title",
    );
    has(
        &f.fails(&["update", &y, "doks/a.md", "--set", "x=1"]),
        "one document at a time",
    );
    // Nothing was written by any of them.
    assert!(!f.read("doks/a.md").contains("x: "));
}

#[test]
fn mv_moves_a_dok_and_renames_a_yak() {
    let f = Farm::new("mv");
    let y = f.every_kind();
    has(
        &f.run(&["mv", "doks/a.md", "doks/b.md"]),
        "Moved doks/a.md -> doks/b.md",
    );
    has(&f.run(&["show", &y]), "[a](/doks/b.md)");
    has(&f.run(&["mv", &y, "yak-0001"]), "yak-0001");
    has(&f.run(&["show", "yak-0001"]), "title:    Links");
    // `rename` is the old spelling.
    has(&f.run(&["rename", "yak-0001", "yak-0002"]), "yak-0002");
    assert!(f.cmd(&["show", "yak-0001"]).status.code() == Some(1));
    for doc in [SESSION, SOURCE_ID] {
        has(
            &f.fails(&["mv", doc, "doks/c.md"]),
            "keeps the path yaks gave it",
        );
    }
}

#[test]
fn attachments_on_a_dok_and_a_session_note() {
    let f = Farm::new("attach");
    let y = f.every_kind();
    let shot = f.file("shot.png");
    let log = f.file("build.log");
    for doc in ["doks/a.md", SESSION] {
        f.run(&["attach", doc, &shot, &log]);
        let dir = doc.strip_suffix(".md").unwrap();
        let listed = f.run(&["attachment", "list", doc]);
        assert_eq!(listed.lines().count(), 2, "{listed}");
        has(&listed, &format!("{dir}/shot.png"));
        // The old spelling lists the same.
        assert_eq!(f.run(&["attachment", doc]), listed);

        has(
            &f.run(&["attachment", "rename", doc, "shot.png", "login"]),
            &format!("renamed shot.png -> login.png on {doc}"),
        );
        let name = dir.rsplit('/').next().unwrap();
        let text = f.read(doc);
        has(&text, &format!("![login]({name}/login.png)"));
        assert!(!text.contains("shot.png"), "{text}");
        assert!(f.root().join(dir).join("login.png").is_file());

        has(
            &f.fails(&["attachment", "rename", doc, "login.png", "notes.md"]),
            "would read as another document",
        );
        has(
            &f.run(&["attachment", "promote", doc, "build.log"]),
            "-> sources/",
        );
        let text = f.read(doc);
        has(&text, "](/sources/");
        assert!(!f.root().join(dir).join("build.log").exists());
        assert_eq!(f.run(&["attachment", "list", doc]).lines().count(), 1);
    }
    // A dok's attachment is never markdown, so `--dok` is refused.
    f.run(&["attach", "doks/a.md", &log]);
    has(
        &f.fails(&[
            "attachment",
            "promote",
            "doks/a.md",
            "build.log",
            "--dok",
            "doks/b.md",
        ]),
        "only a markdown attachment becomes a dok",
    );
    // A source has none.
    for args in [
        vec!["attach", SOURCE_ID, &log],
        vec!["attachment", "list", SOURCE_ID],
        vec!["attachment", "rename", SOURCE_ID, "a", "b"],
        vec!["attachment", "promote", SOURCE_ID, "a"],
    ] {
        has(&f.fails(&args), "a source has no attachments");
    }
    // A dok with no attachments says so, and exits 1.
    f.run(&["dok", "new", "doks/empty.md"]);
    has(
        &f.fails(&["attachment", "list", "doks/empty.md"]),
        "no attachments on doks/empty.md",
    );
    has(
        &f.fails(&["attachment", "list", "doks/none.md"]),
        "no such dok: doks/none.md",
    );
    // The yak's own attachments, and the old spellings on it.
    f.run(&["attach", &y, &shot]);
    has(&f.run(&["attachment", "list", &y]), "shot.png");
    has(
        &f.run(&["rename-attachment", &y, "shot.png", "s2"]),
        "renamed shot.png -> s2.png",
    );
    has(&f.run(&["promote", &format!("{y}/s2.png")]), "-> sources/");
    has(&f.fails(&["attachment"]), "name a subcommand");
}
