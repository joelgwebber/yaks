//! Normalization with an offset map back to the original text.
//!
//! The folded form is: Unicode full case folding, then accent folding, then
//! NFC. The rules, so a reviewer can argue with them:
//!
//! - **Case folding** is the standard library's, no extra crate: a character
//!   is lower-cased, upper-cased and lower-cased again (`ß` -> `SS` -> `ss`,
//!   `ẞ` -> `ß` -> `ss`, `ς` -> `σ`, `ﬁ` -> `fi`, `İ` -> `i` + a combining
//!   dot, which accent folding then drops). That equals Unicode's full case folding except for the dotless
//!   `ı`, which folds to `i` here (true folding keeps it apart); for search
//!   that is the friendlier answer.
//! - **Accent folding** drops the combining diacritical marks (the Unicode
//!   blocks `0300..036F`, `1AB0..1AFF`, `1DC0..1DFF`, `20D0..20FF`,
//!   `FE20..FE2F`) after canonical decomposition, so `café`, `cafe` and
//!   `cafe` + U+0301 all fold to `cafe`. Marks that carry meaning (Indic
//!   vowel signs, the Japanese voiced mark, Hangul jamo) are not in those
//!   blocks and stay. Letters with no decomposition (`ø`, `đ`, `ł`) are not
//!   folded, and `й` folds to `и`: follow-ups if they bite.
//!
//! The work is done one extended grapheme cluster at a time, because canonical
//! composition and decomposition never cross a cluster boundary. That also
//! fixes the map's resolution: every normalized byte maps back to the whole
//! original cluster it came from (`ß` -> `ss` maps both `s` to the one `ß`),
//! which is what highlighting wants.

use std::ops::Range;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

/// Normalized text and the way back to the original.
#[derive(Debug, Clone)]
pub struct Normalized {
    text: String,
    orig_len: usize,
    map: Map,
}

#[derive(Debug, Clone)]
enum Map {
    /// Pure ASCII: lower-casing keeps every offset, no map needed.
    Identity,
    /// One entry per original cluster that left any text, in order.
    Clusters(Vec<Cluster>),
}

#[derive(Debug, Clone)]
struct Cluster {
    /// Byte offset in the normalized text where the cluster's output starts.
    norm: usize,
    /// The cluster's byte range in the original text.
    orig: Range<usize>,
}

impl Normalized {
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The original byte range a normalized byte range came from. A range that
    /// starts or ends inside a cluster widens to the whole cluster; an empty
    /// range maps to an empty range at the start of its cluster; offsets past
    /// the end clamp to the original's length.
    pub fn to_original(&self, range: Range<usize>) -> Range<usize> {
        let len = self.text.len();
        let (start, end) = (range.start.min(len), range.end.min(len));
        match &self.map {
            Map::Identity => start..end,
            Map::Clusters(clusters) => {
                let at = |b: usize| {
                    clusters[clusters.partition_point(|c| c.norm <= b) - 1]
                        .orig
                        .clone()
                };
                if start >= len {
                    return self.orig_len..self.orig_len;
                }
                let from = at(start).start;
                if end <= start {
                    return from..from;
                }
                from..at(end - 1).end
            }
        }
    }
}

/// Fold `input` (see the module docs) and remember where every byte came from.
pub fn normalize(input: &str) -> Normalized {
    if input.is_ascii() {
        return Normalized {
            text: input.to_ascii_lowercase(),
            orig_len: input.len(),
            map: Map::Identity,
        };
    }
    let mut text = String::with_capacity(input.len());
    let mut clusters = Vec::new();
    let mut scratch = String::new();
    for (start, g) in input.grapheme_indices(true) {
        scratch.clear();
        fold_cluster(g, &mut scratch);
        if scratch.is_empty() {
            continue; // a cluster of nothing but dropped marks
        }
        clusters.push(Cluster {
            norm: text.len(),
            orig: start..start + g.len(),
        });
        text.push_str(&scratch);
    }
    Normalized {
        text,
        orig_len: input.len(),
        map: Map::Clusters(clusters),
    }
}

fn fold_cluster(g: &str, out: &mut String) {
    // Case folding can produce precomposed characters or fresh marks (`İ`), so
    // decompose again before dropping the marks, then compose what is left.
    let folded: String = g.nfd().flat_map(fold_char).collect();
    out.extend(folded.nfd().filter(|c| !is_accent_mark(*c)).nfc());
}

fn fold_char(c: char) -> impl Iterator<Item = char> {
    c.to_lowercase()
        .flat_map(char::to_uppercase)
        .flat_map(char::to_lowercase)
}

fn is_accent_mark(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> String {
        normalize(s).text().to_string()
    }

    #[test]
    fn ascii_is_lowercased_with_identical_offsets() {
        let x = normalize("Hello World");
        assert_eq!(x.text(), "hello world");
        assert_eq!(x.to_original(6..11), 6..11);
    }

    #[test]
    fn accents_fold_precomposed_and_decomposed() {
        assert_eq!(n("café"), "cafe");
        assert_eq!(n("cafe\u{301}"), "cafe");
        assert_eq!(n("Crème Brûlée"), "creme brulee");
        assert_eq!(n("naïve façade"), "naive facade");
        assert_eq!(n("ǖ"), "u");
    }

    #[test]
    fn output_is_nfc() {
        // Hangul jamo compose to the syllable; Japanese voiced marks compose.
        assert_eq!(n("\u{1112}\u{1161}\u{11AB}"), "\u{D55C}");
        assert_eq!(n("\u{304B}\u{3099}"), "\u{304C}");
        // Both spellings of a Hangul syllable meet.
        assert_eq!(n("\u{D55C}"), n("\u{1112}\u{1161}\u{11AB}"));
    }

    #[test]
    fn meaningful_marks_are_kept() {
        // Devanagari vowel sign and Japanese voiced kana are not accents.
        assert_eq!(n("कि"), "कि");
        assert_eq!(n("が"), "が");
        assert_ne!(n("が"), n("か"));
    }

    #[test]
    fn eszett_folds_to_ss() {
        assert_eq!(n("Straße"), "strasse");
        assert_eq!(n("STRASSE"), "strasse");
        assert_eq!(n("ẞ"), "ss");
        assert_eq!(n("ﬁsh"), "fish");
    }

    #[test]
    fn sigma_forms_meet() {
        assert_eq!(n("ΟΔΟΣ"), n("οδος"));
        assert_eq!(n("οδός"), n("ΟΔΟΣ"));
    }

    #[test]
    fn turkish_dotted_capital_i() {
        // `İ` lowercases to `i` + U+0307; the dot is an accent and goes.
        assert_eq!(n("İstanbul"), "istanbul");
        assert_eq!(n("İstanbul"), n("Istanbul"));
        assert_eq!(n("ıspanak"), "ispanak");
    }

    #[test]
    fn offsets_map_back_through_multibyte_text() {
        // "é" is 2 bytes in the original and 1 in the output.
        let x = normalize("a é b");
        assert_eq!(x.text(), "a e b");
        assert_eq!(x.to_original(2..3), 2..4);
        assert_eq!(x.to_original(4..5), 5..6);
        assert_eq!(x.to_original(0..5), 0..6);
    }

    #[test]
    fn offsets_cover_the_whole_cluster_of_a_decomposed_letter() {
        let orig = "xe\u{301}y"; // e + combining acute: 3 bytes for one letter
        let x = normalize(orig);
        assert_eq!(x.text(), "xey");
        assert_eq!(x.to_original(1..2), 1..4);
        assert_eq!(&orig[x.to_original(2..3)], "y");
    }

    #[test]
    fn an_expanding_fold_maps_both_halves_to_the_one_original() {
        let orig = "aßb";
        let x = normalize(orig);
        assert_eq!(x.text(), "assb");
        assert_eq!(x.to_original(1..2), 1..3);
        assert_eq!(x.to_original(2..3), 1..3);
        assert_eq!(x.to_original(1..3), 1..3);
        assert_eq!(&orig[x.to_original(3..4)], "b");
    }

    #[test]
    fn a_lone_combining_mark_leaves_nothing_but_keeps_later_offsets() {
        let orig = "\u{301}ab";
        let x = normalize(orig);
        assert_eq!(x.text(), "ab");
        assert_eq!(&orig[x.to_original(0..1)], "a");
        assert_eq!(&orig[x.to_original(1..2)], "b");
    }

    #[test]
    fn empty_and_out_of_range_offsets_clamp() {
        let x = normalize("é");
        assert_eq!(x.text(), "e");
        assert_eq!(x.to_original(0..0), 0..0);
        assert_eq!(x.to_original(1..1), 2..2);
        assert_eq!(x.to_original(0..99), 0..2);
        assert_eq!(normalize("").to_original(0..0), 0..0);
    }

    #[test]
    fn crlf_and_emoji_survive() {
        let x = normalize("a\r\nb 👍🏽 é");
        assert_eq!(x.text(), "a\r\nb 👍🏽 e");
    }
}
