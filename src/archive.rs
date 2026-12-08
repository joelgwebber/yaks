//! `yaks archive` and `yaks unarchive` (yaks-d0e8): take doks and sources out
//! of the farm's knowledge without deleting them.
//!
//! An archived item moves under one `.archive/` directory at the farm root,
//! at the same path it had (`.archive/joel/doks/x.md`, `.archive/sources/YYYY/MM/<id>.md`
//! with its sibling directory). Every reader that builds the knowledge base
//! (`find`, `dok list`, `source list`, `check`'s citations) skips dot paths, so
//! the item drops out of search and listings; `peek` and `doctor` still reach
//! it by path, and git keeps it.
//!
//! A batch is one operation (one farm commit): links among the archived items,
//! and from them to items already archived, follow them; links from live
//! documents to an archived item are removed (the link text stays), and so
//! are `sources:`-style frontmatter entries naming it, so nothing live points
//! into the archive. `unarchive` moves items back and rewrites links among
//! archived items to follow; it cannot restore removed links.

use crate::links::{self, From, Link};
use crate::{doks, sessions, sources, store};
use anyhow::{Context, Result, bail};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The archive directory at the farm root.
pub const DIR: &str = ".archive";

/// One item to move: its markdown file and the directory beside it (a dok's
/// attachments, a source's original or tree), both farm-relative.
#[derive(Debug, Clone)]
struct Item {
    /// Farm-relative path of the markdown file where it is now.
    file: String,
    /// Where the file goes.
    to: String,
    /// What a link may call it, besides `file` (a source's id, with or
    /// without its slug: `sources/YYYY/MM/<id>.md`, `sources/YYYY/MM/<id>/`).
    dir: String,
    to_dir: String,
}

/// What a run did (or, dry, would do).
#[derive(Debug, Default)]
pub struct Report {
    /// `(from, to)` per item.
    pub moved: Vec<(String, String)>,
    /// Documents whose links were rewritten to follow a move, with the count.
    pub followed: Vec<(String, usize)>,
    /// Live documents whose links (or frontmatter entries) to an archived
    /// item were removed, with the count.
    pub unlinked: Vec<(String, usize)>,
    /// Live documents that still name an archived item in plain text (not a
    /// link): listed, not edited.
    pub mentions: Vec<String>,
}

/// Whether farm-relative `rel` is inside the archive.
pub fn is_archived(rel: &str) -> bool {
    let rel = rel.trim_start_matches('/');
    rel == DIR || rel.starts_with(&format!("{DIR}/"))
}

/// Archive `paths` (doks by path; sources by id, `sources/YYYY/MM/<id>` or
/// `sources/YYYY/MM/<id>.md`). The caller holds the farm lock (a dry run need not).
pub fn archive(root: &Path, paths: &[String], dry_run: bool) -> Result<Report> {
    let items = paths
        .iter()
        .map(|p| resolve_live(root, p))
        .collect::<Result<Vec<_>>>()?;
    check_batch(root, &items)?;
    run(root, &items, true, dry_run)
}

/// Move archived `paths` back (given as their live path or their
/// `.archive/` path). The caller holds the farm lock.
pub fn unarchive(root: &Path, paths: &[String], dry_run: bool) -> Result<Report> {
    let items = paths
        .iter()
        .map(|p| resolve_archived(root, p))
        .collect::<Result<Vec<_>>>()?;
    check_batch(root, &items)?;
    run(root, &items, false, dry_run)
}

fn archived_path(rel: &str) -> String {
    format!("{DIR}/{rel}")
}

fn item(file: String, to: String) -> Item {
    let dir = file.strip_suffix(".md").unwrap_or(&file).to_string();
    let to_dir = to.strip_suffix(".md").unwrap_or(&to).to_string();
    Item {
        file,
        to,
        dir,
        to_dir,
    }
}

/// A dok or source that is live now, as the item that archives it.
fn resolve_live(root: &Path, given: &str) -> Result<Item> {
    let rel = doks::normalize(given);
    if is_archived(&rel) {
        bail!("{given} is already archived");
    }
    if doks::is_dok_path(&rel) {
        if !root.join(&rel).is_file() {
            bail!("{given}: no such dok (`yaks dok list` shows them)");
        }
        refuse_nested_doks(root, &rel)?;
        return Ok(item(rel.clone(), archived_path(&rel)));
    }
    let looks_like_source = rel.starts_with("sources/") || sources::is_id(sources::id_of(&rel));
    if looks_like_source {
        let dir = sources::resolve_dir(root, &rel)?;
        let file = sources::source_file(&dir);
        return Ok(item(file.clone(), archived_path(&file)));
    }
    bail!(
        "{given}: not a dok or a source (a dok is `doks/...md` or `<herd>/doks/...md`; \
         a source is its id or `sources/YYYY/MM/<id>.md`)"
    )
}

/// An archived dok or source, as the item that brings it back.
fn resolve_archived(root: &Path, given: &str) -> Result<Item> {
    let rel = doks::normalize(given);
    let inner = rel
        .strip_prefix(&format!("{DIR}/"))
        .unwrap_or(&rel)
        .to_string();
    // A bare source id, as `archive` takes it.
    let inner = if !inner.contains('/') && sources::is_id(sources::id_of(&inner)) {
        format!("sources/{inner}")
    } else {
        inner
    };
    let inner = match inner.strip_prefix("sources/") {
        // A source may be named by its id, slug or not, or its directory.
        Some(rest) => {
            let id = rest.trim_end_matches('/');
            let id = id.strip_suffix(".md").unwrap_or(id);
            // `YYYY/MM/<name>` as written, or the name alone.
            let id = id.rsplit('/').next().unwrap_or(id);
            let month = sources::month_dir(id).unwrap_or_default();
            let dir = root.join(DIR).join(&month);
            let found = std::fs::read_dir(&dir)
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|e| e.file_name().to_str().map(String::from))
                .filter_map(|n| n.strip_suffix(".md").map(String::from))
                .find(|n| n == id || sources::id_of(n) == id);
            match found {
                Some(n) => format!("{month}/{n}.md"),
                None => inner,
            }
        }
        None => inner,
    };
    let from = archived_path(&inner);
    if !root.join(&from).is_file() {
        bail!("{given}: nothing archived at {from}");
    }
    if !(doks::is_dok_path(&inner) || inner.starts_with("sources/")) {
        bail!("{given}: {from} is not an archived dok or source");
    }
    if root.join(&inner).exists() {
        bail!("{given}: {inner} exists again; move one of them by hand");
    }
    Ok(item(from, inner))
}

/// A dok's attachment directory moves with it, so it must not hold doks of
/// its own (they would move without being named), as `mv` refuses.
fn refuse_nested_doks(root: &Path, rel: &str) -> Result<()> {
    let dir = rel.strip_suffix(".md").unwrap_or(rel);
    let prefix = format!("{dir}/");
    if let Some(d) = doks::dok_paths(root)
        .into_iter()
        .find(|d| d.starts_with(&prefix))
    {
        bail!(
            "{dir}/ is {rel}'s attachment directory but also holds the dok {d}; archive that too, or first"
        );
    }
    Ok(())
}

fn check_batch(root: &Path, items: &[Item]) -> Result<()> {
    let mut seen = BTreeSet::new();
    for it in items {
        if !seen.insert(it.file.clone()) {
            bail!("{} is named twice", it.file);
        }
        if root.join(&it.to).exists() {
            bail!("{} already exists", it.to);
        }
        if root.join(&it.dir).is_dir() && root.join(&it.to_dir).exists() {
            bail!("{} already exists", it.to_dir);
        }
    }
    Ok(())
}

/// Every markdown document a link can sit in, live and archived:
/// `(farm-relative path, how its relative links read)`. Yaks are separate
/// (their bodies are rewritten through the store).
fn documents(root: &Path) -> Vec<(String, DocKind)> {
    let mut out: Vec<(String, DocKind)> = Vec::new();
    for rel in doks::dok_paths(root) {
        out.push((rel, DocKind::Dok));
    }
    for rel in sessions::paths(root) {
        out.push((rel, DocKind::Dok));
    }
    for s in sources::list(root) {
        out.push((sources::source_file(&s.dir), DocKind::Dok));
    }
    for t in store::yak_files(root) {
        let Some(id) = t.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        for a in crate::attachments::list_attachments(root, id) {
            if links::is_markdown_name(&a.name) {
                let rel = a.path.strip_prefix(root).unwrap_or(&a.path);
                out.push((
                    rel.to_string_lossy().replace('\\', "/"),
                    DocKind::Attachment(id.to_string()),
                ));
            }
        }
    }
    // Archived doks and source files (not the files of a source's tree,
    // which are a snapshot).
    let mut archived = Vec::new();
    walk_md(&root.join(DIR), &mut archived);
    archived.sort();
    for p in archived {
        let rel = p
            .strip_prefix(root)
            .unwrap_or(&p)
            .to_string_lossy()
            .replace('\\', "/");
        let inner = &rel[DIR.len() + 1..];
        if doks::is_dok_path(inner) || sources::is_source_path(inner) {
            out.push((rel, DocKind::Dok));
        }
    }
    out
}

#[derive(Debug, Clone)]
enum DocKind {
    Dok,
    Attachment(String),
}

fn walk_md(dir: &Path, out: &mut Vec<PathBuf>) {
    let rule = crate::layout::Walk {
        skip_dot: false,
        symlinks: crate::layout::Symlinks::Follow,
        strict: false,
    };
    let _ = crate::layout::walk_files(dir, rule, &mut |f| {
        if f.path.extension().and_then(|x| x.to_str()) == Some("md") {
            out.push(f.path);
        }
    });
}

/// Where a farm path goes, if an item of the batch moves it: its file, or a
/// file or directory beside it. A source is named by its id with or without
/// its slug, as everywhere else (`sources/YYYY/MM/<id>`, its `.md`,
/// `sources/YYYY/MM/<id>/<file>`), so those forms match too.
fn moved_to(items: &[Item], path: &str) -> Option<String> {
    for it in items {
        if path == it.file {
            return Some(it.to.clone());
        }
        if path == format!("{}/", it.dir) {
            return Some(format!("{}/", it.to_dir));
        }
        if let Some(rest) = path.strip_prefix(&format!("{}/", it.dir)) {
            return Some(format!("{}/{rest}", it.to_dir));
        }
        if let Some(to) = source_alias(it, path) {
            return Some(to);
        }
    }
    None
}

/// `path` as another name of source item `it` (its id without the slug).
fn source_alias(it: &Item, path: &str) -> Option<String> {
    // `(archived, name, tail)` of a source path, live or under the archive.
    let split = |p: &str| -> Option<(bool, String, String)> {
        let (archived, live) = match p.strip_prefix(&format!("{DIR}/")) {
            Some(r) => (true, r),
            None => (false, p),
        };
        let (name, tail) = sources::split_path(live)?;
        Some((archived, name.to_string(), tail.to_string()))
    };
    let (item_archived, item_name, item_tail) = split(&it.dir)?;
    let (archived, seg, tail) = split(path)?;
    if archived != item_archived || !item_tail.is_empty() {
        return None;
    }
    let tail = tail.strip_prefix('/');
    let name = seg.strip_suffix(".md").unwrap_or(&seg);
    if sources::id_of(name) != sources::id_of(&item_name) || !sources::is_id(sources::id_of(name)) {
        return None;
    }
    Some(match tail {
        None => it.to.clone(),
        Some("") => format!("{}/", it.to_dir),
        Some(t) => format!("{}/{t}", it.to_dir),
    })
}

/// The farm-root destination for `path`, keeping `dest`'s `@rev`, if any, and
/// its `#fragment` as written.
fn rebuild(path: &str, rev: Option<&str>, dest: &str) -> String {
    let mut s = format!("/{}", links::percent_encode_path(path));
    if let Some(r) = rev {
        s.push_str(&format!("@{r}"));
    }
    if let Some((_, frag)) = dest.split_once('#') {
        s.push_str(&format!("#{frag}"));
    }
    s
}

fn run(root: &Path, items: &[Item], archiving: bool, dry_run: bool) -> Result<Report> {
    let tasks = store::load(root, &crate::layout::EVERY)?;
    let ids: BTreeSet<String> = tasks.iter().map(|t| t.id.clone()).collect();
    let is_yak = |s: &str| ids.contains(s);
    let mut report = Report::default();

    // A link in a document at `doc` (which itself moves to `doc_to` if it is
    // one of the items): `Some(new dest)` to follow a move, `Some("")` to
    // remove it (archiving, from a live document), `None` to leave it.
    let decide = |dest: &str, from: From, doc: &str, doc_to: &str| -> Option<String> {
        let Link::Farm { path, rev, .. } = links::parse(dest, from, is_yak) else {
            return None;
        };
        let doc_moves = doc != doc_to;
        let target_after = moved_to(items, &path);
        // A pinned link names the path as it was at that commit, so it is
        // never rewritten to the new place; from a live document it is
        // removed like any other link to an archived item.
        if rev.is_some() {
            let archived = target_after.as_deref().is_some_and(is_archived);
            if archived && !is_archived(doc_to) {
                return Some(String::new());
            }
            return (doc_moves && !dest.starts_with('/'))
                .then(|| rebuild(&path, rev.as_deref(), dest));
        }
        let doc_archived_after = is_archived(doc_to);
        let target_archived_after = match &target_after {
            Some(t) => is_archived(t),
            None => is_archived(&path),
        };
        // Nothing live links into the archive: an item archived now, or a
        // document restored now that linked to one still archived.
        if target_archived_after && !doc_archived_after && (target_after.is_some() || doc_moves) {
            return Some(String::new());
        }
        let target_moves = target_after.is_some();
        let target = target_after.unwrap_or(path);
        // A relative link in a document that moves still names the same
        // thing from its new place when both moved together (a dok's own
        // `x/shot.png`, a source's original): leave it as written.
        if doc_moves && !dest.starts_with('/') {
            if let Link::Farm { path: again, .. } = links::parse(dest, From::Dok(doc_to), is_yak)
                && again == target
            {
                return None;
            }
            return Some(rebuild(&target, None, dest));
        }
        target_moves.then(|| rebuild(&target, None, dest))
    };

    // Yaks (description and notes).
    for mut t in tasks.clone() {
        let (body, n_follow, n_drop) = edit_body(&t.body, |d| decide(d, From::Yak, "", ""));
        if n_follow > 0 {
            report.followed.push((t.id.clone(), n_follow));
        }
        if n_drop > 0 {
            report.unlinked.push((t.id.clone(), n_drop));
        }
        if n_follow + n_drop > 0 && !dry_run {
            t.body = body;
            store::write::save(root, &t)?;
        }
    }

    // Every other markdown document.
    let archived_names: Vec<String> = items
        .iter()
        .filter(|_| archiving)
        .map(|i| i.file.clone())
        .collect();
    for (rel, kind) in documents(root) {
        let me = items.iter().find(|i| i.file == rel);
        let rel_to = me.map_or(rel.clone(), |i| i.to.clone());
        let text =
            std::fs::read_to_string(root.join(&rel)).with_context(|| format!("reading {rel}"))?;
        let attach_id;
        let from = match &kind {
            DocKind::Dok => From::Dok(&rel),
            DocKind::Attachment(id) => {
                attach_id = id.clone();
                From::Attachment(&attach_id)
            }
        };
        // Split by byte offset, so the file is rebuilt exactly as it was
        // around the parts that change.
        let (head, front, sep, body) = split(&text);
        let (new_body, n_follow, n_drop) = edit_body(body, |d| decide(d, from, &rel, &rel_to));
        let live_after = !is_archived(&rel_to);
        let (new_front, f_follow, f_drop) = match front {
            Some(f) => edit_front(f, items, live_after, doc_moves_now(&rel, &rel_to)),
            None => (None, 0, 0),
        };
        if n_follow + f_follow > 0 {
            report.followed.push((rel_to.clone(), n_follow + f_follow));
        }
        if n_drop + f_drop > 0 {
            report.unlinked.push((rel.clone(), n_drop + f_drop));
        }
        if archiving && live_after {
            let out = new_body.as_str();
            if archived_names.iter().any(|n| mentions(out, n)) {
                report.mentions.push(rel.clone());
            }
        }
        let changed = n_follow + n_drop + f_follow + f_drop > 0;
        if !dry_run && (changed || me.is_some()) {
            let front = new_front.as_deref().or(front).unwrap_or("");
            let text = format!("{head}{front}{sep}{new_body}");
            let dest = root.join(&rel_to);
            if let Some(dir) = dest.parent() {
                std::fs::create_dir_all(dir)
                    .with_context(|| format!("creating {}", dir.display()))?;
            }
            store::write::atomic_write(&dest, &text)?;
            if me.is_some() {
                std::fs::remove_file(root.join(&rel)).with_context(|| format!("removing {rel}"))?;
            }
        }
    }

    for it in items {
        report.moved.push((it.file.clone(), it.to.clone()));
        if dry_run {
            continue;
        }
        let dir = root.join(&it.dir);
        if dir.is_dir() {
            let to = root.join(&it.to_dir);
            if let Some(p) = to.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::rename(&dir, &to)
                .with_context(|| format!("moving {} to {}", it.dir, it.to_dir))?;
        }
        // An emptied parent (a herd's doks/ subfolder) is left to git, which
        // does not track directories; remove it so the tree stays tidy.
        prune_empty(root, &it.file);
    }
    Ok(report)
}

fn doc_moves_now(rel: &str, rel_to: &str) -> bool {
    rel != rel_to
}

/// `(opening, frontmatter, closing, body)` of a markdown file, by byte
/// offset, so `opening + frontmatter + closing + body` is the text. A file
/// with no frontmatter is all body.
fn split(text: &str) -> (&str, Option<&str>, &str, &str) {
    let open = if text.starts_with("---\n") {
        4
    } else if text.starts_with("---\r\n") {
        5
    } else {
        return ("", None, "", text);
    };
    let rest = &text[open..];
    let Some(end) = rest.find("\n---") else {
        return ("", None, "", text);
    };
    // The frontmatter keeps its last newline; the closing line runs to the
    // end of its line.
    let front_end = open + end + 1;
    let close_end = text[front_end..]
        .find('\n')
        .map_or(text.len(), |i| front_end + i + 1);
    (
        &text[..open],
        Some(&text[open..front_end]),
        &text[front_end..close_end],
        &text[close_end..],
    )
}

/// Remove now-empty directories above `rel`, up to (not including) the root.
fn prune_empty(root: &Path, rel: &str) {
    let mut p = Path::new(rel).parent();
    while let Some(d) = p {
        if d.as_os_str().is_empty() {
            break;
        }
        if std::fs::remove_dir(root.join(d)).is_err() {
            break;
        }
        p = d.parent();
    }
}

/// Apply `decide` to every inline link of markdown `body`: a new destination
/// rewrites it, an empty one removes the link and keeps its text (an image
/// keeps its alt text). Returns the text, links followed, links removed.
fn edit_body(body: &str, decide: impl Fn(&str) -> Option<String>) -> (String, usize, usize) {
    use pulldown_cmark::{Event, LinkType, Parser, Tag, TagEnd};
    let mut edits: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    let mut follow = 0;
    let mut drop = 0;
    // The open link being removed: its start event's range and its text.
    let mut open: Option<(std::ops::Range<usize>, usize)> = None;
    let mut depth = 0usize;
    for (e, r) in Parser::new_ext(body, crate::markdown_lint::options()).into_offset_iter() {
        match &e {
            Event::Start(Tag::Link {
                dest_url,
                link_type,
                ..
            })
            | Event::Start(Tag::Image {
                dest_url,
                link_type,
                ..
            }) => {
                if open.is_some() {
                    depth += 1;
                    continue;
                }
                if *link_type != LinkType::Inline {
                    continue;
                }
                let dest = dest_url.to_string();
                let Some(new) = decide(&dest) else {
                    continue;
                };
                if new.is_empty() {
                    open = Some((r.clone(), 0));
                    depth = 0;
                    continue;
                }
                let src = &body[r.clone()];
                let Some(o) = src.rfind("](") else {
                    continue;
                };
                let inner = r.start + o + 2;
                let Some(pos) = body[inner..r.end].find(dest.as_str()) else {
                    continue;
                };
                let start = inner + pos;
                edits.push((start..start + dest.len(), new));
                follow += 1;
            }
            Event::End(TagEnd::Link) | Event::End(TagEnd::Image) if open.is_some() => {
                if depth > 0 {
                    depth -= 1;
                    continue;
                }
                let (range, _) = open.take().unwrap();
                // The link's text is what sits between `[` (or `![`) and `](`.
                let src = &body[range.clone()];
                let lead = if src.starts_with("![") { 2 } else { 1 };
                let text = src.rfind("](").map_or("", |end| &src[lead..end]);
                edits.push((range, text.to_string()));
                drop += 1;
            }
            _ => {}
        }
    }
    let mut out = body.to_string();
    for (range, new) in edits.into_iter().rev() {
        out.replace_range(range, &new);
    }
    (out, follow, drop)
}

/// The frontmatter values that name farm files: each `sources/...`,
/// `doks/...` or `<herd>/doks/...` token (a `sources:` entry, `part_of:`,
/// `superseded_by:`, a schema's link field). A token naming an item follows
/// it; when `drop` is set (a live document, archiving), a list entry naming
/// an archived item is removed and a scalar naming one is emptied. Returns
/// the new frontmatter (`None` when unchanged), followed, dropped.
fn edit_front(
    front: &str,
    items: &[Item],
    drop: bool,
    restored: bool,
) -> (Option<String>, usize, usize) {
    let target = |tok: &str| -> Option<String> {
        let t = tok.trim_matches(|c| matches!(c, '"' | '\''));
        let t = t.trim_start_matches('/');
        let (t, frag) = match t.split_once('#') {
            Some((a, b)) => (a, Some(b)),
            None => (t, None),
        };
        if t.contains('@') {
            return None;
        }
        // A restored document's entry naming something still archived is
        // dropped too: it names the archived path, which stays where it is.
        let to = match moved_to(items, t) {
            Some(to) => to,
            None if restored && is_archived(t) => t.to_string(),
            None => return None,
        };
        Some(match frag {
            Some(f) => format!("{to}#{f}"),
            None => to,
        })
    };
    let mut follow = 0;
    let mut dropped = 0;
    let mut out: Vec<String> = Vec::new();
    for line in front.lines() {
        let trimmed = line.trim_start();
        // A block-list entry: `- sources/YYYY/MM/<id>.md`.
        if let Some(val) = trimmed.strip_prefix("- ") {
            if let Some(to) = target(val.trim()) {
                if drop && is_archived(&to) {
                    dropped += 1;
                    continue;
                }
                let indent = &line[..line.len() - trimmed.len()];
                out.push(format!("{indent}- {to}"));
                follow += 1;
                continue;
            }
            out.push(line.to_string());
            continue;
        }
        // `key: value` or `key: [a, b]`.
        if let Some((key, val)) = line.split_once(':') {
            let v = val.trim();
            if let Some(inner) = v.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
                let mut changed = false;
                let mut kept = Vec::new();
                for part in inner.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                    match target(part) {
                        Some(to) if drop && is_archived(&to) => {
                            dropped += 1;
                            changed = true;
                        }
                        Some(to) => {
                            kept.push(to);
                            follow += 1;
                            changed = true;
                        }
                        None => kept.push(part.to_string()),
                    }
                }
                if changed {
                    out.push(format!("{key}: [{}]", kept.join(", ")));
                    continue;
                }
            } else if !v.is_empty()
                && let Some(to) = target(v)
            {
                if drop && is_archived(&to) {
                    dropped += 1;
                    continue;
                }
                out.push(format!("{key}: {to}"));
                follow += 1;
                continue;
            }
        }
        out.push(line.to_string());
    }
    if follow + dropped == 0 {
        return (None, 0, 0);
    }
    // A block list whose entries were all dropped reads `key: []`, not a
    // bare `key:` (null).
    for i in 0..out.len() {
        let is_bare_key = out[i].ends_with(':') && !out[i].starts_with([' ', '-']);
        let next_is_entry = out
            .get(i + 1)
            .is_some_and(|n| n.trim_start().starts_with("- "));
        if is_bare_key && !next_is_entry && front.lines().any(|l| l == out[i]) {
            let had_entries = front
                .lines()
                .skip_while(|l| *l != out[i])
                .nth(1)
                .is_some_and(|n| n.trim_start().starts_with("- "));
            if had_entries {
                out[i].push_str(" []");
            }
        }
    }
    let mut s = out.join("\n");
    s.push('\n');
    (Some(s), follow, dropped)
}

/// Whether `text` still names the archived file `file` (or, for a source,
/// its id) in prose.
fn mentions(text: &str, file: &str) -> bool {
    if text.contains(file) {
        return true;
    }
    match sources::split_path(file).and_then(|(f, _)| f.strip_suffix(".md")) {
        Some(name) => text.contains(&format!(
            "{}/{}",
            sources::month_dir(name).unwrap_or_default(),
            sources::id_of(name)
        )),
        None => false,
    }
}

/// Live documents that link into the archive (for `check`): `(document,
/// line, destination)`. Pinned links (`@rev`) name history and are allowed.
pub fn live_links_into(root: &Path) -> Result<Vec<(String, usize, String)>> {
    let mut out = Vec::new();
    for e in links::edges(root)? {
        if let Link::Farm {
            path, rev: None, ..
        } = &e.link
            && is_archived(path)
        {
            out.push((e.from, e.line, e.dest));
        }
    }
    Ok(out)
}

/// `(from, to)` counts for printing.
pub fn summary(r: &Report, verb: &str) -> String {
    let mut s = String::new();
    for (from, to) in &r.moved {
        s.push_str(&format!("{verb} {from} -> {to}\n"));
    }
    let plural = |n: usize| if n == 1 { "" } else { "s" };
    for (doc, n) in &r.unlinked {
        s.push_str(&format!("  {doc}: {n} link{} removed\n", plural(*n)));
    }
    for (doc, n) in &r.followed {
        s.push_str(&format!("  {doc}: {n} link{} followed\n", plural(*n)));
    }
    for doc in &r.mentions {
        s.push_str(&format!(
            "  {doc}: still names an archived item in plain text (not edited)\n"
        ));
    }
    s
}
