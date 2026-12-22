//! `yaks farms` (yaks-9cbd): this machine's farms, or those of named
//! directories, with inbox counts. Each test points `XDG_DATA_HOME` at a
//! scratch data dir (the `Repo` helper does), so the farms base is the test's,
//! never the real `~/.local/share/yaks/farms`.

mod common;
use common::Repo;
use serde_json::Value;

fn farms(r: &Repo, args: &[&str]) -> Value {
    let mut a = vec!["farms", "--json"];
    a.extend(args);
    serde_json::from_str(&r.run(&a)).unwrap()
}

#[test]
fn lists_the_farms_under_the_data_dir_with_inbox_counts() {
    let r = Repo::new("farms-list");
    let a = r.create("Ask me", "task", None);
    let b = r.create("Ask the agent", "task", None);
    r.run(&["ask", &a, "--note", "which way?"]);
    r.run(&["request", &b, "--note", "please look"]);
    let v = farms(&r, &[]);
    assert_eq!(v.as_array().unwrap().len(), 1, "{v}");
    let f = &v[0];
    assert_eq!(f["inbox"]["awaiting_human"], 1, "{v}");
    assert_eq!(f["inbox"]["awaiting_agent"], 1, "{v}");
    let farm = f["farm_path"].as_str().unwrap();
    assert!(
        farm.contains("-data/yaks/farms/") || farm.contains("-data/yaks/farms"),
        "{farm}"
    );
    assert_eq!(
        std::fs::canonicalize(f["checkout"].as_str().unwrap()).unwrap(),
        std::fs::canonicalize(&r.dir).unwrap()
    );
    let text = r.run(&["farms"]);
    assert!(text.contains("1 human, 1 agent"), "{text}");
    assert!(text.trim_end().ends_with(farm), "{text}");
}

#[test]
fn named_directories_resolve_to_their_farms_once_and_others_to_none() {
    let r = Repo::new("farms-dirs");
    let other = std::env::temp_dir().join(format!("yaks-farms-nofarm-{}", std::process::id()));
    std::fs::create_dir_all(&other).unwrap();
    let sub = r.dir.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let (d1, d2, d3) = (
        r.dir.display().to_string(),
        sub.display().to_string(),
        other.display().to_string(),
    );
    let v = farms(&r, &[&d1, &d2, &d3]);
    assert_eq!(v.as_array().unwrap().len(), 1, "{v}");
    let none = farms(&r, &[&d3]);
    assert_eq!(none, serde_json::json!([]));
    // A name that is no directory is said, not fatal.
    let out = r.cmd(&["farms", "--json", "/no/such/dir"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not a directory"));
    let _ = std::fs::remove_dir_all(&other);
}

#[test]
fn an_empty_machine_lists_nothing() {
    let r = Repo::new("farms-empty");
    std::fs::remove_dir_all(common::data_home(&r.dir)).unwrap();
    assert_eq!(r.run(&["farms"]), "");
    assert_eq!(farms(&r, &[]), serde_json::json!([]));
}

// ---- `inbox --farm` / `--all-farms` (yaks-01ba) ----

use std::path::{Path, PathBuf};

/// Run yaks in `cwd` with `data` as the machine's farms base.
fn at(cwd: &Path, data: &Path, args: &[&str]) -> std::process::Output {
    assert_cmd::Command::cargo_bin("yaks")
        .unwrap()
        .current_dir(cwd)
        .env("XDG_DATA_HOME", data)
        .env("XDG_CACHE_HOME", common::shared_cache_home())
        .env("YAKS_SKILLS_AUTOSYNC", "0")
        .env("YAKS_ACTOR", "tester")
        .args(args)
        .output()
        .unwrap()
}

fn ok(cwd: &Path, data: &Path, args: &[&str]) -> String {
    let out = at(cwd, data, args);
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// A second code repository with a farm under the same farms base as `first`'s.
struct Second(PathBuf);

impl Second {
    fn new(first: &Repo, tag: &str) -> Second {
        let dir = std::env::temp_dir().join(format!("yaks-inbox-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        common::git_init(&dir);
        ok(
            &dir,
            &common::data_home(&first.dir),
            &["init", "--no-skills"],
        );
        Second(dir)
    }
}

impl Drop for Second {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Two farms on one base: `a` has a human question and an agent request, `b`
/// a human question. Returns their yak ids.
fn two_farms(tag: &str) -> (Repo, Second, [String; 3]) {
    let a = Repo::new(tag);
    let b = Second::new(&a, tag);
    let data = common::data_home(&a.dir);
    let q = a.create("Ask me", "task", None);
    let w = a.create("Ask the agent", "task", None);
    a.run(&["ask", &q, "--note", "which way?"]);
    a.run(&["request", &w, "--note", "please look"]);
    let id = |args: &[&str]| -> String {
        let v: Value = serde_json::from_str(&ok(&b.0, &data, args)).unwrap();
        v["id"].as_str().unwrap().to_string()
    };
    let bq = id(&["create", "Other farm question", "--json"]);
    ok(&b.0, &data, &["ask", &bq, "--note", "which one?"]);
    (a, b, [q, w, bq])
}

fn dir_name(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn inbox_farm_lists_each_named_farm_under_a_heading() {
    let (a, b, [q, w, bq]) = two_farms("ib-dirs");
    let data = common::data_home(&a.dir);
    // From a directory that is in no farm: neither is "the" farm.
    let nowhere = std::env::temp_dir().join(format!("yaks-inbox-nowhere-{}", std::process::id()));
    std::fs::create_dir_all(&nowhere).unwrap();
    let (da, db) = (a.dir.display().to_string(), b.0.display().to_string());
    let text = ok(&nowhere, &data, &["inbox", "--farm", &da, "--farm", &db]);
    for needle in [&q, &w, &bq] {
        assert!(text.contains(needle.as_str()), "{text}");
    }
    let (ha, hb) = (
        text.find(&format!("{} (", dir_name(&a.dir))).expect(&text),
        text.find(&format!("{} (", dir_name(&b.0))).expect(&text),
    );
    // Sorted by farm name; each row sits under its own farm's heading.
    let (first, second) = if ha < hb { (ha, hb) } else { (hb, ha) };
    let own = |id: &str| text.find(id).unwrap();
    for (id, under) in [(&q, ha), (&w, ha), (&bq, hb)] {
        let next = if under == first { second } else { text.len() };
        assert!(
            under < own(id) && own(id) < next,
            "{id} under {under}: {text}"
        );
    }
    assert!(
        text.contains(&format!(
            "({})",
            std::fs::canonicalize(&a.dir).unwrap().display()
        )),
        "the heading names the checkout: {text}"
    );
    // The shared flags apply in every farm: `--for agent` keeps only `w`.
    let agent = ok(
        &nowhere,
        &data,
        &["inbox", "--farm", &da, "--farm", &db, "--for", "agent"],
    );
    assert!(
        agent.contains(&w) && !agent.contains(&q) && !agent.contains(&bq),
        "{agent}"
    );
    assert!(
        !agent.contains(&dir_name(&b.0)),
        "a farm with no rows has no heading: {agent}"
    );
    let herd = ok(
        &nowhere,
        &data,
        &["inbox", "--farm", &da, "--farm", &db, "--herd", "nope"],
    );
    assert_eq!(
        herd.trim(),
        "Inbox empty: nothing awaiting a human or an agent."
    );
    // One directory, one farm.
    let one = ok(&nowhere, &data, &["inbox", "--farm", &db]);
    assert!(one.contains(&bq) && !one.contains(&q), "{one}");
    let _ = std::fs::remove_dir_all(&nowhere);
}

#[test]
fn inbox_all_farms_reads_the_machine_from_anywhere() {
    let (a, b, [q, w, bq]) = two_farms("ib-all");
    let data = common::data_home(&a.dir);
    let nowhere = std::env::temp_dir().join(format!("yaks-inbox-all-{}", std::process::id()));
    std::fs::create_dir_all(&nowhere).unwrap();
    let text = ok(&nowhere, &data, &["inbox", "--all-farms"]);
    for needle in [&q, &w, &bq, &dir_name(&a.dir), &dir_name(&b.0)] {
        assert!(text.contains(needle.as_str()), "{needle} in {text}");
    }
    // Without the flag it is still the current farm's inbox, in no heading.
    let plain = ok(&a.dir, &data, &["inbox"]);
    assert!(plain.contains(&q) && !plain.contains(&bq), "{plain}");
    assert!(plain.starts_with("Awaiting"), "{plain}");
    let _ = std::fs::remove_dir_all(&nowhere);
}

#[test]
fn inbox_farms_json_rows_name_their_farm_and_checkout() {
    let (a, b, [q, w, bq]) = two_farms("ib-json");
    let data = common::data_home(&a.dir);
    let (da, db) = (a.dir.display().to_string(), b.0.display().to_string());
    let v: Value = serde_json::from_str(&ok(
        &a.dir,
        &data,
        &["inbox", "--farm", &da, "--farm", &db, "--json"],
    ))
    .unwrap();
    let rows = v.as_array().unwrap();
    assert_eq!(rows.len(), 3, "{v}");
    for (id, dir) in [(&q, &a.dir), (&w, &a.dir), (&bq, &b.0)] {
        let row = rows.iter().find(|r| r["id"] == id.as_str()).expect(id);
        assert_eq!(row["farm"], dir_name(dir).as_str(), "{row}");
        assert_eq!(
            std::fs::canonicalize(row["checkout"].as_str().unwrap()).unwrap(),
            std::fs::canonicalize(dir).unwrap()
        );
        assert!(
            Path::new(row["farm_path"].as_str().unwrap()).is_dir(),
            "{row}"
        );
        // Still a yak row with the inbox keys.
        for k in ["kind", "path", "needs", "replied", "why"] {
            assert!(row.get(k).is_some(), "{k} in {row}");
        }
    }
    // Under a single farm the rows are unchanged.
    let plain: Value = serde_json::from_str(&ok(&a.dir, &data, &["inbox", "--json"])).unwrap();
    assert!(plain[0].get("farm").is_none() && plain[0].get("checkout").is_none());
}

#[test]
fn an_unreadable_farm_or_directory_is_a_warning_not_a_failure() {
    let (a, b, [q, _w, bq]) = two_farms("ib-bad");
    let data = common::data_home(&a.dir);
    // `b`'s farm is from a newer yaks.
    let root = ok(&b.0, &data, &["path"]);
    std::fs::write(Path::new(root.trim()).join("schema"), "999\n").unwrap();
    let nofarm = std::env::temp_dir().join(format!("yaks-inbox-nofarm-{}", std::process::id()));
    std::fs::create_dir_all(&nofarm).unwrap();
    let args = ["inbox", "--all-farms", "--json"];
    let out = at(&nofarm, &data, &args);
    assert!(out.status.success());
    let rows: Value = serde_json::from_slice(&out.stdout).unwrap();
    let ids: Vec<&str> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert!(
        ids.contains(&q.as_str()) && !ids.contains(&bq.as_str()),
        "{ids:?}"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains(&format!("farm {}", dir_name(&b.0))) && err.contains("newer than this yaks"),
        "{err}"
    );
    // A directory in no farm is said, and the rest is still listed.
    let (da, dn) = (a.dir.display().to_string(), nofarm.display().to_string());
    let out = at(&nofarm, &data, &["inbox", "--farm", &da, "--farm", &dn]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains(&format!("no farm for {dn}")));
    assert!(String::from_utf8_lossy(&out.stdout).contains(&q));
    // The two selectors are exclusive, and a bad filter is still an error.
    assert!(
        !at(&nofarm, &data, &["inbox", "--all-farms", "--farm", &da])
            .status
            .success()
    );
    assert!(
        !at(
            &nofarm,
            &data,
            &["inbox", "--all-farms", "--where", "a.b=c"]
        )
        .status
        .success()
    );
    let _ = std::fs::remove_dir_all(&nofarm);
}
