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

    /// Whether this is an identifier field ([`Field::id`]).
    pub fn is_identifier(&self) -> bool {
        self.identifier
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

impl Query {
    /// Whether the document made of `fields` matches: [`Query::matches`]
    /// without the hits, and lazily. A field is normalized and tokenized only
    /// when a clause gets to it, and a clause stops at its first occurrence,
    /// so a broad query (one letter, as-you-type) is usually decided by the
    /// id or title without reading the body.
    pub fn is_match(&self, fields: &[Field]) -> bool {
        let mut lazy: Vec<Option<Indexed>> = (0..fields.len()).map(|_| None).collect();
        holds(self, fields, &mut lazy)
    }
}

fn index(f: &Field) -> Indexed {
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
}

fn holds(q: &Query, fields: &[Field], lazy: &mut [Option<Indexed>]) -> bool {
    let mut found = |seq: &Seq, name: Option<&str>| {
        for (i, f) in fields.iter().enumerate() {
            // Field names are compared folded, as `eval` does; the common
            // ASCII name needs no normalization.
            if let Some(n) = name {
                let same = if f.name.is_ascii() {
                    f.name.eq_ignore_ascii_case(n)
                } else {
                    normalize(&f.name).text() == n
                };
                if !same {
                    continue;
                }
            }
            let hit = match lazy[i].as_ref() {
                Some(ix) => !seq_hits(seq, std::slice::from_ref(ix), |_| true).is_empty(),
                None if seq.words.len() == 1 && seq.words[0].is_ascii() => {
                    one_word_in_lines(seq, f)
                }
                None => {
                    let ix = lazy[i].insert(index(f));
                    !seq_hits(seq, std::slice::from_ref(ix), |_| true).is_empty()
                }
            };
            if hit {
                return true;
            }
        }
        false
    };
    match q {
        Query::All => true,
        Query::Text(seq) => found(seq, None),
        Query::Field { name, value } => found(value, Some(name)),
        Query::Not(inner) => !holds(inner, fields, lazy),
        Query::And(parts) => parts.iter().all(|p| holds(p, fields, lazy)),
    }
}

/// A one-word clause (ASCII) against one field without tokenizing all of
/// it. A token never spans whitespace (a word has none, an identifier chain
/// is joined only by punctuation), so a matching token lies inside one line;
/// a line where the word does not start a word of the line's [`rough_fold`]
/// holds no such token. Only the remaining lines are normalized and
/// tokenized, which keeps a broad as-you-type prefix (`m`, `ma`) cheap on
/// long bodies.
fn one_word_in_lines(seq: &Seq, f: &Field) -> bool {
    let w = seq.words[0].as_str();
    f.text.split('\n').any(|line| {
        starts_a_word(&rough_fold(line), w)
            && !seq_hits(seq, &[index(&Field::new(f.name.clone(), line))], |_| true).is_empty()
    })
}

/// A per-character approximation of the matcher's fold
/// ([`super::normalize`]), for cheap rejection before the real one: ASCII
/// lowercased; any other character canonically decomposed and case folded,
/// its ASCII results kept, its combining marks dropped and anything else
/// written as a NUL (which no word contains). Every ASCII run the real fold
/// produces is in it, so an ASCII word that does not start a word here
/// ([`starts_a_word`]) is in no token there; the reverse may not hold, which
/// only costs a full match.
pub fn rough_fold(text: &str) -> String {
    use unicode_normalization::char::{decompose_canonical, is_combining_mark};
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() {
            out.push(c.to_ascii_lowercase());
            continue;
        }
        decompose_canonical(c, |d| {
            for f in d
                .to_lowercase()
                .flat_map(char::to_uppercase)
                .flat_map(char::to_lowercase)
            {
                decompose_canonical(f, |g| {
                    if g.is_ascii() {
                        out.push(g);
                    } else if !is_combining_mark(g) {
                        out.push('\0');
                    }
                });
            }
        });
    }
    out
}

/// Whether `w` occurs in `f` where a token could start: at the start, or
/// after a character that is not an ASCII letter or digit (two adjacent
/// ASCII letters or digits are always in one token, so a token never starts
/// between them).
pub fn starts_a_word(f: &str, w: &str) -> bool {
    let b = f.as_bytes();
    f.match_indices(w)
        .any(|(i, _)| i == 0 || !b[i - 1].is_ascii_alphanumeric())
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

    /// `is_match` is `matches(..).is_some()`, for every query the other tests
    /// use.
    #[test]
    fn is_match_agrees_with_matches() {
        for q in [
            "",
            "crash renderer",
            "crash zebra",
            "CAFE",
            "strasse",
            "rash",
            "\"the crash on\"",
            "\"crash on the\"",
            "\"when the new row\"",
            "\"startup tui\"",
            "crash -wip",
            "crash -renderer",
            "-crash",
            "tags:tui",
            "TAGS:TUI",
            "status:crash",
            "title:crash",
            "path:src/tui",
            "herd:main",
            "-kind:bug",
            "issues/123",
            "issues/124",
            "yaks-ca59",
            "id:ca59",
            "tags:\"tui cli\"",
            "?!",
        ] {
            for prefix in [false, true] {
                let p = parse(q, prefix);
                assert_eq!(
                    p.is_match(&doc()),
                    p.matches(&doc()).is_some(),
                    "{q} {prefix}"
                );
            }
        }
    }

    /// The cheap paths never reject what the matcher would find: the rough
    /// fold keeps every ASCII run of the real fold, and the per-line path
    /// agrees with a whole-field match on wrapped, accented and identifier
    /// text.
    #[test]
    fn rough_fold_and_the_line_path_are_sound() {
        for (text, word) in [
            ("Café au lait", "cafe"),
            ("STRAßE", "strasse"),
            ("İstanbul", "istanbul"),
            ("see issues/123\nnext", "123"),
            ("re\u{301}sume\u{301}", "resume"),
            ("ﬁne", "fine"),
        ] {
            assert!(starts_a_word(&rough_fold(text), word), "{text} {word}");
            let q = parse(word, false);
            assert!(q.is_match(&[Field::new("t", text)]), "{text} {word}");
        }
        assert!(!starts_a_word(&rough_fold("research"), "search"));
        assert!(starts_a_word(&rough_fold("re-search"), "search"));
        let body = [Field::new("body", "one line\ntwo searching\nthree")];
        assert!(parse("sear", true).is_match(&body));
        assert!(!parse("sear", false).is_match(&body));
        assert!(!parse("earch", true).is_match(&body));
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
