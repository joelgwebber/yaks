//! The query language and its parser.
//!
//! ```text
//! fix crash            words, ANDed
//! "exact phrase"       consecutive words, across line breaks
//! -wip                 a word the document must not have (also -"a phrase", -tag:x)
//! tag:tui  status:shaving  path:src/foo   field scopes; any `key:value` works
//! tag:"two words"      a scoped phrase
//! ```
//!
//! [`parse`] never fails. What it does not understand degrades to words: an
//! unterminated quote runs to the end of the input, `tag:` with nothing after
//! it is the word `tag`, `http://x` is a word (a value starting `//` is not a
//! scope), a lone `-` is nothing, and a term with no letters or digits in it
//! (`?!`) is dropped. Nothing is parsed as a regex or a number.
//!
//! A bare term that is itself an identifier (`yaks-ca59`, `issues/123`)
//! becomes a phrase of its parts (`yaks` then `ca59`), which is how
//! [`super::tokens`] indexes the text it must meet.
//!
//! Words are stored folded ([`super::normalize`]); a scope name is folded too,
//! so `TAG:x` and `tag:x` are the same scope. Which field names exist is up to
//! the caller: a scope names a [`super::Field`] and matches nothing when the
//! document has no such field.

use super::normalize::normalize;
use super::tokens::tokenize;

/// A run of words that must appear consecutively (one word is the common
/// case), the last optionally a prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seq {
    /// Folded words, never empty.
    pub words: Vec<String>,
    /// The last word matches any word it is a prefix of (as-you-type).
    pub prefix: bool,
    /// The term as typed, folded, punctuation and all (`yaks-ca`): what an
    /// identifier field's prefix is compared with.
    pub raw: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Query {
    /// The empty query: everything matches.
    All,
    /// Words in any field.
    Text(Seq),
    /// Words in the fields called `name` (folded).
    Field { name: String, value: Seq },
    /// The document must not match.
    Not(Box<Query>),
    /// Every part must match; never fewer than two parts.
    And(Vec<Query>),
}

impl Query {
    pub fn is_all(&self) -> bool {
        *self == Query::All
    }
}

/// Parse `input`. With `prefix_last`, the last word is a prefix (as-you-type),
/// unless it is quoted or the input ends in whitespace (the person has moved
/// on from it).
pub fn parse(input: &str, prefix_last: bool) -> Query {
    let mut clauses: Vec<(Query, bool)> = Vec::new(); // (clause, may be a prefix)
    let mut rest = input;
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        let (clause, quoted, after) = term(rest);
        rest = after;
        if let Some(q) = clause {
            clauses.push((q, !quoted));
        }
    }
    if prefix_last && !input.ends_with(char::is_whitespace) {
        if let Some((q, true)) = clauses.last_mut() {
            if let Some(seq) = seq_of(q) {
                seq.prefix = true;
            }
        }
    }
    let mut parts: Vec<Query> = clauses.into_iter().map(|(q, _)| q).collect();
    match parts.len() {
        0 => Query::All,
        1 => parts.remove(0),
        _ => Query::And(parts),
    }
}

fn seq_of(q: &mut Query) -> Option<&mut Seq> {
    match q {
        Query::Text(s) | Query::Field { value: s, .. } => Some(s),
        Query::Not(inner) => seq_of(inner),
        _ => None,
    }
}

/// One term from the front of `s` (not blank): the clause if it has any words,
/// whether its value was quoted, and the rest of the input.
fn term(s: &str) -> (Option<Query>, bool, &str) {
    let mut s = s;
    let mut negated = false;
    if let Some(after) = s.strip_prefix('-') {
        if after.starts_with(|c: char| !c.is_whitespace()) {
            negated = true;
            s = after;
        }
    }
    let scope = scope_name(s);
    let value_start = scope.map_or(0, |n| n.len() + 1);
    let (scope, value_start) = if s[value_start..].starts_with("//") {
        (None, 0) // `http://...` is a word
    } else {
        (scope, value_start)
    };
    let body = &s[value_start..];
    let (value, quoted, after) = match body.strip_prefix('"') {
        Some(inner) => match inner.find('"') {
            Some(end) => (&inner[..end], true, &inner[end + 1..]),
            None => (inner, true, ""),
        },
        None => {
            let end = body.find(char::is_whitespace).unwrap_or(body.len());
            (&body[..end], false, &body[end..])
        }
    };
    let clause = seq(value).map(|value| match scope {
        Some(name) => Query::Field {
            name: normalize(name).text().to_string(),
            value,
        },
        None => Query::Text(value),
    });
    let clause = clause.map(|q| if negated { Query::Not(Box::new(q)) } else { q });
    (clause, quoted, after)
}

/// `name` of a leading `name:value` (the value non-empty and not blank).
fn scope_name(s: &str) -> Option<&str> {
    let end = s.find(':')?;
    let name = &s[..end];
    let mut chars = name.chars();
    let ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let value = &s[end + 1..];
    (ok && value.starts_with(|c: char| !c.is_whitespace())).then_some(name)
}

fn seq(value: &str) -> Option<Seq> {
    let words: Vec<String> = tokenize(value)
        .into_iter()
        .filter(|t| t.is_word())
        .map(|t| t.text)
        .collect();
    (!words.is_empty()).then(|| Seq {
        words,
        prefix: false,
        raw: normalize(value).text().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(words: &[&str]) -> Seq {
        Seq {
            words: words.iter().map(|w| w.to_string()).collect(),
            prefix: false,
            raw: String::new(),
        }
    }

    /// `parse`, with every `raw` blanked so tests compare the words.
    fn p(input: &str, prefix_last: bool) -> Query {
        fn blank(q: Query) -> Query {
            match q {
                Query::Text(s) => Query::Text(Seq {
                    raw: String::new(),
                    ..s
                }),
                Query::Field { name, value } => Query::Field {
                    name,
                    value: Seq {
                        raw: String::new(),
                        ..value
                    },
                },
                Query::Not(i) => Query::Not(Box::new(blank(*i))),
                Query::And(v) => Query::And(v.into_iter().map(blank).collect()),
                Query::All => Query::All,
            }
        }
        blank(parse(input, prefix_last))
    }
    fn text(words: &[&str]) -> Query {
        Query::Text(seq(words))
    }
    fn field(name: &str, words: &[&str]) -> Query {
        Query::Field {
            name: name.into(),
            value: seq(words),
        }
    }
    fn not(q: Query) -> Query {
        Query::Not(Box::new(q))
    }

    #[test]
    fn empty_and_blank_are_all() {
        assert_eq!(p("", false), Query::All);
        assert_eq!(p("   \n\t", true), Query::All);
        assert!(p("", false).is_all());
    }

    #[test]
    fn words_are_anded_and_folded() {
        assert_eq!(
            p("Fix Crash", false),
            Query::And(vec![text(&["fix"]), text(&["crash"])])
        );
        assert_eq!(p("Café", false), text(&["cafe"]));
        assert_eq!(p("one", false), text(&["one"]));
    }

    #[test]
    fn last_word_is_a_prefix_when_asked() {
        let q = p("fix cra", true);
        let Query::And(parts) = q else { panic!() };
        let Query::Text(first) = &parts[0] else {
            panic!()
        };
        let Query::Text(last) = &parts[1] else {
            panic!()
        };
        assert!(!first.prefix);
        assert!(last.prefix);
        // Not asked: no prefix.
        let Query::Text(s) = p("cra", false) else {
            panic!()
        };
        assert!(!s.prefix);
    }

    #[test]
    fn trailing_whitespace_or_quote_ends_the_prefix() {
        let Query::Text(s) = p("cra ", true) else {
            panic!()
        };
        assert!(!s.prefix);
        let Query::Text(s) = p("\"cra\"", true) else {
            panic!()
        };
        assert!(!s.prefix);
    }

    #[test]
    fn prefix_applies_to_scoped_and_negated_last_terms() {
        let Query::Field { value, .. } = p("tag:tu", true) else {
            panic!()
        };
        assert!(value.prefix);
        let Query::Not(inner) = p("-wi", true) else {
            panic!()
        };
        let Query::Text(s) = *inner else { panic!() };
        assert!(s.prefix);
    }

    #[test]
    fn quoted_phrase() {
        assert_eq!(p("\"exact phrase\"", false), text(&["exact", "phrase"]));
        assert_eq!(
            p("a \"b c\" d", false),
            Query::And(vec![text(&["a"]), text(&["b", "c"]), text(&["d"])])
        );
    }

    #[test]
    fn unterminated_quote_runs_to_the_end() {
        assert_eq!(
            p("a \"b c", false),
            Query::And(vec![text(&["a"]), text(&["b", "c"])])
        );
        assert_eq!(p("\"", false), Query::All);
        assert_eq!(p("\"\"", false), Query::All);
    }

    #[test]
    fn negation() {
        assert_eq!(p("-wip", false), not(text(&["wip"])));
        assert_eq!(
            p("fix -wip", false),
            Query::And(vec![text(&["fix"]), not(text(&["wip"]))])
        );
        assert_eq!(p("-\"a b\"", false), not(text(&["a", "b"])));
        assert_eq!(p("-tag:wip", false), not(field("tag", &["wip"])));
    }

    #[test]
    fn a_lone_or_mid_word_dash_is_not_a_negation() {
        assert_eq!(p("-", false), Query::All);
        assert_eq!(
            p("a - b", false),
            Query::And(vec![text(&["a"]), text(&["b"])])
        );
        let Query::Text(s) = parse("yaks-ca59", false) else {
            panic!()
        };
        assert_eq!(s.words, ["yaks", "ca59"]);
        assert_eq!(s.raw, "yaks-ca59");
        assert_eq!(p("--x", false), not(text(&["x"])));
    }

    #[test]
    fn scopes() {
        for name in [
            "tag",
            "type",
            "status",
            "kind",
            "herd",
            "path",
            "custom_key",
            "x-y",
        ] {
            assert_eq!(
                p(&format!("{name}:value"), false),
                field(name, &["value"]),
                "{name}"
            );
        }
        assert_eq!(p("TAG:TUI", false), field("tag", &["tui"]));
        assert_eq!(
            p("tag:\"two words\"", false),
            field("tag", &["two", "words"])
        );
        assert_eq!(
            p("path:src/foo.rs", false),
            field("path", &["src", "foo", "rs"])
        );
        assert_eq!(
            p("status:shaving fix", false),
            Query::And(vec![field("status", &["shaving"]), text(&["fix"])])
        );
    }

    #[test]
    fn broken_scopes_degrade_to_words() {
        assert_eq!(p("tag:", false), text(&["tag"]));
        assert_eq!(
            p("tag: tui", false),
            Query::And(vec![text(&["tag"]), text(&["tui"])])
        );
        assert_eq!(p(":x", false), text(&["x"]));
        assert_eq!(p("1a:x", false), text(&["1a", "x"]));
        assert_eq!(p("tag:?!", false), Query::All);
    }

    #[test]
    fn urls_are_words_not_scopes() {
        let Query::Text(s) = p("http://example.com/a", false) else {
            panic!()
        };
        assert_eq!(s.words, ["http", "example", "com", "a"]);
    }

    #[test]
    fn garbage_never_errors() {
        for g in [
            "\"\"\"",
            "---",
            "-\"",
            "::",
            "a::b",
            "\\",
            "(((",
            "tag:\"",
            "-tag:",
            "\u{301}",
            "\0",
            "   -   ",
            "\"a\" \"b",
            "💥 tag:💥",
            "-:",
            "*",
            "- -",
        ] {
            let _ = p(g, true);
            let _ = p(g, false);
        }
        assert_eq!(p("?!", false), Query::All);
        assert_eq!(p("💥", false), Query::All);
    }
}
