//! The `--json` contract (yaks-e3b1, `docs/cli.md` "JSON contract"): one shape
//! per document kind, whichever command prints it. Each test names the keys a
//! harness may rely on and asserts them, so a key that is renamed or removed
//! fails here. Adding a key never does: update the contract table and bump
//! `json::CONTRACT` instead.

mod common;
use common::Repo;
use serde_json::Value;

fn json(r: &Repo, args: &[&str]) -> Value {
    let mut a = args.to_vec();
    a.push("--json");
    serde_json::from_str(&r.run(&a)).unwrap_or_else(|e| panic!("{args:?}: {e}"))
}

/// `v` has every key in `keys`.
fn has(v: &Value, keys: &[&str], what: &str) {
    for k in keys {
        assert!(v.get(*k).is_some(), "{what}: missing `{k}` in {v}");
    }
}

/// A farm with one of everything: a yak with an attachment, a dok, a release
/// dok, a session note and a source.
struct Farm {
    r: Repo,
    yak: String,
}

fn farm(tag: &str) -> Farm {
    let r = Repo::new(&format!("jc-{tag}"));
    let yak = r.create("Contract yak", "task", None);
    r.run(&["update", &yak, "--add-tag", "api"]);
    r.run(&[
        "dok",
        "new",
        "doks/d1.md",
        "--title",
        "D one",
        "--set",
        "tags=[t1]",
    ]);
    r.run(&["dok", "new", "doks/releases/v9.md", "--type", "release"]);
    std::fs::write(r.dir.join("a.txt"), "hello source\n").unwrap();
    r.run(&[
        "source",
        "add",
        "a.txt",
        "--title",
        "A source",
        "--url",
        "http://x.test/a",
    ]);
    std::fs::write(
        r.dir.join("note.md"),
        format!(
            "## Summary\nx\n\n## Turns\n- good: ok\n\n## Lessons\n- none\n\n## Discussion\nsee {yak}\n"
        ),
    )
    .unwrap();
    r.run(&[
        "session",
        "note",
        "--title",
        "Sess",
        "--description-file",
        "note.md",
    ]);
    std::fs::write(r.dir.join("att.txt"), "x\n").unwrap();
    r.run(&["attach", &yak, "att.txt"]);
    // A dok that links the yak, for `refs --incoming`.
    r.run(&[
        "dok",
        "new",
        "doks/links.md",
        "--description",
        &format!("see [the yak]({yak})"),
    ]);
    Farm { r, yak }
}

/// What every document has, whatever its kind.
const COMMON: &[&str] = &["kind", "path", "title", "tags", "fields"];
/// A yak's keys; the last two are its times, which a command that has not
/// committed the yak yet (`create`) leaves out. `updated` holds the same time
/// as `modified` since schema 11 (kept a release, contract 3).
const YAK: &[&str] = &[
    "kind", "path", "id", "status", "title", "type", "priority", "created", "tags", "fields",
    "updated", "modified",
];
const DOC: &[&str] = &[
    "kind",
    "path",
    "type",
    "title",
    "description",
    "herd",
    "tags",
    "fields",
    "modified",
];

fn by_kind<'a>(rows: &'a Value, kind: &str) -> &'a Value {
    rows.as_array()
        .unwrap()
        .iter()
        .find(|v| v["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} in {rows}"))
}

#[test]
fn yak_shape_is_the_same_in_every_command() {
    let f = farm("yak");
    let id = f.yak.as_str();
    let show = json(&f.r, &["show", id]);
    has(&show, YAK, "show");
    assert_eq!(show["kind"], "yak");
    assert_eq!(show["path"], {
        let (herd, tail) = id.split_once('-').unwrap();
        format!("{herd}/yaks/{}/{id}.md", &tail[..2])
    });
    assert_eq!(show["fields"]["id"], id);
    assert_eq!(show["tags"][0], "api");
    // The same object (bar what only `show` adds) from every other command.
    let list = json(&f.r, &["list"]);
    let search = json(&f.r, &["search", "Contract"]);
    let next = json(&f.r, &["next"]);
    let mixed = json(&f.r, &["list", "--kind", "yak,dok"]);
    for (what, rows) in [
        ("list", &list),
        ("search", &search),
        ("next", &next),
        ("list --kind", &mixed),
    ] {
        let row = by_kind(rows, "yak");
        has(row, YAK, what);
        assert_eq!(row["id"], id, "{what}");
        for k in COMMON {
            assert_eq!(row[*k], show[*k], "{what}: `{k}`");
        }
    }
    // `create`: the same object, plus `file`, the path on this machine.
    let made = json(&f.r, &["create", "Another"]);
    has(&made, &YAK[..YAK.len() - 2], "create");
    has(&made, &["file"], "create");
    assert!(!made["path"].as_str().unwrap().starts_with('/'));
    // The old key for the frontmatter beyond the built-ins, kept a release.
    f.r.run(&["update", id, "--set", "wat=foo"]);
    has(
        &json(&f.r, &["show", id]),
        &["extra"],
        "show (old key `extra`)",
    );
}

#[test]
fn inbox_and_tick_rows_are_yaks_with_their_own_keys() {
    let f = farm("inbox");
    f.r.run(&["ask", &f.yak, "--note", "which one?"]);
    let inbox = json(&f.r, &["inbox"]);
    let row = &inbox[0];
    has(row, YAK, "inbox");
    has(row, &["needs", "replied", "why"], "inbox");
    // Across farms (contract 6) each row also says which farm it is from.
    let dir = f.r.dir.display().to_string();
    let many = json(&f.r, &["inbox", "--farm", &dir]);
    has(&many[0], YAK, "inbox --farm");
    has(
        &many[0],
        &["needs", "replied", "why", "farm", "farm_path", "checkout"],
        "inbox --farm",
    );
    let tick = json(&f.r, &["tick"]);
    has(
        &tick,
        &[
            "dry_run",
            "regrew",
            "held",
            "within",
            "overdue",
            "due_soon",
            "awaiting_human",
            "awaiting_agent",
            "stale",
            "findings",
            "quiet",
        ],
        "tick",
    );
    has(&tick["awaiting_human"][0], YAK, "tick awaiting_human");
    has(
        &tick["awaiting_human"][0],
        &["needs", "replied", "why"],
        "tick awaiting_human",
    );
}

#[test]
fn dok_shape_is_the_same_in_every_command() {
    let f = farm("dok");
    let show = json(&f.r, &["show", "doks/d1.md"]);
    has(&show, DOC, "show");
    has(&show, &["hash", "body"], "show");
    assert_eq!(show["kind"], "dok");
    assert_eq!(show["path"], "doks/d1.md");
    assert_eq!(show["tags"][0], "t1");
    assert_eq!(show["fields"]["title"], "D one");
    let rows = [
        ("dok list", json(&f.r, &["dok", "list"])),
        ("dok query", json(&f.r, &["dok", "query", "--type", "note"])),
        ("list --kind dok", json(&f.r, &["list", "--kind", "dok"])),
        ("search", json(&f.r, &["search", "D one", "--kind", "dok"])),
    ];
    for (what, rows) in &rows {
        let row = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["path"] == "doks/d1.md")
            .unwrap_or_else(|| panic!("{what}: {rows}"));
        has(row, DOC, what);
        for k in COMMON {
            assert_eq!(row[*k], show[*k], "{what}: `{k}`");
        }
    }
}

#[test]
fn release_shape_is_a_dok_of_kind_release() {
    let f = farm("release");
    let show = json(&f.r, &["show", "doks/releases/v9.md"]);
    has(&show, DOC, "show");
    assert_eq!(show["kind"], "release");
    assert_eq!(show["type"], "release");
    let rows = json(&f.r, &["list", "--kind", "dok"]);
    let row = by_kind(&rows, "release");
    assert_eq!(row["path"], "doks/releases/v9.md");
}

#[test]
fn session_shape() {
    let f = farm("session");
    let rows = json(&f.r, &["session", "list"]);
    let row = by_kind(&rows, "session");
    has(row, DOC, "session list");
    assert!(row["path"].as_str().unwrap().starts_with("sessions/"));
    has(
        &row["fields"],
        &["actor", "day", "written"],
        "session fields",
    );
    let show = json(&f.r, &["show", row["path"].as_str().unwrap()]);
    has(&show, DOC, "show");
    has(&show, &["hash", "body"], "show");
    assert_eq!(show["kind"], "session");
}

#[test]
fn source_shape() {
    let f = farm("source");
    let rows = json(&f.r, &["source", "list"]);
    let row = by_kind(&rows, "source");
    has(row, DOC, "source list");
    has(row, &["media_type", "resource"], "source list");
    assert!(row["path"].as_str().unwrap().starts_with("sources/"));
    assert_eq!(row["resource"], "http://x.test/a");
    assert_eq!(row["media_type"], "text/plain");
    // The old key, kept a release: the path without `.md`.
    assert_eq!(
        format!("{}.md", row["dir"].as_str().unwrap()),
        row["path"].as_str().unwrap()
    );
    let show = json(&f.r, &["show", row["path"].as_str().unwrap()]);
    has(&show, DOC, "show");
    has(&show, &["hash", "body", "media_type", "resource"], "show");
    for k in COMMON {
        assert_eq!(row[*k], show[*k], "`{k}`");
    }
}

#[test]
fn find_hit_shape() {
    let f = farm("find");
    let hits = json(&f.r, &["find", "hello"]);
    let hit = by_kind(&hits, "source");
    has(
        hit,
        &["kind", "path", "title", "line", "text", "found_in"],
        "find",
    );
    assert_eq!(hit["found_in"], "sources");
    let found = json(&f.r, &["find", "Contract"]);
    let yak_hit = by_kind(&found, "yak");
    has(
        yak_hit,
        &["id", "path", "title", "line", "text"],
        "find (yak)",
    );
    assert_eq!(yak_hit["id"], f.yak.as_str());
    let found = json(&f.r, &["find", "release"]);
    let rel = by_kind(&found, "release");
    assert_eq!(rel["found_in"], "doks");
}

#[test]
fn refs_incoming_shape() {
    let f = farm("refs");
    let refs = json(&f.r, &["refs", &f.yak, "--incoming"]);
    has(
        &refs,
        &["kind", "path", "id", "title", "incoming", "docs"],
        "refs",
    );
    assert_eq!(refs["kind"], "yak");
    let doc = refs["docs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["path"] == "doks/links.md")
        .unwrap_or_else(|| panic!("{refs}"));
    has(doc, &["kind", "path", "line", "note"], "refs docs");
    assert_eq!(doc["kind"], "dok");
    // A yak that points at it: `kind` is the yak, `via` the relation.
    f.r.create("Child", "task", Some(&f.yak));
    let refs = json(&f.r, &["refs", &f.yak, "--incoming"]);
    let child = &refs["incoming"][0];
    has(
        child,
        &["kind", "path", "id", "title", "status", "via"],
        "refs incoming",
    );
    assert_eq!(child["kind"], "yak");
    assert_eq!(child["via"], "child");
    // A dok's incoming links: the document's identity beside the rows.
    let links = json(&f.r, &["refs", "doks/links.md", "--incoming"]);
    has(&links, &["kind", "path", "title", "incoming"], "refs <dok>");
    assert_eq!(links["kind"], "dok");
    assert_eq!(links["path"], "doks/links.md");
}

#[test]
fn attachment_shape() {
    let f = farm("attachment");
    let rows = json(&f.r, &["attachment", "list", &f.yak]);
    let row = &rows[0];
    has(
        row,
        &["kind", "path", "name", "owner", "file"],
        "attachment list",
    );
    assert_eq!(row["kind"], "attachment");
    assert_eq!(row["name"], "att.txt");
    assert_eq!(row["owner"], f.yak.as_str());
    assert!(row["path"].as_str().unwrap().ends_with("/att.txt"));
    assert!(!row["path"].as_str().unwrap().starts_with('/'));
    assert!(std::path::Path::new(row["file"].as_str().unwrap()).is_file());
}

/// `context` (contract 7): the digest a session starts from. Its yak rows are summaries (no
/// notes, no body), so they carry fewer keys than a yak document on purpose.
#[test]
fn context_shape() {
    let f = farm("context");
    let mine = f.r.create("Mine", "task", None);
    f.r.run(&["shave", &mine]);
    f.r.run(&["ask", &f.yak, "--note", "which one?"]);
    let v = json(&f.r, &["context"]);
    has(
        &v,
        &[
            "version",
            "contract",
            "limit",
            "farm",
            "actor",
            "claims",
            "inbox",
            "next",
            "overdue",
            "shaving_others",
            "read",
        ],
        "context",
    );
    assert!(v["contract"].as_u64().unwrap() >= 7);
    has(
        &v["farm"],
        &["path", "branch", "herds", "sync", "uncommitted"],
        "context farm",
    );
    has(
        &v["actor"],
        &["name", "source", "derived", "thread", "warnings"],
        "context actor",
    );
    assert_eq!(v["actor"]["name"], "tester");
    // The yak this actor shaved is its claim, with the time of its newest note.
    const ROW: &[&str] = &["id", "path", "title", "status", "type", "priority"];
    has(&v["claims"][0], ROW, "context claim");
    has(&v["claims"][0], &["last_note"], "context claim");
    assert_eq!(v["claims"][0]["id"], mine.as_str());
    // The ask is on the human side of the inbox, as a summary row.
    has(
        &v["inbox"],
        &["awaiting_human", "awaiting_agent"],
        "context inbox",
    );
    has(
        &v["inbox"]["awaiting_human"],
        &["count", "rows"],
        "context inbox",
    );
    let row = &v["inbox"]["awaiting_human"]["rows"][0];
    has(row, ROW, "context inbox row");
    has(row, &["needs"], "context inbox row");
    assert_eq!(row["id"], f.yak.as_str());
    assert!(
        row.get("description").is_none(),
        "a summary row carries no body"
    );
    has(
        &v["next"],
        &["count", "by_priority", "rows"],
        "context next",
    );
    has(&v["overdue"], &["count", "rows"], "context overdue");
}

/// `open` (contract 8): what it did, or with `--dry-run` would.
#[test]
fn open_shape() {
    let f = farm("open");
    let v = json(&f.r, &["open", &f.yak, "--dry-run"]);
    has(
        &v,
        &[
            "target",
            "placement",
            "via",
            "opened",
            "reused",
            "pane",
            "direction",
            "argv",
            "exe",
        ],
        "open",
    );
    assert_eq!(v["target"]["kind"], "link");
    // Which place depends on the multiplexer the test runs in (a developer inside tmux or Rex gets
    // a split): tests/open.rs pins that with the environment cleared. The shape is the same.
    assert!(
        matches!(v["placement"].as_str(), Some("split" | "full")),
        "{v}"
    );
    assert_eq!(v["argv"], serde_json::json!(["tui", "--open", f.yak]));
    let v = json(&f.r, &["open", "inbox", "--dry-run"]);
    assert_eq!(
        (v["target"]["kind"].as_str(), v["target"]["name"].as_str()),
        (Some("view"), Some("inbox"))
    );
    assert_eq!(json(&f.r, &["open", "--dry-run"])["target"]["kind"], "tui");
}

/// yaks-66a8: a title with an escaped apostrophe and a ` #` was written correctly and read back
/// empty, by every command.
#[test]
fn a_title_with_an_apostrophe_and_a_hash_reads_back() {
    let r = Repo::new("jc-title-hash");
    let title = "the TUI's # lookup, isn't it #1";
    let id = r.create(title, "task", None);
    let rows = json(&r, &["list", "--all"]);
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|y| y["id"] == id.as_str())
        .unwrap();
    assert_eq!(row["title"], title, "{row}");
    assert_eq!(json(&r, &["show", &id])["title"], title);
    assert_eq!(json(&r, &["goto", "lookup"])[0]["title"], title);
}

/// `goto` (contract 8): ranked answers with the link `open` takes.
#[test]
fn goto_shape() {
    let f = farm("goto");
    let v = json(&f.r, &["goto", "contract", "--limit", "5"]);
    let rows = v.as_array().expect("an array");
    let hit = rows
        .iter()
        .find(|r| r["key"] == f.yak.as_str())
        .unwrap_or_else(|| panic!("the yak is found by its title: {v}"));
    has(
        hit,
        &["kind", "key", "title", "status", "priority", "tags", "link"],
        "goto",
    );
    assert_eq!(hit["kind"], "yak");
    assert_eq!(hit["link"], f.yak.as_str());
    // A document answers with the path `open` takes; a view by name.
    let v = json(&f.r, &["goto", "D", "one", "--kind", "dok"]);
    assert_eq!(v[0]["link"], "/doks/d1.md", "{v}");
    assert_eq!(v[0]["kind"], "dok");
    let v = json(&f.r, &["goto", "inb", "--kind", "view"]);
    assert_eq!(
        (v[0]["kind"].as_str(), v[0]["link"].as_str()),
        (Some("view"), Some("inbox"))
    );
    // Exactly the ids given, in that order; the unknown one is left out.
    let ids = format!("/doks/d1.md,nope-0000,{}", f.yak);
    let v = json(&f.r, &["goto", "--ids", &ids]);
    let keys: Vec<_> = v
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["key"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(keys, ["doks/d1.md".to_string(), f.yak.clone()]);
    assert_eq!(json(&f.r, &["goto", "zzzzqqq"]), serde_json::json!([]));
}

#[test]
fn api_shape() {
    let r = Repo::new("jc-api");
    let v = json(&r, &["api"]);
    has(&v, &["version", "contract"], "api");
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    assert!(v["contract"].as_u64().unwrap() >= 1);
}

#[test]
fn farms_shape() {
    let r = Repo::new("jc-farms");
    let v = json(&r, &["farms"]);
    let row = &v[0];
    has(
        row,
        &[
            "name",
            "farm_path",
            "checkout",
            "origin",
            "herds",
            "inbox",
            "error",
        ],
        "farms",
    );
    has(
        &row["inbox"],
        &["awaiting_human", "awaiting_agent"],
        "farms inbox",
    );
    assert!(row["herds"].is_array());
}
