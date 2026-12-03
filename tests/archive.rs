//! `yaks archive` and `yaks unarchive` through the real binary (yaks-d0e8):
//! items move under `.archive/` in one commit, links among them follow,
//! links from live documents are removed, and the archive is out of `find`,
//! `dok list` and `check` but still read by `peek` and `doctor`.

mod common;
use assert_cmd::Command;
use std::path::PathBuf;

struct Farm {
    dir: PathBuf,
}

impl Farm {
    fn new(tag: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-archive-{tag}-{}", std::process::id()));
        common::cleanup(&dir);
        common::git_init(&dir);
        let f = Farm { dir };
        f.run(&["init", "--no-skills"]);
        f
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::cargo_bin("yaks").unwrap();
        c.current_dir(&self.dir)
            .env("XDG_DATA_HOME", common::data_home(&self.dir))
            .env("XDG_CACHE_HOME", common::cache_home(&self.dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .args(args);
        c
    }

    fn run(&self, args: &[&str]) -> String {
        let out = self.cmd(args).output().unwrap();
        assert!(
            out.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn fails(&self, args: &[&str]) -> String {
        let out = self.cmd(args).output().unwrap();
        assert!(!out.status.success(), "{args:?} should fail");
        String::from_utf8(out.stderr).unwrap()
    }

    fn root(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).trim())
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
    }

    fn exists(&self, rel: &str) -> bool {
        self.root().join(rel).exists()
    }

    fn git(&self, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(self.root())
            .args(args)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    }

    /// Save `text` as a source; returns its file stem (`<id>-<slug>`).
    fn source(&self, name: &str, text: &str, title: &str) -> String {
        let file = self.dir.join(name);
        std::fs::write(&file, text).unwrap();
        let out = self.run(&["source", "add", file.to_str().unwrap(), "--title", title]);
        let path = out.trim().rsplit(' ').next().unwrap().to_string();
        path.rsplit('/')
            .next()
            .unwrap()
            .trim_end_matches(".md")
            .to_string()
    }

    fn dok(&self, path: &str, body: &str, extra: &[&str]) {
        let mut a = vec!["dok", "new", path, "--set", "description=d", "--body", body];
        a.extend_from_slice(extra);
        self.run(&a);
    }
}

fn id_of(stem: &str) -> &str {
    &stem[..19]
}

/// `sources/YYYY/MM`, the month directory of the source named `name`.
fn month(name: &str) -> String {
    format!("sources/{}/{}", &name[..4], &name[5..7])
}

#[test]
fn a_batch_moves_in_one_commit_and_only_live_links_are_removed() {
    let f = Farm::new("batch");
    let src = f.source("z.txt", "zebra stripes\n", "Zebra notes");
    f.dok(
        "doks/topics/old.md",
        "See [other](/doks/topics/other.md), [keep](/doks/topics/keep.md) and ![s](old/shot.png).",
        &[],
    );
    std::fs::create_dir_all(f.root().join("doks/topics/old")).unwrap();
    std::fs::write(f.root().join("doks/topics/old/shot.png"), b"png").unwrap();
    f.dok("doks/topics/other.md", "Back to [old](old.md).", &[]);
    let sources = format!(
        "sources=[{}/{src}.md, sources/2026/01/{}.md]",
        month(&src),
        "2026-01-01-00000000"
    );
    f.dok(
        "doks/topics/keep.md",
        &format!(
            "Keep [old](/doks/topics/old.md), [z](/{}/{}), [pin](/doks/topics/old.md@abcdef1); prose doks/topics/old.md.",
            month(&src),
            id_of(&src)
        ),
        &["--set", &sources],
    );
    f.run(&[
        "create",
        "a yak",
        "--description",
        "[old](/doks/topics/old.md) here",
    ]);
    f.run(&["commit", "-m", "setup"]);
    let before = f.git(&["rev-list", "--count", "HEAD"]);

    let dry = f.run(&[
        "archive",
        "doks/topics/old.md",
        "doks/topics/other.md",
        id_of(&src),
        "--dry-run",
    ]);
    assert!(
        dry.contains("Would archive doks/topics/old.md -> .archive/doks/topics/old.md"),
        "{dry}"
    );
    assert!(f.exists("doks/topics/old.md"), "a dry run moves nothing");

    let out = f.run(&[
        "archive",
        "doks/topics/old.md",
        "doks/topics/other.md",
        id_of(&src),
    ]);
    assert!(
        out.contains("still names an archived item in plain text"),
        "{out}"
    );
    let after = f.git(&["rev-list", "--count", "HEAD"]);
    assert_eq!(
        after.trim().parse::<u32>().unwrap(),
        before.trim().parse::<u32>().unwrap() + 1,
        "one commit for the batch"
    );
    assert_eq!(
        f.git(&["status", "--porcelain"]),
        "",
        "nothing left uncommitted"
    );

    // Moved, with the attachment directory and the source.
    assert!(!f.exists("doks/topics/old.md"));
    assert!(f.exists(".archive/doks/topics/old/shot.png"));
    assert!(f.exists(&format!(".archive/{}/{src}.md", month(&src))));

    // Inside the batch, links follow; links out to live doks stay.
    let old = f.read(".archive/doks/topics/old.md");
    assert!(
        old.contains("[other](/.archive/doks/topics/other.md)"),
        "{old}"
    );
    assert!(old.contains("[keep](/doks/topics/keep.md)"), "{old}");
    assert!(old.contains("![s](old/shot.png)"), "{old}");
    assert!(
        f.read(".archive/doks/topics/other.md")
            .contains("[old](old.md)")
    );

    // From live documents, links (pinned too) and frontmatter entries go;
    // text and other entries stay.
    let keep = f.read("doks/topics/keep.md");
    assert!(
        keep.contains("Keep old, z, pin; prose doks/topics/old.md."),
        "{keep}"
    );
    assert!(
        keep.contains("sources:\n- sources/2026/01/2026-01-01-00000000.md\n---"),
        "{keep}"
    );
    let yak = f.run(&["list", "--json"]);
    let id = yak
        .split("\"id\":")
        .nth(1)
        .unwrap()
        .split('"')
        .nth(1)
        .unwrap()
        .to_string();
    assert!(f.run(&["show", &id]).contains("old here"));

    // Out of the knowledge, still reachable.
    let found = f.cmd(&["find", "zebra"]).output().unwrap();
    assert!(String::from_utf8_lossy(&found.stdout).trim().is_empty());
    assert!(!f.run(&["dok", "list"]).contains("old.md"));
    assert!(
        f.run(&["peek", "/.archive/doks/topics/old.md"])
            .contains("See [other]")
    );
    assert!(f.run(&["doctor"]).contains("All clear"));
}

#[test]
fn unarchive_restores_and_check_flags_a_live_link_into_the_archive() {
    let f = Farm::new("restore");
    let src = f.source("z.txt", "zebra\n", "Zebra notes");
    f.dok("doks/topics/a.md", "To [b](/doks/topics/b.md).", &[]);
    f.dok("doks/topics/b.md", "To [a](/doks/topics/a.md).", &[]);
    f.run(&["archive", "doks/topics/a.md", "doks/topics/b.md", &src]);

    f.run(&["unarchive", ".archive/doks/topics/b.md", id_of(&src)]);
    assert!(f.exists("doks/topics/b.md"));
    assert!(f.exists(&format!("{}/{src}.md", month(&src))));
    // b is live again and a is still archived: b's link to it is removed.
    assert!(f.read("doks/topics/b.md").contains("To a."));
    // a, still archived, follows b back.
    assert!(
        f.read(".archive/doks/topics/a.md")
            .contains("[b](/doks/topics/b.md)")
    );
    assert!(f.run(&["find", "zebra"]).contains("Zebra notes"));

    // A hand-written live link into the archive is a check finding.
    std::fs::write(
        f.root().join("doks/topics/b.md"),
        "---\ntype: note\ntitle: B\ndescription: d\n---\n\nTo [a](/.archive/doks/topics/a.md).\n",
    )
    .unwrap();
    let out = f.cmd(&["check"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("doks/topics/b.md:L1: (/.archive/doks/topics/a.md) is archived"),
        "{text}"
    );
}

#[test]
fn refusals_name_what_is_wrong() {
    let f = Farm::new("refuse");
    f.dok("doks/topics/a.md", "a", &[]);
    assert!(
        f.fails(&["archive", "doks/topics/nope.md"])
            .contains("no such dok")
    );
    assert!(
        f.fails(&["archive", "README.md"])
            .contains("not a dok or a source")
    );
    f.run(&["archive", "doks/topics/a.md"]);
    assert!(
        f.fails(&["archive", ".archive/doks/topics/a.md"])
            .contains("already archived")
    );
    assert!(
        f.fails(&["unarchive", "doks/topics/zz.md"])
            .contains("nothing archived")
    );
}
