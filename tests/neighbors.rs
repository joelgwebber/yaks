//! Links into other farms (yaks-1588), through the real binary: a scratch
//! farm whose `config.yaml` lists a neighbour, the short forms stored as its
//! host URL, read back by shape, given by `url` and `peek`, linted and
//! checked by `doctor`. Nothing touches the network.

mod common;
use assert_cmd::Command;
use serde_json::Value;
use std::path::PathBuf;

const P: &str = "https://github.com/fullstorydev/potemkin";

struct Farm {
    dir: PathBuf,
    /// `XDG_DATA_HOME`: where the farm worktrees live, and so the machine's
    /// farms `Farms::on_machine` lists. Two farms made to share it are on one
    /// machine.
    data: PathBuf,
}

impl Farm {
    fn new(tag: &str, neighbors: &str) -> Farm {
        Farm::on_machine_of(tag, neighbors, None)
    }

    /// A farm on the machine `other` is on (its data home), or a machine of
    /// its own.
    fn on_machine_of(tag: &str, neighbors: &str, other: Option<&Farm>) -> Farm {
        let dir = std::env::temp_dir().join(format!("yaks-neigh-{tag}-{}", std::process::id()));
        common::cleanup(&dir);
        common::git_init(&dir);
        let data = other.map_or_else(|| common::data_home(&dir), |o| o.data.clone());
        let f = Farm { dir, data };
        f.run(&["init", "--no-skills"]);
        let config = f.root().join("config.yaml");
        let mut text = std::fs::read_to_string(&config).unwrap();
        text.push_str(neighbors);
        std::fs::write(config, text).unwrap();
        f
    }

    fn cmd(&self, args: &[&str]) -> std::process::Output {
        Command::cargo_bin("yaks")
            .unwrap()
            .current_dir(&self.dir)
            .env("XDG_DATA_HOME", &self.data)
            .env("XDG_CACHE_HOME", common::cache_home(&self.dir))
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
            "{args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn root(&self) -> PathBuf {
        PathBuf::from(self.run(&["path"]).trim())
    }

    /// A yak made with `body`; its id and what the command said on stderr.
    fn create(&self, body: &str) -> (String, String) {
        let out = self.cmd(&["create", "A yak", "--body", body, "--json"]);
        assert!(out.status.success(), "{out:?}");
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        (
            v["id"].as_str().unwrap().to_string(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }

    /// The yak's file as stored.
    fn file(&self, id: &str) -> String {
        let (h, tail) = id.split_once('-').unwrap();
        let path = self.root().join(format!("{h}/yaks/{}/{id}.md", &tail[..2]));
        std::fs::read_to_string(path).unwrap()
    }

    fn doctor(&self) -> Vec<(String, String)> {
        let out = self.cmd(&["doctor", "--json"]);
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        v.as_array()
            .unwrap()
            .iter()
            .map(|i| {
                (
                    i["kind"].as_str().unwrap().to_string(),
                    i["message"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    }
}

impl Drop for Farm {
    fn drop(&mut self) {
        common::cleanup(&self.dir);
    }
}

const BLOCK: &str = "neighbors:\n  potemkin:\n    url: https://github.com/fullstorydev/potemkin\n";

#[test]
fn short_forms_are_stored_as_the_neighbours_urls_and_read_back_by_shape() {
    let f = Farm::new("store", BLOCK);
    let (id, _) = f.create(
        "[a yak](potemkin-30c8) [a dok](potemkin:/doks/x.md#setup) \
         [a dir](potemkin:code:village/todo/) [a commit](potemkin:commit:5b68be59) \
         [nobody](nobody:/doks/x.md)",
    );
    let stored = f.file(&id);
    for want in [
        format!("[a yak]({P}/blob/yaks/potemkin/yaks/30/potemkin-30c8.md)"),
        format!("[a dok]({P}/blob/yaks/doks/x.md#setup)"),
        format!("[a dir]({P}/tree/HEAD/village/todo)"),
        format!("[a commit]({P}/commit/5b68be59)"),
        "[nobody](nobody:/doks/x.md)".to_string(),
    ] {
        assert!(stored.contains(&want), "{want} not in {stored}");
    }
    // The setting is not needed to read a stored URL: `peek` names it by its shape.
    let peek = f.cmd(&["peek", &format!("{P}/commit/5b68be59")]);
    assert!(!peek.status.success());
    let err = String::from_utf8_lossy(&peek.stderr);
    assert!(err.contains("potemkin:commit:5b68be5"), "{err}");
    assert!(err.contains(&format!("{P}/commit/5b68be59")), "{err}");
    // `url` takes the short forms; a name that is no neighbour fails.
    for (arg, want) in [
        (
            "potemkin-30c8",
            format!("{P}/blob/yaks/potemkin/yaks/30/potemkin-30c8.md"),
        ),
        ("potemkin:/doks/x.md", format!("{P}/blob/yaks/doks/x.md")),
        (
            "potemkin:code:src/a.rs@3f2a9c1:12-20",
            format!("{P}/blob/3f2a9c1/src/a.rs#L12-L20"),
        ),
        ("potemkin:commit:5b68be59", format!("{P}/commit/5b68be59")),
    ] {
        assert_eq!(f.run(&["url", arg]).trim(), want, "{arg}");
        let peek = f.cmd(&["peek", arg]);
        let err = String::from_utf8_lossy(&peek.stderr);
        assert!(err.contains("in another repository"), "{arg}: {err}");
    }
    assert!(!f.cmd(&["url", "nobody:/doks/x.md"]).status.success());
    // The stored URLs are not broken links; the unknown name is.
    let broken: Vec<_> = f
        .doctor()
        .into_iter()
        .filter(|(k, _)| k == "broken-link")
        .collect();
    assert_eq!(broken.len(), 1, "{broken:?}");
    assert!(broken[0].1.contains("nobody:/doks/x.md"), "{broken:?}");
}

#[test]
fn a_flow_map_config_reads_and_the_bare_id_is_linted() {
    let f = Farm::new(
        "flow",
        "neighbors: {potemkin: {url: https://github.com/fullstorydev/potemkin}}\n",
    );
    let (id, err) = f.create("see potemkin-30c8 and potemkin-farm");
    assert!(
        err.contains("`potemkin-30c8` is a yak of a neighbour farm: link it"),
        "{err}"
    );
    assert!(err.contains("[potemkin-30c8](potemkin-30c8)"), "{err}");
    assert!(!err.contains("potemkin-farm"), "{err}");
    // The write only warned: the text is as given.
    assert!(
        f.file(&id).contains("see potemkin-30c8 and"),
        "{}",
        f.file(&id)
    );
    assert_eq!(
        f.run(&["url", "potemkin-30c8"]).trim(),
        format!("{P}/blob/yaks/potemkin/yaks/30/potemkin-30c8.md")
    );
}

#[test]
fn doctor_reports_a_bad_entry_a_twice_claimed_herd_and_an_unrewritten_short_form() {
    let f = Farm::new(
        "doctor",
        "neighbors:\n  potemkin:\n    url: https://github.com/fullstorydev/potemkin\n  \
         other:\n    url: https://github.com/o/other\n    herds: [potemkin]\n  \
         broken:\n    branch: x\n  \
         far:\n    url: https://git.example.com/o/far\n",
    );
    let issues = f.doctor();
    let neighbors: Vec<&str> = issues
        .iter()
        .filter(|(k, _)| k == "bad-neighbor")
        .map(|(_, m)| m.as_str())
        .collect();
    assert_eq!(neighbors.len(), 3, "{neighbors:?}");
    assert!(neighbors.iter().any(|m| m.contains("broken: no `url:`")));
    assert!(
        neighbors
            .iter()
            .any(|m| m.contains("potemkin is claimed by potemkin and by other"))
    );
    assert!(
        neighbors
            .iter()
            .any(|m| m.contains("far: url:") && m.contains("yaks.host"))
    );
    // A short form a hand edit left (writers rewrite it) is named, with its URL.
    let (id, _) = f.create("x");
    let (h, tail) = id.split_once('-').unwrap();
    let path = f.root().join(format!("{h}/yaks/{}/{id}.md", &tail[..2]));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text.replace("x\n", "[d](potemkin:/doks/x.md)\n")).unwrap();
    let broken: Vec<_> = f
        .doctor()
        .into_iter()
        .filter(|(k, _)| k == "broken-link")
        .collect();
    assert_eq!(broken.len(), 1, "{broken:?}");
    assert!(
        broken[0]
            .1
            .contains(&format!("write {P}/blob/yaks/doks/x.md")),
        "{broken:?}"
    );
}

/// A neighbour that is a farm of its own on this machine: its code repository
/// (`origin` the neighbour's URL, a committed `src/lib.rs`) and the farm
/// `init` made in it. Returns it and the id of a yak in it.
fn neighbour_here(tag: &str, mine: &Farm) -> (Farm, String) {
    let n = Farm::on_machine_of(tag, "", Some(mine));
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .current_dir(&n.dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["remote", "add", "origin", P]);
    // Its yaks are of the herd `mine` calls it by (`potemkin-<hex>`).
    git(&["config", "yaks.herd", "potemkin"]);
    std::fs::create_dir_all(n.dir.join("src")).unwrap();
    std::fs::write(n.dir.join("src/lib.rs"), "pub fn a() {}\npub fn b() {}\n").unwrap();
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "the code"]);
    let (id, _) = n.create("The neighbour's own words.");
    (n, id)
}

/// The URL of yak `id` in the neighbour's farm, as a host shows it.
fn yak_url(id: &str) -> String {
    let (h, tail) = id.split_once('-').unwrap();
    format!("{P}/blob/yaks/{h}/yaks/{}/{id}.md", &tail[..2])
}

#[test]
fn a_neighbour_checked_out_here_is_peeked_and_doctor_checks_its_links() {
    let f = Farm::new("local", BLOCK);
    // Not checked out on this machine: the old error, now with the reason.
    let lonely = f.cmd(&["peek", &format!("{P}/blob/main/src/lib.rs")]);
    let err = String::from_utf8_lossy(&lonely.stderr);
    assert!(!lonely.status.success(), "{err}");
    assert!(err.contains("in another repository"), "{err}");
    assert!(
        err.contains("fullstorydev/potemkin is not checked out here"),
        "{err}"
    );

    let (n, id) = neighbour_here("local-nb", &f);
    let peek = |dest: &str| f.cmd(&["peek", dest]);
    let said = |o: &std::process::Output| {
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    };

    // A yak and a code range, read in the neighbour's farm and checkout.
    let o = peek(&yak_url(&id));
    assert!(o.status.success(), "{}", said(&o));
    let text = said(&o);
    assert!(text.contains(&format!("── {id}")), "{text}");
    assert!(text.contains("The neighbour's own words."), "{text}");
    let o = peek(&format!("{P}/blob/main/src/lib.rs#L2"));
    assert!(o.status.success(), "{}", said(&o));
    let text = said(&o);
    assert!(text.contains("potemkin:code:src/lib.rs"), "{text}");
    assert!(
        text.contains("pub fn b() {}") && !text.contains("pub fn a() {}"),
        "{text}"
    );
    // The short forms read the same, through `neighbors:`.
    let o = peek(&format!("potemkin-{}", id.split_once('-').unwrap().1));
    assert!(
        said(&o).contains("The neighbour's own words."),
        "{}",
        said(&o)
    );

    // Missing there: the browser's old error, with why.
    let o = peek(&format!("{P}/blob/main/src/nope.rs"));
    assert!(!o.status.success());
    let text = said(&o);
    assert!(text.contains("open it in a browser"), "{text}");
    assert!(text.contains("nope.rs"), "{text}");
    let o = peek(&yak_url("potemkin-ffff"));
    assert!(!o.status.success());
    assert!(said(&o).contains("open it in a browser"), "{}", said(&o));

    // `doctor`: the links that are there are quiet, the missing ones broken.
    f.create(&format!(
        "[yak]({}) [code]({P}/blob/main/src/lib.rs#L1) [gone]({P}/blob/main/src/nope.rs) \
         [commit]({P}/commit/0123456789abcdef)",
        yak_url(&id)
    ));
    let broken: Vec<_> = f
        .doctor()
        .into_iter()
        .filter(|(k, _)| k == "broken-link")
        .collect();
    assert_eq!(broken.len(), 1, "{broken:?}");
    assert!(broken[0].1.contains("nope.rs"), "{broken:?}");
    assert!(broken[0].1.contains("fullstorydev/potemkin"), "{broken:?}");
    drop(n);
}
