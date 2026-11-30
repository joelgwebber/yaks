//! Notes on doks (yaks-e052, design `/doks/design/one-document-model.md`
//! section 7): the note log is a capability a dok has as a yak does, so
//! `update <dok> --note` appends, `--description` keeps the notes, `show
//! --json` lists them, the merge driver unions two machines' notes, and a
//! note anchor resolves and survives `mv`.

mod common;
use common::Repo;
use serde_json::Value;

fn farm(tag: &str) -> Repo {
    let r = Repo::new(&format!("dknotes-{tag}"));
    r.run(&[
        "dok",
        "new",
        "doks/design/x.md",
        "--title",
        "X",
        "--description",
        "Intro text.",
    ]);
    r
}

fn fails(r: &Repo, args: &[&str]) -> String {
    let out = r.cmd(args);
    assert!(!out.status.success(), "{args:?} should fail");
    String::from_utf8(out.stderr).unwrap()
}

fn show(r: &Repo, path: &str) -> Value {
    serde_json::from_str(&r.run(&["show", path, "--json"])).unwrap()
}

fn root_file(r: &Repo, rel: &str) -> String {
    let root = r.run(&["path"]);
    std::fs::read_to_string(std::path::Path::new(root.trim()).join(rel)).unwrap()
}

#[test]
fn update_appends_notes_with_meta_and_show_json_lists_them() {
    let r = farm("append");
    let out = r.run(&[
        "update",
        "doks/design/x.md",
        "--note",
        "first review",
        "--meta",
        "kind=review",
    ]);
    assert!(out.contains("Updated doks/design/x.md"), "{out}");
    assert!(out.contains("hash: "), "{out}");
    r.run(&["update", "doks/design/x.md", "--note", "second"]);
    let v = show(&r, "doks/design/x.md");
    let notes = v["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 2, "{v}");
    assert_eq!(notes[0]["text"], "first review");
    assert_eq!(notes[0]["actor"], "tester");
    assert_eq!(notes[0]["meta"]["kind"], "review");
    assert_eq!(notes[1]["text"], "second");
    // The file is the one note format: a `####` heading and an italic line.
    let text = root_file(&r, "doks/design/x.md");
    assert!(text.contains("\n#### 20"), "{text}");
    assert!(text.contains("*tester · kind: review*"), "{text}");
    // A dok with no notes lists none.
    r.run(&["dok", "new", "doks/plain.md", "--description", "Plain."]);
    assert!(show(&r, "doks/plain.md").get("notes").is_none());
}

#[test]
fn a_note_alone_is_an_edit_and_a_note_needs_text_for_its_meta() {
    let r = farm("alone");
    let err = fails(&r, &["update", "doks/design/x.md", "--meta", "k=v"]);
    assert!(err.contains("--meta needs a note"), "{err}");
    // The yak-only flags are still refused, naming the flag.
    let err = fails(&r, &["update", "doks/design/x.md", "--priority", "1"]);
    assert!(err.contains("--priority is for a yak"), "{err}");
}

#[test]
fn description_replaces_only_the_text_before_the_notes() {
    let r = farm("desc");
    r.run(&["update", "doks/design/x.md", "--note", "keep me"]);
    let before = root_file(&r, "doks/design/x.md");
    let note_part = before.split_once("#### ").unwrap().1.to_string();
    r.run(&["update", "doks/design/x.md", "--description", "New intro."]);
    let after = root_file(&r, "doks/design/x.md");
    assert!(after.contains("New intro."), "{after}");
    assert!(!after.contains("Intro text."), "{after}");
    assert_eq!(after.split_once("#### ").unwrap().1, note_part);
    assert_eq!(show(&r, "doks/design/x.md")["notes"][0]["text"], "keep me");
    // `--old/--new` still edits one passage of the body.
    r.run(&[
        "update",
        "doks/design/x.md",
        "--old",
        "New",
        "--new",
        "Newer",
    ]);
    assert!(root_file(&r, "doks/design/x.md").contains("Newer intro."));
}

#[test]
fn a_release_dok_has_a_note_log() {
    let r = farm("nocap");
    r.run(&["dok", "new", "doks/releases/v1.md", "--type", "release"]);
    // A release dok has one.
    r.run(&["update", "doks/releases/v1.md", "--note", "released"]);
    assert_eq!(
        show(&r, "doks/releases/v1.md")["notes"][0]["text"],
        "released"
    );
    // A session note and a source are refused (`tests/addresses.rs`).
}

#[test]
fn note_anchors_resolve_in_peek_and_doctor_and_survive_mv() {
    let r = farm("anchor");
    r.run(&["update", "doks/design/x.md", "--note", "anchored note"]);
    let notes = show(&r, "doks/design/x.md");
    let ts = notes["notes"][0]["ts"].as_str().unwrap().to_string();
    let slug: String = ts
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-')
        .flat_map(char::to_lowercase)
        .collect();
    r.run(&[
        "dok",
        "new",
        "doks/y.md",
        "--description",
        &format!("See [n](/doks/design/x.md#{slug}) and [o](/doks/design/x.md#{ts})."),
    ]);
    for frag in [slug.as_str(), ts.as_str()] {
        let p = r.run(&["peek", &format!("/doks/design/x.md#{frag}")]);
        assert!(p.contains("anchored note"), "{p}");
    }
    let doctor = r.run(&["doctor"]);
    assert!(doctor.contains("All clear"), "{doctor}");
    // A note the dok does not have is a broken link.
    r.run(&[
        "update",
        "doks/y.md",
        "--old",
        &format!("#{slug}"),
        "--new",
        "#2020-01-01t000000z",
    ]);
    let out = r.cmd(&["doctor"]);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(text.contains("2020-01-01t000000z"), "{text}");
    r.run(&[
        "update",
        "doks/y.md",
        "--old",
        "#2020-01-01t000000z",
        "--new",
        &format!("#{slug}"),
    ]);
    // `mv` keeps the anchor on the links it rewrites.
    r.run(&["mv", "doks/design/x.md", "doks/design/z.md"]);
    let y = root_file(&r, "doks/y.md");
    assert!(y.contains(&format!("/doks/design/z.md#{slug}")), "{y}");
    assert!(y.contains(&format!("/doks/design/z.md#{ts}")), "{y}");
    assert!(r.run(&["doctor"]).contains("All clear"));
    let p = r.run(&["peek", &format!("/doks/design/z.md#{slug}")]);
    assert!(p.contains("anchored note"), "{p}");
}

/// What `yaks merge-driver %O %A %B %P` writes for three versions of `path`.
fn merge(r: &Repo, path: &str, base: &str, ours: &str, theirs: &str) -> String {
    let dir = r.dir.join("merge");
    std::fs::create_dir_all(&dir).unwrap();
    for (n, t) in [("base", base), ("ours", ours), ("theirs", theirs)] {
        std::fs::write(dir.join(n), t).unwrap();
    }
    let out = std::process::Command::new(assert_cmd::cargo::cargo_bin("yaks"))
        .current_dir(&r.dir)
        .env("XDG_CACHE_HOME", common::data_home(&r.dir))
        .env("YAKS_SKILLS_AUTOSYNC", "0")
        .args(["merge-driver"])
        .args([dir.join("base"), dir.join("ours"), dir.join("theirs")])
        .arg(path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::read_to_string(dir.join("ours")).unwrap()
}

#[test]
fn the_merge_driver_unions_the_notes_of_a_dok() {
    let r = farm("merge");
    let base =
        "---\ntype: note\ntitle: X\n---\n\nIntro.\n\n#### 2026-11-01T10:00:00Z\n\n*a*\n\nold\n";
    let ours = format!("{base}\n#### 2026-11-02T10:00:00Z\n\n*b*\n\nfrom ours\n");
    let theirs = format!("{base}\n#### 2026-11-03T10:00:00Z\n\n*c*\n\nfrom theirs\n");
    let m = merge(&r, "doks/x.md", base, &ours, &theirs);
    assert!(!m.contains("<<<<<<<"), "{m}");
    let at = |s: &str| m.find(s).unwrap_or_else(|| panic!("{s} missing in {m}"));
    assert!(at("old") < at("from ours") && at("from ours") < at("from theirs"));
    // Both sides changing the description still merges it as text, notes
    // kept; a field both sides set differently keeps ours in `merge_conflicts:`.
    let ours2 = ours.replace("title: X", "title: Ours");
    let theirs2 = theirs.replace("title: X", "title: Theirs");
    let m = merge(&r, "doks/x.md", base, &ours2, &theirs2);
    assert!(
        m.contains("title: Ours") && m.contains("merge_conflicts:"),
        "{m}"
    );
    assert!(m.contains("from ours") && m.contains("from theirs"), "{m}");
    // A note one side dropped stays dropped.
    let dropped = "---\ntype: note\ntitle: X\n---\n\nIntro.\n";
    let m = merge(&r, "doks/x.md", base, dropped, base);
    assert!(!m.contains("old"), "{m}");
}
