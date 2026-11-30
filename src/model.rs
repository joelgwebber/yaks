//! Core task model for yaks.
//!
//! Status and parentage are frontmatter fields (`status:`, `parent:`); every
//! yak is one file at a stable path, `<herd>/yaks/<id>.md` (flat, stable ids).
//!
//! A yak is a [`Document`] like any other farm file; [`Task`] is a typed view
//! over its fields (yaks-8fb0).

use crate::document::Document;
use crate::fields::{Fields, Value};
use std::ops::{Deref, DerefMut};

/// Lifecycle state, the frontmatter `status:` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Hairy,
    Shaving,
    Shorn,
    Dead,
}

impl Status {
    /// The status's name (`hairy`, `shaving`, `shorn`, `dead`): what the
    /// `status:` field holds.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Hairy => "hairy",
            Status::Shaving => "shaving",
            Status::Shorn => "shorn",
            Status::Dead => "dead",
        }
    }

    /// Not finished: hairy or shaving. Shorn and dead are both finished, and
    /// a finished yak never has an open child (the family invariant,
    /// yaks-9b41).
    pub fn is_open(self) -> bool {
        matches!(self, Status::Hairy | Status::Shaving)
    }

    /// Parse a `status:` value (exactly one of the names [`Status::as_str`]
    /// returns). `None` for anything else.
    pub fn parse(s: &str) -> Option<Status> {
        match s {
            "hairy" => Some(Status::Hairy),
            "shaving" => Some(Status::Shaving),
            "shorn" => Some(Status::Shorn),
            "dead" => Some(Status::Dead),
            _ => None,
        }
    }

    /// Compact single-character glyph for listings.
    pub fn glyph(self) -> char {
        match self {
            Status::Hairy => 'H',
            Status::Shaving => 'S',
            Status::Shorn => 'N',
            Status::Dead => 'X',
        }
    }

    /// Status emoji (bison/razor/sheep/skull), matching the TUI list + tab bar.
    pub fn emoji(self) -> &'static str {
        match self {
            Status::Hairy => "\u{1f9ac}",
            Status::Shaving => "\u{1fa92}",
            Status::Shorn => "\u{1f411}",
            Status::Dead => "\u{1f480}",
        }
    }

    /// A dependency counts as "resolved" once it is shorn or dead.
    pub fn is_resolved(self) -> bool {
        matches!(self, Status::Shorn | Status::Dead)
    }
}

/// A yak: a typed view over a [`Document`].
///
/// The document (`doc`, and through `Deref` `t.fields` and `t.body`) holds
/// every frontmatter key in file order, built-in or not, and the body. The
/// typed fields below are a parsed cache of the built-in keys
/// ([`BUILT_IN_KEYS`]), read once by [`Task::parse`] so a listing never
/// re-parses them. Read and change a built-in through its typed field; read
/// and change any other key through `fields`.
///
/// The cache is the truth for the built-ins: [`Task::render`] writes each
/// built-in whose value differs from what `fields` holds (in place, or in
/// canonical order when new) and leaves every other line alone, so an edit
/// rewrites only the keys it changed and an untouched yak renders to the
/// bytes it was read from. Until then a built-in's entry in `fields` may be
/// stale (or absent, for a task built in memory), so never read one there.
///
/// `created`/`updated` are opaque ISO-8601 strings, never reformatted.
/// Equality compares the typed fields, the other keys ([`Task::extra`]) and
/// the body, not how they are written.
#[derive(Debug, Clone)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub priority: u8,
    pub status: Status,
    pub created: Option<String>,
    pub updated: Option<String>,
    pub parent: Option<String>,
    pub tags: Vec<String>,
    pub depends_on: Vec<String>,
    pub source: Option<String>,
    /// Pull-request URLs (the active PR or PRs for this yak's code); a list,
    /// unlike `source`, because one yak routinely has several.
    pub prs: Vec<String>,
    /// A soft, external hand-off, not ownership and not a status. `human` (or
    /// any value but `agent`) is a block: the yak is not ready in `next`;
    /// raised by `ask`. `agent` is the answered counterpart: `answer` sets it,
    /// the yak is not blocked, and only `pickup` clears it. See
    /// [`Task::awaiting_human`] / [`Task::awaiting_agent`].
    pub needs: Option<String>,
    /// An optional rerunnable verification command (the scriptable form of a
    /// yak's evidence contract). `yaks verify <id>` runs it and records the
    /// PASS/FAIL as an attributed note. Never auto-run — invoked explicitly.
    pub verify: Option<String>,
    /// The file: every frontmatter key (`commit:`, `due:`, a hand-added key,
    /// a newer binary's field, and the built-ins as last written) and the
    /// body. Each key is re-emitted exactly as read unless set, so a
    /// round-trip never drops or reformats it (yaks-1f34). Its `path` is
    /// empty: a yak's path follows from its id.
    pub doc: Document,
}

impl Deref for Task {
    type Target = Document;
    fn deref(&self) -> &Document {
        &self.doc
    }
}

impl DerefMut for Task {
    fn deref_mut(&mut self) -> &mut Document {
        &mut self.doc
    }
}

impl PartialEq for Task {
    fn eq(&self, o: &Task) -> bool {
        self.id == o.id
            && self.title == o.title
            && self.kind == o.kind
            && self.priority == o.priority
            && self.status == o.status
            && self.created == o.created
            && self.updated == o.updated
            && self.parent == o.parent
            && self.tags == o.tags
            && self.depends_on == o.depends_on
            && self.source == o.source
            && self.prs == o.prs
            && self.needs == o.needs
            && self.verify == o.verify
            && self.extra() == o.extra()
            && self.body.trim() == o.body.trim()
    }
}

impl Eq for Task {}

/// The frontmatter keys [`Task`] models itself (each has its own field and
/// command-line flag). Any other key is read from `fields` ([`Task::extra`]);
/// `update --set` refuses these.
pub const BUILT_IN_KEYS: &[&str] = &[
    "id",
    "title",
    "status",
    "type",
    "priority",
    "created",
    "updated",
    "parent",
    "depends_on",
    "tags",
    // The schema-6 name of `tags`, still read from an unmigrated file.
    "labels",
    "source",
    "prs",
    "needs",
    "verify",
];

/// The `needs` value meaning "awaiting an agent to pick the work up" (a human
/// answered a question, or requested work with `request`).
/// Every other value is an open question (awaiting a human).
pub const NEEDS_AGENT: &str = "agent";

/// The built-in keys in the order a new yak is written with them (the order
/// `write::frontmatter` always used); a key added to an existing file goes
/// after the last of the keys before it here that the file has.
const CANONICAL: [&str; 14] = [
    "id",
    "title",
    "status",
    "type",
    "priority",
    "created",
    "updated",
    "parent",
    "depends_on",
    "tags",
    "source",
    "prs",
    "needs",
    "verify",
];

/// One built-in key's value as [`Task::from_document`] reads it: borrowed
/// from the file when it is a scalar on the key's line or a block list of
/// plain scalars (nearly every value: [`crate::fields::plain_raw`],
/// [`crate::fields::plain_list_raw`]), parsed otherwise.
enum Raw<'a> {
    Plain(&'a str),
    List(Vec<&'a str>),
    Parsed(Option<Value>),
}

impl Raw<'_> {
    fn of(text: &str) -> Raw<'_> {
        if let Some(p) = crate::fields::plain_raw(text) {
            return Raw::Plain(p);
        }
        if let Some(items) = crate::fields::plain_list_raw(text) {
            return Raw::List(items);
        }
        Raw::Parsed(crate::fields::parse_raw(text))
    }

    /// A scalar's text, empty included; `""` when absent or not a scalar.
    fn scalar(self) -> String {
        match self {
            Raw::Plain(p) => p.to_string(),
            Raw::Parsed(Some(Value::Plain(s) | Value::Str(s))) => s,
            Raw::List(_) | Raw::Parsed(_) => String::new(),
        }
    }

    /// A `status:` value, read without a copy.
    fn status(self) -> Option<Status> {
        match self {
            Raw::Plain(p) => Status::parse(p),
            other => Status::parse(&other.scalar()),
        }
    }

    /// A scalar's text: `None` when absent, empty, or not a scalar.
    fn text(self) -> Option<String> {
        Some(self.scalar()).filter(|s| !s.is_empty())
    }

    /// A list's scalar items (a lone scalar is a one-item list); empty items
    /// dropped.
    fn list(self) -> Vec<String> {
        let items = match self {
            Raw::Plain(p) => return vec![p.to_string()],
            Raw::List(items) => return items.into_iter().map(String::from).collect(),
            Raw::Parsed(Some(Value::List(items))) => items,
            Raw::Parsed(Some(Value::Null) | None) => return Vec::new(),
            Raw::Parsed(Some(one)) => vec![one],
        };
        items
            .into_iter()
            .filter_map(|i| match i {
                Value::Plain(s) | Value::Str(s) if !s.is_empty() => Some(s),
                _ => None,
            })
            .collect()
    }
}

impl Task {
    /// A new hairy task of type `task`, priority 3, with nothing else set:
    /// the start of a task built in memory.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Task {
        Task {
            id: id.into(),
            title: title.into(),
            kind: "task".to_string(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            updated: None,
            parent: None,
            tags: Vec::new(),
            depends_on: Vec::new(),
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Document::default(),
        }
    }

    /// Parse a yak file. `None` when it has no frontmatter block or no `id:`.
    /// A missing or invalid `status:` reads as hairy, a missing `type:` as
    /// `task`, a missing or invalid `priority:` as 3 (doctor reports the
    /// invalid ones from the file's text).
    pub fn parse(text: &str) -> Option<Task> {
        let doc = Document::parse("", text);
        if !doc.has_frontmatter() {
            return None;
        }
        Task::from_document(doc)
    }

    /// The typed view over `doc`: its built-in keys read into the cache.
    /// `None` when it has no `id:`.
    pub fn from_document(doc: Document) -> Option<Task> {
        let mut t = Task::new(String::new(), String::new());
        let mut labels = None;
        let mut tags_seen = false;
        // One pass over the raw entries, parsing only the built-in keys.
        for (key, text) in doc.fields.raw_entries() {
            // Only the built-in keys are read; any other is skipped unparsed.
            let v = || Raw::of(text);
            match key {
                "id" => t.id = v().scalar(),
                "title" => t.title = v().scalar(),
                "status" => {
                    if let Some(s) = v().status() {
                        t.status = s;
                    }
                }
                "type" => t.kind = v().scalar(),
                "priority" => t.priority = v().scalar().parse().unwrap_or(3),
                "created" => t.created = v().text(),
                "updated" => t.updated = v().text(),
                "parent" => t.parent = v().text(),
                "source" => t.source = v().text(),
                "needs" => t.needs = v().text(),
                "verify" => t.verify = v().text(),
                "depends_on" => t.depends_on = v().list(),
                "prs" => t.prs = v().list(),
                "tags" => {
                    t.tags = v().list();
                    tags_seen = true;
                }
                // The schema-6 name of `tags`, read until migrated.
                "labels" => labels = Some(v().list()),
                _ => {}
            }
        }
        if !tags_seen {
            if let Some(l) = labels {
                t.tags = l;
            }
        }
        if t.id.is_empty() {
            return None;
        }
        t.doc = doc;
        Some(t)
    }

    /// The frontmatter keys that are not built-in (`due:`, `commit:`, a
    /// hand-added key), in file order, with their lines as written.
    pub fn extra(&self) -> Fields {
        self.doc.fields.without(BUILT_IN_KEYS)
    }

    /// The document as it will be written: `doc` with every built-in key
    /// whose cached value differs from what `fields` holds written from the
    /// cache (in place, or after the canonical keys before it when new),
    /// and the rest untouched.
    pub fn document(&self) -> Document {
        let mut doc = self.doc.clone();
        // What the file says now, read the way `from_document` reads it.
        let on_file = Task::from_document(Document::new("", doc.fields.clone(), ""));
        let s = |v: &str| Some(Value::Str(v.to_string()));
        let opt = |v: &Option<String>| v.as_deref().and_then(s);
        let list = |v: &[String]| {
            (!v.is_empty()).then(|| Value::List(v.iter().map(|i| Value::Str(i.clone())).collect()))
        };
        for (i, key) in CANONICAL.iter().enumerate() {
            let same = on_file.as_ref().is_some_and(|f| match *key {
                "id" => f.id == self.id,
                "title" => f.title == self.title,
                "status" => f.status == self.status,
                "type" => f.kind == self.kind,
                "priority" => f.priority == self.priority,
                "created" => f.created == self.created,
                "updated" => f.updated == self.updated,
                "parent" => f.parent == self.parent,
                "depends_on" => f.depends_on == self.depends_on,
                "tags" => f.tags == self.tags,
                "source" => f.source == self.source,
                "prs" => f.prs == self.prs,
                "needs" => f.needs == self.needs,
                "verify" => f.verify == self.verify,
                _ => true,
            });
            if same {
                continue;
            }
            let value = match *key {
                "id" => s(&self.id),
                "title" => s(&self.title),
                "status" => s(self.status.as_str()),
                "type" => s(&self.kind),
                "priority" => Some(Value::Plain(self.priority.to_string())),
                "created" => opt(&self.created),
                "updated" => opt(&self.updated),
                "parent" => opt(&self.parent),
                "depends_on" => list(&self.depends_on),
                "tags" => {
                    // A changed `labels:` list is written under its new name.
                    doc.fields.remove("labels");
                    list(&self.tags)
                }
                "source" => opt(&self.source),
                "prs" => list(&self.prs),
                "needs" => opt(&self.needs),
                "verify" => opt(&self.verify),
                _ => None,
            };
            match value {
                Some(v) => doc.fields.set_ordered(key, &v, &CANONICAL[..i]),
                None => {
                    doc.fields.remove(key);
                }
            }
        }
        doc
    }

    /// The file text: [`Task::document`] rendered.
    pub fn render(&self) -> String {
        self.document().render()
    }

    /// An open question: `needs` is set to anything but `agent`. Blocks `next`.
    pub fn awaiting_human(&self) -> bool {
        self.needs.as_deref().is_some_and(|n| n != NEEDS_AGENT)
    }

    /// An answered question nobody has picked up yet (`needs: agent`). Does not
    /// block `next`.
    pub fn awaiting_agent(&self) -> bool {
        self.needs.as_deref() == Some(NEEDS_AGENT)
    }
}

/// Split raw label input into canonical labels — the one parser every entry
/// point (CLI flags, TUI label fields, filters) shares. A label may not contain
/// a comma or whitespace, so each input string is split on both, trimmed,
/// emptied pieces dropped, and duplicates removed (first occurrence wins).
/// `foo, bar`, `foo bar`, and `foo,bar` all yield `[foo, bar]`. Idempotent.
pub fn normalize_tags<I, S>(raw: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut out: Vec<String> = Vec::new();
    for s in raw {
        for piece in s.as_ref().split(|c: char| c == ',' || c.is_whitespace()) {
            if !piece.is_empty() && !out.iter().any(|l| l == piece) {
                out.push(piece.to_string());
            }
        }
    }
    out
}

/// How a tag list is shown anywhere in the TUI (yaks-bd59, yaks-362d): each
/// tag as `#tag`, joined by a space (`#cli #tui`). One style for list rows, the
/// detail pane, the dok viewer's field rows and the Doks tab, and what a person
/// types into a tag filter. Empty for no tags.
pub fn tags_display<S: AsRef<str>>(tags: &[S]) -> String {
    tags.iter()
        .map(|t| format!("#{}", t.as_ref()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether `label` is already canonical: non-empty, no comma, no whitespace.
/// Legacy on-disk labels that fail this (e.g. `ui,docs`) are flagged by
/// `doctor` and re-split the next time the yak's labels are edited.
pub fn is_canonical_tag(label: &str) -> bool {
    !label.is_empty() && !label.contains(|c: char| c == ',' || c.is_whitespace())
}

/// Diff an edited label list against a yak's current labels, as the
/// (add, remove) pair a `TaskEdit` carries. `new` must already be normalized.
/// Compares against the *normalized* current labels, so a legacy `ui,docs`
/// label reads as `ui` + `docs`. Returns `None` when nothing changes; when the
/// only difference is legacy spelling, returns `new` as the add set so the
/// edit re-writes the yak's labels canonically (see `Farm::update`).
pub fn tag_edit(cur: &[String], new: &[String]) -> Option<(Vec<String>, Vec<String>)> {
    if cur == new {
        return None;
    }
    let cur_n = normalize_tags(cur);
    let add: Vec<String> = new.iter().filter(|l| !cur_n.contains(l)).cloned().collect();
    let remove: Vec<String> = cur_n.iter().filter(|l| !new.contains(l)).cloned().collect();
    if add.is_empty() && remove.is_empty() {
        if cur_n == new {
            // Only legacy spelling differs: re-assert the labels to canonicalize.
            return Some((new.to_vec(), Vec::new()));
        }
        // Same set, different order: not worth a rewrite.
        return None;
    }
    Some((add, remove))
}

#[cfg(test)]
mod task_view_tests {
    use super::*;

    const FILE: &str = "---\nid: y-0001\ntitle: 'A: title'\nstatus: hairy\ntype: task\npriority: 3\n\
        created: '2026-01-01T00:00:00Z'\nupdated: '2026-01-01T00:00:00Z'\ndue: 2026-02-01 # soon\n\
        tags: [a, b]\nassignee: alice\n---\nBody without a blank line or a final newline";

    #[test]
    fn an_untouched_yak_renders_to_the_bytes_it_was_read_from() {
        let t = Task::parse(FILE).unwrap();
        assert_eq!((t.title.as_str(), t.tags.len()), ("A: title", 2));
        assert_eq!(t.render(), FILE);
    }

    #[test]
    fn an_edit_rewrites_only_the_keys_it_changed() {
        let mut t = Task::parse(FILE).unwrap();
        t.status = Status::Shaving;
        t.updated = Some("2026-01-02T00:00:00Z".into());
        assert_eq!(
            t.render(),
            FILE.replace("status: hairy", "status: shaving")
                .replace("updated: '2026-01-01", "updated: '2026-01-02")
        );
        // A flow list stays a flow list; a new key goes after the canonical
        // keys before it, not at the end.
        let mut t = Task::parse(FILE).unwrap();
        t.tags.push("c".into());
        t.parent = Some("y-0000".into());
        assert_eq!(
            t.render(),
            FILE.replace("tags: [a, b]", "tags: [a, b, c]").replace(
                "updated: '2026-01-01T00:00:00Z'\n",
                "updated: '2026-01-01T00:00:00Z'\nparent: y-0000\n"
            )
        );
        // Clearing a list removes its key.
        let mut t = Task::parse(FILE).unwrap();
        t.tags.clear();
        assert_eq!(t.render(), FILE.replace("tags: [a, b]\n", ""));
    }

    #[test]
    fn a_new_yak_is_written_in_canonical_order() {
        let mut t = Task::new("y-0002", "no");
        t.created = Some("2026-01-01T00:00:00Z".into());
        t.verify = Some("cargo test".into());
        t.tags = vec!["x".into()];
        t.depends_on = vec!["y-0001".into()];
        t.fields.set("due", &Value::Plain("2026-02-01".into()));
        t.body = "Desc.".into();
        assert_eq!(
            t.render(),
            "---\nid: y-0002\ntitle: 'no'\nstatus: hairy\ntype: task\npriority: 3\n\
             created: '2026-01-01T00:00:00Z'\ndepends_on:\n- y-0001\ntags:\n- x\n\
             verify: cargo test\ndue: 2026-02-01\n---\n\nDesc.\n"
        );
    }

    #[test]
    fn labels_read_as_tags_and_an_edit_writes_tags() {
        let text = "---\nid: y-1\ntitle: t\nlabels:\n- ui\n---\n";
        let mut t = Task::parse(text).unwrap();
        assert_eq!(t.tags, ["ui"]);
        assert_eq!(t.render(), text, "unchanged, it stays as written");
        t.tags.push("docs".into());
        assert_eq!(
            t.render(),
            "---\nid: y-1\ntitle: t\ntags:\n- ui\n- docs\n---\n"
        );
    }

    #[test]
    fn equality_is_semantic_not_textual() {
        let read = Task::parse(FILE).unwrap();
        let mut built = Task::new("y-0001", "A: title");
        built.created = read.created.clone();
        built.updated = read.updated.clone();
        built.tags = read.tags.clone();
        built.fields = read.extra();
        built.body = read.body.clone();
        assert_eq!(built, read);
        assert_eq!(Task::parse(&built.render()).unwrap(), read);
    }
}

#[cfg(test)]
mod label_tests {
    use super::*;

    fn v(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn normalize_splits_on_commas_and_whitespace() {
        for raw in [
            "foo, bar",
            "foo bar",
            "foo,bar",
            " foo ,, bar ,",
            "foo\tbar\n",
        ] {
            assert_eq!(normalize_tags([raw]), v(&["foo", "bar"]), "input {raw:?}");
        }
    }

    #[test]
    fn normalize_flattens_many_args_and_dedupes_in_order() {
        assert_eq!(normalize_tags(["b,a", "a", "c b", ""]), v(&["b", "a", "c"]));
        assert!(normalize_tags(["", " , "]).is_empty());
        // Idempotent.
        let once = normalize_tags(["x, y z"]);
        assert_eq!(normalize_tags(&once), once);
    }

    #[test]
    fn canonical_label_rejects_commas_and_spaces() {
        assert!(is_canonical_tag("ui"));
        assert!(is_canonical_tag("needs-review"));
        assert!(!is_canonical_tag("ui,docs"));
        assert!(!is_canonical_tag("bug ui"));
        assert!(!is_canonical_tag(""));
    }

    #[test]
    fn tags_display_is_one_style() {
        assert_eq!(tags_display(&["cli", "tui"]), "#cli #tui");
        assert_eq!(tags_display::<&str>(&[]), "");
    }

    #[test]
    fn label_edit_diffs_against_normalized_current() {
        assert_eq!(tag_edit(&v(&["a", "b"]), &v(&["a", "b"])), None);
        assert_eq!(tag_edit(&v(&["a", "b"]), &v(&["b", "a"])), None);
        assert_eq!(
            tag_edit(&v(&["a", "b"]), &v(&["a", "c"])),
            Some((v(&["c"]), v(&["b"])))
        );
        // Legacy `ui,docs` with an unchanged set: re-assert to canonicalize.
        assert_eq!(
            tag_edit(&v(&["ui,docs"]), &v(&["ui", "docs"])),
            Some((v(&["ui", "docs"]), vec![]))
        );
        // Legacy label, dropping one half: remove the normalized piece.
        assert_eq!(
            tag_edit(&v(&["ui,docs"]), &v(&["ui"])),
            Some((vec![], v(&["docs"])))
        );
    }
}
