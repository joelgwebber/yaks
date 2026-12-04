//! `yaks refs <dok> --incoming` says what came of the dok (yaks-bda5): each
//! referring yak's status, closing note and the release that shipped it, one
//! entry per yak. Through the real binary on a scratch code repo with tags and
//! a scratch farm.

mod common;
use common::Repo;
use serde_json::Value;

struct Scene {
    r: Repo,
    shipped: String,
    later: String,
    dead: String,
    open: String,
}

/// A dok, and four yaks that link it: one named by a commit between `v0.1.0`
/// and `v0.2.0` (and again before `v0.3.0`), one named only between `v0.2.0`
/// and `v0.3.0`, one slaughtered, one open and named only after `v0.3.0`.
fn scene(tag: &str) -> Scene {
    let r = Repo::new(tag);
    r.commit("initial");
    r.git(&["tag", "v0.1.0"]);
    r.run(&["dok", "new", "doks/idea.md", "--description", "An idea."]);
    let link = "see [the idea](/doks/idea.md)";

    let shipped = r.create("Shipped", "feature", None);
    let later = r.create("Later", "task", None);
    let dead = r.create("Dead", "task", None);
    let open = r.create("Open", "task", None);
    for id in [&shipped, &later, &dead, &open] {
        r.run(&["update", id, "--note", link]);
    }
    // A second link from one yak: one entry, two lines.
    r.run(&[
        "update",
        &shipped,
        "--note",
        "again: [idea](/doks/idea.md#x)",
    ]);
    r.run(&["shave", &shipped]);
    r.run(&["shorn", &shipped, "--change", "Adds it."]);
    // The word after the shear is the last one.
    r.run(&["update", &shipped, "--note", "Verdict: it works."]);
    r.run(&["update", &dead, "--note", "Reason: superseded."]);
    r.run(&["slaughter", &dead]);
    r.run(&["shave", &later]);
    r.run(&["update", &later, "--note", "done"]);
    r.run(&["shorn", &later, "--no-change"]);

    r.commit(&format!("{shipped}: the feature"));
    r.commit("Bump version to 0.2.0.");
    r.git(&["tag", "v0.2.0"]);
    r.commit(&format!("{later}: after the release"));
    // Named again in the next release: the earliest one still counts.
    r.commit(&format!("{shipped}: a fix"));
    r.commit("Bump version to 0.3.0.");
    r.git(&["tag", "v0.3.0"]);
    r.commit(&format!("{open}: work after the last tag"));
    Scene {
        r,
        shipped,
        later,
        dead,
        open,
    }
}

fn row<'a>(j: &'a Value, id: &str) -> Vec<&'a Value> {
    j["incoming"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["from"] == id)
        .collect()
}

#[test]
fn json_gives_each_yak_its_status_closing_note_and_release() {
    let s = scene("dokrefs-json");
    let j: Value =
        serde_json::from_str(&s.r.run(&["refs", "doks/idea.md", "--incoming", "--json"])).unwrap();
    assert_eq!(j["releases_checked"], true, "{j}");

    let shipped = row(&j, &s.shipped);
    assert_eq!(shipped.len(), 2, "a row per link: {j}");
    for e in &shipped {
        assert_eq!(e["status"], "shorn");
        assert_eq!(e["release"], "v0.2.0", "{j}");
        assert_eq!(e["closing"]["text"], "Verdict: it works.");
    }
    let later = row(&j, &s.later);
    assert_eq!(later[0]["status"], "shorn");
    assert_eq!(later[0]["release"], "v0.3.0");
    assert_eq!(later[0]["closing"]["text"], "done");
    // A dead yak's closing note is its reason; no commit names it.
    let dead = row(&j, &s.dead);
    assert_eq!(dead[0]["status"], "dead");
    assert_eq!(dead[0]["release"], Value::Null);
    assert_eq!(dead[0]["closing"]["text"], "Reason: superseded.");
    // An open yak has no closing note; a commit after the last tag names it
    // but no release has it.
    let open = row(&j, &s.open);
    assert_eq!(open[0]["status"], "hairy");
    assert_eq!(open[0]["release"], Value::Null);
    assert_eq!(open[0]["closing"], Value::Null);
}

#[test]
fn text_groups_a_yaks_links_into_one_entry() {
    let s = scene("dokrefs-text");
    let out = s.r.run(&["refs", "doks/idea.md", "--incoming"]);
    let head = format!("  {}  shorn  v0.2.0", s.shipped);
    assert_eq!(out.matches(&head).count(), 1, "{out}");
    assert!(out.contains("closed: Verdict: it works."), "{out}");
    assert!(
        out.contains(&format!("  {}  shorn  v0.3.0", s.later)),
        "{out}"
    );
    assert!(
        out.contains(&format!("  {}  dead  unreleased", s.dead)),
        "{out}"
    );
    assert!(out.contains("closed: Reason: superseded."), "{out}");
    assert!(
        out.contains(&format!("  {}  hairy  unreleased", s.open)),
        "{out}"
    );
    // Both links of the shipped yak sit under its one entry.
    let after = out.split(&head).nth(1).unwrap();
    let entry: Vec<&str> = after
        .lines()
        .skip(1)
        .take_while(|l| l.starts_with("    "))
        .collect();
    assert_eq!(
        entry.iter().filter(|l| l.contains("/doks/idea.md")).count(),
        2,
        "{out}"
    );
}

#[test]
fn outside_a_code_checkout_the_release_is_left_out_not_none() {
    let s = scene("dokrefs-nocode");
    // From the farm's own worktree there is no code repository.
    let farm = s.r.run(&["path"]);
    let run = |args: &[&str]| {
        let o = assert_cmd::Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(farm.trim())
            .env("XDG_DATA_HOME", common::data_home(&s.r.dir))
            .env("XDG_CACHE_HOME", common::cache_home(&s.r.dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "{args:?}: {o:?}");
        String::from_utf8(o.stdout).unwrap()
    };
    let j: Value =
        serde_json::from_str(&run(&["refs", "doks/idea.md", "--incoming", "--json"])).unwrap();
    assert_eq!(j["releases_checked"], false, "{j}");
    assert_eq!(row(&j, &s.shipped)[0]["status"], "shorn");
    assert_eq!(row(&j, &s.shipped)[0]["release"], Value::Null);
    let out = run(&["refs", "doks/idea.md", "--incoming"]);
    assert!(out.contains(&format!("  {}  shorn\n", s.shipped)), "{out}");
    assert!(!out.contains("unreleased"), "{out}");
}
