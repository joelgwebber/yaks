//! The tantivy tokenizer over [`crate::matcher`]'s identifier-aware tokens.
//!
//! The matcher folds the text (NFC, case, accents) and finds the words, the
//! parts of identifier chains (`issues`, `123`) and the wholes (`issues/123`);
//! this adapter hands exactly those to tantivy, so what the index holds is
//! what [`crate::matcher::Query::matches`] compares: no case or accent filter
//! sits on top, the tokens arrive folded. A whole shares the position of its
//! first part and spans its parts' positions, as the matcher numbers them, so a
//! phrase of words and parts is a run of consecutive positions.

use crate::matcher::{TokenKind, tokenize};
use tantivy::tokenizer::{Token, TokenStream, Tokenizer};

/// The name the analyzer is registered under in the index.
pub const NAME: &str = "yaks";

#[derive(Clone, Default)]
pub struct IdentTokenizer {
    tokens: Vec<Token>,
}

pub struct IdentStream<'a> {
    tokens: &'a mut [Token],
    next: usize,
}

impl Tokenizer for IdentTokenizer {
    type TokenStream<'a> = IdentStream<'a>;

    fn token_stream<'a>(&'a mut self, text: &'a str) -> IdentStream<'a> {
        self.tokens.clear();
        let all = tokenize(text);
        for (i, t) in all.iter().enumerate() {
            // A whole is followed by its parts: its length is how many.
            let position_length = match t.kind {
                TokenKind::Whole => all[i + 1..]
                    .iter()
                    .take_while(|p| p.kind == TokenKind::Part)
                    .count()
                    .max(1),
                _ => 1,
            };
            self.tokens.push(Token {
                offset_from: t.range.start,
                offset_to: t.range.end,
                position: t.pos,
                text: t.text.clone(),
                position_length,
            });
        }
        IdentStream {
            tokens: &mut self.tokens,
            next: 0,
        }
    }
}

impl TokenStream for IdentStream<'_> {
    fn advance(&mut self) -> bool {
        if self.next < self.tokens.len() {
            self.next += 1;
            true
        } else {
            false
        }
    }

    fn token(&self) -> &Token {
        &self.tokens[self.next - 1]
    }

    fn token_mut(&mut self) -> &mut Token {
        &mut self.tokens[self.next - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<(String, usize, usize)> {
        let mut t = IdentTokenizer::default();
        let mut st = t.token_stream(s);
        let mut v = vec![];
        while st.advance() {
            let t = st.token();
            v.push((t.text.clone(), t.position, t.position_length));
        }
        v
    }

    #[test]
    fn identifiers_are_parts_and_a_whole() {
        let t = |a: &[(&str, usize, usize)]| {
            a.iter()
                .map(|(s, p, l)| (s.to_string(), *p, *l))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            toks("see issues/123."),
            t(&[
                ("see", 0, 1),
                ("issues/123", 1, 2),
                ("issues", 1, 1),
                ("123", 2, 1)
            ])
        );
        assert_eq!(
            toks("(Yaks-CA59)"),
            t(&[("yaks-ca59", 0, 2), ("yaks", 0, 1), ("ca59", 1, 1)])
        );
        assert_eq!(toks("a - b"), t(&[("a", 0, 1), ("b", 1, 1)]));
    }

    #[test]
    fn tokens_are_folded_and_offsets_index_the_original() {
        let text = "Café Straße";
        let mut t = IdentTokenizer::default();
        let mut st = t.token_stream(text);
        let mut seen = vec![];
        while st.advance() {
            let t = st.token();
            seen.push((t.text.clone(), text[t.offset_from..t.offset_to].to_string()));
        }
        assert_eq!(
            seen,
            [
                ("cafe".to_string(), "Café".to_string()),
                ("strasse".to_string(), "Straße".to_string())
            ]
        );
    }
}
