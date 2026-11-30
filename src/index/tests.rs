//! The index against a scratch farm in a scratch git repository.

use super::*;
use crate::matcher::parse;
use std::process::Command;

struct Scratch {
    root: PathBuf,
    farm: PathBuf,
    cache: PathBuf,
    clock: i64,
}

fn git(dir: &Path, args: &[&str], date: Option<i64>) {
    let mut c = Command::new("git");
    c.arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args);
    if let Some(d) = date {
        let d = format!("{d} +0000");
        c.env("GIT_AUTHOR_DATE", &d).env("GIT_COMMITTER_DATE", &d);
    }
    let out = c.output().unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

impl Scratch {
    /// A repository whose farm is its `farm/` subdirectory (so the prefix
    /// handling is exercised), with one commit.
    fn new(tag: &str) -> Scratch {
        let root = std::env::temp_dir().join(format!("yaks-index-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let farm = root.join("farm");
        std::fs::create_dir_all(&farm).unwrap();
        git(&root, &["init", "-q"], None);
        let mut s = Scratch {
            cache: root.join("cache"),
            root,
            farm,
            clock: 1_700_000_000,
        };
        s.write("yak/yaks/yak-0001.md", "---\nid: yak-0001\ntitle: Derived index\nstatus: shaving\ntags:\n- perf\n---\n\nThe cache holds a phrase: quick brown fox. See issues/123.\n");
        s.write("yak/yaks/yak-0002.md", "---\nid: yak-0002\ntitle: Café notes\nstatus: hairy\ntags:\n- tui\n---\n\nLinks [one](yak-0001) and [d](/doks/design/x.md#setup).\n");
        s.write(
            "doks/design/x.md",
            "---\ntype: topic\n---\n# X design\n\nQuick thoughts on the quick fox.\n",
        );
        s.commit("first");
        s
    }
    fn write(&self, rel: &str, text: &str) {
        let p = self.farm.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    fn commit(&mut self, msg: &str) -> i64 {
        self.clock += 1000;
        git(&self.root, &["add", "-A"], None);
        git(&self.root, &["commit", "-q", "-m", msg], Some(self.clock));
        self.clock
    }
    fn index(&self) -> Index {
        Index::open_in(&self.farm, &self.cache).unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn find(i: &Index, q: &str) -> Vec<String> {
    let mut v: Vec<String> = i
        .search(&parse(q, false), Sort::Relevance, 50)
        .unwrap()
        .into_iter()
        .map(|h| h.path)
        .collect();
    v.sort();
    v
}

const Y1: &str = "yak/yaks/yak-0001.md";
const Y2: &str = "yak/yaks/yak-0002.md";
const X: &str = "doks/design/x.md";

#[test]
fn cold_build_finds_words_phrases_prefixes_and_identifiers() {
    let s = Scratch::new("cold");
    let mut i = s.index();
    assert_eq!(i.len(), 0);
    let r = i.refresh().unwrap();
    assert_eq!((r.indexed, r.removed), (3, 0));
    assert_eq!(i.len(), 3);
    assert_eq!(find(&i, "quick"), [X, Y1]);
    assert_eq!(find(&i, "\"quick brown\""), [Y1]);
    assert_eq!(find(&i, "\"brown quick\""), Vec::<String>::new());
    // folded: accents and case
    assert_eq!(find(&i, "CAFE"), [Y2]);
    // a prefix, as typed
    let p = i.search(&parse("quic", true), Sort::Relevance, 10).unwrap();
    assert_eq!(p.len(), 2);
    // an identifier is one term and its parts
    assert_eq!(find(&i, "issues/123"), [Y1]);
    assert_eq!(find(&i, "issues 123"), [Y1]);
    assert_eq!(find(&i, "\"issues 123\""), [Y1]);
    // not, and a lone not
    assert_eq!(find(&i, "quick -brown"), [X]);
    assert_eq!(find(&i, "-quick"), [Y2]);
    // the path's words
    assert_eq!(find(&i, "path:design"), [X]);
}

#[test]
fn field_terms_scope_to_frontmatter_values() {
    let s = Scratch::new("fields");
    let mut i = s.index();
    i.refresh().unwrap();
    assert_eq!(find(&i, "status:shaving"), [Y1]);
    assert_eq!(
        find(&i, "STATUS:Hairy"),
        Vec::<String>::new()
            .into_iter()
            .chain([Y2.to_string()])
            .collect::<Vec<_>>()
    );
    assert_eq!(find(&i, "tag:tui"), [Y2]);
    assert_eq!(find(&i, "tags:perf"), [Y1]);
    assert_eq!(find(&i, "kind:topic"), [X]);
    assert_eq!(find(&i, "kind:yak"), [Y1, Y2]);
    assert_eq!(find(&i, "type:topic"), [X]);
    assert_eq!(find(&i, "title:cafe"), [Y2]);
    // a prefix of a value
    let p = i
        .search(&parse("status:sha", true), Sort::Relevance, 10)
        .unwrap();
    assert_eq!(p.len(), 1);
    // an unscoped search sees frontmatter values
    assert_eq!(find(&i, "hairy"), [Y2]);
}

#[test]
fn link_edges_and_backlinks() {
    let s = Scratch::new("links");
    let mut i = s.index();
    i.refresh().unwrap();
    assert_eq!(i.backlinks("yak-0001").unwrap(), [Y2]);
    assert_eq!(i.backlinks("doks/design/x.md").unwrap(), [Y2]);
    assert_eq!(i.backlinks("/doks/design/x.md#setup").unwrap(), [Y2]);
    assert_eq!(
        i.backlinks("doks/design/x.md#other").unwrap(),
        Vec::<String>::new()
    );
    assert_eq!(
        i.outgoing(Y2).unwrap().unwrap(),
        ["doks/design/x.md", "doks/design/x.md#setup", "yak-0001"]
    );
    assert_eq!(i.outgoing("nope.md").unwrap(), None);
}

#[test]
fn refresh_after_an_edit_reindexes_only_that_file() {
    let mut s = Scratch::new("edit");
    let mut i = s.index();
    i.refresh().unwrap();
    // nothing changed: nothing written
    assert_eq!(i.refresh().unwrap(), Refreshed::default());
    s.write(
        X,
        "---\ntype: topic\n---\n# X design\n\nNow about zebras, and [y](yak-0002).\n",
    );
    // sleep past the mtime granularity is not needed: the size changed
    let r = i.refresh().unwrap();
    assert_eq!((r.indexed, r.removed), (1, 0));
    assert_eq!(find(&i, "zebras"), [X]);
    assert_eq!(find(&i, "quick"), [Y1]);
    assert_eq!(i.backlinks("yak-0002").unwrap(), [X]);
    s.commit("edit x");
}

#[test]
fn a_commit_moves_modified_times_and_the_log_is_incremental() {
    let mut s = Scratch::new("commit");
    let first = s.clock;
    let mut i = s.index();
    i.refresh().unwrap();
    for p in [Y1, Y2, X] {
        assert_eq!(i.modified(p).unwrap(), Some(first), "{p}");
    }
    // edit one file and commit
    s.write(
        Y1,
        "---\nid: yak-0001\ntitle: Derived index\nstatus: shorn\ntags:\n- perf\n---\n\nDone.\n",
    );
    let second = s.commit("shear");
    let r = i.refresh().unwrap();
    assert_eq!(r.indexed, 1);
    assert_eq!(i.modified(Y1).unwrap(), Some(second));
    assert_eq!(i.modified(Y2).unwrap(), Some(first));
    // a commit that touches a file the index already has with the same bytes
    // (an amend of the time only) moves nothing; a new commit on another file
    // changes only that one
    s.write(
        Y2,
        "---\nid: yak-0002\ntitle: Café notes\nstatus: shorn\ntags:\n- tui\n---\n\nChanged.\n",
    );
    let third = s.commit("y2");
    i.refresh().unwrap();
    assert_eq!(i.modified(Y2).unwrap(), Some(third));
    assert_eq!(i.modified(X).unwrap(), Some(first));
    // sorted by modified time: newest first
    let hits = i.search(&parse("", false), Sort::Modified, 10).unwrap();
    assert_eq!(
        hits.iter().map(|h| h.path.as_str()).collect::<Vec<_>>(),
        [Y2, Y1, X]
    );
}

#[test]
fn committing_an_already_indexed_dirty_file_sets_its_git_time() {
    let mut s = Scratch::new("dirty");
    let first = s.clock;
    let mut i = s.index();
    // a dirty edit: its time is the file's own, not git's
    s.write(X, "---\ntype: topic\n---\n# X design\n\nDirty text.\n");
    i.refresh().unwrap();
    let m = i.modified(X).unwrap().unwrap();
    assert!(m > first, "file mtime {m} should be recent");
    assert_eq!(i.modified(Y1).unwrap(), Some(first));
    // commit it: same bytes, same stat, but git now has its time
    let second = s.commit("x");
    let r = i.refresh().unwrap();
    assert_eq!(r.indexed, 1);
    assert_eq!(i.modified(X).unwrap(), Some(second));
}

#[test]
fn a_mechanical_commit_is_skipped() {
    let mut s = Scratch::new("mech");
    let first = s.clock;
    let mut i = s.index();
    i.refresh().unwrap();
    // a layout rewrite of every file, marked mechanical
    for p in [Y1, Y2, X] {
        let mut t = std::fs::read_to_string(s.farm.join(p)).unwrap();
        t.push_str("\n<!-- migrated -->\n");
        s.write(p, &t);
    }
    s.clock += 1000;
    git(&s.root, &["add", "-A"], None);
    git(
        &s.root,
        &["commit", "-q", "-m", "migrate\n\nMechanical: schema 11"],
        Some(s.clock),
    );
    let r = i.refresh().unwrap();
    assert_eq!(
        r.indexed, 3,
        "the bytes changed, so the documents are rewritten"
    );
    for p in [Y1, Y2, X] {
        assert_eq!(
            i.modified(p).unwrap(),
            Some(first),
            "{p} keeps its real time"
        );
    }
    // a real edit afterwards wins over both
    s.write(X, "---\ntype: topic\n---\n# X\n\nReal.\n");
    let third = s.commit("real");
    i.refresh().unwrap();
    assert_eq!(i.modified(X).unwrap(), Some(third));
}

#[test]
fn a_deleted_file_leaves_the_index() {
    let mut s = Scratch::new("del");
    let mut i = s.index();
    i.refresh().unwrap();
    std::fs::remove_file(s.farm.join(X)).unwrap();
    let r = i.refresh().unwrap();
    assert_eq!((r.indexed, r.removed), (0, 1));
    assert_eq!(i.len(), 2);
    assert_eq!(find(&i, "quick"), [Y1]);
    assert_eq!(i.modified(X).unwrap(), None);
    // the link edge to it is gone with the source, not with the target
    assert_eq!(i.backlinks("doks/design/x.md").unwrap(), [Y2]);
    s.commit("rm");
    assert_eq!(i.refresh().unwrap(), Refreshed::default());
}

#[test]
fn a_new_yak_turns_bare_ids_in_other_documents_into_edges() {
    let mut s = Scratch::new("ids");
    s.write("doks/y.md", "Mentions yak-0003 in prose.\n");
    let mut i = s.index();
    i.refresh().unwrap();
    assert_eq!(i.backlinks("yak-0003").unwrap(), Vec::<String>::new());
    s.write(
        "yak/yaks/yak-0003.md",
        "---\nid: yak-0003\ntitle: New\nstatus: hairy\n---\n\nbody\n",
    );
    i.refresh().unwrap();
    assert_eq!(i.backlinks("yak-0003").unwrap(), ["doks/y.md"]);
}

#[test]
fn reopening_is_warm_and_a_version_mismatch_rebuilds() {
    let s = Scratch::new("warm");
    {
        let mut i = s.index();
        i.refresh().unwrap();
    }
    let mut i = s.index();
    assert_eq!(i.len(), 3);
    assert_eq!(i.refresh().unwrap(), Refreshed::default());
    drop(i);
    // an index that is not ours (a corrupt meta) is wiped and rebuilt
    std::fs::write(s.cache.join("meta.json"), "{ not json").unwrap();
    let mut i = s.index();
    assert_eq!(i.len(), 0);
    assert_eq!(i.refresh().unwrap().indexed, 3);
}

#[test]
fn outside_git_the_file_time_is_the_modified_time() {
    let root = std::env::temp_dir().join(format!("yaks-index-nogit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("a.md"), "hello\n").unwrap();
    // Not inside a repository only when the temp dir is not in one: skip
    // the claim otherwise (the test still shows the index builds).
    let mut i = Index::open_in(&root, &root.join(".cache")).unwrap();
    i.refresh().unwrap();
    let t = i.modified("a.md").unwrap().unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    assert!((now - t).abs() < 60);
    assert_eq!(find(&i, "hello"), ["a.md"]);
    let _ = std::fs::remove_dir_all(&root);
}

/// The bench: `YAKS_INDEX_BENCH=<farm dir> cargo test --release -p yaks
/// index_bench -- --ignored --nocapture`. The farm must be inside a git
/// repository (a clone, never the real farm: the bench rewrites one file).
#[test]
#[ignore]
fn index_bench() {
    use std::time::Instant;
    let Ok(farm) = std::env::var("YAKS_INDEX_BENCH") else {
        eprintln!("set YAKS_INDEX_BENCH=<farm dir>");
        return;
    };
    let farm = PathBuf::from(farm);
    let cache = std::env::temp_dir().join(format!("yaks-index-bench-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    let t = Instant::now();
    let mut i = Index::open_in(&farm, &cache).unwrap();
    let r = i.refresh().unwrap();
    eprintln!("cold build: {:?} ({} documents)", t.elapsed(), r.indexed);
    let size: u64 = std::fs::read_dir(&cache)
        .unwrap()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum();
    eprintln!("index size: {:.1} MB", size as f64 / 1e6);
    drop(i);
    let t = Instant::now();
    let mut i = Index::open_in(&farm, &cache).unwrap();
    let open = t.elapsed();
    let t = Instant::now();
    let r = i.refresh().unwrap();
    eprintln!(
        "warm open {open:?} + refresh of an untouched farm {:?} ({r:?})",
        t.elapsed()
    );
    let target = i
        .search(&parse("", false), Sort::Modified, 1)
        .unwrap()
        .remove(0)
        .path;
    let abs = farm.join(&target);
    let mut text = std::fs::read_to_string(&abs).unwrap();
    text.push_str("\nbench edit\n");
    std::fs::write(&abs, text).unwrap();
    let t = Instant::now();
    let r = i.refresh().unwrap();
    eprintln!(
        "refresh after one edit ({target}): {:?} ({r:?})",
        t.elapsed()
    );
    let t = Instant::now();
    let hits = i
        .search(&parse("derived index", false), Sort::Relevance, 20)
        .unwrap();
    eprintln!("phrase query: {:?} ({} hits)", t.elapsed(), hits.len());
    let _ = std::fs::remove_dir_all(&cache);
}
