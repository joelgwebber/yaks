//! Schema 12 (yaks-adb5): sources are filed by month, as session notes are.
//! A source `sources/<date>-<sha8>-<slug>.md` and the directory beside it
//! move to `sources/YYYY/MM/`, the year and month of the date its name leads
//! with ([`crate::sources::month_dir`]); file names do not change, so ids stay
//! what they were. Three commits on a farm branch, each stamped `Mechanical:`
//! so a file's modified time survives them ([`crate::index`] skips mechanical
//! commits and carries a time across a mechanical rename):
//!
//! 1. **The move** ([`plan_moves`]): every dated source file and sibling
//!    directory, live under `sources/` or archived under
//!    `.archive/sources/`, renamed with no change to a byte, so git pairs
//!    every rename at 100%. A name without a leading date is left where it
//!    is and reported.
//! 2. **The links** ([`rewrite_ref`]): every link and frontmatter reference
//!    to a moved source written at its new place. In yak bodies, their
//!    markdown attachments, doks, schemas and session notes (link
//!    destinations and frontmatter), and the `part_of:` and `superseded_by:`
//!    of a source's own frontmatter; never a source's body (a snapshot, whose
//!    relative links still hold: its directory moved with it), code, prose,
//!    or a pinned link (`@rev`, which names the path as it was).
//! 3. **The marker**: `schema` (and a `.yaks/schema` stub) says 12.
//!
//! [`plan`] reads only; [`apply`] writes and commits. A farm outside git gets
//! the same edits in place, with no commits. An interrupted run is run again:
//! a moved file is not moved twice, and the rewrite is idempotent (a dated
//! path is never rewritten). The flat paths are read here and nowhere else.

use crate::fields::{Fields, Value};
use crate::links::{self, From};
use crate::sources::{SOURCES_DIR, month_dir};
use crate::store;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// What the schema-12 stage did (or would do).
#[derive(Debug, Default, Clone)]
pub struct Report {
    /// Source files moved into their month directory.
    pub moved_files: usize,
    /// Sibling directories moved beside them.
    pub moved_dirs: usize,
    /// Entries of `sources/` with no leading date, left where they are.
    pub undated: Vec<String>,
    /// The move commit (short hash), on a farm branch.
    pub move_commit: Option<String>,
    /// References rewritten (link destinations and frontmatter entries), and
    /// in how many files.
    pub links: usize,
    pub link_files: usize,
    /// The links commit.
    pub links_commit: Option<String>,
    /// The commit writing the `schema` marker.
    pub marker_commit: Option<String>,
}

impl Report {
    pub fn is_empty(&self) -> bool {
        self.moved_files == 0 && self.moved_dirs == 0 && self.links == 0
    }
}

/// One path the move renames, from the farm root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub from: String,
    pub to: String,
    pub dir: bool,
}

/// The directories that hold sources flat before schema 12: live, and in
/// the archive (which keeps the path an item had).
fn source_roots() -> [String; 2] {
    [
        SOURCES_DIR.to_string(),
        format!("{}/{SOURCES_DIR}", crate::archive::DIR),
    ]
}

/// The schema-12 move: each dated entry directly under `sources/` (and
/// `.archive/sources/`), a source's file or its sibling directory, to the
/// month its name says. Sorted. Refuses when a destination already exists.
/// The second value lists the entries with no leading date, left in place.
pub fn plan_moves(root: &Path) -> Result<(Vec<Move>, Vec<String>)> {
    let mut out = Vec::new();
    let mut undated = Vec::new();
    for base in source_roots() {
        let Ok(rd) = std::fs::read_dir(root.join(&base)) else {
            continue;
        };
        let mut entries: Vec<(String, bool)> = rd
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_str()?.to_string();
                let dir = e.file_type().ok()?.is_dir();
                Some((n, dir))
            })
            .filter(|(n, _)| !n.starts_with('.'))
            .collect();
        entries.sort();
        for (name, dir) in entries {
            let stem = if dir {
                name.as_str()
            } else {
                match name.strip_suffix(".md") {
                    Some(s) => s,
                    None => {
                        undated.push(format!("{base}/{name}"));
                        continue;
                    }
                }
            };
            let Some(month) = month_dir(stem) else {
                // A year directory of the new layout is not an entry to move.
                let is_year = dir && name.len() == 4 && name.bytes().all(|b| b.is_ascii_digit());
                if !is_year {
                    undated.push(format!("{base}/{name}"));
                }
                continue;
            };
            // `sources/2026/11` from the live month; the archive keeps its prefix.
            let month = format!("{base}{}", &month[SOURCES_DIR.len()..]);
            let from = format!("{base}/{name}");
            let to = format!("{month}/{name}");
            if std::fs::symlink_metadata(root.join(&to)).is_ok() {
                anyhow::bail!("cannot move {from} to {to}: {to} already exists; nothing was moved");
            }
            out.push(Move { from, to, dir });
        }
    }
    Ok((out, undated))
}

fn apply_moves(root: &Path, moves: &[Move]) -> Result<()> {
    for m in moves {
        let to = root.join(&m.to);
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating {}", parent.display()))?;
        }
        std::fs::rename(root.join(&m.from), &to)
            .with_context(|| format!("moving {} to {}", m.from, m.to))?;
    }
    Ok(())
}

// ------------------------------------------------------------------- links

/// One reference to a source as written, from the farm root
/// (`/sources/<name>.md#x`, `sources/<name>/shot.png`,
/// `/.archive/sources/<name>.md`, a leading `/` or none), at its schema-12
/// place: `YYYY/MM/` inserted after `sources/`. `None` when it is not such a
/// reference, is already dated, names an undated name, or is pinned to a
/// revision (`@<rev>`), which names the file as it was then.
pub fn rewrite_ref(r: &str) -> Option<String> {
    let lead_len = r.len() - r.trim_start_matches('/').len();
    let (lead, rest) = r.split_at(lead_len);
    let (prefix, after) = match rest.strip_prefix(&format!("{}/", crate::archive::DIR)) {
        Some(a) => (format!("{}/", crate::archive::DIR), a),
        None => (String::new(), rest),
    };
    let after = after.strip_prefix("sources/")?;
    let end = after.find(['/', '#', '@', '?']).unwrap_or(after.len());
    let (seg, tail) = after.split_at(end);
    if tail.split('#').next().is_some_and(|p| p.contains('@')) {
        return None;
    }
    let name = seg.strip_suffix(".md").unwrap_or(seg);
    let month = month_dir(&links::percent_decode(name))?;
    let ym = &month[SOURCES_DIR.len() + 1..];
    Some(format!("{lead}{prefix}sources/{ym}/{seg}{tail}"))
}

/// A link destination written in `from`, at its schema-12 place: only a
/// farm path that reads from the farm root (a `/` path anywhere, or a
/// relative one in a yak or an attachment) is one; a dok's relative link is
/// relative to the dok.
fn rewrite_dest(dest: &str, from: From) -> Option<String> {
    let rooted = dest.starts_with('/') || matches!(from, From::Yak | From::Attachment(_));
    if !rooted || dest.contains("://") {
        return None;
    }
    rewrite_ref(dest)
}

/// The frontmatter keys whose entries name a source.
const SOURCE_KEYS: &[&str] = &["sources", "part_of", "superseded_by"];

/// `fields` with every scalar source reference of [`SOURCE_KEYS`] at its
/// schema-12 place (a map item, a source's provenance, is not a reference),
/// and how many entries changed.
pub fn source_fields(fields: &mut Fields) -> usize {
    let mut n = 0;
    for key in SOURCE_KEYS {
        let Some(v) = fields.get(key) else { continue };
        let mut changed = 0;
        let fix = |item: &Value, changed: &mut usize| match item {
            Value::Plain(s) | Value::Str(s) => match rewrite_ref(s.trim()) {
                Some(new) => {
                    *changed += 1;
                    Value::Str(new)
                }
                None => item.clone(),
            },
            other => other.clone(),
        };
        let new = match &v {
            Value::List(items) => Value::List(items.iter().map(|i| fix(i, &mut changed)).collect()),
            other => fix(other, &mut changed),
        };
        if changed > 0 {
            let one_line = fields.raw(key).is_some_and(|t| !t.contains('\n'));
            if one_line && matches!(new, Value::List(_)) {
                fields.set_flow(key, &new);
            } else {
                fields.set(key, &new);
            }
            n += changed;
        }
    }
    n
}

/// One file's text with its source references at their schema-12 place:
/// the frontmatter's [`SOURCE_KEYS`] and, unless `body` is false (a
/// source's snapshot), the body's link destinations. The new text and the
/// count.
pub fn rewrite_text(text: &str, from: From, body: bool) -> (String, usize) {
    let mut doc = crate::document::Document::parse("", text);
    let (mut out, mut n) = (text.to_string(), 0);
    if doc.has_frontmatter() {
        let f = source_fields(&mut doc.fields);
        if f > 0 {
            out = doc.render();
            n += f;
        }
    }
    if body {
        let b = store::split_frontmatter(&out).map_or(out.as_str(), |(_, b)| b);
        let head = out[..out.len() - b.len()].to_string();
        let (b, l) = links::rewrite(b, |dest| rewrite_dest(dest, from));
        if l > 0 {
            out = format!("{head}{b}");
            n += l;
        }
    }
    (out, n)
}

/// Every file that may refer to a source, from the farm root, with how its
/// links read and whether its body is rewritten: yak files and their
/// markdown attachments, doks, schemas, session notes (bodies too), and the
/// sources' own files (frontmatter only), live and archived.
fn referring_files(root: &Path) -> Vec<(PathBuf, Kind)> {
    let mut out: Vec<(PathBuf, Kind)> = Vec::new();
    for path in store::yak_files(root) {
        let Some(id) = path.file_stem().and_then(|s| s.to_str()).map(String::from) else {
            continue;
        };
        for a in crate::attachments::list_attachments_any(root, &id) {
            if links::is_markdown_name(&a.name) && a.path.is_file() {
                out.push((a.path, Kind::Attachment(id.clone())));
            }
        }
        out.push((path, Kind::Yak));
    }
    let mut docs = crate::doks::dok_paths(root);
    docs.extend(crate::sessions::paths(root));
    if let Ok(rd) = std::fs::read_dir(root.join(crate::schemas::SCHEMAS_DIR)) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.ends_with(".md") && e.path().is_file() {
                docs.push(format!("{}/{n}", crate::schemas::SCHEMAS_DIR));
            }
        }
    }
    // Archived doks keep their links too.
    let mut archived = Vec::new();
    walk_md(&root.join(crate::archive::DIR), &mut archived);
    for p in archived {
        let rel = store::rel_path(root, &p);
        let inner = &rel[crate::archive::DIR.len() + 1..];
        if crate::doks::is_dok_path(inner) {
            docs.push(rel);
        }
    }
    for rel in docs {
        out.push((root.join(&rel), Kind::Dok(rel)));
    }
    // The sources, where they are: flat before the move, dated after.
    for base in source_roots() {
        for dir in [root.join(&base)] {
            let mut files = Vec::new();
            source_files(&dir, &mut files);
            out.extend(files.into_iter().map(|p| (p, Kind::Source)));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

/// How a referring file is read.
#[derive(Debug, Clone)]
enum Kind {
    Yak,
    Attachment(String),
    Dok(String),
    Source,
}

/// The source files under a `sources/` directory, flat or in month
/// directories: `<name>.md` directly in it or in `YYYY/MM/`. Never a file of
/// a source's sibling directory.
fn source_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let md_in = |d: &Path, out: &mut Vec<PathBuf>| {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.ends_with(".md") && !n.starts_with('.') && e.path().is_file() {
                out.push(e.path());
            }
        }
    };
    md_in(dir, out);
    for y in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let yn = y.file_name().to_string_lossy().into_owned();
        if !digits(&yn, 4) || !y.path().is_dir() {
            continue;
        }
        for m in std::fs::read_dir(y.path()).into_iter().flatten().flatten() {
            let mn = m.file_name().to_string_lossy().into_owned();
            if digits(&mn, 2) && m.path().is_dir() {
                md_in(&m.path(), out);
            }
        }
    }
}

fn walk_md(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        if e.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let p = e.path();
        if p.is_dir() {
            walk_md(&p, out);
        } else if p.extension().and_then(|x| x.to_str()) == Some("md") {
            out.push(p);
        }
    }
}

/// The link rewrite of the farm at `root`, planned: `(file, new text)` for
/// each file that changes, and the counts. The same before the move and
/// after it: a reference is rewritten from its own text, never the file's
/// place.
fn plan_links(root: &Path, r: &mut Report) -> Result<Vec<(PathBuf, String)>> {
    let mut writes = Vec::new();
    for (path, kind) in referring_files(root) {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let (new, n) = match &kind {
            Kind::Yak => {
                if store::split_frontmatter(&text).is_none() {
                    continue;
                }
                rewrite_text(&text, From::Yak, true)
            }
            Kind::Attachment(id) => rewrite_text(&text, From::Attachment(id), true),
            Kind::Dok(rel) => rewrite_text(&text, From::Dok(rel), true),
            Kind::Source => rewrite_text(&text, From::Cli, false),
        };
        if n > 0 {
            r.links += n;
            r.link_files += 1;
        }
        if new != text {
            writes.push((path, new));
        }
    }
    Ok(writes)
}

// --------------------------------------------------------------- the stage

/// What the stage would do to the farm at `root`, read as it lies.
pub fn plan(root: &Path) -> Result<Report> {
    let mut r = Report::default();
    let (moves, undated) = plan_moves(root)?;
    r.moved_files = moves.iter().filter(|m| !m.dir).count();
    r.moved_dirs = moves.iter().filter(|m| m.dir).count();
    r.undated = undated;
    plan_links(root, &mut r)?;
    Ok(r)
}

/// Apply the stage to the farm at `root`, then write the `schema` marker (and
/// a `.yaks/schema` stub, so a yaks older than both says "upgrade"). On a
/// farm branch, three commits (the move, the links, the marker), the first
/// two skipped when they have nothing; the caller has refused a dirty farm
/// and holds the lock.
pub fn apply(root: &Path) -> Result<Report> {
    let mut r = Report::default();
    let branch = store::farm_git(root).map(|fg| fg.top);
    let commit = |msg: &str| -> Result<Option<String>> {
        match &branch {
            Some(top) => crate::migrate::commit_all(top, msg).map(Some),
            None => Ok(None),
        }
    };

    let (moves, undated) = plan_moves(root)?;
    r.moved_files = moves.iter().filter(|m| !m.dir).count();
    r.moved_dirs = moves.iter().filter(|m| m.dir).count();
    r.undated = undated;
    apply_moves(root, &moves)?;
    if !moves.is_empty() {
        r.move_commit = commit(&format!(
            "yaks: file the sources by month, schema 12 ({} file(s), {} director(ies) to sources/YYYY/MM/; no content change)",
            r.moved_files, r.moved_dirs
        ))?;
    }

    let writes = plan_links(root, &mut r)?;
    for (path, text) in &writes {
        store::write::atomic_write(path, text)?;
    }
    if !writes.is_empty() {
        r.links_commit = commit(&format!(
            "yaks: schema 12 links: {} source reference(s) at sources/YYYY/MM/ ({} file(s))",
            r.links,
            writes.len()
        ))?;
    }

    let marker = format!("{}\n", store::SCHEMA);
    let before = std::fs::read_to_string(root.join("schema")).unwrap_or_default();
    store::write::atomic_write(&root.join("schema"), &marker)?;
    let stub = root.join(".yaks").join("schema");
    if stub.is_file() {
        store::write::atomic_write(&stub, &marker)?;
    }
    if before != marker || branch.as_deref().is_some_and(dirty) {
        r.marker_commit = commit(&format!(
            "yaks: migrate the farm to schema {}",
            store::SCHEMA
        ))?;
    }
    Ok(r)
}

/// Whether the worktree at `top` has anything to commit.
fn dirty(top: &Path) -> bool {
    crate::branchfarm::git(top, &["status", "--porcelain", "--", "."])
        .is_ok_and(|s| !s.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "2026-11-05-0272f64e-proton-page";
    const BARE: &str = "2026-10-22-1a2b3c4d";
    const SHOT: &str = "2026-11-06-cccccccc-shot";

    fn put(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// A schema-11 farm with three sources (one with an original, one
    /// unslugged, one a part of the first) and links to them from a yak, its
    /// evidence document, a dok and a session note, one of them pinned.
    fn schema_11_farm(root: &Path) {
        let yak = "yaks-1a2b";
        put(root, "schema", "11\n");
        put(root, "config.yaml", "herd: yaks\n");
        put(
            root,
            &format!("sources/{PAGE}.md"),
            "---\ntype: source\ntitle: Proton page\nfile: page.png\nsha256: aa\nsources:\n  - id: web\n    resource: https://x.y\n---\n\nThe original is [page.png](2026-11-05-0272f64e-proton-page/page.png).\n",
        );
        put(root, &format!("sources/{PAGE}/page.png"), "png");
        put(
            root,
            &format!("sources/{BARE}.md"),
            "---\ntype: source\ntitle: Bare\nsha256: bb\n---\n\nText.\n",
        );
        put(
            root,
            &format!("sources/{SHOT}.md"),
            &format!(
                "---\ntype: source\ntitle: Shot\nsha256: cc\npart_of: /sources/{PAGE}.md\n---\n\nx\n"
            ),
        );
        put(root, "sources/notes.txt", "not a source\n");
        put(
            root,
            &format!("yaks/yaks/1a/{yak}.md"),
            &format!(
                "---\nid: {yak}\ntitle: T\nstatus: hairy\ncreated: '2026-01-01T00:00:00Z'\n---\n\n\
                 See [the page](/sources/{PAGE}.md#top) and ![shot](/sources/{PAGE}/page.png), \
                 [pinned](/sources/{BARE}.md@3f2a9c1), and `sources/{BARE}.md` in code.\n"
            ),
        );
        put(
            root,
            &format!("yaks/yaks/1a/{yak}/evidence.md"),
            &format!("From [it](/sources/{BARE}).\n"),
        );
        put(
            root,
            "doks/research/r.md",
            &format!(
                "---\ntype: note\ntitle: R\nsources:\n- /sources/{PAGE}.md\n- code:src/a.rs\n---\n\nPer [the bare one](/sources/{BARE}.md).\n"
            ),
        );
        put(
            root,
            "sessions/2026/11/s.md",
            &format!("---\ntype: session-review\n---\n\nSaved [shot](/sources/{SHOT}.md).\n"),
        );
    }

    #[test]
    fn a_schema_11_farm_branch_files_its_sources_by_month_in_three_commits() {
        let base = std::env::temp_dir().join(format!("yaks-m12-branch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("farm");
        std::fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "-q", "-b", "yaks"]);
        schema_11_farm(&root);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "base"]);
        // The citation count before, as `check` reads it (with the flat
        // reader of the farm before the move it would be the same 2 of 3:
        // the page family and the bare source).
        let page_file = format!("sources/2026/11/{PAGE}.md");

        // A dry run plans it and writes nothing.
        let dry = crate::migrate::run(&root, true).unwrap();
        assert_eq!(
            (dry.s12.moved_files, dry.s12.moved_dirs),
            (3, 1),
            "{:?}",
            dry.s12
        );
        assert_eq!(dry.s12.undated, ["sources/notes.txt"]);
        assert_eq!((dry.s12.links, dry.s12.link_files), (7, 5), "{:?}", dry.s12);
        assert!(root.join(format!("sources/{PAGE}.md")).is_file());
        assert_eq!(
            std::fs::read_to_string(root.join("schema")).unwrap(),
            "11\n"
        );

        let done = crate::migrate::run(&root, false).unwrap();
        let s = &done.s12;
        assert_eq!(
            (s.moved_files, s.moved_dirs, s.links, s.link_files),
            (3, 1, 7, 5)
        );
        let commits = [
            s.move_commit.clone().expect("move"),
            s.links_commit.clone().expect("links"),
            s.marker_commit.clone().expect("marker"),
        ];
        assert_eq!(git(&root, &["rev-list", "--count", "HEAD"]).trim(), "4");
        for c in &commits {
            let msg = git(&root, &["log", "-1", "--format=%B", c]);
            assert!(msg.contains("Mechanical: migrate"), "{msg}");
        }
        // The move: every path a 100% rename, nothing else.
        let mv = git(
            &root,
            &["show", "-M", "--name-status", "--format=", &commits[0]],
        );
        assert_eq!(mv.lines().count(), 4, "{mv}");
        assert!(mv.lines().all(|l| l.starts_with("R100")), "{mv}");
        assert!(mv.contains(&format!(
            "sources/{PAGE}/page.png\tsources/2026/11/{PAGE}/page.png"
        )));
        assert!(mv.contains(&format!("\tsources/2026/10/{BARE}.md")));
        // The links commit touches only the files that refer to a source.
        let ln = git(&root, &["show", "--name-status", "--format=", &commits[1]]);
        assert!(ln.lines().all(|l| l.starts_with('M')), "{ln}");
        assert_eq!(ln.lines().count(), 5, "{ln}");
        assert_eq!(
            std::fs::read_to_string(root.join("schema")).unwrap(),
            "12\n"
        );
        assert!(git(&root, &["status", "--porcelain"]).trim().is_empty());

        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap();
        let yak = read("yaks/yaks/1a/yaks-1a2b.md");
        assert!(
            yak.contains(&format!("[the page](/sources/2026/11/{PAGE}.md#top)")),
            "{yak}"
        );
        assert!(
            yak.contains(&format!("![shot](/sources/2026/11/{PAGE}/page.png)")),
            "{yak}"
        );
        assert!(
            yak.contains(&format!("[pinned](/sources/{BARE}.md@3f2a9c1)")),
            "pins stay: {yak}"
        );
        assert!(
            yak.contains(&format!("`sources/{BARE}.md` in code")),
            "{yak}"
        );
        assert!(
            read("yaks/yaks/1a/yaks-1a2b/evidence.md")
                .contains(&format!("(/sources/2026/10/{BARE})"))
        );
        let dok = read("doks/research/r.md");
        assert!(
            dok.contains(&format!("- /sources/2026/11/{PAGE}.md\n- code:src/a.rs\n")),
            "{dok}"
        );
        assert!(
            dok.contains(&format!("(/sources/2026/10/{BARE}.md)")),
            "{dok}"
        );
        assert!(read("sessions/2026/11/s.md").contains(&format!("(/sources/2026/11/{SHOT}.md)")));
        // A source's own frontmatter follows; its body, a snapshot, does not
        // (its relative link still resolves: the directory moved with it).
        let shot = read(&format!("sources/2026/11/{SHOT}.md"));
        assert!(shot.contains(&format!("part_of: /{page_file}\n")), "{shot}");
        assert!(read(&page_file).ends_with(&format!("[page.png]({PAGE}/page.png).\n")));
        assert!(
            root.join(format!("sources/2026/11/{PAGE}/page.png"))
                .is_file()
        );

        // The readers see the dated layout: every source listed, the part
        // nested under its page, and the citations still counted (the page
        // family by the dok and the yak, the bare one by the dok).
        let all = crate::sources::list(&root);
        assert_eq!(all.len(), 3);
        let c = crate::sources::citations(&root, &all);
        for id in [
            "2026-11-05-0272f64e",
            "2026-10-22-1a2b3c4d",
            "2026-11-06-cccccccc",
        ] {
            assert!(c.is_cited(&c.top(id.to_string())), "{id}");
        }
        assert_eq!(
            c.parent.get("2026-11-06-cccccccc").map(String::as_str),
            Some("2026-11-05-0272f64e")
        );
        assert!(crate::sources::is_source_path(&page_file));
        assert_eq!(
            crate::locate::farm_file_in(&root, "sources/2026/10/2026-10-22-1a2b3c4d"),
            format!("sources/2026/10/{BARE}.md")
        );

        // Idempotent: nothing left, no commit.
        let again = crate::migrate::run(&root, false).unwrap();
        assert!(again.is_noop(), "{again:?}");
        assert!(plan(&root).unwrap().is_empty());
        assert_eq!(git(&root, &["rev-list", "--count", "HEAD"]).trim(), "4");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_farm_outside_git_is_edited_in_place_and_an_interrupted_run_finishes() {
        let root = std::env::temp_dir().join(format!("yaks-m12-plain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        schema_11_farm(&root);
        // Interrupted after the move: the links and the marker are still to do.
        let (moves, _) = plan_moves(&root).unwrap();
        apply_moves(&root, &moves).unwrap();
        let r = crate::migrate::run(&root, false).unwrap();
        assert_eq!((r.s12.moved_files, r.s12.links), (0, 7), "{:?}", r.s12);
        assert!(r.s12.move_commit.is_none() && r.s12.marker_commit.is_none());
        assert_eq!(
            std::fs::read_to_string(root.join("schema")).unwrap(),
            "12\n"
        );
        assert!(
            std::fs::read_to_string(root.join("doks/research/r.md"))
                .unwrap()
                .contains(&format!("(/sources/2026/10/{BARE}.md)"))
        );
        assert!(crate::migrate::run(&root, false).unwrap().is_noop());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_taken_destination_refuses_before_anything_moves() {
        let root = std::env::temp_dir().join(format!("yaks-m12-clash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        schema_11_farm(&root);
        put(&root, &format!("sources/2026/10/{BARE}.md"), "other\n");
        let err = plan_moves(&root).unwrap_err().to_string();
        assert!(err.contains("already exists"), "{err}");
        assert!(crate::migrate::run(&root, false).is_err());
        assert!(
            root.join(format!("sources/{PAGE}.md")).is_file(),
            "nothing moved"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_flat_reference_gains_its_month_and_nothing_else_changes() {
        let r = rewrite_ref;
        assert_eq!(
            r("/sources/2026-11-05-0272f64e-proton.md#top").as_deref(),
            Some("/sources/2026/11/2026-11-05-0272f64e-proton.md#top")
        );
        assert_eq!(
            r("sources/2026-11-05-0272f64e-proton/shot.png").as_deref(),
            Some("sources/2026/11/2026-11-05-0272f64e-proton/shot.png")
        );
        assert_eq!(
            r("/sources/2026-11-03-81364278").as_deref(),
            Some("/sources/2026/11/2026-11-03-81364278")
        );
        assert_eq!(
            r("/.archive/sources/2025-01-02-abcdef12-x.md").as_deref(),
            Some("/.archive/sources/2025/01/2025-01-02-abcdef12-x.md")
        );
        for same in [
            "/sources/2026/11/2026-11-05-0272f64e-proton.md",
            "/sources/2026-11-05-0272f64e-proton.md@3f2a9c1",
            "/sources/notes.md",
            "/sources/",
            "/doks/sources/2026-11-05-0272f64e.md",
            "/resources/2026-11-05-0272f64e.md",
            "code:sources/2026-11-05-0272f64e.md",
        ] {
            assert_eq!(r(same), None, "{same}");
        }
    }

    #[test]
    fn a_doks_relative_link_is_not_a_source() {
        let (out, n) = rewrite_text(
            "[a](sources/2026-01-01-abcd1234.md) [b](/sources/2026-01-01-abcd1234.md)\n",
            From::Dok("doks/x.md"),
            true,
        );
        assert_eq!(n, 1);
        assert_eq!(
            out,
            "[a](sources/2026-01-01-abcd1234.md) [b](/sources/2026/01/2026-01-01-abcd1234.md)\n"
        );
        // From a yak, a relative path reads from the farm root.
        let (out, n) = rewrite_text("[a](sources/2026-01-01-abcd1234.md)\n", From::Yak, true);
        assert_eq!(
            (out.as_str(), n),
            ("[a](sources/2026/01/2026-01-01-abcd1234.md)\n", 1)
        );
    }

    #[test]
    fn frontmatter_entries_move_and_a_sources_body_does_not() {
        let src = "---\ntype: source\npart_of: /sources/2026-01-01-aaaaaaaa-page.md\nsources:\n  - id: web\n    resource: x\n---\n\nSee [it](/sources/2026-01-01-aaaaaaaa-page.md).\n";
        let (new, n) = rewrite_text(src, From::Cli, false);
        assert_eq!(n, 1);
        assert!(
            new.contains(
                "part_of: /sources/2026/01/2026-01-01-aaaaaaaa-page.md\nsources:\n  - id: web\n"
            ),
            "{new}"
        );
        assert!(new.ends_with("See [it](/sources/2026-01-01-aaaaaaaa-page.md).\n"));
        let dok = "---\ntype: note\nsources: [/sources/2026-01-01-aaaaaaaa-page.md, code:src/a.rs]\n---\n\nB\n";
        let (new, n) = rewrite_text(dok, From::Dok("doks/n.md"), true);
        assert_eq!(n, 1);
        assert!(
            new.contains(
                "sources: [/sources/2026/01/2026-01-01-aaaaaaaa-page.md, code:src/a.rs]\n"
            ),
            "{new}"
        );
        // Idempotent.
        assert_eq!(
            rewrite_text(&new, From::Dok("doks/n.md"), true),
            (new.clone(), 0)
        );
    }
}
