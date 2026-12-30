//! Frontmatter fields as data (yaks-1f34, design yaks-8384): an ordered set of
//! top-level keys whose values are parsed from a small YAML subset, with an
//! exact round-trip of every entry nobody edited.
//!
//! [`Fields`] keeps each top-level entry as the raw lines it was read from
//! (`key: value` plus any indented or `- ` continuation lines). Rendering
//! re-emits those lines untouched, so a file only changes where a key was set
//! or removed. A value is parsed only when asked for ([`Fields::get`]), which
//! keeps loading a large farm as cheap as before.
//!
//! The subset is what yaks, Hearth/OKF doks, sources and schemas actually
//! use: plain, single- and double-quoted scalars; flow lists `[a, b]` and flow
//! maps `{a: b}`, nested; block lists (of scalars or of maps) and block maps,
//! nested by indentation; literal and folded block scalars (`|`, `>`); and
//! `#` comments. Anchors, aliases, tags and multiple documents are not
//! supported: such an entry still round-trips, it just has no parsed value.
//!
//! Every frontmatter value yaks writes, a yak's built-in fields included, is
//! written here, by one quoting rule ([`quote_str`], see [`Value`]).

// Readers used by tests now and by doks and schemas next (yaks-9af0, yaks-8e75).
#![allow(dead_code)]

use serde_json::{Map, Value as Json, json};

/// A parsed frontmatter value.
///
/// The quoting rule, the one place it is described: a scalar is written
/// without quotes when YAML reads it back as the same text, else
/// single-quoted (`''` escaping), or double-quoted when it holds a line
/// break. A `Str` must also read back as a *string*, so one that YAML 1.1
/// would resolve to a number, bool, date or null is quoted too (`'3'`,
/// `'yes'`, `'2026-11-01T00:00:00Z'`); a `Plain` is meant as written, so
/// `3` and `2026-11-05` stay plain. See [`quote_str`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// No value (`key:` with nothing after it, `~`, `null`).
    Null,
    /// A scalar written without quotes: may read as a number, bool or date.
    Plain(String),
    /// A quoted or block scalar: always a string.
    Str(String),
    List(Vec<Value>),
    /// Keys in file order.
    Map(Vec<(String, Value)>),
}

impl Value {
    /// The scalar text of a plain or quoted scalar; `None` for anything else.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Plain(s) | Value::Str(s) => Some(s),
            _ => None,
        }
    }

    /// A list's items; a lone scalar reads as a one-item list, `Null` as empty.
    pub fn as_list(&self) -> Vec<&Value> {
        match self {
            Value::List(items) => items.iter().collect(),
            Value::Null => Vec::new(),
            other => vec![other],
        }
    }

    /// The value under `key` in a map.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Map(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// JSON for `--json`: a plain scalar that reads as a bool, integer or
    /// float becomes one; everything else is a string.
    pub fn to_json(&self) -> Json {
        match self {
            Value::Null => Json::Null,
            Value::Str(s) => json!(s),
            Value::Plain(s) => plain_json(s),
            Value::List(items) => Json::Array(items.iter().map(Value::to_json).collect()),
            Value::Map(entries) => {
                let mut m = Map::new();
                for (k, v) in entries {
                    m.insert(k.clone(), v.to_json());
                }
                Json::Object(m)
            }
        }
    }

    /// A value from a command-line `key=value`: `[a, b]` and `{a: b}` parse
    /// as flow collections, an empty string is `Null`, anything else is a
    /// plain scalar (quoted on output when YAML would misread it).
    pub fn from_cli(text: &str) -> Value {
        let t = text.trim();
        if t.is_empty() {
            return Value::Null;
        }
        if t.starts_with('[') || t.starts_with('{') {
            if let Some(v) = parse_flow(t) {
                return v;
            }
        }
        Value::Plain(t.to_string())
    }
}

fn plain_json(s: &str) -> Json {
    match s {
        "true" | "True" | "TRUE" => return json!(true),
        "false" | "False" | "FALSE" => return json!(false),
        _ => {}
    }
    if let Ok(i) = s.parse::<i64>() {
        return json!(i);
    }
    if s.bytes().any(|b| b.is_ascii_digit())
        && s.bytes()
            .all(|b| b.is_ascii_digit() || b".-+eE".contains(&b))
    {
        if let Ok(f) = s.parse::<f64>() {
            return json!(f);
        }
    }
    json!(s)
}

/// One top-level frontmatter entry: the exact lines it was written as,
/// joined by `\n` (no final newline), and where its key sits in them
/// (`None` for a comment or blank line kept between entries). An entry read
/// from a file is a span of the text it was read from ([`Fields`] keeps that
/// text once); an entry written since owns its text. Loading a large farm
/// parses every yak's frontmatter, so a read costs two allocations, not one
/// per entry.
#[derive(Debug, Clone)]
struct Entry {
    src: Src,
    /// The key's byte range within the entry's text.
    key: Option<(u32, u32)>,
}

#[derive(Debug, Clone)]
enum Src {
    /// A byte range of [`Fields::read`].
    Read(u32, u32),
    Own(String),
}

impl Entry {
    /// An owned entry for `text`, its key found in the first line.
    fn new(text: String) -> Entry {
        let first = text.split('\n').next().unwrap_or("");
        let key = top_key(first);
        Entry {
            src: Src::Own(text),
            key,
        }
    }

    fn text<'a>(&'a self, read: &'a str) -> &'a str {
        match &self.src {
            Src::Read(a, b) => &read[*a as usize..*b as usize],
            Src::Own(s) => s,
        }
    }

    fn key<'a>(&'a self, read: &'a str) -> Option<&'a str> {
        let (a, b) = self.key?;
        Some(&self.text(read)[a as usize..b as usize])
    }
}

/// An ordered set of frontmatter entries that round-trips byte for byte.
/// Equal when they render the same text.
#[derive(Debug, Clone, Default)]
pub struct Fields {
    /// The frontmatter text the entries were read from.
    read: String,
    entries: Vec<Entry>,
}

impl PartialEq for Fields {
    fn eq(&self, o: &Fields) -> bool {
        self.entries.len() == o.entries.len()
            && self.entries.iter().zip(&o.entries).all(|(a, b)| {
                a.text(&self.read) == b.text(&o.read) && a.key.is_some() == b.key.is_some()
            })
    }
}

impl Eq for Fields {}

/// The key of a top-level `key: ...` line, if it is one: no indentation, not
/// a list item, not a comment, and a key of `[A-Za-z_][A-Za-z0-9_.-]*` (or a
/// quoted key) before the colon.
fn top_key(line: &str) -> Option<(u32, u32)> {
    if line.starts_with([' ', '\t', '-', '#']) {
        return None;
    }
    let (a, b, rest) = key_span(line)?;
    (rest.is_empty() || rest.starts_with([' ', '\t'])).then_some((a as u32, b as u32))
}

/// Split `key: rest` (or `key:` at the end of the line) into the key, unquoted,
/// and the text after the colon.
fn split_key(line: &str) -> Option<(String, &str)> {
    let (a, b, rest) = key_span(line)?;
    Some((line[a..b].to_string(), rest))
}

/// Where the key of `key: rest` sits in `line` (inside the quotes of a
/// quoted key), and the text after the colon.
fn key_span(line: &str) -> Option<(usize, usize, &str)> {
    let lead = line.len() - line.trim_start().len();
    let t = &line[lead..];
    if let Some(q @ ('\'' | '"')) = t.chars().next() {
        let end = t[1..].find(q)? + 1;
        let rest = t[end + 1..].strip_prefix(':')?;
        return Some((lead + 1, lead + end, rest));
    }
    // `[A-Za-z_][A-Za-z0-9_.-]*` then `:`, scanned byte by byte so a line
    // that is not a key stops at its first character that cannot be one.
    let b = t.as_bytes();
    if !b
        .first()
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
    {
        return None;
    }
    let colon = b
        .iter()
        .position(|c| !(c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'-')))?;
    if b[colon] != b':' {
        return None;
    }
    let rest = &t[colon + 1..];
    if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    Some((lead, lead + colon, rest))
}

impl Fields {
    /// Parse the frontmatter text between the `---` lines. Never fails: any
    /// line that is not a new top-level key belongs to the entry before it.
    pub fn parse(text: &str) -> Fields {
        // A `\r\n` file is read as its `\n` text: every line yaks keeps or
        // writes ends in `\n` alone (as it always has).
        let read = if text.contains('\r') {
            let mut t: String = text
                .lines()
                .map(|l| format!("{}\n", l.strip_suffix('\r').unwrap_or(l)))
                .collect();
            if !text.ends_with('\n') {
                t.pop();
            }
            t
        } else {
            text.to_string()
        };
        let mut entries: Vec<Entry> = Vec::new();
        // The open entry: where it starts, where its last line ends, its key.
        let mut open: Option<(usize, usize, Option<(u32, u32)>)> = None;
        let close = |open: &mut Option<(usize, usize, Option<(u32, u32)>)>,
                     entries: &mut Vec<Entry>| {
            if let Some((a, b, key)) = open.take() {
                entries.push(Entry {
                    src: Src::Read(a as u32, b as u32),
                    key,
                });
            }
        };
        let mut at = 0;
        for line in read.split_inclusive('\n') {
            let start = at;
            at += line.len();
            let line = line.strip_suffix('\n').unwrap_or(line);
            let end = start + line.len();
            if let Some(k) = top_key(line) {
                close(&mut open, &mut entries);
                open = Some((start, end, Some(k)));
                continue;
            }
            let continues = !line.trim().is_empty() && !line.starts_with('#');
            match &mut open {
                Some((_, b, Some(_))) if continues => *b = end,
                _ => {
                    close(&mut open, &mut entries);
                    open = Some((start, end, None));
                }
            }
        }
        close(&mut open, &mut entries);
        entries.shrink_to_fit();
        Fields { read, entries }
    }

    /// The frontmatter text, one line per `\n`-terminated line (no `---`).
    pub fn render(&self) -> String {
        let mut out = String::new();
        for line in self.lines() {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    /// Every raw line, in order.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.entries
            .iter()
            .flat_map(|e| e.text(&self.read).split('\n'))
    }

    pub fn is_empty(&self) -> bool {
        self.entries.iter().all(|e| e.key.is_none())
    }

    /// The keys, in file order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().filter_map(|e| e.key(&self.read))
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys().any(|k| k == key)
    }

    /// The raw text of `key`'s entry: its lines as written, joined by `\n`.
    pub fn raw(&self, key: &str) -> Option<&str> {
        self.entry(key).map(|e| e.text(&self.read))
    }

    fn entry(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.key(&self.read) == Some(key))
    }

    fn position(&self, key: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.key(&self.read) == Some(key))
    }

    /// `key`'s parsed value. `None` when the key is absent or its value uses
    /// YAML this parser does not read (it still round-trips).
    pub fn get(&self, key: &str) -> Option<Value> {
        parse_entry(self.raw(key)?)
    }

    /// Every key with its value (`None` where it could not be parsed).
    pub fn iter(&self) -> impl Iterator<Item = (&str, Option<Value>)> {
        self.entries
            .iter()
            .filter_map(|e| Some((e.key(&self.read)?, parse_entry(e.text(&self.read)))))
    }

    /// Every key with its raw text, unparsed (parse one with [`parse_raw`]).
    /// What a reader that wants only some keys walks.
    pub fn raw_entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .filter_map(|e| Some((e.key(&self.read)?, e.text(&self.read))))
    }

    /// Set `key` to `value` as [`Fields::set`] does, but a key that is not
    /// there yet goes right after the last of `before` that is (at the start
    /// when none is), not at the end. A list keeps flow style (`k: [a, b]`)
    /// when the entry it replaces was written on one line. How a yak's
    /// built-in fields stay in their canonical order.
    pub fn set_ordered(&mut self, key: &str, value: &Value, before: &[&str]) {
        if let Some(e) = self.entry(key) {
            if !e.text(&self.read).contains('\n')
                && matches!(value, Value::List(items) if !items.is_empty())
            {
                self.set_flow(key, value);
            } else {
                self.set(key, value);
            }
            return;
        }
        let at = self
            .entries
            .iter()
            .rposition(|e| e.key(&self.read).is_some_and(|k| before.contains(&k)))
            .map_or(0, |i| i + 1);
        self.entries
            .insert(at, Entry::new(render_entry(key, value).join("\n")));
    }

    /// These fields without the entries of `keys` (and with the comments and
    /// blank lines kept between entries).
    pub fn without(&self, keys: &[&str]) -> Fields {
        Fields {
            read: self.read.clone(),
            entries: self
                .entries
                .iter()
                .filter(|e| !e.key(&self.read).is_some_and(|k| keys.contains(&k)))
                .cloned()
                .collect(),
        }
    }

    /// Set `key` to `value`: its entry is rewritten in place, or appended at
    /// the end when new. Other entries keep their exact text.
    pub fn set(&mut self, key: &str, value: &Value) {
        self.set_raw(key, render_entry(key, value).join("\n"));
    }

    /// Set `key` to `value` written on one line (`key: [a, b]`) when it fits
    /// there, else as [`Fields::set`] writes it. Keeps a flow-style list in
    /// flow style when it is rewritten.
    pub fn set_flow(&mut self, key: &str, value: &Value) {
        if matches!(value, Value::List(_) | Value::Map(_)) && flow_fits(value) {
            self.set_raw(key, format!("{}: {}", render_key(key), render_flow(value)));
        } else {
            self.set(key, value);
        }
    }

    /// Replace `key`'s entry with this exact text (lines joined by `\n`, the
    /// first its `key: ...` line). Used by the merge driver to keep a side's
    /// formatting.
    pub fn set_raw(&mut self, key: &str, text: impl Into<String>) {
        let e = Entry::new(text.into());
        debug_assert_eq!(e.key(""), Some(key), "set_raw: the text's key");
        match self.position(key) {
            Some(i) => self.entries[i] = e,
            None => self.entries.push(e),
        }
    }

    /// Remove `key`; true if it was there.
    pub fn remove(&mut self, key: &str) -> bool {
        let before = self.entries.len();
        let read = &self.read;
        self.entries.retain(|e| e.key(read) != Some(key));
        self.entries.len() != before
    }

    /// These fields as the canonical writer writes them (the schema-11
    /// normalization, yaks-48b6): every entry re-rendered from its parsed
    /// value by the one quoting rule ([`quote_str`]), a list written on one
    /// line kept in flow style when it fits ([`Fields::set_flow`]), and, when
    /// `order` is given, those keys first in that order, then the rest as
    /// written. An entry is kept exactly as written when its value does not
    /// parse, when it holds a `#` comment (which a value does not carry), or
    /// when its re-rendering would not read back as the same value;
    /// and the order is kept as written when the block holds a comment or a
    /// blank line, which belongs to no key. Idempotent.
    pub fn normalized(&self, order: &[&str]) -> Fields {
        let mut out = Fields::default();
        let mut keyed: Vec<(String, String)> = Vec::new();
        let mut loose = false;
        for e in &self.entries {
            let text = e.text(&self.read);
            let Some(key) = e.key(&self.read) else {
                loose = true;
                keyed.push((String::new(), text.to_string()));
                continue;
            };
            let commented = text
                .split('\n')
                .any(|l| strip_comment(l.trim_end()) != l.trim_end());
            let written = parse_entry(text).filter(|_| !commented).and_then(|v| {
                let one_line = !text.contains('\n');
                let mut f = Fields::default();
                if one_line && matches!(&v, Value::List(items) if !items.is_empty()) {
                    f.set_flow(key, &v);
                } else {
                    f.set(key, &v);
                }
                let new = f.raw(key)?.to_string();
                parse_entry(&new)
                    .is_some_and(|w| same_text(&w, &v))
                    .then_some(new)
            });
            keyed.push((key.to_string(), written.unwrap_or_else(|| text.to_string())));
        }
        if !loose && !order.is_empty() {
            let rank = |k: &str| order.iter().position(|o| *o == k).unwrap_or(order.len());
            keyed.sort_by_key(|(k, _)| rank(k));
        }
        out.entries = keyed.into_iter().map(|(_, t)| Entry::new(t)).collect();
        out
    }

    /// A JSON object of every key whose value parses.
    pub fn to_json(&self) -> Json {
        let mut m = Map::new();
        for (k, v) in self.iter() {
            if let Some(v) = v {
                m.insert(k.to_string(), v.to_json());
            }
        }
        Json::Object(m)
    }
}

/// Whether two values read the same: equal, with a plain and a quoted scalar
/// of the same text counted equal. The quoting rule ([`quote_str`]) quotes a
/// string that would read as anything else, so a value it writes plain still
/// reads as the string it was.
fn same_text(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Plain(x) | Value::Str(x), Value::Plain(y) | Value::Str(y)) => x == y,
        (Value::List(x), Value::List(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same_text(a, b))
        }
        (Value::Map(x), Value::Map(y)) => {
            x.len() == y.len()
                && x.iter()
                    .zip(y)
                    .all(|((ka, a), (kb, b))| ka == kb && same_text(a, b))
        }
        _ => a == b,
    }
}

// ---------------------------------------------------------------- parsing

/// One logical line: its indentation and text with any trailing comment
/// removed. Blank and comment-only lines are dropped before parsing.
#[derive(Debug, Clone)]
struct Line<'a> {
    indent: usize,
    text: &'a str,
    /// The raw line (for block scalars, which keep comments and spacing).
    raw: &'a str,
}

fn logical(text: &str) -> Vec<Line<'_>> {
    text.split('\n')
        .map(|l| {
            let indent = l.len() - l.trim_start_matches(' ').len();
            Line {
                indent,
                text: strip_comment(l[indent..].trim_end()),
                raw: l,
            }
        })
        .collect()
}

/// Drop a ` #` comment that is outside quotes and brackets' quoted strings. Inside quotes an
/// escape does not close them: `''` in a single-quoted scalar, a backslash and the next character
/// in a double-quoted one (as [`quoted`] reads them), so `'it''s # here'` is one value.
fn strip_comment(s: &str) -> &str {
    if !s.contains('#') {
        return s;
    }
    let mut quote: Option<char> = None;
    let mut prev = ' ';
    let mut chars = s.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match quote {
            Some('\'') if c == '\'' => {
                if chars.peek().is_some_and(|&(_, n)| n == '\'') {
                    chars.next(); // `''`: an apostrophe, the quote goes on
                } else {
                    quote = None;
                }
            }
            Some('"') if c == '\\' => {
                chars.next(); // the escaped character, whatever it is
            }
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if (c == '\'' || c == '"') && (prev == ' ' || "[{,:".contains(prev) || i == 0) => {
                quote = Some(c)
            }
            None if c == '#' && (i == 0 || prev == ' ' || prev == '\t') => {
                return s[..i].trim_end();
            }
            None => {}
        }
        prev = c;
    }
    s
}

/// The value of one entry's raw text (its `key: ...` line first), as
/// [`Fields::get`] reads it.
pub fn parse_raw(text: &str) -> Option<Value> {
    parse_entry(text)
}

/// The scalar text of one entry's raw text, borrowed, when it is a scalar
/// on the key's line that needs no unescaping: `x` for `key: x` and for
/// `key: 'x'` (no `''` inside). `None` for anything else (an escape, a
/// collection, a null word, a comment, several lines), which [`parse_raw`]
/// reads. What a reader of many files uses to skip allocations for the
/// common case; it agrees with [`parse_raw`].
pub fn plain_raw(text: &str) -> Option<&str> {
    if text.contains('\n') {
        return None;
    }
    let (_, _, after) = key_span(text)?;
    let t = after.trim();
    let first = t.chars().next()?;
    if first == '\'' {
        let inner = t[1..].strip_suffix('\'')?;
        return (!inner.contains('\'')).then_some(inner);
    }
    if "[{\"&*!|>#".contains(first)
        || t.contains(" #")
        || matches!(t, "~" | "null" | "Null" | "NULL")
    {
        return None;
    }
    Some(t)
}

/// The items of a block list of plain scalars (`key:` then `- x` lines
/// flush with it), borrowed; `None` for any other shape, which
/// [`parse_raw`] reads. Agrees with [`parse_raw`].
pub fn plain_list_raw(text: &str) -> Option<Vec<&str>> {
    let (first, rest) = text.split_once('\n')?;
    let (_, _, after) = key_span(first)?;
    if !after.trim().is_empty() {
        return None;
    }
    rest.split('\n')
        .map(|l| {
            let item = l.strip_prefix("- ")?.trim();
            let first = item.chars().next()?;
            if "[{'\"&*!|>#".contains(first)
                || item.contains(" #")
                || item.contains(": ")
                || item.ends_with(':')
                || matches!(item, "~" | "null" | "Null" | "NULL")
            {
                return None;
            }
            Some(item)
        })
        .collect()
}

/// The text of a one-line scalar as written after a `key: ` (`'it''s'`,
/// `"a\tb"`, `plain`), unquoted by the same rules as a frontmatter value. Any
/// other text (a flow collection, a null word, unbalanced quotes) is
/// returned trimmed, as written. For the line formats that are not
/// frontmatter but share its scalars: note metadata and `config.yaml`.
pub fn scalar_text(text: &str) -> String {
    match parse_inline(text) {
        Some(Value::Plain(s) | Value::Str(s)) => s,
        _ => text.trim().to_string(),
    }
}

fn parse_entry(text: &str) -> Option<Value> {
    if let Some(v) = parse_simple(text) {
        return v;
    }
    let all = logical(text);
    let first = all.first()?;
    let (_, rest) = split_key(first.text)?;
    let rest = rest.trim();
    let mut p = Parser { lines: all, pos: 1 };
    let v = p.value_after_key(rest, 0)?;
    p.skip_blank();
    (p.pos >= p.lines.len()).then_some(v)
}

/// The fast path of [`parse_entry`] for the two shapes nearly every entry
/// has: `key: scalar-or-flow` on one line, and `key:` followed by `- scalar`
/// items flush with it (a yak's `tags:`). `None` for anything else, which
/// the full parser reads; the answer is the same as the full parser's.
fn parse_simple(text: &str) -> Option<Option<Value>> {
    let (first, rest) = match text.split_once('\n') {
        Some((f, r)) => (f, Some(r)),
        None => (text, None),
    };
    let (_, _, after) = key_span(first)?;
    let after = strip_comment(after.trim());
    if after.starts_with(['|', '>']) {
        return None;
    }
    let Some(rest) = rest else {
        return Some(if after.is_empty() {
            Some(Value::Null)
        } else {
            parse_inline(after)
        });
    };
    if !after.is_empty() {
        return None;
    }
    let mut items = Vec::with_capacity(rest.bytes().filter(|b| *b == b'\n').count() + 1);
    for l in rest.split('\n') {
        let item = l.strip_prefix("- ")?;
        let item = strip_comment(item.trim());
        // A nested map or list item, or an empty one: the full parser's.
        if item.is_empty() || item.starts_with(['[', '{']) || is_map_item(item) {
            return None;
        }
        items.push(parse_inline(item));
    }
    Some(
        items
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .map(Value::List),
    )
}

struct Parser<'a> {
    lines: Vec<Line<'a>>,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_blank(&mut self) {
        while self.lines.get(self.pos).is_some_and(|l| l.text.is_empty()) {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<Line<'a>> {
        self.skip_blank();
        self.lines.get(self.pos).cloned()
    }

    /// The value of a key whose line is at `indent`, given the text after its
    /// colon. Nested blocks go deeper than `indent`; a block list may sit at
    /// the same indentation as its key (the style yaks writes).
    fn value_after_key(&mut self, rest: &str, indent: usize) -> Option<Value> {
        if rest.starts_with('|') || rest.starts_with('>') {
            return Some(self.block_scalar(rest, indent));
        }
        if !rest.is_empty() {
            return parse_inline(rest);
        }
        match self.peek() {
            Some(l) if l.text.starts_with("- ") || l.text == "-" => {
                if l.indent >= indent {
                    self.block_list(l.indent)
                } else {
                    Some(Value::Null)
                }
            }
            Some(l) if l.indent > indent => self.block_map(l.indent),
            _ => Some(Value::Null),
        }
    }

    fn block_list(&mut self, indent: usize) -> Option<Value> {
        let mut items = Vec::new();
        while let Some(l) = self.peek() {
            if l.indent != indent || !(l.text.starts_with("- ") || l.text == "-") {
                if l.indent > indent {
                    return None;
                }
                break;
            }
            self.pos += 1;
            let item = l.text[1..].trim_start();
            // The item's own content starts this many columns in.
            let inner = indent + (l.text.len() - item.len());
            if item.is_empty() {
                match self.peek() {
                    Some(n) if n.indent > indent => {
                        let v = if n.text.starts_with("- ") {
                            self.block_list(n.indent)?
                        } else {
                            self.block_map(n.indent)?
                        };
                        items.push(v);
                    }
                    _ => items.push(Value::Null),
                }
            } else if is_map_item(item) {
                // `- key: value` opens a map whose other keys line up with it.
                items.push(self.map_from(item, inner)?);
            } else {
                items.push(parse_inline(item)?);
            }
        }
        Some(Value::List(items))
    }

    fn block_map(&mut self, indent: usize) -> Option<Value> {
        let mut entries = Vec::new();
        while let Some(l) = self.peek() {
            if l.indent < indent {
                break;
            }
            if l.indent > indent {
                return None;
            }
            self.pos += 1;
            let (k, rest) = split_key(l.text)?;
            let v = self.value_after_key(rest.trim(), indent)?;
            entries.push((k, v));
        }
        Some(Value::Map(entries))
    }

    /// A map whose first `key: value` is `first` (already consumed, from a
    /// `- ` item) and whose other keys sit at `indent`.
    fn map_from(&mut self, first: &str, indent: usize) -> Option<Value> {
        let (k, rest) = split_key(first)?;
        let mut entries = vec![(k, self.value_after_key(rest.trim(), indent)?)];
        if let Some(Value::Map(more)) = self
            .peek()
            .filter(|l| l.indent == indent)
            .and_then(|_| self.block_map(indent))
        {
            entries.extend(more);
        }
        Some(Value::Map(entries))
    }

    fn block_scalar(&mut self, header: &str, indent: usize) -> Value {
        let folded = header.starts_with('>');
        let keep = header.contains('+');
        let strip = header.contains('-');
        let mut body: Vec<&str> = Vec::new();
        let mut base: Option<usize> = None;
        while let Some(l) = self.lines.get(self.pos) {
            let blank = l.raw.trim().is_empty();
            if !blank && l.indent <= indent {
                break;
            }
            if !blank && base.is_none() {
                base = Some(l.indent);
            }
            body.push(l.raw);
            self.pos += 1;
        }
        let base = base.unwrap_or(indent + 1);
        let lines: Vec<&str> = body
            .iter()
            .map(|r| if r.len() >= base { &r[base..] } else { "" })
            .collect();
        let mut text = if folded {
            let mut out = String::new();
            for (i, l) in lines.iter().enumerate() {
                if i > 0 {
                    out.push(if l.is_empty() || lines[i - 1].is_empty() {
                        '\n'
                    } else {
                        ' '
                    });
                }
                out.push_str(l);
            }
            out
        } else {
            lines.join("\n")
        };
        if !keep {
            text = text.trim_end_matches('\n').to_string();
            if !strip {
                text.push('\n');
            }
        }
        Value::Str(text)
    }
}

/// Whether a list item's text is `key: value` (a map), not a scalar.
fn is_map_item(item: &str) -> bool {
    !item.starts_with(['[', '{', '\'', '"']) && split_key(item).is_some()
}

/// A value written on one line after a key or `- `.
fn parse_inline(text: &str) -> Option<Value> {
    let t = text.trim();
    match t.chars().next()? {
        '[' | '{' => parse_flow(t),
        '\'' | '"' => {
            let (s, rest) = quoted(t)?;
            rest.trim().is_empty().then_some(Value::Str(s))
        }
        '&' | '*' | '!' => None,
        _ => Some(plain(t)),
    }
}

fn plain(t: &str) -> Value {
    match t {
        "~" | "null" | "Null" | "NULL" => Value::Null,
        _ => Value::Plain(t.to_string()),
    }
}

/// A quoted scalar at the start of `t`: its value and the text after it.
fn quoted(t: &str) -> Option<(String, &str)> {
    let q = t.chars().next()?;
    // The common case, a quoted run with no escape in it, is one copy.
    let inner = &t[1..];
    let stop = |c: char| c == q || (q == '"' && c == '\\');
    if let Some(end) = inner.find(stop) {
        let after = &inner[end..];
        if after.starts_with(q) && !(q == '\'' && after[1..].starts_with('\'')) {
            return Some((inner[..end].to_string(), &after[1..]));
        }
    }
    let mut out = String::with_capacity(t.len());
    let mut chars = t[1..].char_indices();
    while let Some((i, c)) = chars.next() {
        if q == '\'' && c == '\'' {
            if t[1 + i + 1..].starts_with('\'') {
                out.push('\'');
                chars.next();
                continue;
            }
            return Some((out, &t[1 + i + 1..]));
        }
        if q == '"' && c == '\\' {
            let (_, e) = chars.next()?;
            out.push(match e {
                'n' => '\n',
                't' => '\t',
                '0' => '\0',
                other => other,
            });
            continue;
        }
        if q == '"' && c == '"' {
            return Some((out, &t[1 + i + 1..]));
        }
        out.push(c);
    }
    None
}

/// A flow collection, `[...]` or `{...}`, taking the whole of `t`.
fn parse_flow(t: &str) -> Option<Value> {
    let (v, rest) = flow(t.trim())?;
    rest.trim().is_empty().then_some(v)
}

fn flow(t: &str) -> Option<(Value, &str)> {
    let open = t.chars().next()?;
    let close = match open {
        '[' => ']',
        '{' => '}',
        _ => return None,
    };
    let mut rest = t[1..].trim_start();
    let mut items: Vec<Value> = Vec::new();
    let mut entries: Vec<(String, Value)> = Vec::new();
    loop {
        if let Some(r) = rest.strip_prefix(close) {
            return Some((
                if open == '[' {
                    Value::List(items)
                } else {
                    Value::Map(entries)
                },
                r,
            ));
        }
        if open == '{' {
            let (k, r) = flow_scalar(rest, true)?;
            let r = r.trim_start().strip_prefix(':')?.trim_start();
            let (v, r) = if r.starts_with([',', '}']) {
                (Value::Null, r)
            } else {
                flow_item(r)?
            };
            entries.push((k.as_str()?.to_string(), v));
            rest = r.trim_start();
        } else {
            let (v, r) = flow_item(rest)?;
            items.push(v);
            rest = r.trim_start();
        }
        if let Some(r) = rest.strip_prefix(',') {
            rest = r.trim_start();
        } else if !rest.starts_with(close) {
            return None;
        }
    }
}

fn flow_item(t: &str) -> Option<(Value, &str)> {
    if t.starts_with(['[', '{']) {
        flow(t)
    } else {
        flow_scalar(t, false)
    }
}

/// A scalar inside a flow collection: quoted, or plain up to `,` `]` `}` (and
/// up to `: ` when it is a map key).
fn flow_scalar(t: &str, key: bool) -> Option<(Value, &str)> {
    if t.starts_with(['\'', '"']) {
        let (s, r) = quoted(t)?;
        return Some((Value::Str(s), r));
    }
    let bytes = t.as_bytes();
    let mut end = t.len();
    for (i, &b) in bytes.iter().enumerate() {
        let colon_ends = b == b':'
            && (i + 1 == bytes.len() || matches!(bytes[i + 1], b' ' | b',' | b'}' | b']'));
        if matches!(b, b',' | b']' | b'}') || (key && colon_ends) {
            end = i;
            break;
        }
    }
    let s = t[..end].trim();
    if s.is_empty() {
        return None;
    }
    Some((plain(s), &t[end..]))
}

// ---------------------------------------------------------------- writing

/// The lines for `key: value`, in the style yaks writes: scalars plain unless
/// YAML would misread them, lists of scalars as block lists at the key's
/// indentation, short maps of scalars in flow style, anything else as nested
/// blocks.
fn render_entry(key: &str, value: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let k = render_key(key);
    match value {
        Value::Null => out.push(format!("{k}:")),
        Value::List(items) if items.is_empty() => out.push(format!("{k}: []")),
        Value::Map(entries) if entries.is_empty() => out.push(format!("{k}: {{}}")),
        Value::List(_) | Value::Map(_) if flow_fits(value) && matches!(value, Value::Map(_)) => {
            out.push(format!("{k}: {}", render_flow(value)))
        }
        Value::List(items) => {
            out.push(format!("{k}:"));
            // Scalars flush with the key (yaks' own style for `tags:` and
            // `depends_on:`); a list holding maps indented two, as OKF doks
            // and Hearth's `source.md` write `sources:`.
            let indent = if items.iter().any(|i| matches!(i, Value::Map(_))) {
                2
            } else {
                0
            };
            for item in items {
                render_item(item, indent, &mut out);
            }
        }
        Value::Map(entries) => {
            out.push(format!("{k}:"));
            for (ek, ev) in entries {
                render_nested(ek, ev, 2, &mut out);
            }
        }
        scalar => out.push(format!("{k}: {}", render_scalar(scalar))),
    }
    out
}

fn render_nested(key: &str, value: &Value, indent: usize, out: &mut Vec<String>) {
    let pad = " ".repeat(indent);
    let k = render_key(key);
    match value {
        Value::List(items) if !items.is_empty() && !flow_fits(value) => {
            out.push(format!("{pad}{k}:"));
            for item in items {
                render_item(item, indent, out);
            }
        }
        Value::Map(entries) if !entries.is_empty() && !flow_fits(value) => {
            out.push(format!("{pad}{k}:"));
            for (ek, ev) in entries {
                render_nested(ek, ev, indent + 2, out);
            }
        }
        Value::List(_) | Value::Map(_) => out.push(format!("{pad}{k}: {}", render_flow(value))),
        Value::Null => out.push(format!("{pad}{k}:")),
        scalar => out.push(format!("{pad}{k}: {}", render_scalar(scalar))),
    }
}

fn render_item(item: &Value, indent: usize, out: &mut Vec<String>) {
    let pad = " ".repeat(indent);
    match item {
        Value::Map(entries) if !entries.is_empty() && !flow_fits(item) => {
            let mut first = true;
            for (k, v) in entries {
                let mut sub = Vec::new();
                render_nested(k, v, indent + 2, &mut sub);
                if first {
                    sub[0] = format!("{pad}- {}", sub[0].trim_start());
                    first = false;
                }
                out.extend(sub);
            }
        }
        Value::List(_) | Value::Map(_) => out.push(format!("{pad}- {}", render_flow(item))),
        Value::Null => out.push(format!("{pad}-")),
        scalar => out.push(format!("{pad}- {}", render_scalar(scalar))),
    }
}

/// Whether a collection is small enough to write on one line: scalars only,
/// at most one level of nesting, and under 80 columns.
fn flow_fits(v: &Value) -> bool {
    let scalars = match v {
        Value::List(items) => items
            .iter()
            .all(|i| !matches!(i, Value::List(_) | Value::Map(_))),
        Value::Map(entries) => entries
            .iter()
            .all(|(_, i)| !matches!(i, Value::List(_) | Value::Map(_))),
        _ => true,
    };
    scalars && render_flow(v).len() <= 72
}

fn render_flow(v: &Value) -> String {
    match v {
        Value::List(items) => {
            let parts: Vec<String> = items.iter().map(render_flow).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Map(entries) => {
            let parts: Vec<String> = entries
                .iter()
                .map(|(k, v)| format!("{}: {}", render_key(k), render_flow(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        Value::Null => "null".to_string(),
        Value::Plain(s) | Value::Str(s) => {
            let r = render_scalar(v);
            if r == *s && s.contains([',', '[', ']', '{', '}']) {
                format!("'{}'", s.replace('\'', "''"))
            } else {
                r
            }
        }
    }
}

fn render_key(k: &str) -> String {
    if split_key(&format!("{k}:")).is_some_and(|(kk, _)| kk == k) {
        k.to_string()
    } else {
        format!("'{}'", k.replace('\'', "''"))
    }
}

/// A scalar by the quoting rule (see [`Value`]).
fn render_scalar(v: &Value) -> String {
    match v {
        Value::Plain(s) if !breaks_plain(s) => s.clone(),
        Value::Plain(s) | Value::Str(s) => quote_str(s),
        Value::Null => "null".to_string(),
        _ => String::new(),
    }
}

/// A string scalar as yaks writes it (see [`Value`]): plain when YAML reads
/// it back as this same string, else single-quoted with `''` escaping, or
/// double-quoted when it holds a line break. Also what a note's metadata
/// values are written with.
pub fn quote_str(s: &str) -> String {
    if s.contains('\n') {
        format!(
            "\"{}\"",
            s.replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
        )
    } else if breaks_plain(s) || resolves_nonstring(s) {
        format!("'{}'", s.replace('\'', "''"))
    } else {
        s.to_string()
    }
}

/// Whether `s` written plain would not read back as the text `s`: empty,
/// edge whitespace, a leading indicator character, a `: ` or ` #` inside,
/// a trailing `:`, a line break, or a null word.
fn breaks_plain(s: &str) -> bool {
    let Some(first) = s.chars().next() else {
        return true;
    };
    first.is_whitespace()
        || s.ends_with(char::is_whitespace)
        || "!&*?|>%@`\"'#,[]{}:".contains(first)
        || s.starts_with("- ")
        || s == "-"
        || s.contains(": ")
        || s.ends_with(':')
        || s.contains(" #")
        || s.contains('\n')
        || matches!(s, "~" | "null" | "Null" | "NULL")
}

/// Would YAML 1.1 implicit resolution read plain `s` as a non-string (a
/// bool, number or timestamp)?
fn resolves_nonstring(s: &str) -> bool {
    is_bool(s) || is_int(s) || is_float(s) || is_timestamp(s)
}

fn is_bool(s: &str) -> bool {
    matches!(
        s,
        "y" | "Y"
            | "yes"
            | "Yes"
            | "YES"
            | "n"
            | "N"
            | "no"
            | "No"
            | "NO"
            | "true"
            | "True"
            | "TRUE"
            | "false"
            | "False"
            | "FALSE"
            | "on"
            | "On"
            | "ON"
            | "off"
            | "Off"
            | "OFF"
    )
}

fn is_int(s: &str) -> bool {
    let body = s.strip_prefix(['+', '-']).unwrap_or(s);
    !body.is_empty() && body.bytes().all(|b| b.is_ascii_digit())
}

fn is_float(s: &str) -> bool {
    s.bytes().any(|b| b == b'.' || b == b'e' || b == b'E') && s.parse::<f64>().is_ok()
}

/// `YYYY-MM-DD` optionally followed by `T`/space and a time: the common YAML
/// timestamp shapes (`created:` and `updated:` among them).
fn is_timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 10
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
        && (b.len() == 10 || matches!(b[10], b'T' | b't' | b' '))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> String {
        s.to_string()
    }

    #[test]
    fn an_escaped_quote_does_not_end_a_quoted_scalar_before_its_hash() {
        // yaks-66a8: `''` is an apostrophe, so the ` #` after it is still inside the quotes.
        for title in [
            "the TUI's # lookup",
            "'quoted' # x",
            "it's #1, isn't it # really",
            "say \"hi\" # now",
            "a \\ # b",
            "x: y # z",
            "''' #",
        ] {
            let written = format!("title: {}\n", quote_str(title));
            let f = Fields::parse(&written);
            assert_eq!(f.get("title"), Some(Value::Str(p(title))), "{written}");
        }
        // a real comment after a quoted value that holds an escape is still a comment
        let f = Fields::parse("a: 'it''s' # the comment\nb: \"x \\\" y\" # the comment\n");
        assert_eq!(f.get("a"), Some(Value::Str(p("it's"))));
        assert_eq!(f.get("b"), Some(Value::Str(p("x \" y"))));
        // a hand-written double-quoted title: `\"` is a quote, so its ` #` is inside
        let f = Fields::parse("t: \"a \\\" # b\" # c\n");
        assert_eq!(f.get("t"), Some(Value::Str(p("a \" # b"))));
        // and in a flow list
        let f = Fields::parse("tags: ['it''s # a', b] # c\n");
        assert_eq!(
            f.get("tags"),
            Some(Value::List(vec![
                Value::Str(p("it's # a")),
                Value::Plain(p("b"))
            ]))
        );
    }

    #[test]
    fn untouched_frontmatter_round_trips_byte_for_byte() {
        let text = "\
id: yaks-1a2b
title: 'It''s here: a title'
labels:
- ui
- docs
# a comment

generated: {by: agent:joel@joel, at: 2026-10-28T16:14:47Z}
sources:
  - id: file
    resource: \"/tmp/x.png\"   # trailing comment
    as_of: 2025-11-25
fields:
  platform: {type: text, description: Product name (the row key)}
  as_of: {type: date}
weird: &anchor value
";
        assert_eq!(Fields::parse(text).render(), text);
    }

    #[test]
    fn values_parse_from_the_subset_real_farms_use() {
        let f = Fields::parse(
            "\
title: 'It''s: here'
priority: 3
labels:
- ui
- 'a, b'
tags: [subtext, \"signals\", forms]
generated: {by: agent:joel@joel, at: 2026-10-28T16:14:47Z}
sources:
  - id: file
    resource: \"/tmp/x.png\"   # comment
    as_of: 2025-11-25
  - raw/sources/a/source.md
fields:
  platform: {type: text, description: Product name (the row key)}
empty:
note: |
  line one
  line two
",
        );
        assert_eq!(f.get("title"), Some(Value::Str(p("It's: here"))));
        assert_eq!(f.get("priority"), Some(Value::Plain(p("3"))));
        assert_eq!(
            f.get("labels"),
            Some(Value::List(vec![
                Value::Plain(p("ui")),
                Value::Str(p("a, b"))
            ]))
        );
        assert_eq!(
            f.get("tags").unwrap().to_json(),
            json!(["subtext", "signals", "forms"])
        );
        assert_eq!(
            f.get("generated").unwrap().to_json(),
            json!({"by": "agent:joel@joel", "at": "2026-10-28T16:14:47Z"})
        );
        assert_eq!(
            f.get("sources").unwrap().to_json(),
            json!([{"id": "file", "resource": "/tmp/x.png", "as_of": "2025-11-25"}, "raw/sources/a/source.md"])
        );
        assert_eq!(
            f.get("fields").unwrap().to_json(),
            json!({"platform": {"type": "text", "description": "Product name (the row key)"}})
        );
        assert_eq!(f.get("empty"), Some(Value::Null));
        assert_eq!(f.get("note"), Some(Value::Str(p("line one\nline two\n"))));
        assert_eq!(f.to_json()["priority"], json!(3));
    }

    #[test]
    fn unsupported_yaml_round_trips_without_a_value() {
        let f = Fields::parse("a: &x 1\nb: *x\n");
        assert_eq!(f.get("a"), None);
        assert_eq!(f.get("b"), None);
        assert_eq!(f.render(), "a: &x 1\nb: *x\n");
    }

    #[test]
    fn set_rewrites_only_that_entry_and_appends_new_keys() {
        let mut f = Fields::parse("a: 1\nlist:\n- x\n# keep me\nb: 'two'\n");
        f.set("a", &Value::Plain(p("5")));
        f.set(
            "commit",
            &Value::List(vec![Value::Plain(p("3f2a9c1")), Value::Plain(p("e99754d"))]),
        );
        f.set("due", &Value::Plain(p("2026-11-05")));
        assert_eq!(
            f.render(),
            "a: 5\nlist:\n- x\n# keep me\nb: 'two'\ncommit:\n- 3f2a9c1\n- e99754d\ndue: 2026-11-05\n"
        );
        assert!(f.remove("list"));
        assert!(!f.remove("list"));
        assert_eq!(
            f.render(),
            "a: 5\n# keep me\nb: 'two'\ncommit:\n- 3f2a9c1\n- e99754d\ndue: 2026-11-05\n"
        );
    }

    #[test]
    fn written_values_read_back_equal() {
        let cases = vec![
            Value::Plain(p("plain")),
            Value::Str(p("needs: quotes")),
            Value::Str(p("it's")),
            Value::Str(p("two\nlines")),
            Value::Str(p("true")),
            Value::List(vec![Value::Plain(p("a")), Value::Str(p("b, c"))]),
            Value::Map(vec![
                (p("by"), Value::Plain(p("human:joel"))),
                (p("at"), Value::Plain(p("2026-11-01T00:00:00Z"))),
            ]),
            Value::List(vec![
                Value::Map(vec![
                    (p("id"), Value::Plain(p("file"))),
                    (
                        p("resource"),
                        Value::Str(p(
                            "/a long path/that goes on and on and on/and further still/to make it wrap.png",
                        )),
                    ),
                ]),
                Value::Plain(p("x")),
            ]),
            Value::Map(vec![
                (p("nested"), Value::List(vec![Value::Plain(p("a"))])),
                (
                    p("deeper"),
                    Value::Map(vec![(
                        p("k"),
                        Value::List(vec![Value::Map(vec![(p("q"), Value::Plain(p("1")))])]),
                    )]),
                ),
            ]),
        ];
        for v in cases {
            let mut f = Fields::default();
            f.set("k", &v);
            let back = Fields::parse(&f.render()).get("k");
            assert_eq!(
                back.as_ref().map(Value::to_json),
                Some(v.to_json()),
                "rendered:\n{}",
                f.render()
            );
        }
    }

    #[test]
    fn cli_values() {
        assert_eq!(Value::from_cli(""), Value::Null);
        assert_eq!(Value::from_cli("2026-11-05"), Value::Plain(p("2026-11-05")));
        assert_eq!(
            Value::from_cli("[a, b]"),
            Value::List(vec![Value::Plain(p("a")), Value::Plain(p("b"))])
        );
        assert_eq!(Value::from_cli("[unclosed"), Value::Plain(p("[unclosed")));
    }

    #[test]
    fn the_fast_path_reads_what_the_full_parser_reads() {
        let text = "a: 1\nb: 'q # x' # c\nc:\nd: [x, 'y, z']\ne: &x 1\nf:\n- a\n- 'b: c'\n- d # c\n\
            g:\n- k: v\nh:\n-\n- x\ni:\n  - x\nj: |\n  t\nk:\n- [a]\nl: \"x\\ty\"\nm: null\n\
            n: a#b\no:   spaced  \np: ~\nq: x: y\n'r': 2026-01-01T00:00:00Z\ns: 'it''s'\nt: 'x'\n\
            u:\n- a\n- b c\n- 'q'\nv:\n- k:\n";
        let f = Fields::parse(text);
        for (k, lines) in f.raw_entries() {
            let full = {
                let all = logical(lines);
                let (_, rest) = split_key(all[0].text).unwrap();
                let mut p = Parser {
                    lines: all.clone(),
                    pos: 1,
                };
                p.value_after_key(rest.trim(), 0).filter(|_| {
                    p.skip_blank();
                    p.pos >= p.lines.len()
                })
            };
            if let Some(fast) = parse_simple(lines) {
                assert_eq!(fast, full, "{k}");
            }
            if let Some(p) = plain_raw(lines) {
                assert_eq!(full.as_ref().and_then(Value::as_str), Some(p), "{k}");
            }
            if let Some(items) = plain_list_raw(lines) {
                let want: Vec<Value> = items.iter().map(|i| Value::Plain(i.to_string())).collect();
                assert_eq!(full, Some(Value::List(want)), "{k}");
            }
            assert_eq!(parse_entry(lines), full, "{k}");
        }
    }

    #[test]
    fn a_hash_inside_a_value_is_not_a_comment() {
        let f = Fields::parse("url: https://x.test/a#frag\nq: 'a # b'\nc: x # gone\n");
        assert_eq!(f.get("url"), Some(Value::Plain(p("https://x.test/a#frag"))));
        assert_eq!(f.get("q"), Some(Value::Str(p("a # b"))));
        assert_eq!(f.get("c"), Some(Value::Plain(p("x"))));
    }
}
