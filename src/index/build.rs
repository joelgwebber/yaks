//! One farm file, read into what the index stores: [`Entry`].
//!
//! Pure: text in, entry out, with no tantivy and no filesystem. The index
//! writes an entry as a document ([`super::schema`]).

use crate::doks::Dok;
use crate::fields::Value;
use crate::links::{self, From, Link};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// From the farm root, `/`-separated.
    pub path: String,
    /// `yak`, `attachment`, or a dok's `type:` (`note` without one).
    pub kind: String,
    pub title: String,
    pub tags: Vec<String>,
    pub body: String,
    /// Every piece of text a scan searches besides the body ([`meta_of`]):
    /// the frontmatter values, the id, the path, the kind, and what a missing
    /// field defaults to (`hairy`, `note`).
    pub meta: Vec<String>,
    /// Every frontmatter key (lowercased) with its scalar values: lists and
    /// maps flatten, so `depends_on: [a, b]` is two values of `depends_on`.
    pub fields: Vec<(String, Vec<String>)>,
    /// Outgoing link targets, deduplicated and sorted (see [`targets`]).
    pub links: Vec<String>,
}

/// How the document at `path` reads its links (the same rule as
/// [`links::edges`]): a yak, an attachment of a yak, or a dok.
pub fn from_of(path: &str) -> (From<'_>, &'static str) {
    match links::yak_file_parts(path) {
        Some((_, None)) => (From::Yak, "yak"),
        Some((id, Some(_))) => (From::Attachment(id), "attachment"),
        None => (From::Dok(path), ""),
    }
}

/// The id of the yak whose own file is `path`.
pub fn yak_id(path: &str) -> Option<&str> {
    match links::yak_file_parts(path) {
        Some((id, None)) => Some(id),
        _ => None,
    }
}

/// The text a scan searches besides title, tags and body: the fields of the
/// same subject the query tree evaluates ([`crate::query::Subject`]: a yak
/// for a yak file, else a dok, session note or source by where it lies), so
/// a clause the scan matches is a clause the index finds. The title and the
/// tags are indexed as their own fields too (a yak read as a dok can spell
/// them differently); the body is the subject's last field.
pub fn meta_of(path: &str, text: &str) -> Vec<String> {
    use crate::query::{Doc, Kind, Subject};
    let mut fields = match yak_id(path).and_then(|_| crate::model::Task::parse(text)) {
        Some(t) => t.text_fields(),
        None => {
            let kind = if path.starts_with(&format!("{}/", crate::sessions::DIR)) {
                Kind::Session
            } else if path.starts_with(&format!("{}/", crate::sources::SOURCES_DIR)) {
                Kind::Source
            } else {
                Kind::Dok
            };
            Doc {
                kind,
                dok: Dok::parse(path, text),
            }
            .text_fields()
        }
    };
    fields.pop(); // the body
    fields.into_iter().map(|f| f.text).collect()
}

fn scalars(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Null => {}
        Value::Plain(s) | Value::Str(s) => out.push(s.clone()),
        Value::List(items) => items.iter().for_each(|i| scalars(i, out)),
        Value::Map(entries) => entries.iter().for_each(|(_, v)| scalars(v, out)),
    }
}

/// Read the file `path` (farm-relative) with contents `text`. `is_yak` says
/// whether a token is the id of a yak of the farm (a bare id in prose or a
/// short link is only an edge then).
pub fn entry(path: &str, text: &str, is_yak: &dyn Fn(&str) -> bool) -> Entry {
    let dok = Dok::parse(path, text);
    let (from, kind) = from_of(path);
    let kind = if kind.is_empty() {
        dok.kind()
    } else {
        kind.to_string()
    };
    let mut fields = Vec::new();
    for (key, value) in dok.fields.iter() {
        let Some(value) = value else { continue };
        let mut vals = Vec::new();
        scalars(&value, &mut vals);
        fields.push((key.to_lowercase(), vals));
    }
    let mut set = BTreeSet::new();
    for f in links::extract(&dok.body) {
        targets(&links::parse(&f.dest, from, is_yak), &mut set);
    }
    for (_, id) in links::yak_mentions(&dok.body, from, is_yak) {
        set.insert(id);
    }
    Entry {
        path: path.to_string(),
        kind,
        title: dok.title(),
        tags: dok.tags(),
        body: dok.body.clone(),
        meta: meta_of(path, text),
        fields,
        links: set.into_iter().collect(),
    }
}

/// The edge terms of one link: the target without its anchor (`doks/x.md`,
/// `yaks-1a2b`, `yaks-1a2b/shot.png`, `code:src/a.rs`, `commit:<sha>`, a URL),
/// plus the target with it (`doks/x.md#setup`, `yaks-1a2b#<note>`) when there
/// is one, so `backlinks("doks/x.md")` finds every link to the document and
/// `backlinks("doks/x.md#setup")` those to one section. In-document anchors
/// and `../` links point at nothing outside the document: no edge.
fn targets(link: &Link, out: &mut BTreeSet<String>) {
    let full = links::dest(link).map(|d| d.strip_prefix('/').unwrap_or(&d).to_string());
    let base = match link {
        Link::Yak { id, .. } => id.clone(),
        Link::Farm { path, .. } => path.clone(),
        Link::Attachment { id, name, .. } => format!("{id}/{name}"),
        Link::Code { path, .. } => format!("code:{path}"),
        Link::Commit { sha } => format!("commit:{sha}"),
        Link::Url(u) => u.clone(),
        Link::Foreign(f) => f.url(false),
        Link::Local(_) | Link::Upward(_) => return,
    };
    out.insert(base);
    // A rev is part of what the link names (`path@sha`): keep that form too.
    out.extend(full);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_yak(s: &str) -> bool {
        s.starts_with("yaks-")
    }

    #[test]
    fn a_yak_is_its_frontmatter_and_body() {
        let text = "---\nid: yaks-0001\ntitle: Fix the crash\nstatus: shaving\ntags:\n- perf\n- tui\ndepends_on:\n- yaks-0002\n---\n\nSee [d](/doks/x.md#setup) and yaks-0003.\n";
        let e = entry("yaks/yaks/00/yaks-0001.md", text, &is_yak);
        assert_eq!(e.kind, "yak");
        assert_eq!(e.title, "Fix the crash");
        assert_eq!(e.tags, ["perf", "tui"]);
        assert!(e.body.starts_with("See [d]"));
        assert!(e.meta.contains(&"shaving".to_string()));
        assert!(e.meta.contains(&"yaks-0001".to_string()), "the id");
        assert!(
            e.meta.contains(&"yaks/yaks/00/yaks-0001.md".to_string()),
            "the path"
        );
        assert!(
            e.fields
                .contains(&("depends_on".to_string(), vec!["yaks-0002".to_string()]))
        );
        assert_eq!(
            e.links,
            ["doks/x.md", "doks/x.md#setup", "yaks-0003"].map(String::from)
        );
    }

    #[test]
    fn a_dok_has_its_type_as_kind_and_reads_links_relative_to_itself() {
        let text = "---\ntype: topic\n---\n# Heading title\n\n[sib](sib.md), [up](#local), [web](https://e.com/x)\n";
        let e = entry("doks/design/a.md", text, &is_yak);
        assert_eq!(e.kind, "topic");
        assert_eq!(e.title, "Heading title");
        assert_eq!(
            e.links,
            ["doks/design/sib.md", "https://e.com/x"].map(String::from)
        );
        let bare = entry("doks/b.md", "just text\n", &is_yak);
        assert_eq!(bare.kind, "note");
        assert!(bare.fields.is_empty());
    }

    #[test]
    fn an_attachment_links_from_beside_its_siblings() {
        let e = entry("yaks/yaks/yaks-0001/report.md", "![x](shot.png)\n", &is_yak);
        assert_eq!(e.kind, "attachment");
        assert!(e.links.contains(&"yaks-0001/shot.png".to_string()));
    }
}
