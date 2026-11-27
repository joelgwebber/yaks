//! Matching a [`Query`] against a document's named text fields.
//!
//! The caller decides what a document is: it passes fields (`title`, `tags`,
//! `body`, `path`, ...) as `name` + text. Several fields may share a name (one
//! per tag, say), and a `field:` scope in the query selects every field with
//! that (folded) name. A document with no field of that name does not match
//! the scope; nothing is invented, so `tags:` and `tag:` are the caller's to
//! reconcile.
//!
//! Semantics, per clause:
//!
//! - A **text** clause matches when the words occur as consecutive tokens in
//!   one field (a single word is the common case). Words are whole tokens,
//!   never parts of one, except the last when it is a prefix. Consecutive
//!   means consecutive words: line breaks, punctuation and Markdown between
//!   them do not count, so a phrase wraps across lines. A phrase does not run
//!   from one field into the next.
//! - A **field** clause is the same, restricted to the fields it names.
//! - **Not** matches when its clause finds nothing, and contributes no hits.
//! - **And** needs every part.
//!
//! The result says where: one [`Hit`] per occurrence, as a byte range in the
//! original text of that field (a prefix hit covers the whole word it
//! matched). There is no score: the one ordering signal is
//! [`Match::id_prefix`], set when a positive clause's text, as typed, is a
//! prefix of an identifier field ([`Field::id`]), so an exact id or path
//! prefix sorts first. BM25 and recency belong to the index.

use super::normalize::normalize;
use super::query::{Query, Seq};
use super::tokens::{Token, tokenize};
use std::ops::Range;

/// A named piece of a document's text.
#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub text: String,
    identifier: bool,
}

impl Field {
    /// A prose field (title, tags, body).
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Field {
        Field {
            name: name.into(),
            text: text.into(),
            identifier: false,
        }
    }

    /// An identifier field (a yak id, a path): matched like any field, and a
    /// query that is a prefix of the whole text also sets [`Match::id_prefix`].
    pub fn id(name: impl Into<String>, text: impl Into<String>) -> Field {
        Field {
            identifier: true,
            ..Field::new(name, text)
        }
    }
}

/// One place a query matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// Index into the fields passed to [`Query::matches`].
    pub field: usize,
    /// Byte range in that field's original text.
    pub range: Range<usize>,
}

/// A document matched.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Match {
    /// Every occurrence, ordered by field then position.
    pub hits: Vec<Hit>,
    /// The query is a prefix of an identifier field: rank this first.
    pub id_prefix: bool,
}

struct Indexed {
    name: String,
    folded: String,
    identifier: bool,
    tokens: Vec<Token>,
}

impl Query {
    /// Whether the document made of `fields` matches, and where.
    pub fn matches(&self, fields: &[Field]) -> Option<Match> {
        let indexed: Vec<Indexed> = fields
            .iter()
            .map(|f| {
                let n = normalize(&f.text);
                Indexed {
                    name: normalize(&f.name).text().to_string(),
                    tokens: super::tokens::tokenize_normalized(&n)
                        .into_iter()
                        .filter(Token::is_word)
                        .collect(),
                    folded: n.text().to_string(),
                    identifier: f.identifier,
                }
            })
            .collect();
        let mut hits = eval(self, &indexed)?;
        hits.sort_by(|a, b| {
            (a.field, a.range.start, a.range.end).cmp(&(b.field, b.range.start, b.range.end))
        });
        hits.dedup();
        Some(Match {
            hits,
            id_prefix: id_prefix(self, &indexed),
        })
    }
}

fn eval(q: &Query, fields: &[Indexed]) -> Option<Vec<Hit>> {
    match q {
        Query::All => Some(Vec::new()),
        Query::Text(seq) => nonempty(seq_hits(seq, fields, |_| true)),
        Query::Field { name, value } => nonempty(seq_hits(value, fields, |f| f.name == *name)),
        Query::Not(inner) => eval(inner, fields).is_none().then(Vec::new),
        Query::And(parts) => {
            let mut all = Vec::new();
            for p in parts {
                all.extend(eval(p, fields)?);
            }
            Some(all)
        }
    }
}

fn nonempty(hits: Vec<Hit>) -> Option<Vec<Hit>> {
    (!hits.is_empty()).then_some(hits)
}

fn seq_hits(seq: &Seq, fields: &[Indexed], pick: impl Fn(&Indexed) -> bool) -> Vec<Hit> {
    let n = seq.words.len();
    let mut hits = Vec::new();
    for (field, f) in fields.iter().enumerate().filter(|(_, f)| pick(f)) {
        for run in f.tokens.windows(n) {
            if run.iter().zip(&seq.words).enumerate().all(|(i, (t, w))| {
                if i + 1 == n && seq.prefix {
                    t.text.starts_with(w.as_str())
                } else {
                    t.text == *w
                }
            }) {
                hits.push(Hit {
                    field,
                    range: run[0].range.start..run[n - 1].range.end,
                });
            }
        }
    }
    hits
}

/// Whether a positive clause of the query is a prefix of an identifier field.
fn id_prefix(q: &Query, fields: &[Indexed]) -> bool {
    let is_prefix = |seq: &Seq, pick: &dyn Fn(&Indexed) -> bool| {
        fields
            .iter()
            .any(|f| f.identifier && pick(f) && f.folded.starts_with(&seq.raw))
    };
    match q {
        Query::Text(seq) => is_prefix(seq, &|_| true),
        Query::Field { name, value } => is_prefix(value, &|f| f.name == *name),
        Query::And(parts) => parts.iter().any(|p| id_prefix(p, fields)),
        Query::All | Query::Not(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::super::parse;
    use super::*;

    fn doc() -> Vec<Field> {
        vec![
            Field::id("id", "yaks-ca59"),
            Field::new("title", "Fix the crash on café startup"),
            Field::new("tags", "tui"),
            Field::new("tags", "cli"),
            Field::new("status", "shaving"),
            Field::id("path", "src/tui/render.rs"),
            Field::new(
                "body",
                "The renderer panics when the\nnew row wraps.\n\nSee issues/123 and Straße notes.",
            ),
        ]
    }

    fn m(query: &str) -> Option<Match> {
        parse(query, false).matches(&doc())
    }
    fn found(query: &str) -> bool {
        m(query).is_some()
    }
    /// The matched text, `field:text` per hit.
    fn hits(query: &str) -> Vec<String> {
        let d = doc();
        m(query)
            .unwrap()
            .hits
            .iter()
            .map(|h| format!("{}:{}", d[h.field].name, &d[h.field].text[h.range.clone()]))
            .collect()
    }

    #[test]
    fn empty_query_matches_everything_and_nothing_matches_an_empty_document() {
        assert_eq!(m("").unwrap(), Match::default());
        assert!(parse("x", false).matches(&[]).is_none());
        assert!(parse("", false).matches(&[]).is_some());
    }

    #[test]
    fn words_are_anded_across_fields() {
        assert!(found("crash renderer"));
        assert!(found("shaving crash"));
        assert!(!found("crash zebra"));
    }

    #[test]
    fn case_and_accents_fold_both_ways() {
        assert!(found("CAFE"));
        assert!(found("café"));
        assert!(found("cafe\u{301}"));
        assert!(
            parse("cafe", false)
                .matches(&[Field::new("t", "Café")])
                .is_some()
        );
        assert!(
            parse("Café", false)
                .matches(&[Field::new("t", "cafe")])
                .is_some()
        );
    }

    #[test]
    fn eszett_matches_ss() {
        assert!(found("strasse"));
        assert!(found("STRASSE"));
        assert!(found("straße"));
        assert!(
            parse("straße", false)
                .matches(&[Field::new("t", "STRASSE")])
                .is_some()
        );
        assert_eq!(hits("strasse"), ["body:Straße"]);
    }

    #[test]
    fn dotted_capital_i_matches_plain_i() {
        let d = [Field::new("t", "İstanbul")];
        assert!(parse("istanbul", false).matches(&d).is_some());
        assert!(parse("Istanbul", false).matches(&d).is_some());
        assert!(
            parse("İstanbul", false)
                .matches(&[Field::new("t", "istanbul")])
                .is_some()
        );
    }

    #[test]
    fn matching_inside_a_word_does_not_work() {
        assert!(!found("rash"));
        assert!(!found("enderer"));
        assert!(!found("earch"));
        // ...except as a prefix, asked for.
        assert!(parse("rend", true).matches(&doc()).is_some());
        assert!(parse("rend", false).matches(&doc()).is_none());
        assert!(parse("ende", true).matches(&doc()).is_none());
    }

    #[test]
    fn prefix_is_only_the_last_word() {
        assert!(parse("the crash on ca", true).matches(&doc()).is_some());
        assert!(parse("th crash", true).matches(&doc()).is_none());
        // A finished word (trailing space) is whole.
        assert!(parse("cra ", true).matches(&doc()).is_none());
    }

    #[test]
    fn phrase_needs_consecutive_words() {
        assert!(found("\"the crash on\""));
        assert!(!found("\"crash on the\""));
        assert!(!found("\"fix crash\""));
    }

    #[test]
    fn phrase_matches_across_a_line_break() {
        assert!(found("\"when the new row\""));
        assert_eq!(hits("\"when the new row\""), ["body:when the\nnew row"]);
        assert!(found("\"row wraps see issues\"")); // across a blank line too
        let crlf = [Field::new("body", "end of one line\r\nstart of the next")];
        assert!(parse("\"line start\"", false).matches(&crlf).is_some());
    }

    #[test]
    fn phrase_does_not_cross_fields() {
        // title ends "startup", the next field starts "tui".
        assert!(!found("\"startup tui\""));
        assert!(!found("\"tui cli\""));
    }

    #[test]
    fn negation_excludes() {
        assert!(found("crash -wip"));
        assert!(!found("crash -renderer"));
        assert!(found("-wip"));
        assert!(!found("-crash"));
        assert!(!found("-\"the crash\""));
        assert!(found("-\"crash the\""));
        assert!(!found("crash -tags:tui"));
        assert!(found("crash -tags:zzz"));
    }

    #[test]
    fn negation_contributes_no_hits() {
        assert_eq!(hits("crash -wip"), ["title:crash"]);
    }

    #[test]
    fn scopes_restrict_to_named_fields() {
        assert!(found("tag:x") == false);
        assert!(parse("tags:tui", false).matches(&doc()).is_some());
        assert!(found("tags:cli"));
        assert!(found("status:shaving"));
        assert!(!found("status:hairy"));
        assert!(!found("status:crash")); // `crash` is in the title, not the status
        assert!(found("title:crash"));
        assert!(found("TITLE:CRASH"));
        assert!(found("path:render"));
        assert!(found("path:src/tui"));
        assert_eq!(hits("title:the"), ["title:the"]);
    }

    #[test]
    fn a_scope_the_document_lacks_never_matches() {
        assert!(!found("herd:main"));
        assert!(!found("kind:bug"));
        assert!(found("-kind:bug"));
    }

    #[test]
    fn same_named_fields_are_each_searched_but_do_not_join() {
        assert!(found("tags:tui"));
        assert!(found("tags:cli"));
        assert!(!found("tags:\"tui cli\""));
    }

    #[test]
    fn identifiers_are_found_by_their_parts_and_as_a_whole() {
        assert!(found("issues/123"));
        assert!(found("issues"));
        assert!(found("123"));
        assert!(found("yaks-ca59"));
        assert!(found("ca59"));
        assert!(found("render.rs"));
        assert!(!found("issues/124"));
        assert_eq!(hits("issues/123"), ["body:issues/123"]);
        assert_eq!(hits("id:ca59"), ["id:ca59"]);
        assert!(parse("yaks-ca", true).matches(&doc()).is_some());
    }

    #[test]
    fn hits_are_original_byte_ranges_in_order() {
        assert_eq!(hits("the"), ["title:the", "body:The", "body:the"]);
        let d = doc();
        let r = m("café").unwrap().hits[0].range.clone();
        assert_eq!(&d[1].text[r], "café");
    }

    #[test]
    fn hit_ranges_widen_over_decomposed_and_expanded_letters() {
        let d = [Field::new("t", "a re\u{301}sume\u{301} and Stra\u{DF}e")];
        let mm = parse("resume strasse", false).matches(&d).unwrap();
        let texts: Vec<&str> = mm
            .hits
            .iter()
            .map(|h| &d[0].text[h.range.clone()])
            .collect();
        assert_eq!(texts, ["re\u{301}sume\u{301}", "Stra\u{DF}e"]);
    }

    #[test]
    fn id_prefix_flags_identifier_prefixes_only() {
        assert!(parse("yaks-ca", true).matches(&doc()).unwrap().id_prefix);
        assert!(parse("yaks-ca59", false).matches(&doc()).unwrap().id_prefix);
        assert!(parse("src/tui", true).matches(&doc()).unwrap().id_prefix);
        assert!(parse("path:src/", true).matches(&doc()).unwrap().id_prefix);
        assert!(
            parse("YAKS-CA59 crash", false)
                .matches(&doc())
                .unwrap()
                .id_prefix
        );
        // A match inside the id, a prose prefix, or a negation do not count.
        assert!(!m("ca59").unwrap().id_prefix);
        assert!(!m("crash").unwrap().id_prefix);
        assert!(!m("render").unwrap().id_prefix);
        assert!(!m("crash -zzz").unwrap().id_prefix);
        assert!(!m("").unwrap().id_prefix);
        // A prose field is never an identifier, even with the same text.
        let d = [Field::new("title", "yaks-ca59")];
        assert!(!parse("yaks-ca", true).matches(&d).unwrap().id_prefix);
    }

    #[test]
    fn garbage_queries_never_panic_or_error() {
        for g in [
            "\"", "-", "::", "tag:", "(((", "\u{301}", "💥", "- -", "a\0b",
        ] {
            let _ = parse(g, true).matches(&doc());
            let _ = parse(g, false).matches(&doc());
        }
        // Garbage with no words is the empty query: everything matches.
        assert!(found("?!"));
        assert!(found("\"\""));
    }

    #[test]
    fn unicode_documents_do_not_break_offsets() {
        let d = [Field::new("body", "日本語 👍🏽 naïve résumé\r\nline")];
        let mm = parse("naive resume", false).matches(&d).unwrap();
        let texts: Vec<&str> = mm
            .hits
            .iter()
            .map(|h| &d[0].text[h.range.clone()])
            .collect();
        assert_eq!(texts, ["naïve", "résumé"]);
        let mm = parse("\"naive resume line\"", false).matches(&d).unwrap();
        assert_eq!(&d[0].text[mm.hits[0].range.clone()], "naïve résumé\r\nline");
    }
}
