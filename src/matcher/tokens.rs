//! Identifier-aware tokens: Unicode word boundaries (UAX #29), plus the
//! punctuation that holds identifiers together.
//!
//! The text is normalized first (see [`super::normalize`]) and segmented in
//! its folded form; every token's `range` is mapped back to a byte range of
//! the original text, so a caller highlights or quotes the text as written.
//!
//! What a token is:
//!
//! - A **part** is a word of the UAX #29 segmentation, further split at `.`,
//!   `_` and `:` (UAX #29 keeps `foo.rs`, `foo_bar` and `a:b` whole; for
//!   identifiers we want `foo` and `rs`). Digits and letters stay together
//!   (`ca59`). Camel case is not split.
//! - Parts joined only by identifier punctuation (`/ \ - _ . : @ #`, no spaces)
//!   form a **chain**: `issues/123`, `yaks-ca59`, `src/foo.rs`,
//!   `joel@example.com`. A chain of one part is a plain [`TokenKind::Word`]. A
//!   longer chain yields each part ([`TokenKind::Part`]) and the whole run
//!   ([`TokenKind::Whole`], the folded text from the first part to the last,
//!   punctuation included): `issues`, `123` and `issues/123`.
//! - `pos` numbers the words and parts `0, 1, 2, ...`; a whole shares the `pos`
//!   of its first part. Phrase matching walks consecutive `pos` (line breaks
//!   and punctuation between words are not tokens), and ignores wholes: they
//!   are for an index to key on (`issues/123` as one exact term).

use super::normalize::{Normalized, normalize};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// A word that is not part of an identifier chain.
    Word,
    /// One piece of an identifier chain (`issues` in `issues/123`).
    Part,
    /// A whole identifier chain (`issues/123`), alongside its parts.
    Whole,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// The folded text (what matching compares).
    pub text: String,
    /// Index among the words and parts; a whole has its first part's.
    pub pos: usize,
    /// Byte range in the original text.
    pub range: Range<usize>,
    pub kind: TokenKind,
}

impl Token {
    /// A word or a part: what phrases are made of.
    pub fn is_word(&self) -> bool {
        self.kind != TokenKind::Whole
    }
}

/// Tokenize `text`, in text order (a whole just before its parts).
pub fn tokenize(text: &str) -> Vec<Token> {
    tokenize_normalized(&normalize(text))
}

/// [`tokenize`] for text already normalized.
pub fn tokenize_normalized(norm: &Normalized) -> Vec<Token> {
    let s = norm.text();
    let mut parts: Vec<Range<usize>> = Vec::new();
    for (at, word) in s.unicode_word_indices() {
        let mut off = 0;
        for piece in word.split(['.', '_', ':']) {
            if !piece.is_empty() {
                parts.push(at + off..at + off + piece.len());
            }
            off += piece.len() + 1; // the separator is one ASCII byte
        }
    }

    let mut out = Vec::with_capacity(parts.len());
    let mut pos = 0;
    let mut i = 0;
    while i < parts.len() {
        let mut j = i + 1;
        while j < parts.len() && joins(&s[parts[j - 1].end..parts[j].start]) {
            j += 1;
        }
        let token = |range: &Range<usize>, pos, kind| Token {
            text: s[range.clone()].to_string(),
            pos,
            range: norm.to_original(range.clone()),
            kind,
        };
        if j - i == 1 {
            out.push(token(&parts[i], pos, TokenKind::Word));
        } else {
            out.push(token(
                &(parts[i].start..parts[j - 1].end),
                pos,
                TokenKind::Whole,
            ));
            for (k, part) in parts[i..j].iter().enumerate() {
                out.push(token(part, pos + k, TokenKind::Part));
            }
        }
        pos += j - i;
        i = j;
    }
    out
}

/// Whether the text between two words holds them in one identifier.
fn joins(gap: &str) -> bool {
    !gap.is_empty() && gap.chars().all(|c| "/\\-_.:@#".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text(kind)` for every token, for compact assertions.
    fn show(text: &str) -> Vec<String> {
        tokenize(text)
            .iter()
            .map(|t| {
                let k = match t.kind {
                    TokenKind::Word => "w",
                    TokenKind::Part => "p",
                    TokenKind::Whole => "W",
                };
                format!("{}{}:{}", k, t.pos, t.text)
            })
            .collect()
    }

    #[test]
    fn plain_words_and_punctuation() {
        assert_eq!(show("Hello, world!"), ["w0:hello", "w1:world"]);
        assert_eq!(show("  "), Vec::<String>::new());
        assert_eq!(show(""), Vec::<String>::new());
        assert_eq!(show("?!... --"), Vec::<String>::new());
    }

    #[test]
    fn issue_reference_yields_parts_and_whole() {
        assert_eq!(show("issues/123"), ["W0:issues/123", "p0:issues", "p1:123"]);
    }

    #[test]
    fn yak_id_yields_parts_and_whole() {
        assert_eq!(show("yaks-ca59"), ["W0:yaks-ca59", "p0:yaks", "p1:ca59"]);
    }

    #[test]
    fn path_yields_parts_and_whole() {
        assert_eq!(
            show("src/foo.rs"),
            ["W0:src/foo.rs", "p0:src", "p1:foo", "p2:rs"]
        );
        assert_eq!(
            show("a_b.c:d"),
            ["W0:a_b.c:d", "p0:a", "p1:b", "p2:c", "p3:d"]
        );
        assert_eq!(
            show("joel@example.com"),
            ["W0:joel@example.com", "p0:joel", "p1:example", "p2:com"]
        );
    }

    #[test]
    fn surrounding_punctuation_is_not_part_of_the_identifier() {
        assert_eq!(
            show("see (yaks-ca59), then."),
            ["w0:see", "W1:yaks-ca59", "p1:yaks", "p2:ca59", "w3:then"]
        );
        assert_eq!(show("foo.rs."), ["W0:foo.rs", "p0:foo", "p1:rs"]);
    }

    #[test]
    fn spaces_end_an_identifier() {
        assert_eq!(show("a - b"), ["w0:a", "w1:b"]);
        assert_eq!(show("yaks / ca59"), ["w0:yaks", "w1:ca59"]);
    }

    #[test]
    fn positions_run_on_across_lines_and_chains() {
        let t = tokenize("one\ntwo\r\nissues/7\n\nfour");
        let words: Vec<_> = t
            .iter()
            .filter(|t| t.is_word())
            .map(|t| (t.pos, t.text.as_str()))
            .collect();
        assert_eq!(
            words,
            [(0, "one"), (1, "two"), (2, "issues"), (3, "7"), (4, "four")]
        );
    }

    #[test]
    fn tokens_are_folded() {
        assert_eq!(
            show("Café STRASSE Straße"),
            ["w0:cafe", "w1:strasse", "w2:strasse"]
        );
        assert_eq!(
            show("Crème-Brûlée"),
            ["W0:creme-brulee", "p0:creme", "p1:brulee"]
        );
    }

    #[test]
    fn original_ranges_index_the_original_text() {
        let text = "Ünï issues/123 straße";
        let t = tokenize(text);
        let slice = |k: TokenKind, folded: &str| {
            let tok = t.iter().find(|t| t.kind == k && t.text == folded).unwrap();
            &text[tok.range.clone()]
        };
        assert_eq!(slice(TokenKind::Word, "uni"), "Ünï");
        assert_eq!(slice(TokenKind::Whole, "issues/123"), "issues/123");
        assert_eq!(slice(TokenKind::Part, "123"), "123");
        // `ß` expands to `ss` but maps back to itself.
        assert_eq!(slice(TokenKind::Word, "strasse"), "straße");
    }

    #[test]
    fn ranges_cover_decomposed_letters_and_cjk() {
        let text = "re\u{301}sume\u{301} 日本語";
        let t = tokenize(text);
        assert_eq!(t[0].text, "resume");
        assert_eq!(&text[t[0].range.clone()], "re\u{301}sume\u{301}");
        // CJK has no spaces; UAX #29 splits it per character here, and every
        // range is still a valid slice of the original.
        assert!(t.len() >= 2);
        assert!(t.iter().all(|t| text.get(t.range.clone()).is_some()));
    }

    #[test]
    fn numbers_and_apostrophes() {
        assert_eq!(show("3.14"), ["W0:3.14", "p0:3", "p1:14"]);
        assert_eq!(show("don't"), ["w0:don't"]);
        assert_eq!(show("tag:foo"), ["W0:tag:foo", "p0:tag", "p1:foo"]);
    }
}
