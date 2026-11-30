//! One document substrate (yaks-8fb0, design `/doks/design/one-document-model.md`
//! section 6): every farm markdown file, yak, dok, session note or source, is a
//! [`Document`]: a path, its frontmatter as [`Fields`] and a markdown body.
//!
//! This module is the one place a file is split into frontmatter and body
//! ([`split_frontmatter`], [`Document::parse`]) and the one place it is put
//! back together ([`Document::render`]). Everything about how a value is
//! written (quoting, list style, key order of an edit) is [`Fields`]'s.
//!
//! A document read from disk and written back unedited is byte for byte the
//! file it was read from: the frontmatter keeps every line as written (see
//! [`Fields`]), and a private frame remembers how the body sat in the file
//! (the blank line after `---` or none, a final newline or none, no `---`
//! block at all). A document built in memory, or a body written over an empty
//! one, gets the canonical frame: `---`, the fields, `---`, a blank line, the
//! body and one final newline.
//!
//! A document's kind is not stored: a yak's follows from its path, a dok's is
//! its `type:` field ([`crate::doks::Dok::kind`]).

use crate::fields::Fields;

/// A farm markdown file: frontmatter fields and a body.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    /// From the farm root, `/`-separated (`doks/topics/x.md`). Empty for a
    /// yak, whose path follows from its id ([`crate::store::task_path`]), and
    /// for a document that is only merged or rendered.
    pub path: String,
    /// Every frontmatter key, in file order.
    pub fields: Fields,
    /// The markdown body's content: what follows the frontmatter, without the
    /// newlines that separate it from the closing `---` and without trailing
    /// whitespace. Assign any text: [`Document::render`] normalizes it the
    /// same way.
    pub body: String,
    frame: Frame,
}

/// How a read document's body sat in its file, so an unedited document
/// renders back to the same bytes. The default is the canonical frame of a
/// document built in memory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Frame {
    /// The file had no `---` frontmatter block: the whole text is the body.
    bare: bool,
    /// The text around the body as read; `None` for the canonical frame.
    around: Option<Around>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Around {
    /// A non-empty body: the text before it (the end of the `---` line and
    /// any blank lines) and after it (trailing whitespace, the final newline).
    Body { lead: Edge, trail: Edge },
    /// An empty body: everything after the closing `---`, as read.
    Empty(Edge),
}

/// The text on one side of a body. Nearly every file has one of a few, held
/// without an allocation (a farm load reads tens of thousands of files).
type Edge = std::borrow::Cow<'static, str>;

fn edge(s: &str) -> Edge {
    const COMMON: [&str; 5] = ["", "\n", "\n\n", "\r\n", "\r\n\r\n"];
    match COMMON.iter().find(|c| **c == s) {
        Some(c) => Edge::Borrowed(c),
        None => Edge::Owned(s.to_string()),
    }
}

/// Split `---\n<frontmatter>\n---<after>` into the frontmatter text
/// (including its final newline, so `Fields::parse(front).render() == front`)
/// and everything after the closing `---`. `None` when the text does not
/// start with a `---` block that is closed.
fn split(text: &str) -> Option<(&str, &str)> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    // An empty block: the closing `---` is the very next line.
    if let Some(after) = rest.strip_prefix("---") {
        if after.is_empty() || after.starts_with(['\n', '\r']) {
            return Some(("", after));
        }
    }
    let end = rest.find("\n---")?;
    Some((&rest[..end + 1], &rest[end + 4..]))
}

/// Split a file into its frontmatter text (without the final newline) and its
/// body (without the newlines after the closing `---`). For the readers that
/// only look at one half; a document that is written back is a [`Document`].
pub fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let (front, after) = split(text)?;
    let front = front.strip_suffix('\n').unwrap_or(front);
    Some((front, after.trim_start_matches(['\r', '\n'])))
}

/// The body's content: leading newlines and trailing whitespace removed.
fn content(body: &str) -> &str {
    body.trim_start_matches(['\r', '\n']).trim_end()
}

impl Document {
    /// A document built in memory (canonical frame).
    pub fn new(path: impl Into<String>, fields: Fields, body: impl Into<String>) -> Document {
        Document {
            path: path.into(),
            fields,
            body: body.into(),
            frame: Frame::default(),
        }
    }

    /// Parse a file's text. Never fails: a file with no `---` block is all
    /// body ([`Document::has_frontmatter`] is false).
    pub fn parse(path: impl Into<String>, text: &str) -> Document {
        let (fields, after, bare) = match split(text) {
            Some((front, after)) => (Fields::parse(front), after, false),
            None => (Fields::default(), text, true),
        };
        let body = content(after);
        let around = if body.is_empty() {
            Around::Empty(edge(after))
        } else {
            let start = after.len() - after.trim_start_matches(['\r', '\n']).len();
            Around::Body {
                lead: edge(&after[..start]),
                trail: edge(&after[start + body.len()..]),
            }
        };
        Document {
            path: path.into(),
            fields,
            body: body.to_string(),
            frame: Frame {
                bare,
                around: Some(around),
            },
        }
    }

    /// Whether the document has a `---` frontmatter block: read with one, or
    /// built in memory. A file without one is reported by doctor.
    pub fn has_frontmatter(&self) -> bool {
        !self.frame.bare
    }

    /// The body as it reads in the rendered file, from its first line to the
    /// end of the file (its final newline included): what `--json` reports
    /// as a dok's body.
    pub fn file_body(&self) -> String {
        let text = self.render();
        if self.has_frontmatter() || !self.fields.is_empty() {
            if let Some((_, body)) = split_frontmatter(&text) {
                return body.to_string();
            }
        }
        text.trim_start_matches(['\r', '\n']).to_string()
    }

    /// The file text: the frontmatter block (unless the file had none and
    /// still has no fields), then the body, framed as it was read when the
    /// framing still applies, else canonically.
    pub fn render(&self) -> String {
        let body = content(&self.body);
        let front = !self.frame.bare || !self.fields.is_empty();
        let mut s = String::new();
        if front {
            s.push_str("---\n");
            s.push_str(&self.fields.render());
            s.push_str("---");
        }
        // The frame as read applies while the document keeps its shape (a
        // block or none) and its body stays empty or non-empty.
        let around = self
            .frame
            .around
            .as_ref()
            .filter(|_| front != self.frame.bare);
        match (around, body.is_empty()) {
            (Some(Around::Empty(tail)), true) => s.push_str(tail),
            (Some(Around::Body { lead, trail }), false) => {
                s.push_str(lead);
                s.push_str(body);
                s.push_str(trail);
            }
            (_, true) => {
                if front {
                    s.push('\n');
                }
            }
            (_, false) => {
                if front {
                    s.push_str("\n\n");
                }
                s.push_str(body);
                s.push('\n');
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::Value;

    fn round(text: &str) {
        assert_eq!(Document::parse("x.md", text).render(), text, "{text:?}");
    }

    #[test]
    fn every_framing_round_trips_byte_for_byte() {
        for text in [
            "---\nid: a\n---\n\nBody.\n",
            "---\nid: a\n---\n\nBody.",
            "---\nid: a\n---\nBody.\n",
            "---\nid: a\n---\n\n\nBody.\n\n",
            "---\nid: a\n---\n",
            "---\nid: a\n---",
            "---\nid: a\n---\n\n",
            "---\n---\n",
            "---\n---\n\nBody\n",
            "---\nid: a\n\n# c\n---\n\nBody  \n",
            "No frontmatter.\n",
            "\n\nNo frontmatter, no final newline",
            "",
            "---\nnot closed\n",
        ] {
            round(text);
        }
    }

    #[test]
    fn the_body_is_its_content_and_a_new_one_keeps_the_frame() {
        let mut d = Document::parse("x.md", "---\nid: a\n---\nOld.");
        assert_eq!(d.body, "Old.");
        d.body = "New.\n\n".into();
        assert_eq!(d.render(), "---\nid: a\n---\nNew.");
    }

    #[test]
    fn a_body_over_an_empty_one_or_in_memory_is_framed_canonically() {
        let mut d = Document::parse("x.md", "---\nid: a\n---\n");
        d.body = "Now a body".into();
        assert_eq!(d.render(), "---\nid: a\n---\n\nNow a body\n");
        d.body.clear();
        assert_eq!(d.render(), "---\nid: a\n---\n");
        let mut f = Fields::default();
        f.set("title", &Value::Str("T".into()));
        assert_eq!(
            Document::new("x.md", f.clone(), "b").render(),
            "---\ntitle: T\n---\n\nb\n"
        );
        assert_eq!(
            Document::new("x.md", f, "").render(),
            "---\ntitle: T\n---\n"
        );
    }

    #[test]
    fn a_bare_file_gains_a_block_only_when_given_fields() {
        let mut d = Document::parse("x.md", "Just text");
        assert!(!d.has_frontmatter());
        assert_eq!(d.render(), "Just text");
        d.fields.set("type", &Value::Plain("note".into()));
        assert_eq!(d.render(), "---\ntype: note\n---\n\nJust text\n");
    }

    #[test]
    fn split_frontmatter_gives_both_halves() {
        assert_eq!(
            split_frontmatter("---\na: 1\nb: 2\n---\n\nbody\n"),
            Some(("a: 1\nb: 2", "body\n"))
        );
        assert_eq!(split_frontmatter("---\n---\nbody"), Some(("", "body")));
        assert_eq!(split_frontmatter("body"), None);
    }
}
