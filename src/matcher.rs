//! The shared text matcher (yaks-7d41, design: the farm dok
//! `/doks/design/one-document-model.md`, section 8): one way to ask "does this
//! document match what the person typed", for `find`, `--search`, the TUI `/`,
//! the pickers and completion to share. This is the pure core; the one query
//! tree ([`crate::query`], yaks-23c9) is what calls it.
//!
//! Four layers, each its own file and each testable alone:
//!
//! - [`normalize`]: NFC, full Unicode case folding and accent folding, with a
//!   map from normalized byte offsets back to the original text.
//! - [`tokenize`]: Unicode word boundaries, identifier-aware (`issues/123`,
//!   `yaks-ca59`, `src/foo.rs` yield their parts and the whole).
//! - [`parse`]: the query language (words ANDed, `"a phrase"`, `-word`,
//!   `field:value`, the last word a prefix while typing). It never fails:
//!   anything it does not understand is a word.
//! - [`Query::matches`]: match a query against a document's named
//!   [`Field`]s, answering whether it matches and where (byte ranges in the
//!   original text, for highlighting and `path:line`).
//!
//! What it does not do: ranking beyond [`Match::id_prefix`] (BM25 belongs to
//! the index), any I/O, or knowing what a yak is: the caller names the fields.

// Parts of the core (token kinds, offset maps) are public for the index
// (yaks-9bcd) and tests rather than for today's callers.
#![allow(dead_code, unused_imports)]

mod normalize;
mod query;
mod search;
mod tokens;

pub use normalize::{Normalized, normalize};
pub use query::{Query, Seq, parse};
pub use search::{Field, Hit, Match, rough_fold, starts_a_word};
pub use tokens::{Token, TokenKind, tokenize};
