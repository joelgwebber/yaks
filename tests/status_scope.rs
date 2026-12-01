//! `--ready`, `--tangled` and `--status` (yaks-977b): the relations imply
//! hairy in one place, so `list --ready` agrees with `next`, and `next`,
//! `tangled` and `inbox` honour `--status` instead of overwriting it.

mod common;
use common::Repo;
use serde_json::Value;

fn create(r: &Repo, title: &str, extra: &[&str]) -> String {
    let mut a = vec!["create", title, "--json"];
    a.extend_from_slice(extra);
    let v: Value = serde_json::from_str(&r.run(&a)).unwrap();
    v["id"].as_str().unwrap().to_string()
}

/// The ids a `--json` listing prints, sorted.
fn ids(r: &Repo, args: &[&str]) -> Vec<String> {
    let mut a = args.to_vec();
    a.push("--json");
    let v: Value = serde_json::from_str(&r.run(&a)).unwrap();
    let rows = v
        .as_array()
        .or_else(|| v["yaks"].as_array())
        .unwrap()
        .clone();
    let mut out: Vec<String> = rows
        .iter()
        .map(|t| t["id"].as_str().unwrap().to_string())
        .collect();
    out.sort();
    out
}

struct Ids {
    ready: String,
    shaving: String,
    shorn: String,
    blocker_shaving: String,
    tangled_hairy: String,
    tangled_shaving: String,
    asked_hairy: String,
    asked_shorn: String,
}

/// A farm with a yak in every state the three commands tell apart.
fn farm(tag: &str) -> (Repo, Ids) {
    let r = Repo::new(tag);
    let ready = create(&r, "ready", &[]);
    let shaving = create(&r, "shaving", &[]);
    r.run(&["shave", &shaving]);
    let shorn = create(&r, "shorn", &[]);
    r.run(&["shave", &shorn]);
    r.run(&["shorn", &shorn, "--change", "done"]);
    // A shaving blocker keeps both dependants tangled.
    let blocker_shaving = create(&r, "blocker", &[]);
    r.run(&["shave", &blocker_shaving]);
    let tangled_hairy = create(&r, "tangled", &["--depends-on", &blocker_shaving]);
    let tangled_shaving = create(&r, "tangled shaving", &["--depends-on", &blocker_shaving]);
    r.run(&["shave", &tangled_shaving]);
    let asked_hairy = create(&r, "asked hairy", &[]);
    r.run(&["ask", &asked_hairy, "--note", "q?"]);
    let asked_shorn = create(&r, "asked shorn", &[]);
    r.run(&["shave", &asked_shorn]);
    r.run(&["shorn", &asked_shorn, "--change", "done"]);
    r.run(&["ask", &asked_shorn, "--note", "q?"]);
    (
        r,
        Ids {
            ready,
            shaving,
            shorn,
            blocker_shaving,
            tangled_hairy,
            tangled_shaving,
            asked_hairy,
            asked_shorn,
        },
    )
}

#[test]
fn list_ready_is_hairy_and_agrees_with_next() {
    let (r, i) = farm("ss-ready");
    let listed = ids(&r, &["list", "--ready"]);
    assert_eq!(listed, ids(&r, &["next"]));
    // Hairy only: not the shaving or shorn yaks the old predicate let through.
    assert!(listed.contains(&i.ready));
    for not in [&i.shaving, &i.shorn, &i.blocker_shaving, &i.tangled_shaving] {
        assert!(!listed.contains(not), "{not} is not hairy");
    }
}

#[test]
fn list_tangled_is_hairy_and_agrees_with_tangled() {
    let (r, i) = farm("ss-tangled");
    let listed = ids(&r, &["list", "--tangled"]);
    assert_eq!(listed, vec![i.tangled_hairy.clone()]);
    assert_eq!(listed, ids(&r, &["tangled"]));
    assert!(
        !listed.contains(&i.tangled_shaving),
        "a shaving yak is not hairy"
    );
}

#[test]
fn next_and_tangled_honour_status() {
    let (r, i) = farm("ss-honour");
    // `ready` implies hairy, so a conflicting `--status` finds nothing: it is
    // not overwritten with hairy.
    assert!(ids(&r, &["next", "--status", "shorn"]).is_empty());
    assert!(ids(&r, &["tangled", "--status", "shaving"]).is_empty());
    // A compatible one narrows to the same rows.
    assert_eq!(ids(&r, &["next", "--status", "hairy"]), ids(&r, &["next"]));
    assert_eq!(
        ids(&r, &["tangled", "--status", "hairy"]),
        vec![i.tangled_hairy]
    );
}

#[test]
fn inbox_honours_status() {
    let (r, i) = farm("ss-inbox");
    let mut all = vec![i.asked_hairy.clone(), i.asked_shorn.clone()];
    all.sort();
    assert_eq!(ids(&r, &["inbox"]), all, "every status by default");
    assert_eq!(
        ids(&r, &["inbox", "--status", "shorn"]),
        vec![i.asked_shorn]
    );
    assert_eq!(
        ids(&r, &["inbox", "--status", "hairy"]),
        vec![i.asked_hairy]
    );
    assert!(ids(&r, &["inbox", "--status", "dead"]).is_empty());
}
