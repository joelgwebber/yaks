//! The index's tantivy schema and how an [`Entry`] becomes a document.

use super::build::Entry;
use super::tokenizer::NAME;
use crate::matcher::normalize;
use tantivy::TantivyDocument;
use tantivy::schema::{
    FAST, Field, IndexRecordOption, NumericOptions, STORED, STRING, Schema, TextFieldIndexing,
    TextOptions,
};

/// Bump when the schema or what a document holds changes: an index of another
/// version is deleted and rebuilt on open.
pub const VERSION: u64 = 2;

/// The schema's fields, looked up once.
#[derive(Clone, Copy)]
pub struct Fields {
    /// The farm-relative path: the key of a document.
    pub path: Field,
    /// `yak`, `attachment`, or a dok's type (raw term).
    pub kind: Field,
    /// Text with positions (the matcher's tokens): title, tags, body, the
    /// other frontmatter values, and the path's words.
    pub title: Field,
    pub tags: Field,
    pub body: Field,
    pub meta: Field,
    pub path_text: Field,
    /// Every frontmatter value as a raw term `key:value` (the key lowercased,
    /// the value as written and folded): a `status:shaving` scope.
    pub terms: Field,
    /// Outgoing link targets, raw terms (stored: read back by path).
    pub links: Field,
    /// Modified time, seconds (fast, stored).
    pub mtime: Field,
    /// What the freshness check compares: the file's size and mtime
    /// (nanoseconds) when it was read, and whether git called it dirty.
    pub size: Field,
    pub stat: Field,
    pub dirty: Field,
}

pub fn build() -> (Schema, Fields) {
    let mut b = Schema::builder();
    let indexing = || {
        TextFieldIndexing::default()
            .set_tokenizer(NAME)
            .set_index_option(IndexRecordOption::WithFreqsAndPositions)
    };
    let text = TextOptions::default().set_indexing_options(indexing());
    let fast = NumericOptions::default().set_fast();
    let fields = Fields {
        path: b.add_text_field("path", STRING | STORED | FAST),
        kind: b.add_text_field("kind", STRING),
        title: b.add_text_field("title", text.clone().set_stored()),
        tags: b.add_text_field("tags", text.clone()),
        body: b.add_text_field("body", text.clone()),
        meta: b.add_text_field("meta", text.clone()),
        path_text: b.add_text_field("path_text", text),
        terms: b.add_text_field("terms", STRING),
        links: b.add_text_field("links", STRING | STORED),
        mtime: b.add_i64_field("mtime", fast.clone().set_stored()),
        size: b.add_u64_field("size", fast.clone()),
        stat: b.add_i64_field("stat", fast.clone()),
        dirty: b.add_u64_field("dirty", fast),
    };
    (b.build(), fields)
}

/// What the file looked like when it was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stat {
    pub size: u64,
    /// File mtime, nanoseconds since the epoch.
    pub stat: i64,
    pub dirty: bool,
}

/// The document of `entry`, modified at `mtime` seconds.
pub fn document(f: &Fields, e: &Entry, mtime: i64, stat: Stat) -> TantivyDocument {
    let mut d = TantivyDocument::default();
    d.add_text(f.path, &e.path);
    d.add_text(f.kind, &e.kind);
    d.add_text(f.title, &e.title);
    for t in &e.tags {
        d.add_text(f.tags, t);
    }
    d.add_text(f.body, &e.body);
    for m in &e.meta {
        d.add_text(f.meta, m);
    }
    d.add_text(f.path_text, &e.path);
    for (key, vals) in &e.fields {
        for v in vals {
            d.add_text(f.terms, format!("{key}:{v}"));
            let folded = normalize(v).text().to_string();
            if folded != *v {
                d.add_text(f.terms, format!("{key}:{folded}"));
            }
        }
    }
    for l in &e.links {
        d.add_text(f.links, l);
    }
    d.add_i64(f.mtime, mtime);
    d.add_u64(f.size, stat.size);
    d.add_i64(f.stat, stat.stat);
    d.add_u64(f.dirty, stat.dirty as u64);
    d
}
