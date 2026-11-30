//! The one rewrite engine (yaks-3b08, design `/doks/design/one-document-model.md`
//! section 5): when something in the farm moves, every reference to it is
//! rewritten to its new place, in every document that can hold one.
//!
//! A move is a [`Move`]: a yak's id (`mv <id>`, `rename-herd`), one of a
//! yak's or a document's attachments (`attachment rename`), an attachment
//! leaving its owner (`attachment promote`), or a farm path, a file or a
//! directory (`mv`, a herd's doks in `rename-herd`). [`run`] reads every yak (title, body, frontmatter), every
//! markdown attachment, every dok, session note and source, and rewrites:
//!
//! - body links, in every form the grammar reads (the short `yaks-1a2b`, the
//!   path `/<herd>/yaks/<id>.md`, `#note` anchors, `<id>/<file>`, a bare
//!   sibling in an attachment, `/farm/paths`, dok-relative paths), keeping the
//!   `#anchor` as written and writing the canonical form
//!   ([`links::canonical_dest`]); a pinned link (`@<rev>`) names the path as
//!   it was at that commit and is left alone;
//! - link-typed frontmatter: a yak's `parent` and `depends_on`, and in any
//!   document the [`LINK_KEYS`] and every field its schema types `link`;
//! - for a yak id, its bare mentions in prose (which the TUI still autolinks),
//!   outside link destinations.
//!
//! A link is rewritten when its target moved, or when the document holding it
//! moved and the link would read differently from the new place (a dok's
//! relative link, an attachment's bare sibling once it is a dok). Callers
//! validate the move and hold the farm lock; the engine moves the files it
//! names (not a promoted attachment, which its caller has already saved) and
//! writes each changed document once.

use crate::doks::Dok;
use crate::fields::Fields;
use crate::links::{self, From, Link};
use crate::model::Task;
use crate::{doks, refs, schemas, sessions, sources, store};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Frontmatter keys that hold links (or yak ids) in any document, whatever
/// its schema says: what `rename`, `mv` and `promote` keep pointing right.
pub const LINK_KEYS: &[&str] = &[
    "parent",
    "depends_on",
    "sources",
    "part_of",
    "superseded_by",
];

/// One thing that moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move {
    /// A yak's id: its file, its attachment directory and every mention.
    Yak { old: String, new: String },
    /// Yak `id`'s attachment `old` (a file, or an attached directory) is now `new`.
    Attachment {
        id: String,
        old: String,
        new: String,
    },
    /// Yak `id`'s attachment `name` left the yak for the farm file `path` (a
    /// dok, a source). The caller has written `path` and removed the
    /// attachment; the engine only rewrites references.
    Promoted {
        id: String,
        name: String,
        path: String,
    },
    /// A farm path, from the farm root: a file, or a directory when both end
    /// in `/` (everything below it moves).
    Path { old: String, new: String },
    /// A document's attachment (a file, or an attached directory) in its
    /// attachment directory `dir` (`doks/x` for `doks/x.md`) is now `new`:
    /// a path move whose links' text follows the new name, as
    /// [`Move::Attachment`]'s does.
    DocAttachment {
        dir: String,
        old: String,
        new: String,
    },
}

/// One document a relocation changed (or would, in a dry run).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Edit {
    /// Where the document was: a yak id, `<id>/<file>` for a markdown
    /// attachment, or a farm path.
    pub doc: String,
    /// Where it is now, when it moved with the relocation.
    pub to: Option<String>,
    /// A yak's file.
    pub yak: bool,
    /// What changed: frontmatter keys, and for a yak `title` and `body`.
    pub fields: Vec<String>,
    /// The 1-based body lines that changed.
    pub lines: Vec<usize>,
    /// How many references were rewritten (links, field values, mentions).
    pub refs: usize,
}

/// The farm path of yak `id`'s attachment `name` (`<herd>/yaks/<id>/<name>`;
/// an empty name is the directory itself, with its `/`).
fn attachment_path(id: &str, name: &str) -> String {
    let dir = format!("{}/{}/{id}/", store::herd_of(id), store::YAKS_SUBDIR);
    format!("{dir}{name}")
}

fn yak_file(id: &str) -> String {
    format!("{}/{}/{id}.md", store::herd_of(id), store::YAKS_SUBDIR)
}

/// `#frag` of a destination as written, or empty.
fn frag_of(dest: &str) -> String {
    dest.split_once('#')
        .map(|(_, f)| format!("#{f}"))
        .unwrap_or_default()
}

fn stem(name: &str) -> String {
    let file = name.rsplit('/').next().unwrap_or(name);
    Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file)
        .to_string()
}

/// A set of moves and the farm's yak ids before and after them: everything
/// needed to rewrite one text.
pub struct Relocation {
    moves: Vec<Move>,
    ids: HashMap<String, String>,
    /// Farm paths that move, old -> new; a directory ends in `/`.
    paths: Vec<(String, String)>,
    /// The farm paths of renamed attachments (no trailing `/`), old -> new:
    /// a link whose text is the old file stem follows the new one.
    renamed: Vec<(String, String)>,
    before: HashSet<String>,
    after: HashSet<String>,
}

impl Relocation {
    /// `before` is every yak id of the farm before the moves.
    pub fn new(moves: Vec<Move>, before: HashSet<String>) -> Relocation {
        let mut ids = HashMap::new();
        let mut paths = Vec::new();
        let mut renamed = Vec::new();
        let mut rename = |paths: &mut Vec<(String, String)>, old: String, new: String| {
            paths.push((old.clone(), new.clone()));
            paths.push((format!("{old}/"), format!("{new}/")));
            renamed.push((old, new));
        };
        for m in &moves {
            match m {
                Move::Yak { old, new } => {
                    ids.insert(old.clone(), new.clone());
                    paths.push((yak_file(old), yak_file(new)));
                    paths.push((attachment_path(old, ""), attachment_path(new, "")));
                }
                Move::Attachment { id, old, new } => rename(
                    &mut paths,
                    attachment_path(id, old),
                    attachment_path(id, new),
                ),
                Move::DocAttachment { dir, old, new } => {
                    rename(&mut paths, format!("{dir}/{old}"), format!("{dir}/{new}"))
                }
                Move::Promoted { id, name, path } => {
                    paths.push((attachment_path(id, name), path.clone()));
                }
                Move::Path { old, new } => paths.push((old.clone(), new.clone())),
            }
        }
        let mut after: HashSet<String> = before
            .iter()
            .filter(|i| !ids.contains_key(*i))
            .cloned()
            .collect();
        after.extend(ids.values().cloned());
        Relocation {
            moves,
            ids,
            paths,
            renamed,
            before,
            after,
        }
    }

    /// The new farm path of the renamed attachment `link` names, with the
    /// old one, when it names one.
    fn renamed_target(&self, link: &Link) -> Option<(&str, &str)> {
        let path = match link {
            Link::Attachment { id, name, .. } => attachment_path(id, name),
            Link::Farm {
                path, rev: None, ..
            } => path.clone(),
            _ => return None,
        };
        let path = path.trim_end_matches('/');
        self.renamed
            .iter()
            .find(|(o, _)| o == path)
            .map(|(o, n)| (o.as_str(), n.as_str()))
    }

    fn renames_yaks(&self) -> bool {
        !self.ids.is_empty()
    }

    /// The new id of a renamed yak.
    pub fn id(&self, id: &str) -> Option<&str> {
        self.ids.get(id).map(String::as_str)
    }

    /// Where farm path `p` is after the moves, when it moves.
    pub fn path(&self, p: &str) -> Option<String> {
        self.paths.iter().find_map(|(o, n)| {
            if p == o {
                Some(n.clone())
            } else if o.ends_with('/') {
                p.strip_prefix(o.as_str()).map(|rest| format!("{n}{rest}"))
            } else {
                None
            }
        })
    }

    /// What a farm path names once moved: a yak's file or attachment by the
    /// grammar's shape (`links::parse` reads `/<herd>/yaks/...` the same
    /// way), else a plain farm path.
    fn classify(&self, path: &str, anchor: Option<links::Anchor>) -> Link {
        if let Some((id, tail)) = links::yak_file_parts(path)
            && self.after.contains(id)
        {
            return match tail {
                None => Link::Yak {
                    id: id.to_string(),
                    note: None,
                },
                Some(name) => Link::Attachment {
                    id: id.to_string(),
                    name: name.to_string(),
                    anchor,
                },
            };
        }
        // `<herd>/yaks/<id>/`: the whole attachment directory.
        if let Some(dir) = path.strip_suffix('/')
            && let Some((_, id)) = dir.rsplit_once('/')
            && self.after.contains(id)
            && dir == attachment_path(id, "").trim_end_matches('/')
        {
            return Link::Attachment {
                id: id.to_string(),
                name: String::new(),
                anchor,
            };
        }
        Link::Farm {
            path: path.to_string(),
            rev: None,
            anchor,
        }
    }

    /// `link` (read before the moves) with its target moved, or `None` when
    /// the target does not move. A pinned link is never moved.
    pub fn link(&self, link: &Link) -> Option<Link> {
        match link {
            Link::Yak { id, note } => self.id(id).map(|n| Link::Yak {
                id: n.to_string(),
                note: note.clone(),
            }),
            Link::Attachment { id, name, anchor } => {
                let to = self.path(&attachment_path(id, name))?;
                Some(self.classify(&to, anchor.clone()))
            }
            Link::Farm {
                path,
                rev: None,
                anchor,
            } => {
                let to = self.path(path)?;
                Some(self.classify(&to, anchor.clone()))
            }
            _ => None,
        }
    }

    /// The destination to write for `new` (what `old`, written `dest`, names
    /// after the moves) in a document at `from`, of yak `own`: the canonical
    /// form, with the anchor as written. An attachment keeps the form it was
    /// written in (farm path, `<id>/<file>`, bare sibling) unless that no
    /// longer resolves from where it sits, and is never shortened; a farm path
    /// stays relative when it was and is still below the document.
    fn write(&self, old: &Link, new: &Link, dest: &str, from: From, own: Option<&str>) -> String {
        let frag = frag_of(dest);
        let body = dest.split('#').next().unwrap_or(dest);
        let enc = links::percent_encode_path;
        match new {
            Link::Yak { id, note } => {
                let short = links::dest(new).unwrap_or_else(|| id.clone());
                let mut out =
                    links::canonical_dest(&self.after, from, own, &short).map_or(short, |(s, _)| s);
                if note.is_none() {
                    out.push_str(&frag);
                }
                out
            }
            Link::Attachment { id, name, .. } => {
                let n = enc(name);
                let bare = !body.contains('/') && matches!(old, Link::Attachment { .. });
                let base = if body.starts_with('/') {
                    format!("/{}{frag}", attachment_path(id, &n))
                } else if bare && matches!(from, From::Attachment(o) if o == id) {
                    format!("{n}{frag}")
                } else {
                    format!("{id}/{n}{frag}")
                };
                match links::canonical_dest(&self.after, from, own, &base) {
                    Some((c, _))
                        if bare || c.split('#').next().is_some_and(|p| p.contains('/')) =>
                    {
                        c
                    }
                    _ => base,
                }
            }
            Link::Farm { path, rev, .. } => {
                let rev = rev.as_ref().map(|r| format!("@{r}")).unwrap_or_default();
                let relative = matches!(old, Link::Farm { .. }) && !body.starts_with('/');
                if relative && let From::Dok(doc) = from {
                    let dir = doc.rsplit_once('/').map_or("", |(d, _)| d);
                    if let Some(rest) = path.strip_prefix(&format!("{dir}/")) {
                        return format!("{}{rev}{frag}", enc(rest));
                    }
                }
                format!("/{}{rev}{frag}", enc(path))
            }
            _ => dest.to_string(),
        }
    }

    /// Rewrite the references in markdown `text`, a document that sat at
    /// `old_from` and sits at `new_from` (the same place when it does not
    /// move), of yak `own` after the moves. Returns the text and how many
    /// references changed.
    pub fn text(
        &self,
        text: &str,
        old_from: From,
        new_from: From,
        own: Option<&str>,
    ) -> (String, usize) {
        let is_old = |s: &str| self.before.contains(s);
        let is_new = |s: &str| self.after.contains(s);
        let doc_moves = old_from != new_from;
        let (mut out, mut n) = links::rewrite_spans(text, |span| {
            let link = links::parse(span.dest, old_from, is_old);
            let new = match self.link(&link) {
                Some(l) => l,
                // The target stays; the link is rewritten only when it would
                // read as something else from where it sits now.
                None if doc_moves
                    && matches!(link, Link::Farm { .. } | Link::Attachment { .. })
                    && links::parse(span.dest, new_from, is_new) != link =>
                {
                    link.clone()
                }
                None => return None,
            };
            let dest = self.write(&link, &new, span.dest, new_from, own);
            let mut edit = links::SpanEdit::default();
            if dest != span.dest {
                edit.dest = Some(dest);
            }
            // A link whose text is the attachment's file stem (what `attach`
            // writes) follows a renamed file, and its `!` follows the image
            // line: a yak's attachment or a document's alike.
            if let Some((on, nn)) = self.renamed_target(&link)
                && span.label == stem(on)
            {
                edit.label = Some(stem(nn));
                edit.image = Some(store::is_image_name(nn));
            }
            (edit != links::SpanEdit::default()).then_some(edit)
        });
        // `yaks attach` once wrote a name with a space as is, which markdown
        // does not read as a link: follow that literal form too.
        for m in &self.moves {
            let (id, old, new) = match m {
                Move::Attachment { id, old, new } => {
                    (id, old, format!("{id}/{}", links::percent_encode_path(new)))
                }
                Move::Promoted { id, name, path } => (id, name, format!("/{path}")),
                _ => continue,
            };
            let lit = format!("]({id}/{old})");
            if old.contains(' ') && out.contains(&lit) {
                n += out.matches(&lit).count();
                out = out.replace(&lit, &format!("]({new})"));
            }
        }
        if self.renames_yaks() {
            let (o, k) = self.prose(&out);
            out = o;
            n += k;
        }
        (out, n)
    }

    /// Bare mentions of renamed yak ids in `text`, outside link destinations
    /// (those are links, rewritten above): the same whole-token, real-id rule
    /// as [`refs::rewrite`].
    fn prose(&self, text: &str) -> (String, usize) {
        let count = std::cell::Cell::new(0);
        let lookup = |t: &str| {
            let n = self.ids.get(t).cloned();
            if n.is_some() {
                count.set(count.get() + 1);
            }
            n
        };
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        for r in links::dest_ranges(text) {
            out.push_str(&refs::rewrite(&text[at..r.start], lookup).0);
            out.push_str(&text[r.clone()]);
            at = r.end;
        }
        out.push_str(&refs::rewrite(&text[at..], lookup).0);
        (out, count.get())
    }

    /// One frontmatter value (a yak id, or a link from the farm root) with its
    /// target moved, in the form it was written; `None` when it stays.
    fn value(&self, s: &str) -> Option<String> {
        if let Some(n) = self.id(s.trim()) {
            return Some(n.to_string());
        }
        let link = links::parse(s, From::Cli, |t| self.before.contains(t));
        let new = self.link(&link)?;
        let frag = frag_of(s);
        let abs = s.trim().starts_with('/');
        let enc = links::percent_encode_path;
        Some(match &new {
            Link::Yak { id, .. } if !s.contains('/') => format!("{id}{frag}"),
            Link::Yak { id, .. } => format!("/{}{frag}", yak_file(id)),
            Link::Attachment { id, name, .. } if abs => {
                format!("/{}{frag}", attachment_path(id, &enc(name)))
            }
            Link::Attachment { id, name, .. } => format!("{id}/{}{frag}", enc(name)),
            Link::Farm { path, .. } if abs => format!("/{}{frag}", enc(path)),
            Link::Farm { path, .. } => format!("{}{frag}", enc(path)),
            _ => return None,
        })
    }

    /// Rewrite the link-typed `keys` of `f` in place; returns the keys changed
    /// and how many values. Each value is replaced inside the line it is
    /// written on, quotes and all, so the entry keeps its exact shape; a
    /// scalar inside a map (a source's provenance) is not a link and is left
    /// alone.
    fn fields(&self, f: &mut Fields, keys: &[String]) -> (Vec<String>, usize) {
        let mut changed = Vec::new();
        let mut n = 0;
        for key in keys {
            let Some(lines) = f.raw(key) else { continue };
            let mut k = 0;
            let new: Vec<String> = lines
                .split('\n')
                .enumerate()
                .map(|(i, l)| self.field_line(l, i == 0, &mut k))
                .collect();
            if k > 0 {
                f.set_raw(key, new.join("\n"));
                changed.push(key.clone());
                n += k;
            }
        }
        (changed, n)
    }

    /// One raw frontmatter line of a link-typed entry with its scalar values
    /// moved: after `key:` on the `first` line (a scalar, or a flow list
    /// `[a, b]`), or a `- value` list item. Counts the values changed in `k`.
    fn field_line(&self, line: &str, first: bool, k: &mut usize) -> String {
        let (head, rest) = if first {
            match line.split_once(':') {
                Some((h, r)) => (format!("{h}:"), r),
                None => return line.to_string(),
            }
        } else {
            let t = line.trim_start();
            match t.strip_prefix('-') {
                // A map item (`- id: web`) holds no link of ours.
                Some(r) if !is_map_item(r) => (format!("{}-", &line[..line.len() - t.len()]), r),
                _ => return line.to_string(),
            }
        };
        let trimmed = rest.trim();
        let items: Vec<&str> = match trimmed.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            Some(inner) => inner.split(',').collect(),
            None => vec![trimmed],
        };
        let mut out = rest.to_string();
        for item in items {
            let raw = item.trim();
            let bare = raw.trim_matches(|c| c == '\'' || c == '"');
            if bare.is_empty() || (first && bare.starts_with('{')) {
                continue;
            }
            if let Some(new) = self.value(bare) {
                let at = out.find(bare).unwrap_or(0);
                out.replace_range(at..at + bare.len(), &new);
                *k += 1;
            }
        }
        format!("{head}{out}")
    }
}

/// Whether the text after a list item's `-` is a map (`id: web`), not a
/// scalar (`/doks/x.md`, whose `:` would only come in a URL).
fn is_map_item(rest: &str) -> bool {
    let t = rest.trim();
    t.starts_with('{')
        || t.split_once(": ").is_some_and(|(k, _)| {
            !k.is_empty() && k.chars().all(|c| c.is_alphanumeric() || c == '_')
        })
        || t.ends_with(':')
}

/// The 1-based lines where `a` and `b` differ (a rewrite keeps the line count).
fn changed_lines(a: &str, b: &str) -> Vec<usize> {
    a.lines()
        .zip(b.lines())
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(i, _)| i + 1)
        .collect()
}

/// The link-typed keys of a document of schema `kind`: [`LINK_KEYS`] and the
/// schema's `link` fields.
fn link_keys(root: &Path, kind: &str, built_in: bool) -> Vec<String> {
    let mut keys: Vec<String> = if built_in {
        LINK_KEYS.iter().map(|k| k.to_string()).collect()
    } else {
        Vec::new()
    };
    if let Some(s) = schemas::load(root, kind) {
        for f in s.fields.into_iter().filter(|f| f.kind == "link") {
            if !keys.contains(&f.name) {
                keys.push(f.name);
            }
        }
    }
    keys
}

/// A document read as a [`Dok`] (a dok, a session note, a source).
struct Doc {
    dok: Dok,
    to: String,
}

fn render_doc(d: &Dok) -> String {
    if d.has_frontmatter() {
        d.render()
    } else {
        d.body.clone()
    }
}

/// Apply `moves` to the farm at `root`: rewrite every reference to what
/// moves, move the files, and write each changed document once (nothing is
/// written with `dry_run`). The caller has validated the moves and holds the
/// farm lock. Returns the documents changed, yaks first (by id), then the
/// rest by path.
pub fn run(root: &Path, moves: Vec<Move>, dry_run: bool) -> Result<Vec<Edit>> {
    let tasks = store::load(root, &crate::farm::EVERY)?;
    let before: HashSet<String> = tasks.iter().map(|t| t.id.clone()).collect();
    let r = Relocation::new(moves, before);
    let mut edits = Vec::new();

    // Yaks: frontmatter, title, body; then their markdown attachments.
    let yak_keys = {
        let mut k = link_keys(root, schemas::YAK_TYPE, false);
        // `parent` and `depends_on` are the task's own fields, below.
        k.extend(LINK_KEYS[2..].iter().map(|s| s.to_string()));
        k
    };
    let mut yak_writes: Vec<Task> = Vec::new();
    let mut file_writes: Vec<(std::path::PathBuf, String)> = Vec::new();
    for t in &tasks {
        let new_id = r.id(&t.id).map(String::from);
        let own = new_id.clone().unwrap_or_else(|| t.id.clone());
        let mut next = t.clone();
        next.id = own.clone();
        let mut e = Edit {
            doc: t.id.clone(),
            to: new_id.clone(),
            yak: true,
            ..Default::default()
        };
        if let Some(np) = t.parent.as_deref().and_then(|p| r.id(p)) {
            next.parent = Some(np.to_string());
            e.fields.push("parent".into());
            e.refs += 1;
        }
        if t.depends_on.iter().any(|d| r.id(d).is_some()) {
            next.depends_on = t
                .depends_on
                .iter()
                .map(|d| r.id(d).map_or_else(|| d.clone(), String::from))
                .collect();
            e.fields.push("depends_on".into());
            e.refs += t.depends_on.iter().filter(|d| r.id(d).is_some()).count();
        }
        let (keys, k) = r.fields(&mut next.doc.fields, &yak_keys);
        e.fields.extend(keys);
        e.refs += k;
        if r.renames_yaks() {
            let (title, k) = r.prose(&t.title);
            if k > 0 {
                next.title = title;
                e.fields.push("title".into());
                e.refs += k;
            }
        }
        let (body, k) = r.text(&t.body, From::Yak, From::Yak, Some(&own));
        if k > 0 {
            e.lines = changed_lines(&t.body, &body);
            next.body = body;
            e.fields.push("body".into());
            e.refs += k;
        }
        if e.to.is_some() || e.refs > 0 {
            yak_writes.push(next);
            edits.push(e);
        }

        for a in crate::farm::list_attachments(root, &t.id) {
            if !links::is_markdown_name(&a.name) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&a.path) else {
                continue;
            };
            let name = match r.link(&Link::Attachment {
                id: t.id.clone(),
                name: a.name.clone(),
                anchor: None,
            }) {
                Some(Link::Attachment { name, .. }) => name,
                // Promoted out: its caller has moved it already.
                Some(_) => continue,
                None => a.name.clone(),
            };
            let (text, k) = r.text(
                &text,
                From::Attachment(&t.id),
                From::Attachment(&own),
                Some(&own),
            );
            if k > 0 {
                let doc = format!("{}/{}", t.id, a.name);
                let to = format!("{own}/{name}");
                edits.push(Edit {
                    to: (to != doc).then_some(to),
                    doc,
                    lines: Vec::new(),
                    refs: k,
                    ..Default::default()
                });
                file_writes.push((store::artifact_dir(root, &own).join(&name), text));
            }
        }
    }

    // Doks, session notes and sources.
    let mut docs: Vec<Doc> = Vec::new();
    for d in doks::load_all(root)?
        .into_iter()
        .chain(sessions::load_all(root)?)
    {
        let to = r.path(&d.path).unwrap_or_else(|| d.path.clone());
        docs.push(Doc { dok: d, to });
    }
    for s in sources::list(root) {
        let path = sources::source_file(&s.dir);
        let text =
            std::fs::read_to_string(root.join(&path)).with_context(|| format!("reading {path}"))?;
        let to = r.path(&path).unwrap_or_else(|| path.clone());
        docs.push(Doc {
            dok: Dok::parse(&path, &text),
            to,
        });
    }
    let mut doc_writes: Vec<Dok> = Vec::new();
    let mut keys_of: HashMap<String, Vec<String>> = HashMap::new();
    for Doc { dok, to } in docs {
        let mut next = dok.clone();
        next.path = to.clone();
        let keys = keys_of
            .entry(dok.kind())
            .or_insert_with_key(|k| link_keys(root, k, true));
        let (fields, mut k) = r.fields(&mut next.fields, &keys);
        let (body, kb) = r.text(&dok.body, From::Dok(&dok.path), From::Dok(&to), None);
        k += kb;
        if k > 0 {
            edits.push(Edit {
                doc: dok.path.clone(),
                to: (to != dok.path).then(|| to.clone()),
                fields,
                lines: changed_lines(&dok.body, &body),
                refs: k,
                ..Default::default()
            });
            next.body = body;
            doc_writes.push(next);
        }
    }

    if !dry_run {
        move_files(root, &r)?;
        for t in &yak_writes {
            store::write::save(root, t)?;
        }
        for (old, new) in &r.ids {
            if !r.ids.values().any(|n| n == old) && old != new {
                let _ = std::fs::remove_file(store::task_path(root, old));
            }
        }
        for (path, text) in &file_writes {
            std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))?;
        }
        for d in &doc_writes {
            let path = root.join(&d.path);
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            store::write::atomic_write(&path, &render_doc(d))?;
        }
    }
    edits.sort_by(|a, b| b.yak.cmp(&a.yak).then_with(|| a.doc.cmp(&b.doc)));
    Ok(edits)
}

/// Move the files the relocation names: a renamed yak's attachment directory
/// (two steps through a temporary name, so a swap or a chain never
/// collides), a renamed attachment, a moved farm file or directory.
fn move_files(root: &Path, r: &Relocation) -> Result<()> {
    let rename = |from: &Path, to: &Path| -> Result<()> {
        if let Some(dir) = to.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::rename(from, to)
            .with_context(|| format!("moving {} to {}", from.display(), to.display()))
    };
    let mut staged = Vec::new();
    for m in &r.moves {
        match m {
            Move::Yak { old, new } => {
                let from = store::artifact_dir(root, old);
                if from.is_dir() {
                    let tmp = root.join(format!(".{new}.rename-tmp"));
                    rename(&from, &tmp)?;
                    staged.push((tmp, store::artifact_dir(root, new)));
                }
            }
            Move::Attachment { id, old, new } => {
                let dir = store::artifact_dir(root, id);
                rename(&dir.join(old), &dir.join(new))?;
            }
            Move::Promoted { .. } => {}
            Move::DocAttachment { dir, old, new } => {
                let dir = root.join(dir);
                rename(&dir.join(old), &dir.join(new))?;
            }
            Move::Path { old, new } => {
                let from = root.join(old.trim_end_matches('/'));
                if from.exists() {
                    rename(&from, &root.join(new.trim_end_matches('/')))?;
                }
            }
        }
    }
    for (tmp, to) in staged {
        rename(&tmp, &to)?;
    }
    Ok(())
}

/// `text`, a markdown document moving from `old_from` to `new_from` while
/// `moves` happen, with its links rewritten as [`run`] would: for a caller
/// that writes the moved document itself (`promote` saving an attachment as
/// a dok).
pub fn moved_text(
    root: &Path,
    moves: Vec<Move>,
    text: &str,
    old_from: From,
    new_from: From,
) -> String {
    Relocation::new(moves, store::all_ids(root))
        .text(text, old_from, new_from, None)
        .0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> HashSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn yak(old: &str, new: &str) -> Move {
        Move::Yak {
            old: old.into(),
            new: new.into(),
        }
    }

    /// A rename rewrites every link form and the bare mention, keeps anchors,
    /// and leaves lookalikes and a link to another yak alone. A real id in a
    /// code span is still renamed, as `rename` always has.
    #[test]
    fn a_renamed_yak_follows_every_form() {
        let r = Relocation::new(
            vec![yak("zz-0001", "qq-0002")],
            ids(&["zz-0001", "zz-0003"]),
        );
        let text = "[a](zz-0001) [b](/zz/yaks/zz-0001.md#2026-11-04t221303z) \
                    [c](zz-0001/shot.png#L2) [d](/zz/yaks/zz-0001/shot.png) \
                    zz-0001, `zz-0001`, zz-00011, [e](zz-0003)";
        let (out, n) = r.text(text, From::Yak, From::Yak, Some("zz-0003"));
        assert_eq!(
            out,
            "[a](/qq/yaks/qq-0002.md) [b](/qq/yaks/qq-0002.md#2026-11-04t221303z) \
             [c](/qq/yaks/qq-0002/shot.png#L2) [d](/qq/yaks/qq-0002/shot.png) \
             qq-0002, `qq-0002`, zz-00011, [e](zz-0003)"
        );
        assert_eq!(n, 6);
    }

    /// A pinned link names the path at that commit: never moved.
    #[test]
    fn a_pinned_link_is_left_alone() {
        let r = Relocation::new(
            vec![Move::Path {
                old: "doks/a.md".into(),
                new: "doks/b.md".into(),
            }],
            ids(&[]),
        );
        let text = "[x](/doks/a.md@abcdef1#s) [y](/doks/a.md#s)";
        let (out, n) = r.text(text, From::Dok("doks/c.md"), From::Dok("doks/c.md"), None);
        assert_eq!(out, "[x](/doks/a.md@abcdef1#s) [y](/doks/b.md#s)");
        assert_eq!(n, 1);
    }

    /// A moved directory carries what is below it; a dok's relative link
    /// stays relative when its target is still below it.
    #[test]
    fn a_moved_directory_and_relative_links() {
        let r = Relocation::new(
            vec![Move::Path {
                old: "doks/x/".into(),
                new: "doks/y/".into(),
            }],
            ids(&[]),
        );
        assert_eq!(r.path("doks/x/a/b.png").as_deref(), Some("doks/y/a/b.png"));
        assert_eq!(r.path("doks/xx/b.png"), None);
        let (out, _) = r.text(
            "[p](x/pic.png)",
            From::Dok("doks/x.md"),
            From::Dok("doks/x.md"),
            None,
        );
        assert_eq!(out, "[p](y/pic.png)");
    }

    /// A renamed attachment: the link text that is its stem follows, and so
    /// does the image `!`; a bare sibling stays bare.
    #[test]
    fn a_renamed_attachment_keeps_its_form() {
        let r = Relocation::new(
            vec![Move::Attachment {
                id: "zz-0001".into(),
                old: "log.txt".into(),
                new: "shot.png".into(),
            }],
            ids(&["zz-0001"]),
        );
        let (out, _) = r.text(
            "[log](zz-0001/log.txt) [log](log.txt) [keep](log.txt)",
            From::Attachment("zz-0001"),
            From::Attachment("zz-0001"),
            Some("zz-0001"),
        );
        assert_eq!(
            out,
            "![shot](zz-0001/shot.png) ![shot](shot.png) [keep](shot.png)"
        );
    }

    /// Frontmatter values follow in the form they were written; a map entry
    /// (a source's provenance) is left alone.
    #[test]
    fn link_fields_follow() {
        let r = Relocation::new(
            vec![
                yak("zz-0001", "zz-0002"),
                Move::Path {
                    old: "sources/a.md".into(),
                    new: "sources/b.md".into(),
                },
            ],
            ids(&["zz-0001"]),
        );
        let mut f = Fields::parse(
            "parent: zz-0001\nsources:\n- sources/a.md\n- '/sources/a.md#x'\n- id: web\n  resource: sources/a.md\ndepends_on: [zz-0001, zz-0009]\nother: zz-0001\n",
        );
        let keys: Vec<String> = LINK_KEYS.iter().map(|s| s.to_string()).collect();
        let (changed, n) = r.fields(&mut f, &keys);
        assert_eq!(changed, ["parent", "depends_on", "sources"]);
        assert_eq!(n, 4);
        let text = f.render();
        assert!(text.contains("parent: zz-0002\n"), "{text}");
        assert!(
            text.contains("- sources/b.md\n- '/sources/b.md#x'\n"),
            "{text}"
        );
        assert!(text.contains("depends_on: [zz-0002, zz-0009]\n"), "{text}");
        assert!(text.contains("resource: sources/a.md"), "{text}");
        assert!(text.contains("other: zz-0001"), "{text}");
    }
}
