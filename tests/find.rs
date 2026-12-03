//! `yaks find` through the real binary (yaks-bdcb): each kind, `--scope`,
//! `--kind`, `--json`, `--regex`, exit codes, and that binary files are skipped.

mod common;
use assert_cmd::Command;
use serde_json::Value;
use std::path::PathBuf;

struct Farm {
    dir: PathBuf,
}

impl Farm {
    fn new(tag: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-find-{tag}-{}", std::process::id()));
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

    fn root(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).trim())
    }

    fn put(&self, rel: &str, bytes: &[u8]) {
        let p = self.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }

    /// `find` with `args`, as `(exit code, stdout)`.
    fn find(&self, args: &[&str]) -> (i32, String) {
        let mut a = vec!["find"];
        a.extend_from_slice(args);
        let out = self.cmd(&a);
        (
            out.status.code().unwrap(),
            String::from_utf8(out.stdout).unwrap(),
        )
    }

    fn find_json(&self, args: &[&str]) -> Vec<Value> {
        let mut a = args.to_vec();
        a.push("--json");
        let (_, out) = self.find(&a);
        serde_json::from_str::<Value>(&out)
            .unwrap()
            .as_array()
            .unwrap()
            .clone()
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
    }
}

fn paths(hits: &[Value]) -> Vec<String> {
    let mut v: Vec<String> = hits
        .iter()
        .map(|h| h["path"].as_str().unwrap().to_string())
        .collect();
    v.dedup();
    v
}

/// A farm with one thing of each kind that mentions "quokka", plus decoys.
fn stocked(tag: &str) -> (Farm, String) {
    let f = Farm::new(tag);
    let out = f.run(&[
        "create",
        "Zoo census",
        "--description",
        "Count the quokka herd.",
        "--json",
    ]);
    let id = serde_json::from_str::<Value>(&out).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    f.run(&["update", &id, "--note", "Saw a Quokka by the gate."]);
    f.put(
        "doks/topics/marsupials.md",
        b"---\ntype: topic\ntitle: Marsupials\ntags: [quokka-facts]\n---\n\n# Marsupials\n\nThe quokka smiles.\n",
    );
    f.put(
        "web/doks/field-notes.md",
        b"---\ntitle: Field notes\n---\nNothing here but the QUOKKA.\n",
    );
    // One file: the frontmatter is the provenance (lines 1-4), the body the text.
    f.put(
        "sources/2026/01/2026-01-01-aaaaaaaa.md",
        b"---\ntitle: Animal almanac\nmedia_type: text/html\n---\nChapter one.\nQuokkas live on Rottnest.\n",
    );
    f.put(
        "sessions/2026/chat.md",
        b"---\ntitle: Zoo chat\n---\nwe talked about a quokka\n",
    );
    (f, id)
}

#[test]
fn finds_each_kind_with_path_line_and_title() {
    let (f, id) = stocked("kinds");
    let (code, out) = f.find(&["quokka"]);
    assert_eq!(code, 0);
    let ypath = format!("yak/yaks/{}/{id}.md", &id[4..6]);
    // Group headers carry the title; match lines are `path:line: text`.
    assert!(out.contains(&format!("{ypath}  Zoo census\n")), "{out}");
    assert!(
        out.contains(&format!("{ypath}:")) && out.contains("Count the quokka herd."),
        "{out}"
    );
    assert!(out.contains("Saw a Quokka by the gate."), "{out}");
    assert!(
        out.contains("doks/topics/marsupials.md  Marsupials\n"),
        "{out}"
    );
    assert!(
        out.contains("doks/topics/marsupials.md:4: tags: [quokka-facts]"),
        "{out}"
    );
    assert!(
        out.contains("doks/topics/marsupials.md:9: The quokka smiles."),
        "{out}"
    );
    assert!(
        out.contains("web/doks/field-notes.md:4: Nothing here but the QUOKKA."),
        "{out}"
    );
    // Whole words: `quokka` is not `Quokkas` (`find quokkas` finds it).
    assert!(!out.contains("Quokkas live on Rottnest."), "{out}");
    let (_, plural) = f.find(&["quokkas"]);
    assert!(
        plural.contains("sources/2026/01/2026-01-01-aaaaaaaa.md  Animal almanac\n")
            && plural
                .contains("sources/2026/01/2026-01-01-aaaaaaaa.md:6: Quokkas live on Rottnest."),
        "{plural}"
    );
    assert!(out.contains("sessions/2026/chat.md  Zoo chat\n"), "{out}");
    assert!(
        out.contains("sessions/2026/chat.md:4: we talked about a quokka"),
        "{out}"
    );
    // A file with several matches is one group: its header appears once.
    assert_eq!(out.matches(&format!("{ypath}  ")).count(), 1, "{out}");
}

#[test]
fn json_has_kind_path_title_line_text() {
    let (f, id) = stocked("json");
    let hits = f.find_json(&["quokka"]);
    let h = hits
        .iter()
        .find(|h| h["path"] == "sessions/2026/chat.md")
        .unwrap();
    // `kind` is the document's (singular); `found_in` the old `kind`, kept a release.
    assert_eq!(h["kind"], "session");
    assert_eq!(h["found_in"], "sessions");
    assert_eq!(h["title"], "Zoo chat");
    assert_eq!(h["line"], 4);
    assert_eq!(h["text"], "we talked about a quokka");
    let kinds: Vec<&str> = hits
        .iter()
        .map(|h| h["found_in"].as_str().unwrap())
        .collect();
    for k in ["yaks", "doks", "sessions"] {
        assert!(kinds.contains(&k), "{k} missing: {kinds:?}");
    }
    let y = hits.iter().find(|h| h["found_in"] == "yaks").unwrap();
    assert_eq!(y["kind"], "yak");
    assert_eq!(y["id"], id.as_str());
    assert_eq!(y["path"], format!("yak/yaks/{}/{id}.md", &id[4..6]));
    assert_eq!(y["title"], "Zoo census");
}

#[test]
fn kind_flag_limits_what_is_searched() {
    let (f, _) = stocked("kindflag");
    for (kind, only) in [
        ("doks", "doks"),
        ("sources", "sources"),
        ("sessions", "sessions"),
        ("yaks", "yaks"),
    ] {
        let hits = f
            .find_json(&["quokka quokkas", "--kind", kind])
            .into_iter()
            .chain(f.find_json(&["quokka", "--kind", kind]))
            .chain(f.find_json(&["quokkas", "--kind", kind]))
            .collect::<Vec<_>>();
        assert!(!hits.is_empty(), "{kind}");
        assert!(
            hits.iter().all(|h| h["found_in"] == only),
            "{kind}: {hits:?}"
        );
    }
    let two = f.find_json(&["quokka", "--kind", "doks", "--kind", "sessions"]);
    assert!(
        two.iter()
            .all(|h| h["found_in"] == "doks" || h["found_in"] == "sessions")
    );
    assert!(
        two.iter().any(|h| h["found_in"] == "doks")
            && two.iter().any(|h| h["found_in"] == "sessions")
    );
    assert!(
        !f.cmd(&["find", "quokka", "--kind", "bogus"])
            .status
            .success()
    );
}

#[test]
fn path_keeps_whole_path_segments() {
    let (f, _) = stocked("scope");
    assert_eq!(
        paths(&f.find_json(&["quokka", "--path", "doks"])),
        ["doks/topics/marsupials.md"]
    );
    assert_eq!(
        paths(&f.find_json(&["quokka", "--path", "doks/topics"])),
        ["doks/topics/marsupials.md"]
    );
    // Whole segments, as `path:` in a query: a partial name is no match.
    assert_eq!(f.find(&["quokka", "--path", "doks/topics/marsu"]).0, 1);
    assert_eq!(
        paths(&f.find_json(&["quokka", "--scope", "web"])),
        ["web/doks/field-notes.md"]
    );
    // A directory name is not a bare string prefix: `we` is not `web`.
    assert_eq!(f.find(&["quokka", "--scope", "we"]).0, 1);
    let two = paths(&f.find_json(&["quokka", "--scope", "web", "--scope", "sessions"]));
    assert_eq!(two, ["web/doks/field-notes.md", "sessions/2026/chat.md"]);
    assert_eq!(f.find(&["quokka", "--scope", "nothing/here"]).0, 1);
}

#[test]
fn case_is_ignored_unless_asked() {
    let (f, _) = stocked("case");
    let loose = f.find_json(&["QUOKKA", "--kind", "doks"]);
    assert_eq!(loose.len(), 3);
    let exact = f.find_json(&["QUOKKA", "--kind", "doks", "--case-sensitive"]);
    assert_eq!(paths(&exact), ["web/doks/field-notes.md"]);
    assert_eq!(f.find(&["quokka", "-i", "--kind", "doks"]).0, 0);
}

#[test]
fn regex_is_opt_in() {
    let (f, _) = stocked("regex");
    // Without --regex the pattern is a text query: `quokka.*smiles` is the
    // phrase "quokka smiles", and `quokka.*rottnest` is not one.
    assert_eq!(
        paths(&f.find_json(&["quokka.*smiles"])),
        ["doks/topics/marsupials.md"]
    );
    assert_eq!(f.find(&["quokkas.*rottnest"]).0, 1);
    let hits = f.find_json(&["quokka.*smiles", "--regex"]);
    assert_eq!(paths(&hits), ["doks/topics/marsupials.md"]);
    let hits = f.find_json(&["^quokkas?\\b", "--regex", "--kind", "sources"]);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0]["line"], 6);
    let out = f.cmd(&["find", "(", "--regex"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("invalid pattern"));
}

#[test]
fn exit_one_without_a_match_and_empty_json_array() {
    let (f, _) = stocked("none");
    let (code, out) = f.find(&["no-such-text-anywhere"]);
    assert_eq!((code, out.as_str()), (1, ""));
    let (code, out) = f.find(&["no-such-text-anywhere", "--json"]);
    assert_eq!((code, out.trim()), (1, "[]"));
}

#[test]
fn binary_files_and_originals_are_skipped() {
    let (f, _) = stocked("binary");
    // The original of a source and a binary `.md` hold the text, but are not searched.
    f.put(
        "sources/2026/01/2026-01-01-aaaaaaaa/original.html",
        b"<p>needle-in-original</p>",
    );
    f.put(
        "sources/2026/01/2026-01-01-aaaaaaaa/original.pdf",
        b"%PDF needle-in-original\0\x01\x02",
    );
    f.put(
        "sources/2026/01/2026-01-01-bbbbbbbb.md",
        b"---\ntitle: Blob\n---\nneedle-in-original\0binary",
    );
    f.put("doks/blob.md", b"needle-in-original \xff\xfe not utf-8");
    f.put("sessions/raw.md", b"needle-in-original\0");
    assert_eq!(f.find(&["needle-in-original"]).0, 1);
}

/// yaks-e83f: a directory source's tree sits beside its file, and `find`
/// searches the text files in it where they lie (no joined copy), under the
/// source's own title; a non-text file in the tree is skipped.
#[test]
fn a_directory_sources_tree_is_searched_in_place() {
    let (f, _) = stocked("tree");
    f.put(
        "sources/2026/02/2026-02-02-cccccccc.md",
        b"---\ntitle: Zoo repo\nfile_count: 2\n---\n\nThe saved tree.\n",
    );
    f.put(
        "sources/2026/02/2026-02-02-cccccccc/src/zoo.rs",
        b"// needle-in-tree\nfn main() {}\n",
    );
    f.put(
        "sources/2026/02/2026-02-02-cccccccc/logo.png",
        b"\x89PNG needle-in-tree",
    );
    let hits = f.find_json(&["needle-in-tree"]);
    assert_eq!(
        paths(&hits),
        ["sources/2026/02/2026-02-02-cccccccc/src/zoo.rs"]
    );
    assert_eq!(hits[0]["kind"], "source");
    assert_eq!(hits[0]["found_in"], "sources");
    assert_eq!(hits[0]["title"], "Zoo repo");
    assert_eq!(hits[0]["line"], 1);
}

#[test]
fn sessions_is_a_reserved_herd_name() {
    let f = Farm::new("reserved");
    let out = f.cmd(&["create", "x", "--herd", "sessions"]);
    assert!(!out.status.success());
    // And a `sessions/` directory is never read as a herd, so its markdown is
    // not a yak even with a `yaks/` inside.
    f.put(
        "sessions/yaks/sessions-0001.md",
        b"---\nid: sessions-0001\ntitle: Not a yak\n---\nneedle\n",
    );
    let hits = f.find_json(&["needle"]);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0]["kind"], "session");
    assert_eq!(hits[0]["found_in"], "sessions");
    assert!(!f.run(&["list", "--json"]).contains("sessions-0001"));
}
