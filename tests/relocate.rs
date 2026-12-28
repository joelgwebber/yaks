//! The one rewrite engine (yaks-3b08), through the real binary: each command
//! that moves something (`rename`, `rename-herd`, `mv`, `promote`,
//! `rename-attachment`) rewrites every link form to it (the short form, the
//! path form, a note anchor, an attachment by `<id>/<file>`, by farm path and
//! as a bare sibling, a dok path, link-typed frontmatter) in every file kind
//! (a yak's body and frontmatter, a markdown attachment, a dok, a session
//! note, a source), and `doctor` stays clean. `refs` and `refs --incoming`
//! read a path-form link.

mod common;
use assert_cmd::Command;
use serde_json::Value;
use std::path::PathBuf;

struct Farm {
    dir: PathBuf,
}

impl Farm {
    fn new(tag: &str) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-relocate-{tag}-{}", std::process::id()));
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
            .env_remove("DELTA_CURRENT_THREAD_ID")
            .env_remove("PI_SESSION_ID")
            .env_remove("YAKS_THREAD")
            .args(args)
            .output()
            .unwrap()
    }

    fn run(&self, args: &[&str]) -> String {
        let out = self.cmd(args);
        assert!(
            out.status.success(),
            "{args:?} failed: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn create(&self, herd: &str, extra: &[&str]) -> String {
        let mut a = vec!["create", "A yak", "--herd", herd, "--json"];
        a.extend_from_slice(extra);
        let v: Value = serde_json::from_str(&self.run(&a)).unwrap();
        v["id"].as_str().unwrap().to_string()
    }

    fn root(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).trim())
    }

    fn yak(&self, id: &str) -> String {
        std::fs::read_to_string(self.run(&["path", id]).trim()).unwrap()
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Attach `text` as `name` to `id` without a link (an evidence document).
    fn attach_doc(&self, id: &str, name: &str, text: &str) {
        let src = self.dir.join(name);
        std::fs::write(&src, text).unwrap();
        self.run(&["attach", id, src.to_str().unwrap(), "--no-link"]);
    }

    fn attach(&self, id: &str, name: &str) {
        let src = self.dir.join(name);
        std::fs::write(&src, b"bytes").unwrap();
        self.run(&["attach", id, src.to_str().unwrap()]);
    }

    /// The latest note's anchor (its slug) after adding one.
    fn note(&self, id: &str, text: &str) -> String {
        let out = self.run(&["update", id, "--note", text]);
        out.trim().rsplit('#').next().unwrap().to_string()
    }

    fn doctor(&self) {
        let out = self.cmd(&["doctor"]);
        assert!(
            out.status.success(),
            "doctor: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// A dok (written by hand, as a person may).
    fn dok(&self, rel: &str, front: &str, body: &str) {
        self.write(
            rel,
            &format!("---\ntype: note\ntitle: T\ndescription: d\n{front}---\n\n{body}\n"),
        );
    }

    fn session(&self, body: &str) -> String {
        let rel = "sessions/2026/11/tester-2026-11-27-1200-s.md";
        self.write(
            rel,
            &format!("---\ntype: session-review\ntitle: S\nsource: session-note\n---\n\n## Summary\n\n{body}\n"),
        );
        rel.to_string()
    }

    fn source(&self, front: &str, body: &str) -> String {
        let rel = "sources/2026/11/2026-11-27-abcd1234-s.md";
        self.write(rel, &format!("---\ntitle: S\n{front}---\n\n{body}\n"));
        rel.to_string()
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

/// Yak `id`'s directory from the farm root at schema 11,
/// `<herd>/yaks/<s1>/<id>` (its file is this plus `.md`): the shard is the
/// first two digits of a 4- or 5-digit id.
fn ydir(id: &str) -> String {
    let (h, tail) = id.split_once('-').unwrap();
    format!("{h}/yaks/{}/{id}", &tail[..2])
}

fn lacks(text: &str, gone: &str) {
    assert!(!text.contains(gone), "still has {gone:?} in:\n{text}");
}

/// Every link form to yak `t` (with attachment `shot.png` and note `slug`).
fn yak_forms(t: &str, slug: &str) -> String {
    let h = t.split('-').next().unwrap();
    format!(
        "short [a]({t}), path [b](/{h}/yaks/{t}.md), note [c](/{h}/yaks/{t}.md#{slug}), \
         att [d]({t}/shot.png), att-path [e](/{h}/yaks/{t}/shot.png#L2), bare {t}."
    )
}

/// [`yak_forms`] after `t` became `n` (herd `nh`), as written from `from`: a
/// yak in another herd, or a dok (both write an attachment from the root).
fn assert_yak_forms(text: &str, t: &str, n: &str, slug: &str) {
    let d = ydir(n);
    has(text, &format!("[a](/{d}.md)"));
    has(text, &format!("[b](/{d}.md)"));
    has(text, &format!("[c](/{d}.md#{slug})"));
    has(text, &format!("[e](/{d}/shot.png#L2)"));
    has(text, &format!("bare {n}."));
    lacks(text, t);
}

#[test]
fn refs_read_a_path_form_link() {
    let f = Farm::new("refs");
    let t = f.create("zz", &[]);
    let s = f.create("zz", &["--description", &format!("see [x]({t})")]);
    has(&f.yak(&s), &format!("[x](/{}.md)", ydir(&t)));
    let out = f.run(&["refs", &s]);
    assert!(out.contains(&t), "refs misses the path link: {out}");
    let inc: Value = serde_json::from_str(&f.run(&["refs", &t, "--incoming", "--json"])).unwrap();
    assert!(
        inc.to_string().contains(&s),
        "--incoming misses the path link: {inc}"
    );
    // A path link to a note and to an attachment count too, once per line.
    let slug = f.note(&t, "a note");
    f.attach(&t, "shot.png");
    let u = f.create(
        "qq",
        &[
            "--description",
            &format!("[n](/zz/yaks/{t}.md#{slug}) [a](/zz/yaks/{t}/shot.png)"),
        ],
    );
    let out = f.run(&["refs", &u]);
    assert_eq!(out.matches(&t).count(), 1, "{out}");
    let inc = f.run(&["refs", &t, "--incoming"]);
    has(&inc, &u);
}

#[test]
fn rename_rewrites_every_form_in_every_file_kind() {
    let f = Farm::new("rename");
    let t = f.create("zz", &[]);
    f.attach(&t, "shot.png");
    let slug = f.note(&t, "a note");
    let forms = yak_forms(&t, &slug);
    // A yak in another herd: frontmatter and body.
    let y = f.create("qq", &["--parent", &t, "--depends-on", &t]);
    f.run(&["update", &y, "--note", &forms]);
    f.attach_doc(&y, "evidence.md", &format!("{forms}\n"));
    f.dok("doks/a.md", &format!("superseded_by:\n- {t}\n"), &forms);
    let session = f.session(&forms);
    let source = f.source("", &forms);
    f.doctor();

    let out = f.run(&["rename", &t, "zz-0001"]);
    for doc in [
        y.as_str(),
        "doks/a.md",
        &session,
        &source,
        &format!("{y}/evidence.md"),
    ] {
        has(&out, doc);
    }
    let n = "zz-0001";
    let yak = f.yak(&y);
    has(&yak, &format!("parent: {n}"));
    has(&yak, &format!("- {n}"));
    assert_yak_forms(&yak, &t, n, &slug);
    for rel in ["doks/a.md", &session, &source] {
        assert_yak_forms(&f.read(rel), &t, n, &slug);
    }
    has(&f.read("doks/a.md"), &format!("- {n}\n"));
    let ev = f.read(&format!("{}/evidence.md", ydir(&y)));
    assert_yak_forms(&ev, &t, n, &slug);
    // Its own body keeps the short attachment form beside it.
    has(&f.yak(n), &format!("![shot]({n}/shot.png)"));
    assert!(f.root().join(format!("{}/shot.png", ydir(n))).is_file());
    f.doctor();

    // And back: the farm is as it was, link for link.
    f.run(&["rename", n, &t]);
    has(&f.yak(&y), &format!("[b](/{}.md)", ydir(&t)));
    lacks(&f.yak(&y), n);
    f.doctor();
}

#[test]
fn rename_herd_moves_the_herd_segment_and_its_doks() {
    let f = Farm::new("herd");
    let t = f.create("zz", &[]);
    f.attach(&t, "shot.png");
    let slug = f.note(&t, "a note");
    let forms = yak_forms(&t, &slug);
    f.dok("zz/doks/x.md", "", "Herd dok, links [img](x/pic.png).");
    f.write("zz/doks/x/pic.png", "png");
    let y = f.create("qq", &[]);
    f.run(&[
        "update",
        &y,
        "--note",
        &format!("{forms} dok [x](/zz/doks/x.md#top)"),
    ]);
    f.dok(
        "doks/a.md",
        "",
        &format!("{forms} [x](/zz/doks/x.md) [p](/zz/doks/x/pic.png)"),
    );
    f.doctor();

    f.run(&["rename-herd", "zz", "ww"]);
    let n = t.replacen("zz-", "ww-", 1);
    let yak = f.yak(&y);
    assert_yak_forms(&yak, &t, &n, &slug);
    has(&yak, "[x](/ww/doks/x.md#top)");
    let a = f.read("doks/a.md");
    assert_yak_forms(&a, &t, &n, &slug);
    has(&a, "[x](/ww/doks/x.md)");
    has(&a, "[p](/ww/doks/x/pic.png)");
    // The herd's doks moved, and their own relative links still resolve.
    has(&f.read("ww/doks/x.md"), "[img](x/pic.png)");
    assert!(!f.root().join("zz/doks").exists());
    f.doctor();
}

#[test]
fn mv_rewrites_doks_sessions_sources_attachments_and_link_fields() {
    let f = Farm::new("mv");
    f.write(
        "schemas/decision.md",
        "---\ntype: Dok Type\ntitle: Decision\nfields:\n  supersedes: {type: link}\n---\n",
    );
    f.dok("doks/topics/a.md", "", "## Setup\n\nSee [b](sub/b.md).");
    f.dok("doks/topics/sub/b.md", "", "Back.");
    let forms =
        "rel [r](a.md#setup), abs [s](/doks/topics/a.md), pinned [p](/doks/topics/a.md@abcdef1)";
    f.dok("doks/topics/c.md", "sources:\n- doks/topics/a.md\n", forms);
    f.write(
        "doks/d.md",
        "---\ntype: decision\ntitle: D\ndescription: d\nsupersedes: /doks/topics/a.md\n---\n\nx\n",
    );
    let y = f.create("zz", &["--description", "[s](/doks/topics/a.md#setup)"]);
    f.attach_doc(&y, "ev.md", "[s](/doks/topics/a.md)\n");
    let session = f.session("[s](/doks/topics/a.md)");
    let source = f.source("part_of: doks/topics/a.md\n", "[s](/doks/topics/a.md)");

    f.run(&["mv", "doks/topics/a.md", "doks/design/a.md"]);
    let c = f.read("doks/topics/c.md");
    has(&c, "[r](/doks/design/a.md#setup)");
    has(&c, "[s](/doks/design/a.md)");
    has(&c, "[p](/doks/topics/a.md@abcdef1)");
    has(&c, "- doks/design/a.md\n");
    has(&f.read("doks/d.md"), "supersedes: /doks/design/a.md\n");
    has(&f.yak(&y), "[s](/doks/design/a.md#setup)");
    has(
        &f.read(&format!("{}/ev.md", ydir(&y))),
        "[s](/doks/design/a.md)",
    );
    has(&f.read(&session), "[s](/doks/design/a.md)");
    let src = f.read(&source);
    has(&src, "[s](/doks/design/a.md)");
    has(&src, "part_of: doks/design/a.md\n");
    has(&f.read("doks/design/a.md"), "[b](/doks/topics/sub/b.md)");
}

#[test]
fn promote_rewrites_every_form_in_every_file_kind() {
    let f = Farm::new("promote");
    let t = f.create("zz", &[]);
    f.attach(&t, "finding.md");
    let forms = format!("[a]({t}/finding.md#x) [b](/zz/yaks/{t}/finding.md)");
    let y = f.create("qq", &["--description", &forms]);
    f.attach_doc(&t, "ev.md", "[sib](finding.md)\n");
    f.attach_doc(&y, "ev.md", &format!("{forms}\n"));
    f.dok("doks/a.md", "", &forms);
    let session = f.session(&forms);
    let source = f.source("", &forms);

    f.run(&[
        "promote",
        &format!("{t}/finding.md"),
        "--dok",
        "doks/finding.md",
    ]);
    let want = |text: &str| {
        has(text, "[a](/doks/finding.md#x)");
        has(text, "[b](/doks/finding.md)");
        lacks(
            text,
            "/finding.md)"
                .replace("/finding", &format!("{t}/finding"))
                .as_str(),
        );
    };
    want(&f.yak(&y));
    want(&f.read(&format!("{}/ev.md", ydir(&y))));
    want(&f.read("doks/a.md"));
    want(&f.read(&session));
    want(&f.read(&source));
    has(
        &f.read(&format!("{}/ev.md", ydir(&t))),
        "[sib](/doks/finding.md)",
    );
    has(&f.yak(&t), "[finding](/doks/finding.md)");
    f.doctor();
}

#[test]
fn rename_attachment_rewrites_every_form_in_every_file_kind() {
    let f = Farm::new("att");
    let t = f.create("zz", &[]);
    f.attach(&t, "shot.png");
    let forms = format!("[a]({t}/shot.png) [b](/zz/yaks/{t}/shot.png#L1)");
    let y = f.create("qq", &["--description", &forms]);
    f.attach_doc(&t, "ev.md", "![shot](shot.png)\n");
    f.attach_doc(&y, "ev.md", &format!("{forms}\n"));
    f.dok("doks/a.md", "", &forms);
    let session = f.session(&forms);
    let source = f.source("", &forms);
    f.doctor();

    let out = f.run(&["rename-attachment", &t, "shot.png", "pic"]);
    has(&out, &format!("{}/pic.png", ydir(&t)));
    let want = |text: &str| {
        // The path form stays a path from the farm root (never `<id>/...`
        // relative inside another document).
        has(text, &format!("[b](/{}/pic.png#L1)", ydir(&t)));
        has(text, &format!("pic.png)"));
        lacks(text, "shot.png");
    };
    for text in [
        f.yak(&y),
        f.read(&format!("{}/ev.md", ydir(&y))),
        f.read("doks/a.md"),
        f.read(&session),
        f.read(&source),
    ] {
        want(&text);
    }
    has(&f.yak(&t), &format!("![pic]({t}/pic.png)"));
    has(&f.read(&format!("{}/ev.md", ydir(&t))), "![pic](pic.png)");
    f.doctor();

    // The error names where the attachments live (no stale `.yaks/`).
    let out = f.cmd(&["rename-attachment", &t, "nope.png", "x"]);
    let err = String::from_utf8_lossy(&out.stderr);
    has(&err, &format!("({}/)", ydir(&t)));
    lacks(&err, ".yaks");
}
