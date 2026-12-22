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
    let farm = f["farm"].as_str().unwrap();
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
