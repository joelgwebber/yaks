//! Markdown lint over the prose a writer stores (yaks-87b1, design: section 1
//! of `/doks/design/writing-links.md`): a list of [`Finding`]s, each with a
//! kind, a place, a message and, where one answer exists, the exact
//! replacement.
//!
//! The text is parsed with the options every yaks render uses ([`options`]),
//! so "flagged" means "renders so in yaks". Code spans, code blocks, link text
//! and destinations, headings and HTML are never read for references; a note's
//! heading and metadata line are not part of the text handed over (a whole body
//! is split into its description and notes first, [`lint_body`]).
//!
//! Kinds that need a fact about the farm or the code repository (does this id
//! name a yak, is this hex word a commit, is this path tracked) ask a
//! [`Facts`]; the concrete one is [`crate::lintfacts::FarmFacts`], tests use a
//! fake. A finding is made only when its fact is confirmed, so a plain word
//! that happens to look like an id, a hash or a path stays quiet.
//!
//! **Run-on lines** (yaks-ef3b) are adjacent source lines that CommonMark
//! joins into one paragraph, so what the author wrote as separate lines renders
//! as a single run of prose ([`has_run_on`] is the cheap yes/no).

use std::collections::HashSet;
use std::ops::Range;
use std::sync::Arc;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::store;

/// The `pulldown-cmark` options every yaks markdown render uses (GFM tables,
/// footnotes, strikethrough, task lists, alerts). The single source of truth
/// for the TUI renderer and the lint, so the two agree on what joins.
pub fn options() -> Options {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_GFM);
    opts
}

/// What a finding is about; the names are `list --lint <kind>`'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// `(1) ... (2) ...` in one paragraph: make it a list.
    Enumeration,
    /// Adjacent lines that render joined.
    RunOn,
    /// The bare id of a yak of this farm, or of a neighbour farm's herd.
    YakId,
    /// A bare hash of a commit of the code repository.
    Commit,
    /// A bare path tracked in the code repository.
    RepoPath,
    /// A bare path of a farm document, or one cut off with `...`.
    FarmPath,
    /// A `--flag`, `~/...` or `/Users/...` outside code.
    CodeText,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::Enumeration,
        Kind::RunOn,
        Kind::YakId,
        Kind::Commit,
        Kind::RepoPath,
        Kind::FarmPath,
        Kind::CodeText,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Enumeration => "enumeration",
            Kind::RunOn => "run-on",
            Kind::YakId => "yak-id",
            Kind::Commit => "commit",
            Kind::RepoPath => "repo-path",
            Kind::FarmPath => "farm-path",
            Kind::CodeText => "code-text",
        }
    }

    pub fn parse(s: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.name() == s)
    }

    /// Every kind's name, for a message that lists them.
    pub fn names() -> String {
        Kind::ALL.map(Kind::name).join(", ")
    }
}

/// One thing to fix in a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: Kind,
    /// 1-based line and column (in characters) of the text's first byte
    /// involved.
    pub line: usize,
    pub col: usize,
    pub message: String,
    /// What to write instead of [`Finding::span`], when there is exactly one
    /// answer. Never set for an enumeration or a run-on: those need a person.
    pub fix: Option<String>,
    /// The bytes of the text the finding is about (and `fix` replaces).
    pub span: Range<usize>,
}

/// What a path of the code repository is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepoPath {
    File,
    Dir,
}

/// A farm path that exists, and how to link to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarmHit {
    /// The farm-relative path it resolved to (a cut-off one, completed).
    pub path: String,
    /// The link's text.
    pub label: String,
    /// The link's destination.
    pub dest: String,
}

/// The facts a finding is confirmed by.
pub trait Facts {
    /// Is `id` a yak of this farm (any herd)?
    fn yak_exists(&self, id: &str) -> bool;
    /// Is `id` shaped like a yak of a neighbour farm's herd (`neighbors:` in
    /// `config.yaml`, yaks-1588)? Never says whether that yak exists: the
    /// neighbour's farm is not here.
    fn neighbor_yak(&self, _id: &str) -> bool {
        false
    }
    /// Which of these lowercase hex words (7 to 40 digits) name a commit of
    /// the code repository, asked in one batch. Empty without a checkout.
    fn commits(&self, words: &[String]) -> HashSet<String>;
    /// `path` (no leading `/`, no trailing `/`) in the code repository.
    fn repo_path(&self, path: &str) -> Option<RepoPath>;
    /// A farm-relative `path` (a trailing `/` names a directory): where it
    /// resolves. With `cut`, `path`'s last segment is a prefix, and it must
    /// complete in exactly one way.
    fn farm_path(&self, path: &str, cut: bool) -> Option<FarmHit>;
}

/// No facts: nothing needs confirming that this cannot refuse. Only the
/// pattern kinds (enumeration, run-on, code text) can be found.
pub struct NoFacts;

impl Facts for NoFacts {
    fn yak_exists(&self, _: &str) -> bool {
        false
    }
    fn commits(&self, _: &[String]) -> HashSet<String> {
        HashSet::new()
    }
    fn repo_path(&self, _: &str) -> Option<RepoPath> {
        None
    }
    fn farm_path(&self, _: &str, _: bool) -> Option<FarmHit> {
        None
    }
}

/// The inline text of one block (a paragraph, a list item, a table cell, a
/// heading): where its prose sits, and whether it holds a soft break.
#[derive(Default)]
struct Block {
    first: Option<usize>,
    soft: Option<usize>,
    /// Contiguous source ranges of plain text outside links, in order.
    segs: Vec<Range<usize>>,
}

impl Block {
    fn touch(&mut self, at: usize) {
        self.first.get_or_insert(at);
    }
    fn add(&mut self, r: Range<usize>) {
        match self.segs.last_mut() {
            Some(last) if last.end == r.start => last.end = r.end,
            _ => self.segs.push(r),
        }
    }
}

/// What a word of prose looks like, before the facts confirm it.
enum Shape {
    CodeText,
    Id,
    Hex,
    Farm { cut: bool },
    Repo,
}

/// A word of plain prose, trimmed of the punctuation around it.
struct Word<'a> {
    /// The trimmed word in the text.
    span: Range<usize>,
    s: &'a str,
}

/// Every finding of `text`, in text order: the whole list of [`Kind`]s.
pub fn lint(text: &str, facts: &dyn Facts) -> Vec<Finding> {
    lint_only(text, facts, None)
}

/// [`lint`], looking only for `only` when given (a kind that needs no fact is
/// then never asked for one).
pub fn lint_only(text: &str, facts: &dyn Facts, only: Option<Kind>) -> Vec<Finding> {
    let want = |k: Kind| only.is_none_or(|o| o == k);
    let mut blocks: Vec<Block> = Vec::new();
    let mut stack: Vec<Block> = Vec::new();
    let mut skip = 0usize;
    for (e, r) in Parser::new_ext(text, options()).into_offset_iter() {
        match e {
            Event::Start(
                Tag::Paragraph | Tag::Item | Tag::TableCell | Tag::FootnoteDefinition(_),
            ) => {
                stack.push(Block::default());
            }
            Event::Start(Tag::Heading { .. }) => {
                skip += 1;
                stack.push(Block::default());
            }
            Event::Start(Tag::Link { .. } | Tag::Image { .. }) => {
                skip += 1;
                stack.last_mut().map(|b| b.touch(r.start));
            }
            Event::Start(Tag::CodeBlock(_)) => skip += 1,
            Event::End(
                TagEnd::Paragraph | TagEnd::Item | TagEnd::TableCell | TagEnd::FootnoteDefinition,
            ) => {
                blocks.extend(stack.pop());
            }
            Event::End(TagEnd::Heading(_)) => {
                skip -= 1;
                blocks.extend(stack.pop());
            }
            Event::End(TagEnd::Link | TagEnd::Image | TagEnd::CodeBlock) => skip -= 1,
            Event::Text(_) => {
                if stack.is_empty() {
                    stack.push(Block::default());
                }
                if let Some(b) = stack.last_mut() {
                    if skip == 0 {
                        b.touch(r.start);
                        b.add(r);
                    }
                }
            }
            Event::Code(_) => {
                stack.last_mut().map(|b| b.touch(r.start));
            }
            Event::SoftBreak => {
                stack.last_mut().map(|b| b.soft.get_or_insert(r.start));
            }
            _ => {}
        }
    }
    blocks.extend(stack);

    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .collect();
    let place = |off: usize| {
        let line = starts.partition_point(|&s| s <= off);
        let from = starts[line - 1];
        (line, text[from..off].chars().count() + 1)
    };
    let mut out = Vec::new();
    let mut push = |kind: Kind, span: Range<usize>, message: String, fix: Option<String>| {
        let (line, col) = place(span.start);
        out.push(Finding {
            kind,
            line,
            col,
            message,
            fix,
            span,
        });
    };

    let mut words: Vec<(Word, Shape)> = Vec::new();
    for b in &blocks {
        if want(Kind::RunOn) {
            if let Some(at) = b.soft {
                let at = b.first.unwrap_or(at);
                push(
                    Kind::RunOn,
                    at..at,
                    "adjacent lines render as one paragraph: put a blank line between blocks, or make a list"
                        .into(),
                    None,
                );
            }
        }
        if want(Kind::Enumeration) {
            if let Some(span) = enumeration(text, &b.segs) {
                push(
                    Kind::Enumeration,
                    span,
                    "inline enumeration `(1) ... (2) ...`: make it a list".into(),
                    None,
                );
            }
        }
        for seg in &b.segs {
            for w in split_words(text, seg.clone()) {
                if let Some(shape) = shape_of(w.s).filter(|s| want(shape_kind(s))) {
                    words.push((w, shape));
                }
            }
        }
    }

    let hex: Vec<String> = {
        let mut seen = HashSet::new();
        words
            .iter()
            .filter(|(_, s)| matches!(s, Shape::Hex))
            .map(|(w, _)| w.s.to_string())
            .filter(|h| seen.insert(h.clone()))
            .collect()
    };
    let commits = if hex.is_empty() {
        HashSet::new()
    } else {
        facts.commits(&hex)
    };

    for (w, shape) in words {
        let s = w.s;
        match shape {
            Shape::CodeText => push(
                Kind::CodeText,
                w.span,
                format!("`{s}` is code or a path of this machine: put it in backticks"),
                Some(format!("`{s}`")),
            ),
            Shape::Id => {
                if facts.yak_exists(s) {
                    push(
                        Kind::YakId,
                        w.span,
                        format!("`{s}` is a yak of this farm: link it"),
                        Some(format!("[{s}]({s})")),
                    );
                } else if facts.neighbor_yak(s) {
                    push(
                        Kind::YakId,
                        w.span,
                        format!("`{s}` is a yak of a neighbour farm: link it"),
                        Some(format!("[{s}]({s})")),
                    );
                }
            }
            Shape::Hex => {
                if commits.contains(s) {
                    let short = &s[..7];
                    push(
                        Kind::Commit,
                        w.span,
                        format!("`{short}` is a commit of the code repository: link it"),
                        Some(format!("[{short}](commit:{s})")),
                    );
                }
            }
            Shape::Farm { cut } => {
                let (body, frag) = match s.split_once('#') {
                    Some((b, f)) => (b, format!("#{f}")),
                    None => (s, String::new()),
                };
                let path = body.trim_start_matches('/');
                let path = path
                    .strip_suffix("...")
                    .or_else(|| path.strip_suffix('…'))
                    .unwrap_or(path);
                if let Some(hit) = facts.farm_path(path, cut) {
                    let message = if cut {
                        format!("`{s}` is cut off: it is `{}`", hit.path)
                    } else {
                        format!("`{s}` is a document of this farm: link it")
                    };
                    push(
                        Kind::FarmPath,
                        w.span,
                        message,
                        Some(format!("[{}]({}{frag})", hit.label, hit.dest)),
                    );
                }
            }
            Shape::Repo => {
                let (path, _) = split_line_suffix(s);
                let bare = path.trim_end_matches('/');
                let Some(found) = facts.repo_path(bare) else {
                    continue;
                };
                let (what, dest) = match found {
                    RepoPath::File => ("file", format!("code:{s}")),
                    RepoPath::Dir => ("directory", format!("code:{bare}/")),
                };
                push(
                    Kind::RepoPath,
                    w.span,
                    format!("`{s}` is a {what} of the code repository: link it"),
                    Some(format!("[{s}]({dest})")),
                );
            }
        }
    }
    out.sort_by_key(|f| (f.span.start, f.span.end));
    out
}

/// The kind a [`Shape`] becomes when its fact is confirmed.
fn shape_kind(s: &Shape) -> Kind {
    match s {
        Shape::CodeText => Kind::CodeText,
        Shape::Id => Kind::YakId,
        Shape::Hex => Kind::Commit,
        Shape::Farm { .. } => Kind::FarmPath,
        Shape::Repo => Kind::RepoPath,
    }
}

/// The span of `(1)` when `(2)` follows it in the same block's prose.
fn enumeration(text: &str, segs: &[Range<usize>]) -> Option<Range<usize>> {
    let mut first: Option<Range<usize>> = None;
    for seg in segs {
        let s = &text[seg.clone()];
        if first.is_none() {
            for (i, _) in s.match_indices("(1)") {
                let before = s[..i].chars().next_back();
                if before.is_none_or(|c| c.is_whitespace() || c == ':' || c == ';') {
                    first = Some(seg.start + i..seg.start + i + 3);
                    // A `(2)` later in this same segment.
                    if s[i + 3..].contains("(2)") {
                        return first;
                    }
                    break;
                }
            }
        } else if s.contains("(2)") {
            return first;
        }
    }
    None
}

/// The words of `seg`, each trimmed of the punctuation around it.
fn split_words(text: &str, seg: Range<usize>) -> Vec<Word<'_>> {
    let s = &text[seg.clone()];
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let ends = s
        .char_indices()
        .map(|(i, c)| (i, c.is_whitespace()))
        .chain(std::iter::once((s.len(), true)));
    for (i, ws) in ends {
        match (start, ws) {
            (None, false) => start = Some(i),
            (Some(b), true) => {
                if let Some(w) = trimmed(text, seg.start + b..seg.start + i) {
                    out.push(w);
                }
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// `r` without the brackets and quotes before it and the punctuation after
/// it. A trailing `...` stays: it marks a cut-off path.
fn trimmed(text: &str, r: Range<usize>) -> Option<Word<'_>> {
    let w = &text[r.clone()];
    let lead = w.len()
        - w.trim_start_matches(['(', '[', '{', '<', '"', '\'', '\u{201c}', '\u{2018}'])
            .len();
    let mut t = &w[lead..];
    loop {
        let before = t.len();
        t = t.trim_end_matches([
            ',', ';', ':', '!', '?', ')', ']', '}', '>', '"', '\'', '\u{201d}', '\u{2019}',
        ]);
        if !(t.ends_with("...") || t.ends_with('\u{2026}')) {
            t = t.trim_end_matches('.');
        }
        if t.len() == before {
            break;
        }
    }
    (!t.is_empty()).then(|| Word {
        span: r.start + lead..r.start + lead + t.len(),
        s: t,
    })
}

/// `src/a.rs:12` -> (`src/a.rs`, `:12`), `:12-40` too; the rest unchanged.
fn split_line_suffix(s: &str) -> (&str, &str) {
    if let Some((p, n)) = s.rsplit_once(':') {
        let digits = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
        let ok = match n.split_once('-') {
            Some((a, b)) => digits(a) && digits(b),
            None => digits(n),
        };
        if ok && !p.is_empty() {
            return (p, &s[p.len()..]);
        }
    }
    (s, "")
}

/// What `w` looks like, or `None` for a word no kind looks for.
fn shape_of(w: &str) -> Option<Shape> {
    if w.len() < 2 || w.contains("://") || w.contains('@') || w.contains('`') {
        return None;
    }
    let b = w.as_bytes();
    // `--flag`, `--flag=value`.
    if let Some(rest) = w.strip_prefix("--") {
        let name = rest.split('=').next().unwrap_or("");
        let ok = name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_');
        return ok.then_some(Shape::CodeText);
    }
    if ["~/", "/Users/", "/home/"]
        .iter()
        .any(|p| w.starts_with(p) && w.len() > p.len())
    {
        return Some(Shape::CodeText);
    }
    // A yak id: `<herd>-<hex>`.
    let idish = b[0].is_ascii_lowercase()
        && w.contains('-')
        && w.len() >= 6
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
        && b[b.len() - 1].is_ascii_alphanumeric();
    // A commit: 7 to 40 lowercase hex digits, a digit and a letter among them.
    let hex = (7..=40).contains(&w.len())
        && b.iter().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
        && b.iter().any(u8::is_ascii_digit)
        && b.iter().any(u8::is_ascii_lowercase);
    if hex {
        return Some(Shape::Hex);
    }
    if idish && !w.contains('/') {
        return Some(Shape::Id);
    }
    // Paths: the farm's, else the code repository's.
    if w.bytes()
        .any(|c| !(c.is_ascii_alphanumeric() || b"/._-+#:~".contains(&c) || c >= 0x80))
    {
        return None;
    }
    let body = w.trim_start_matches('/');
    let cut = w.ends_with("...") || w.ends_with('\u{2026}');
    let mut segs = body.split('/');
    let (first, second) = (segs.next().unwrap_or(""), segs.next());
    let farm_root = matches!(first, "doks" | "sources" | "sessions");
    let herd_yaks = second == Some("yaks")
        && !first.is_empty()
        && first
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    if (farm_root || herd_yaks) && second.is_some_and(|s| !s.is_empty() || w.ends_with('/')) {
        return Some(Shape::Farm { cut });
    }
    if w.starts_with('/')
        || w.starts_with('~')
        || w.starts_with("./")
        || w.starts_with("../")
        || cut
        || w.contains('#')
    {
        return None;
    }
    let (path, _) = split_line_suffix(w);
    let has_ext = path
        .rsplit('/')
        .next()
        .is_some_and(|f| f.rfind('.').is_some_and(|i| i > 0 && i + 1 < f.len()));
    (path.contains('/') || has_ext).then_some(Shape::Repo)
}

/// True if one markdown document has a soft line break: two source lines that
/// render joined. `pulldown-cmark` emits `SoftBreak` only for a newline inside
/// inline content (a paragraph, a tight list item, a multi-line heading), never
/// in code blocks, tables or HTML, and a hard break (two trailing spaces or a
/// trailing backslash) is a `HardBreak`, so any `SoftBreak` is a run-on.
fn doc_has_run_on(text: &str) -> bool {
    Parser::new_ext(text, options()).any(|e| matches!(e, Event::SoftBreak))
}

/// True if a yak body's description or any of its notes has run-on lines.
/// Each block is checked on its own (split by the note delimiters), so the
/// `---` / `▸ <timestamp>` note headers never count.
pub fn has_run_on(body: &str) -> bool {
    doc_has_run_on(&store::description(body))
        || store::parse_notes(body)
            .iter()
            .any(|n| doc_has_run_on(&n.text))
}

/// A `list --lint` predicate: the body has a finding (of `kind`, else of any
/// kind), confirmed by `facts`. It rides inside the query tree
/// ([`crate::query::Rel::Lint`]), so every command that takes the shared
/// filter flags honours it; equal when it asks the same kind of the same facts.
#[derive(Clone)]
pub struct LintFilter {
    kind: Option<Kind>,
    facts: Arc<dyn Facts + Send + Sync>,
}

impl LintFilter {
    pub fn new(kind: Option<Kind>, facts: Arc<dyn Facts + Send + Sync>) -> LintFilter {
        LintFilter { kind, facts }
    }

    /// True if the description or any note of `body` has a finding.
    pub fn matches(&self, body: &str) -> bool {
        !lint_body(body, self.facts.as_ref(), self.kind).is_empty()
    }
}

impl PartialEq for LintFilter {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && Arc::ptr_eq(&self.facts, &other.facts)
    }
}

impl Eq for LintFilter {}

impl std::fmt::Debug for LintFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LintFilter({:?})", self.kind.map(Kind::name))
    }
}

/// `text` with the fix of each of `findings` written over its span, and how
/// many were. Findings without a fix (an enumeration, a run-on) are left for a
/// person. The findings must be of `text` and not overlap, which [`lint`]
/// guarantees (one finding per word).
pub fn apply_fixes(text: &str, findings: &[Finding]) -> (String, usize) {
    let mut fixes: Vec<(&Range<usize>, &str)> = findings
        .iter()
        .filter_map(|f| Some((&f.span, f.fix.as_deref()?)))
        .collect();
    fixes.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    let mut out = text.to_string();
    for (span, fix) in &fixes {
        out.replace_range((*span).clone(), fix);
    }
    (out, fixes.len())
}

/// The findings of a yak body: its description, then each note, each linted
/// on its own (lines count from the block's first line), so a note's heading
/// and metadata line are never read as prose.
pub fn lint_body(body: &str, facts: &dyn Facts, only: Option<Kind>) -> Vec<Finding> {
    let mut out = lint_only(&store::description(body), facts, only);
    for n in store::parse_notes(body) {
        out.extend(lint_only(&n.text, facts, only));
    }
    out
}

/// True if a yak body's description holds a `#### <RFC 3339 timestamp>`
/// heading outside a code fence: in the new note shape that line starts a note,
/// so the description cannot keep it (the one new ambiguity of the format, see
/// `/doks/design/note-format.md`). `convert_notes` leaves such a body in the
/// old shape; the fix is to rewrite the heading (or fence it).
#[allow(dead_code)] // for `doctor`, which check.rs owns (follow-up)
pub fn note_heading_in_description(body: &str) -> bool {
    let lines: Vec<&str> = body.lines().collect();
    let (shape, starts) = store::scan_notes(&lines);
    let end = match shape {
        // New shape: the first heading is the first note, so the description
        // before it holds none by construction.
        Some(store::NoteShape::New) => return false,
        _ => starts.first().copied().unwrap_or(lines.len()),
    };
    let fenced = store::fenced_lines(&lines);
    (0..end).any(|i| !fenced[i] && store::heading_ts(lines[i]).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body with `desc` as its description and each of `notes` appended the
    /// way `yaks update --note` writes them.
    fn body(desc: &str, notes: &[&str]) -> String {
        let mut b = desc.to_string();
        for n in notes {
            b = store::append_note(&b, "2026-10-26T00:00:00Z", Some("t"), n);
        }
        b
    }

    /// Facts from lists: the yaks, the commits, the tracked paths and the
    /// farm paths (`path -> label`) this fake world has.
    #[derive(Default)]
    struct Fake {
        ids: &'static [&'static str],
        commits: &'static [&'static str],
        files: &'static [&'static str],
        dirs: &'static [&'static str],
        farm: &'static [&'static str],
        /// Herds of a neighbour farm.
        neighbor_herds: &'static [&'static str],
    }

    impl Facts for Fake {
        fn yak_exists(&self, id: &str) -> bool {
            self.ids.contains(&id)
        }
        fn neighbor_yak(&self, id: &str) -> bool {
            id.split_once('-')
                .is_some_and(|(h, _)| self.neighbor_herds.contains(&h))
        }
        fn commits(&self, words: &[String]) -> HashSet<String> {
            words
                .iter()
                .filter(|w| self.commits.contains(&w.as_str()))
                .cloned()
                .collect()
        }
        fn repo_path(&self, p: &str) -> Option<RepoPath> {
            if self.files.contains(&p) {
                Some(RepoPath::File)
            } else {
                self.dirs.contains(&p).then_some(RepoPath::Dir)
            }
        }
        fn farm_path(&self, p: &str, cut: bool) -> Option<FarmHit> {
            let mut hits = self
                .farm
                .iter()
                .filter(|f| if cut { f.starts_with(p) } else { **f == p });
            let f = hits.next()?;
            if hits.next().is_some() {
                return None;
            }
            Some(FarmHit {
                path: f.to_string(),
                label: format!("Title of {f}"),
                dest: format!("/{f}"),
            })
        }
    }

    fn world() -> Fake {
        Fake {
            ids: &["yaks-87b1", "fullstory-b154"],
            commits: &["abc1234", "0123456789abcdef0123456789abcdef01234567"],
            files: &["src/main.rs", "Cargo.toml", "src/tui/app.rs"],
            dirs: &["src", "src/tui"],
            farm: &["doks/design/writing-links.md", "doks/design/other.md"],
            neighbor_herds: &["potemkin"],
        }
    }

    /// `(kind, fix)` of each finding of `text` in the fake world.
    fn found(text: &str) -> Vec<(Kind, Option<String>)> {
        lint(text, &world())
            .into_iter()
            .map(|f| (f.kind, f.fix))
            .collect()
    }

    fn fixes(text: &str) -> Vec<String> {
        found(text).into_iter().filter_map(|(_, f)| f).collect()
    }

    #[test]
    fn an_inline_enumeration_is_found_without_a_fix() {
        let f = lint("Options: (1) one; (2) two.", &world());
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!((f[0].kind, f[0].line, f[0].col), (Kind::Enumeration, 1, 10));
        assert_eq!(f[0].fix, None);
        // Across the soft break of one paragraph, and past a code span.
        assert!(
            found("(1) a `x`\n(2) b")
                .iter()
                .any(|(k, _)| *k == Kind::Enumeration)
        );
        // Near-misses: a list, one marker, a call, another block, code.
        assert!(found("1. a\n2. b").is_empty());
        assert!(found("only (1) here").is_empty());
        assert!(found("f(1) and g(2)").is_empty());
        assert!(found("(1) one\n\n(2) two").is_empty());
        assert!(found("`(1) a (2) b`").is_empty());
    }

    #[test]
    fn run_on_lines_are_found_once_per_paragraph_at_its_first_line() {
        let f = lint("fine\n\nfirst line\nsecond\nthird", &world());
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!((f[0].kind, f[0].line, f[0].col), (Kind::RunOn, 3, 1));
        assert_eq!(f[0].fix, None);
        assert!(lint("a  \nb", &world()).is_empty());
        assert!(lint("```\na\nb\n```", &world()).is_empty());
    }

    #[test]
    fn run_on_findings_agree_with_has_run_on() {
        for t in [
            "a\nb",
            "- a\nb",
            "> a\n> b",
            "a\n\nb",
            "a  \nb",
            "| a |\n|---|\n| 1 |",
            "",
        ] {
            let any = lint(t, &NoFacts).iter().any(|f| f.kind == Kind::RunOn);
            assert_eq!(any, doc_has_run_on(t), "{t:?}");
        }
    }

    #[test]
    fn a_bare_id_of_a_neighbour_herd_is_linked() {
        let f = lint("see potemkin-30c8.", &world());
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].kind, Kind::YakId);
        assert_eq!(f[0].fix.as_deref(), Some("[potemkin-30c8](potemkin-30c8)"));
        assert!(f[0].message.contains("neighbour farm"), "{}", f[0].message);
        // Already a link, in code, or another herd: quiet.
        assert!(found("see [potemkin-30c8](potemkin-30c8) and `potemkin-30c8`").is_empty());
        assert!(found("see other-30c8").is_empty());
    }

    #[test]
    fn a_bare_yak_id_that_exists_is_linked() {
        assert_eq!(
            fixes("see yaks-87b1, then fullstory-b154."),
            ["[yaks-87b1](yaks-87b1)", "[fullstory-b154](fullstory-b154)"]
        );
        let f = lint("x\n\nsee yaks-87b1.", &world());
        assert_eq!((f[0].line, f[0].col), (3, 5));
        // Near-misses: no such yak, inside a link (text and destination),
        // code, a fence, a heading, a path that holds an id.
        assert!(found("yaks-0000 and yak-1").is_empty());
        assert!(found("[yaks-87b1](yaks-87b1)").is_empty());
        assert!(found("[see yaks-87b1](/x.md)").is_empty());
        assert!(found("`yaks-87b1`").is_empty());
        assert!(found("```\nyaks-87b1\n```").is_empty());
        assert!(found("## yaks-87b1").is_empty());
        assert!(found("/yaks/yaks/87/yaks-87b1.md").is_empty());
    }

    #[test]
    fn a_bare_commit_that_resolves_is_linked() {
        assert_eq!(fixes("fixed in abc1234."), ["[abc1234](commit:abc1234)"]);
        assert_eq!(
            fixes("at 0123456789abcdef0123456789abcdef01234567 it landed"),
            ["[0123456](commit:0123456789abcdef0123456789abcdef01234567)"]
        );
        // Hex words that are no commit, or not a hash word at all.
        assert!(found("deadbeef and cafe1234 and 1234567").is_empty());
        assert!(found("abc123").is_empty());
        assert!(found("`abc1234` and [abc1234](commit:abc1234)").is_empty());
        assert!(found("```\nabc1234\n```").is_empty());
        assert!(found("src/abc1234.rs and v1.abc1234 and @abc1234").is_empty());
        // No checkout: no finding.
        assert!(lint("abc1234", &NoFacts).is_empty());
    }

    #[test]
    fn a_bare_repo_path_that_is_tracked_is_linked() {
        assert_eq!(
            fixes("edit src/main.rs now"),
            ["[src/main.rs](code:src/main.rs)"]
        );
        assert_eq!(
            fixes("see src/main.rs:12-40."),
            ["[src/main.rs:12-40](code:src/main.rs:12-40)"]
        );
        assert_eq!(fixes("in Cargo.toml"), ["[Cargo.toml](code:Cargo.toml)"]);
        assert_eq!(fixes("under src/tui/ only"), ["[src/tui/](code:src/tui/)"]);
        assert_eq!(fixes("under src/tui, then"), ["[src/tui](code:src/tui/)"]);
        // Not tracked, in backticks, in a link, in a URL, a bare word.
        assert!(found("edit src/nope.rs").is_empty());
        assert!(found("edit `src/main.rs`").is_empty());
        assert!(found("[src/main.rs](code:src/main.rs)").is_empty());
        assert!(found("https://example.com/src/main.rs").is_empty());
        assert!(found("the src and tui words, and/or read/write").is_empty());
    }

    #[test]
    fn a_bare_farm_path_that_exists_is_linked_and_a_cut_one_completes() {
        assert_eq!(
            fixes("per /doks/design/writing-links.md and doks/design/other.md"),
            [
                "[Title of doks/design/writing-links.md](/doks/design/writing-links.md)",
                "[Title of doks/design/other.md](/doks/design/other.md)"
            ]
        );
        assert_eq!(
            fixes("in doks/design/writing-li... it says"),
            ["[Title of doks/design/writing-links.md](/doks/design/writing-links.md)"]
        );
        assert_eq!(
            fixes("see doks/design/writing-links.md#1-lint-on-write."),
            [
                "[Title of doks/design/writing-links.md](/doks/design/writing-links.md#1-lint-on-write)"
            ]
        );
        // A prefix that is not unique, a missing file, backticks.
        assert!(found("doks/design/... and doks/design/o...x").is_empty());
        assert!(found("doks/design/missing.md").is_empty());
        assert!(found("`doks/design/other.md`").is_empty());
    }

    #[test]
    fn flags_and_machine_paths_outside_code_get_backticks() {
        assert_eq!(
            fixes("use --fix-links or --note=x from ~/src and /Users/joel/x or /home/j/y"),
            [
                "`--fix-links`",
                "`--note=x`",
                "`~/src`",
                "`/Users/joel/x`",
                "`/home/j/y`"
            ]
        );
        // Dashes in prose, code, a fence, a link.
        assert!(found("a -- b and --- c and -x").is_empty());
        assert!(found("`--flag` and [--flag](/x.md)").is_empty());
        assert!(found("```sh\nyaks --flag ~/x\n```").is_empty());
    }

    #[test]
    fn each_word_has_one_finding_and_fixes_apply_together() {
        let text = "Landed abc1234 for yaks-87b1 (src/main.rs) with --fix-links.";
        let f = lint(text, &world());
        assert_eq!(f.len(), 4, "{f:?}");
        let (out, n) = apply_fixes(text, &f);
        assert_eq!(n, 4);
        assert_eq!(
            out,
            "Landed [abc1234](commit:abc1234) for [yaks-87b1](yaks-87b1) \
             ([src/main.rs](code:src/main.rs)) with `--fix-links`."
        );
        // The fixed text is clean: the fixes are idempotent.
        assert!(
            lint(&out, &world()).is_empty(),
            "{:?}",
            lint(&out, &world())
        );
    }

    #[test]
    fn no_fix_is_applied_for_an_enumeration_or_a_run_on() {
        let text = "(1) a (2) b\nc";
        let f = lint(text, &world());
        assert_eq!(f.len(), 2);
        assert_eq!(apply_fixes(text, &f), (text.to_string(), 0));
    }

    #[test]
    fn the_canned_requests_are_clean_prose() {
        for k in [store::RequestKind::Tidy, store::RequestKind::Summarize] {
            let text = store::request_text(Some(&k.instruction("yaks-87b1")));
            let f = lint(&text, &world());
            assert!(f.is_empty(), "{k:?}: {f:?}");
        }
    }

    #[test]
    fn a_body_is_linted_per_block_and_skips_note_metadata() {
        let mut b = "Desc see yaks-87b1.".to_string();
        b = store::append_note_meta_in(
            store::NoteShape::New,
            &b,
            "2026-10-26T00:00:00Z",
            Some("worker-1"),
            &[("kind", "move"), ("thread", "yaks-87b1")],
            "done in abc1234\nand more",
        );
        let kinds: Vec<Kind> = lint_body(&b, &world(), None)
            .iter()
            .map(|f| f.kind)
            .collect();
        assert_eq!(
            kinds,
            [Kind::YakId, Kind::RunOn, Kind::Commit].map(|k| k),
            "{kinds:?}"
        );
        assert_eq!(lint_body(&b, &world(), Some(Kind::Commit)).len(), 1,);
    }

    #[test]
    fn flags_lines_that_join() {
        // A two-line paragraph.
        assert!(has_run_on(&body("first line\nsecond line", &[])));
        // A run-on paragraph in a note, the description clean.
        assert!(has_run_on(&body(
            "Clean description.",
            &["fine note", "one\ntwo"]
        )));
        // `a\nb` inside a list item (lazy continuation and indented).
        assert!(has_run_on(&body("- a\nb", &[])));
        assert!(has_run_on(&body("- a\n  b\n- c", &[])));
        // In a block quote.
        assert!(has_run_on(&body("> a\n> b", &[])));
    }

    #[test]
    fn leaves_well_formed_markdown_alone() {
        let clean = [
            // Blank-line paragraphs.
            "one\n\ntwo\n\nthree",
            // Lists, bullets and ordered, and a heading above one.
            "## Facts\n\n- a\n- b\n- c\n\n1. x\n2. y",
            // Fenced code with many lines.
            "Output:\n\n```text\nline 1\nline 2\nline 3\n```",
            // Hard breaks: two trailing spaces, and a trailing backslash.
            "line one  \nline two",
            "line one\\\nline two",
            // A table.
            "| a | b |\n|---|---|\n| 1 | 2 |\n| 3 | 4 |",
            // Empty.
            "",
        ];
        for c in clean {
            assert!(!has_run_on(&body(c, &[])), "description flagged: {c:?}");
            assert!(!has_run_on(&body("Desc.", &[c])), "note flagged: {c:?}");
        }
    }

    #[test]
    fn note_headers_do_not_count() {
        // One-line description and notes: the `---` / `▸` header lines must
        // not join with the text around them.
        let b = body("Desc.", &["note one", "note two"]);
        assert!(b.contains("\n---\n"), "{b}");
        assert!(!has_run_on(&b), "{b}");
    }

    #[test]
    fn note_headers_do_not_count_in_the_new_shape_either() {
        let mut b = "Desc.".to_string();
        for n in ["note one", "note two"] {
            b = store::append_note_meta_in(
                store::NoteShape::New,
                &b,
                "2026-10-26T00:00:00Z",
                Some("t"),
                &[("kind", "move")],
                n,
            );
        }
        assert!(b.contains("\n#### "), "{b}");
        assert!(!has_run_on(&b), "{b}");
        // The run-on in a note is still found, and the italic line is not text.
        let b = store::append_note_meta_in(
            store::NoteShape::New,
            &b,
            "2026-10-27T00:00:00Z",
            Some("t"),
            &[],
            "one\ntwo",
        );
        assert!(has_run_on(&b), "{b}");
    }

    #[test]
    fn a_note_heading_in_an_old_description_is_flagged() {
        let old = body("Desc.", &["n"]);
        assert!(!note_heading_in_description(&old));
        let bad = format!(
            "Intro\n\n#### 2026-01-01T00:00:00Z\n\nmore{}",
            &old["Desc.".len()..]
        );
        assert!(note_heading_in_description(&bad));
        let fenced = "Intro\n\n```\n#### 2026-01-01T00:00:00Z\n```\n".to_string();
        assert!(!note_heading_in_description(&fenced));
        assert!(!note_heading_in_description("#### Not a timestamp"));
    }
}
