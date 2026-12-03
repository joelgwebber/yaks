//! Schema 11 (yaks-48b6, design `/doks/design/one-document-model.md` section
//! 12): the one format change of the one-document model, in three commits on a
//! farm branch, each stamped `Mechanical:` so a file's modified time survives
//! it ([`crate::index`] skips mechanical commits and carries a time across a
//! mechanical rename).
//!
//! 1. **The move** ([`plan_moves`]): every yak file and attachment directory
//!    goes to its sharded path, `<herd>/yaks/<s1>/<id>.md` and
//!    `<herd>/yaks/<s1>/<id>/` ([`store::yak_rel`]), with no change to a byte,
//!    so git pairs every rename at 100%.
//! 2. **The links** ([`rewrite_text`]): every link to a yak or a yak's
//!    attachment written at its new place ([`links::canonical_dest`]), and
//!    every bare mention of a real yak id in prose turned into a link,
//!    `[yaks-1a2b](/yaks/yaks/1a/yaks-1a2b.md)` ([`mention_ranges`] says
//!    which). In yak bodies, markdown attachments, doks, schemas and session
//!    notes; never in a source (a snapshot), code, a heading, link text, a
//!    note's metadata line, a URL or a path, or frontmatter.
//! 3. **The fields** ([`fields_of`]): `sources:`, `part_of:` and
//!    `superseded_by:` entries naming `sources/<id>.md` become the link
//!    `/sources/<id>.md`; `updated:` leaves every yak; every yak's and dok's
//!    frontmatter goes through the canonical writer once
//!    ([`crate::fields::Fields::normalized`]: one quoting rule, a yak's
//!    built-in keys in their canonical order). Then the `schema` marker.
//!
//! [`plan`] reads only; [`apply`] writes and commits. A farm outside git gets
//! the same edits in place, with no commits. An interrupted run is run again:
//! a moved file is not moved twice, and the rewrites are idempotent.

use crate::fields::{Fields, Value};
use crate::links::{self, From};
use crate::store;
use anyhow::{Context, Result};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The schema this stage brings a farm to.
pub const SCHEMA: u32 = 11;

/// What the schema-11 stage did (or would do).
#[derive(Debug, Default, Clone)]
pub struct Report {
    /// Yak files moved to their shard.
    pub moved_files: usize,
    /// Attachment directories moved beside them.
    pub moved_dirs: usize,
    /// The move commit (short hash), on a farm branch.
    pub move_commit: Option<String>,
    /// Links to a yak or an attachment rewritten, and in how many files.
    pub links: usize,
    pub link_files: usize,
    /// Bare mentions turned into links, and in how many files.
    pub mentions: usize,
    pub mention_files: usize,
    /// The links commit.
    pub links_commit: Option<String>,
    /// `sources:`/`part_of:`/`superseded_by:` entries made links, and files.
    pub source_links: usize,
    pub source_link_files: usize,
    /// Yaks that lost their `updated:` line.
    pub updated_removed: usize,
    /// Yaks and doks whose frontmatter the canonical writer changed (beyond
    /// the two edits above).
    pub normalized: usize,
    /// The fields commit, which also writes the `schema` marker.
    pub fields_commit: Option<String>,
}

impl Report {
    pub fn is_empty(&self) -> bool {
        self.moved_files == 0
            && self.moved_dirs == 0
            && self.links == 0
            && self.mentions == 0
            && self.source_links == 0
            && self.updated_removed == 0
            && self.normalized == 0
    }
}

/// One path the move renames, from the farm root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub from: String,
    pub to: String,
    pub dir: bool,
}

/// The schema-11 move: each yak file not at its sharded path
/// ([`store::task_path`]), and the attachment directory of each yak at the
/// unsharded place beside the herd's files. A file whose name is not its own
/// `id:` stays where it is (doctor reports it). Refuses when a destination
/// already exists.
pub fn plan_moves(root: &Path) -> Result<Vec<Move>> {
    let mut out = Vec::new();
    for path in store::yak_files(root) {
        let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let rel = store::rel_path(root, &path);
        let want = store::yak_rel(id);
        if rel == want {
            continue;
        }
        // Only a file that is the yak it is named after, at its herd's
        // unsharded place: anything else is not ours to guess about.
        let unsharded = format!("{}/{}/{id}.md", store::herd_of(id), store::YAKS_SUBDIR);
        if rel != unsharded {
            continue;
        }
        let named = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| crate::model::Task::parse(&t))
            .is_some_and(|t| t.id == id);
        if !named {
            continue;
        }
        if root.join(&want).exists() {
            anyhow::bail!("cannot move {rel} to {want}: {want} already exists; nothing was moved");
        }
        out.push(Move {
            from: rel,
            to: want,
            dir: false,
        });
        let old_dir = format!("{}/{}/{id}", store::herd_of(id), store::YAKS_SUBDIR);
        let new_dir = store::yak_rel_dir(id);
        if old_dir != new_dir && root.join(&old_dir).is_dir() {
            if root.join(&new_dir).exists() {
                anyhow::bail!(
                    "cannot move {old_dir}/ to {new_dir}/: it already exists; nothing was moved"
                );
            }
            out.push(Move {
                from: old_dir,
                to: new_dir,
                dir: true,
            });
        }
    }
    Ok(out)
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

// ------------------------------------------------------------ links, mentions

/// The byte ranges of `text` (markdown) where a bare mention of a yak may be
/// turned into a link: the plain text of paragraphs, list items, tables and
/// quotes. Not code (spans, blocks), not a heading (its slug is an anchor),
/// not a link's or an image's text, not HTML, not a note's italic metadata
/// line (`*actor · key: value*`, which its parser reads), and nothing in a
/// fenced block.
fn prose_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    let meta = note_meta_lines(text);
    let mut out = Vec::new();
    let mut skip = 0usize;
    for (e, r) in Parser::new_ext(text, crate::markdown_lint::options()).into_offset_iter() {
        match e {
            Event::Start(
                Tag::Link { .. }
                | Tag::Image { .. }
                | Tag::Heading { .. }
                | Tag::CodeBlock(_)
                | Tag::HtmlBlock
                | Tag::MetadataBlock(_),
            ) => skip += 1,
            Event::End(
                TagEnd::Link
                | TagEnd::Image
                | TagEnd::Heading(_)
                | TagEnd::CodeBlock
                | TagEnd::HtmlBlock
                | TagEnd::MetadataBlock(_),
            ) => skip = skip.saturating_sub(1),
            Event::Text(_) if skip == 0 => {
                if !meta.iter().any(|m| m.start <= r.start && r.end <= m.end) {
                    out.push(r);
                }
            }
            _ => {}
        }
    }
    out
}

/// The byte ranges of the italic metadata line of each new-shape note (the
/// first non-blank line after its `#### <timestamp>` heading, when it is
/// `*...*`).
fn note_meta_lines(text: &str) -> Vec<std::ops::Range<usize>> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut starts = Vec::with_capacity(lines.len());
    let mut at = 0;
    for l in &lines {
        starts.push(at);
        at += l.len() + 1;
    }
    let (_, heads) = store::scan_notes(&lines);
    let mut out = Vec::new();
    for h in heads {
        let Some(j) = (h + 1..lines.len()).find(|&j| !lines[j].trim().is_empty()) else {
            continue;
        };
        let l = lines[j].trim();
        if l.len() > 1 && l.starts_with('*') && l.ends_with('*') {
            out.push(starts[j]..starts[j] + lines[j].len());
        }
    }
    out
}

/// The bare mentions of real yak ids in `text` that become links, as `(byte
/// range, id)`: whole tokens ([`crate::refs::scan`]) in [`prose_ranges`],
/// except a token that is part of a path or a URL (`/` or `#` beside it, or a
/// word holding `://` or starting `www.`), or the name of a file
/// (`yaks-1a2b.md`, which is not the token).
pub fn mention_ranges(
    text: &str,
    is_yak: &dyn Fn(&str) -> bool,
) -> Vec<(std::ops::Range<usize>, String)> {
    let mut out = Vec::new();
    for r in prose_ranges(text) {
        let seg = &text[r.clone()];
        // `scan` gives char offsets into `seg`.
        let offs: Vec<usize> = seg
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(seg.len()))
            .collect();
        for m in crate::refs::scan(seg, is_yak) {
            let (a, b) = (r.start + offs[m.start], r.start + offs[m.start + m.len]);
            let before = text[..a].chars().next_back();
            let after = text[b..].chars().next();
            if before.is_some_and(|c| matches!(c, '/' | '#' | '@' | '\\'))
                || after.is_some_and(|c| matches!(c, '/' | '#' | '@'))
            {
                continue;
            }
            let ws = |c: char| c.is_whitespace() || matches!(c, '(' | '<' | '"' | '\'');
            let word_start = text[..a].rfind(ws).map_or(0, |i| i + 1);
            let word_end = text[b..]
                .find(char::is_whitespace)
                .map_or(text.len(), |i| b + i);
            let word = &text[word_start..word_end];
            if word.contains("://") || word.starts_with("www.") {
                continue;
            }
            out.push((a..b, m.id));
        }
    }
    out
}

/// `text` (a markdown body sitting in `from`, of yak `own`) with its yak and
/// attachment links at their schema-11 places and its bare mentions made
/// links, and how many of each.
pub fn rewrite_text(
    text: &str,
    ids: &HashSet<String>,
    from: From,
    own: Option<&str>,
) -> (String, usize, usize) {
    let (linked, n_links) = links::rewrite(text, |dest| {
        links::canonical_dest(ids, from, own, dest).map(|(d, _)| d)
    });
    let is_yak = |s: &str| ids.contains(s);
    let found = mention_ranges(&linked, &is_yak);
    let mut out = linked.clone();
    for (r, id) in found.iter().rev() {
        // A `[[yaks-1a2b]]` wiki alias is the same mention: its brackets go.
        let wiki = linked[..r.start].ends_with("[[") && linked[r.end..].starts_with("]]");
        let r = if wiki {
            r.start - 2..r.end + 2
        } else {
            r.clone()
        };
        out.replace_range(r, &format!("[{id}]({})", links::yak_link(id)));
    }
    (out, n_links, found.len())
}

/// A file's text with `f` applied to its body (everything after the
/// frontmatter; the whole text when there is none).
fn on_body(text: &str, f: impl FnOnce(&str) -> (String, usize, usize)) -> (String, usize, usize) {
    let body = store::split_frontmatter(text).map_or(text, |(_, b)| b);
    let head = &text[..text.len() - body.len()];
    let (b, l, m) = f(body);
    (format!("{head}{b}"), l, m)
}

/// The markdown attachments of yak `id`, at its sharded directory or (before
/// the move) the unsharded one.
fn markdown_attachments(root: &Path, id: &str) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(store::artifact_dir_any(root, id)) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| !n.starts_with('.') && links::is_markdown_name(n))
        })
        .collect();
    out.sort();
    out
}

/// Every doks, schema and session file of the farm, from the farm root.
fn document_paths(root: &Path) -> Vec<String> {
    let mut out = crate::doks::dok_paths(root);
    out.extend(crate::sessions::paths(root));
    if let Ok(rd) = std::fs::read_dir(root.join("schemas")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.ends_with(".md") && e.path().is_file() {
                out.push(format!("schemas/{n}"));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The schema-11 link and mention rewrite of the farm at `root`, planned:
/// `(file, new text)` for each file that changes, and the counts.
fn plan_links(root: &Path, r: &mut Report) -> Result<Vec<(PathBuf, String)>> {
    let ids = store::all_ids(root);
    let mut writes = Vec::new();
    let mut note = |path: PathBuf, text: String, new: (String, usize, usize), r: &mut Report| {
        let (new, l, m) = new;
        if l > 0 {
            r.links += l;
            r.link_files += 1;
        }
        if m > 0 {
            r.mentions += m;
            r.mention_files += 1;
        }
        if new != text {
            writes.push((path, new));
        }
    };
    for path in store::yak_files(root) {
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        if store::split_frontmatter(&text).is_none() {
            continue;
        }
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let new = on_body(&text, |b| rewrite_text(b, &ids, From::Yak, Some(&id)));
        note(path.clone(), text, new, r);
        for a in markdown_attachments(root, &id) {
            let Ok(text) = std::fs::read_to_string(&a) else {
                continue;
            };
            let new = on_body(&text, |b| {
                rewrite_text(b, &ids, From::Attachment(&id), None)
            });
            note(a, text, new, r);
        }
    }
    for rel in document_paths(root) {
        let path = root.join(&rel);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let new = on_body(&text, |b| rewrite_text(b, &ids, From::Dok(&rel), None));
        note(path, text, new, r);
    }
    Ok(writes)
}

// ------------------------------------------------------------------- fields

/// The frontmatter keys whose `sources/<id>.md` entries become links.
const SOURCE_KEYS: &[&str] = &["sources", "part_of", "superseded_by"];

/// `fields` with every scalar `sources/...` entry of [`SOURCE_KEYS`] written
/// as the link `/sources/...` (a map item, a source's provenance, is not a
/// reference and is left alone), and how many entries changed.
pub fn source_links(fields: &mut Fields) -> usize {
    let mut n = 0;
    for key in SOURCE_KEYS {
        let Some(v) = fields.get(key) else { continue };
        let mut changed = 0;
        let fix = |item: &Value, changed: &mut usize| match item {
            Value::Plain(s) | Value::Str(s) if s.trim().starts_with("sources/") => {
                *changed += 1;
                Value::Str(format!("/{}", s.trim()))
            }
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

/// What the fields step does to one file: `kind` says which edits apply.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FieldKind {
    /// `updated:` removed, sources links, canonical writer with the yak's key
    /// order.
    Yak,
    /// Sources links and the canonical writer.
    Dok,
    /// Sources links only (a session note, a source: their frontmatter is not
    /// reformatted).
    LinksOnly,
}

/// The fields step of one file: its new text and `(source links, updated
/// removed, normalized)`.
fn fields_of(text: &str, kind: FieldKind) -> (String, usize, bool, bool) {
    let mut doc = crate::document::Document::parse("", text);
    if !doc.has_frontmatter() {
        return (text.to_string(), 0, false, false);
    }
    let links = source_links(&mut doc.fields);
    let removed = kind == FieldKind::Yak && doc.fields.remove("updated");
    let before = doc.render();
    match kind {
        FieldKind::Yak => doc.fields = doc.fields.normalized(&crate::model::CANONICAL),
        FieldKind::Dok => doc.fields = doc.fields.normalized(&[]),
        FieldKind::LinksOnly => {}
    }
    let new = doc.render();
    let normalized = new != before;
    (new, links, removed, normalized)
}

fn plan_fields(root: &Path, r: &mut Report) -> Result<Vec<(PathBuf, String)>> {
    let mut writes = Vec::new();
    let mut files: Vec<(PathBuf, FieldKind)> = store::yak_files(root)
        .into_iter()
        .map(|p| (p, FieldKind::Yak))
        .collect();
    files.extend(
        crate::doks::dok_paths(root)
            .into_iter()
            .map(|p| (root.join(p), FieldKind::Dok)),
    );
    files.extend(
        crate::sessions::paths(root)
            .into_iter()
            .map(|p| (root.join(p), FieldKind::LinksOnly)),
    );
    // The sources are still flat here: schema 12 files them by month after.
    files.extend(crate::sources::flat_list(root).into_iter().map(|s| {
        (
            root.join(crate::sources::source_file(&s.dir)),
            FieldKind::LinksOnly,
        )
    }));
    for (path, kind) in files {
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let (new, links, removed, normalized) = fields_of(&text, kind);
        if links > 0 {
            r.source_links += links;
            r.source_link_files += 1;
        }
        r.updated_removed += removed as usize;
        r.normalized += normalized as usize;
        if new != text {
            writes.push((path, new));
        }
    }
    Ok(writes)
}

// --------------------------------------------------------------- the stage

/// What the stage would do to the farm at `root`, read as it lies. Each step
/// is planned on what the step before leaves (the links of yaks not yet moved
/// read the same: a link is written from the id, not the file's place; the
/// fields of a file not yet relinked do not depend on its body).
pub fn plan(root: &Path) -> Result<Report> {
    let mut r = Report::default();
    for m in plan_moves(root)? {
        if m.dir {
            r.moved_dirs += 1;
        } else {
            r.moved_files += 1;
        }
    }
    plan_links(root, &mut r)?;
    plan_fields(root, &mut r)?;
    Ok(r)
}

/// Apply the stage to the farm at `root`, then write the `schema` marker (and
/// the `.yaks/schema` stub of a farm migrated at schema 9, so a yaks older
/// than both says "upgrade"). On a farm branch, three commits (the move, the
/// links, the fields with the marker), each skipped when it has nothing; the
/// caller has refused a dirty farm and holds the lock.
pub fn apply(root: &Path) -> Result<Report> {
    let mut r = Report::default();
    let branch = store::farm_git(root).map(|fg| fg.top);
    let commit = |msg: &str| -> Result<Option<String>> {
        match &branch {
            Some(top) => crate::migrate::commit_all(top, msg).map(Some),
            None => Ok(None),
        }
    };

    let moves = plan_moves(root)?;
    r.moved_files = moves.iter().filter(|m| !m.dir).count();
    r.moved_dirs = moves.iter().filter(|m| m.dir).count();
    apply_moves(root, &moves)?;
    for m in &moves {
        // The herd's directory may be left with nothing but shards.
        if let Some(p) = root.join(&m.from).parent() {
            let _ = std::fs::remove_dir(p);
        }
    }
    if !moves.is_empty() {
        r.move_commit = commit(&format!(
            "yaks: shard the yak files by id, schema 11 ({} file(s), {} attachment dir(s); no content change)",
            r.moved_files, r.moved_dirs
        ))?;
    }

    let writes = plan_links(root, &mut r)?;
    for (path, text) in &writes {
        store::write::atomic_write(path, text)?;
    }
    if !writes.is_empty() {
        r.links_commit = commit(&format!(
            "yaks: schema 11 links: {} yak link(s) at their sharded paths, {} prose mention(s) as links ({} file(s))",
            r.links,
            r.mentions,
            writes.len()
        ))?;
    }

    let writes = plan_fields(root, &mut r)?;
    for (path, text) in &writes {
        store::write::atomic_write(path, text)?;
    }
    // This stage's own number, not `store::SCHEMA`: the stages after it
    // write theirs, so an interrupted run never claims a layout it lacks.
    let marker = format!("{SCHEMA}\n");
    store::write::atomic_write(&root.join("schema"), &marker)?;
    let stub = root.join(".yaks").join("schema");
    if stub.is_file() {
        store::write::atomic_write(&stub, &marker)?;
    }
    r.fields_commit = commit(&format!(
        "yaks: migrate the farm to schema {SCHEMA} (sources as links, updated: retired, canonical frontmatter: {} file(s))",
        writes.len()
    ))?;
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> HashSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_bare_mention_in_prose_becomes_a_link_and_nothing_else_does() {
        let ids = ids(&["yaks-1a2b", "yaks-3c4d"]);
        let text = "\
## About yaks-1a2b

See yaks-1a2b, and yaks-9999 (not a yak).

`yaks-1a2b` in code, [yaks-3c4d](yaks-3c4d) a link, [about yaks-1a2b](https://x.y).

```
yaks-1a2b in a fence
```

A path yaks-1a2b/shot.png, a URL https://github.com/o/r/blob/yaks/yaks/yaks-1a2b.md, a file yaks-1a2b.md.

#### 2026-11-04T22:13:03Z

*a · parent: yaks-1a2b*

note about yaks-3c4d.
";
        let (out, links, mentions) = rewrite_text(text, &ids, From::Yak, Some("yaks-3c4d"));
        assert_eq!((links, mentions), (1, 2), "{out}");
        assert!(out.contains("## About yaks-1a2b\n"), "{out}");
        assert!(
            out.contains("See [yaks-1a2b](/yaks/yaks/1a/yaks-1a2b.md), and yaks-9999"),
            "{out}"
        );
        assert!(
            out.contains("[yaks-3c4d](/yaks/yaks/3c/yaks-3c4d.md) a link"),
            "{out}"
        );
        assert!(out.contains("`yaks-1a2b` in code"), "{out}");
        assert!(out.contains("[about yaks-1a2b](https://x.y)"), "{out}");
        assert!(out.contains("yaks-1a2b in a fence"), "{out}");
        assert!(out.contains("A path yaks-1a2b/shot.png"), "{out}");
        assert!(
            out.contains("blob/yaks/yaks/yaks-1a2b.md, a file yaks-1a2b.md."),
            "{out}"
        );
        assert!(out.contains("*a · parent: yaks-1a2b*"), "{out}");
        assert!(
            out.contains("note about [yaks-3c4d](/yaks/yaks/3c/yaks-3c4d.md)."),
            "{out}"
        );
        let (wiki, _, n) = rewrite_text("as [[yaks-1a2b]] said", &ids, From::Yak, None);
        assert_eq!(
            (wiki.as_str(), n),
            ("as [yaks-1a2b](/yaks/yaks/1a/yaks-1a2b.md) said", 1)
        );
        // Idempotent.
        assert_eq!(
            rewrite_text(&out, &ids, From::Yak, Some("yaks-3c4d")),
            (out.clone(), 0, 0)
        );
    }

    #[test]
    fn links_at_the_unsharded_place_move_to_the_shard() {
        let ids = ids(&["yaks-1a2b", "yaks-3c4d"]);
        let text = "[a](/yaks/yaks/yaks-1a2b.md#2026-11-04t221303z) ![b](/yaks/yaks/yaks-1a2b/s.png) \
                    [c](yaks-1a2b/log.txt) [d](yaks-3c4d/own.txt) [e](/doks/x.md) [f](/yaks/yaks/yaks-1a2b.md@3f2a9c1)";
        let (out, links, _) = rewrite_text(text, &ids, From::Yak, Some("yaks-3c4d"));
        assert_eq!(
            out,
            "[a](/yaks/yaks/1a/yaks-1a2b.md#2026-11-04t221303z) ![b](/yaks/yaks/1a/yaks-1a2b/s.png) \
             [c](/yaks/yaks/1a/yaks-1a2b/log.txt) [d](yaks-3c4d/own.txt) [e](/doks/x.md) [f](/yaks/yaks/yaks-1a2b.md@3f2a9c1)"
        );
        assert_eq!(links, 3);
    }

    #[test]
    fn sources_entries_become_links_and_updated_leaves_a_yak() {
        let dok = "---\ntype: note\ntitle: \"T\"\nsources:\n- sources/2026-01-01-abcd1234.md\n- code:src/a.rs\n---\n\nBody\n";
        let (new, links, removed, normalized) = fields_of(dok, FieldKind::Dok);
        assert_eq!((links, removed, normalized), (1, false, true));
        assert_eq!(
            new,
            "---\ntype: note\ntitle: T\nsources:\n- /sources/2026-01-01-abcd1234.md\n- code:src/a.rs\n---\n\nBody\n"
        );
        let yak = "---\ntitle: t\nid: y-1\nstatus: hairy\ncreated: \"2026-01-01T00:00:00Z\"\nupdated: '2026-01-02T00:00:00Z'\ndue: 2026-02-01 # soon\n---\n\nB\n";
        let (new, _, removed, _) = fields_of(yak, FieldKind::Yak);
        assert!(removed);
        assert_eq!(
            new,
            "---\nid: y-1\ntitle: t\nstatus: hairy\ncreated: '2026-01-01T00:00:00Z'\ndue: 2026-02-01 # soon\n---\n\nB\n"
        );
        // Idempotent.
        assert_eq!(
            fields_of(&new, FieldKind::Yak),
            (new.clone(), 0, false, false)
        );
        // A source's provenance map is not a reference.
        let src = "---\ntype: source\npart_of: sources/a.md\nsources:\n  - id: web\n    resource: x\n---\n\nText\n";
        let (new, links, _, _) = fields_of(src, FieldKind::LinksOnly);
        assert_eq!(links, 1);
        assert!(
            new.contains("part_of: /sources/a.md\nsources:\n  - id: web\n"),
            "{new}"
        );
    }
}
