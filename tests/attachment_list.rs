//! `yaks attachment list` lists through the farm's one lister
//! (`entries`, the TUI's directory view): an attached directory is one entry
//! with a trailing `/`, `--recursive` lists the files below it, and a yak
//! whose only attachment is a directory is not "no attachments".

mod common;
use common::Repo;
use serde_json::Value;

/// A yak whose only attachment is the directory `proj/` (two levels, a dot
/// file, a `.md` and an archive-named file inside).
fn yak_with_dir(r: &Repo) -> String {
    let yak = r.create("Dir yak", "task", None);
    let d = r.dir.join("proj");
    std::fs::create_dir_all(d.join("src/deep")).unwrap();
    std::fs::write(d.join("a.pdf"), "a").unwrap();
    std::fs::write(d.join(".hidden"), "h").unwrap();
    std::fs::write(d.join("notes.md"), "n").unwrap();
    std::fs::write(d.join("src/main.rs"), "m").unwrap();
    std::fs::write(d.join("src/deep/x.txt"), "x").unwrap();
    r.run(&["attach", &yak, "proj"]);
    yak
}

fn lines(s: &str, root: &str) -> Vec<String> {
    s.lines()
        .map(|l| {
            l.strip_prefix(root)
                .unwrap_or(l)
                .trim_start_matches('/')
                .to_string()
        })
        .collect()
}

#[test]
fn a_yak_whose_only_attachment_is_a_directory_lists_it() {
    let r = Repo::new("attlist-dir");
    let yak = yak_with_dir(&r);
    let root = r.run(&["path", &yak]);
    let root = root.trim().trim_end_matches(".md").to_string();

    assert_eq!(
        lines(&r.run(&["attachment", "list", &yak]), &root),
        ["proj/"]
    );
    // Recursive: every file below, the dot file and `.md` of a yak's
    // directory included, as the TUI counts them.
    let all = lines(&r.run(&["attachment", "list", &yak, "-r"]), &root);
    assert_eq!(
        all,
        [
            "proj/src/deep/x.txt",
            "proj/src/main.rs",
            "proj/.hidden",
            "proj/a.pdf",
            "proj/notes.md"
        ]
    );
    // The FILE form takes a directory, and `-r` unfolds just it.
    assert_eq!(
        lines(&r.run(&["attachment", "list", &yak, "proj/"]), &root),
        ["proj/"]
    );
    assert_eq!(
        lines(
            &r.run(&["attachment", "list", &yak, "proj/src", "-r"]),
            &root
        ),
        ["proj/src/deep/x.txt", "proj/src/main.rs"]
    );
    // JSON says which is which.
    let rows: Value =
        serde_json::from_str(&r.run(&["attachment", "list", &yak, "--json"])).unwrap();
    assert_eq!(rows[0]["name"], "proj/");
    assert!(rows[0]["path"].as_str().unwrap().ends_with("/proj/"));
    let rows: Value =
        serde_json::from_str(&r.run(&["attachment", "list", &yak, "-r", "--json"])).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 5);
    assert!(
        rows.as_array()
            .unwrap()
            .iter()
            .all(|r| !r["name"].as_str().unwrap().ends_with('/'))
    );
    assert_eq!(rows[0]["name"], "proj/src/deep/x.txt");
}

#[test]
fn beside_a_dok_its_markdown_documents_are_not_attachments() {
    let r = Repo::new("attlist-dok");
    r.run(&["dok", "new", "doks/d1.md", "--title", "D one"]);
    let doc = "doks/d1.md";
    let root = r.run(&["path", doc]);
    let dok_dir = std::path::PathBuf::from(root.trim().trim_end_matches(".md"));
    std::fs::create_dir_all(dok_dir.join("sub")).unwrap();
    std::fs::create_dir_all(dok_dir.join("only-docs")).unwrap();
    std::fs::write(dok_dir.join("sub/p.png"), "p").unwrap();
    std::fs::write(dok_dir.join("sub/more.md"), "m").unwrap();
    std::fs::write(dok_dir.join("only-docs/other.md"), "o").unwrap();
    std::fs::write(dok_dir.join("child.md"), "c").unwrap();
    std::fs::write(dok_dir.join("top.png"), "t").unwrap();
    let out = r.run(&["attachment", "list", doc]);
    let names: Vec<&str> = out
        .lines()
        .map(|l| l.rsplit("d1/").next().unwrap())
        .collect();
    assert_eq!(names, ["sub/", "top.png"]);
    let out = r.run(&["attachment", "list", doc, "-r"]);
    let names: Vec<&str> = out
        .lines()
        .map(|l| l.rsplit("d1/").next().unwrap())
        .collect();
    assert_eq!(names, ["sub/p.png", "top.png"]);
}

/// A file inside an attached directory promotes to a source (yaks-eaee): by
/// its name below the attachment directory or by the absolute path `list`
/// prints; the directories it empties go; a directory is refused by name.
#[test]
fn a_nested_attachment_promotes_by_name_or_by_its_listed_path() {
    let r = Repo::new("attlist-promote");
    r.run(&["dok", "new", "doks/p.md", "--title", "P"]);
    let doc = "doks/p.md";
    let root = r.run(&["path", doc]);
    let dir = std::path::PathBuf::from(root.trim().trim_end_matches(".md"));
    std::fs::create_dir_all(dir.join("hoa/Board")).unwrap();
    std::fs::create_dir_all(dir.join("hoa/Gov")).unwrap();
    std::fs::write(dir.join("hoa/Board/minutes.pdf"), "m").unwrap();
    std::fs::write(dir.join("hoa/Gov/aoi.pdf"), "a").unwrap();

    let out = r.cmd(&["attachment", "promote", doc, "hoa/"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("is an attached directory"), "{err}");

    let out = r.run(&["attachment", "promote", doc, "hoa/Board/minutes.pdf"]);
    assert!(out.contains("-> sources/"), "{out}");
    assert!(
        !dir.join("hoa/Board").exists(),
        "emptied directory left behind"
    );
    assert!(dir.join("hoa/Gov/aoi.pdf").exists());

    let listed = r.run(&["attachment", "list", doc, "-r"]);
    let abs = listed.trim();
    assert!(abs.ends_with("hoa/Gov/aoi.pdf"), "{abs}");
    r.run(&["attachment", "promote", doc, abs]);
    assert!(!dir.exists(), "the emptied attachment directory goes too");
    let sources = r.run(&["source", "list"]);
    assert!(
        sources.contains("minutes.pdf") && sources.contains("aoi.pdf"),
        "{sources}"
    );
}
