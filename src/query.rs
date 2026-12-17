//! One query tree over every kind of document (yaks-23c9, design: the farm dok
//! `/doks/design/one-document-model.md`, section 8).
//!
//! A [`Node`] is what `--search`, the shared filter flags, `--where`, `yaks
//! search`, `yaks find`, `list --kind`, `bulk`, `dok query`, `session list`,
//! the TUI `/` and the pickers all compile to, and one evaluator answers it
//! for any [`Subject`] (a yak, a dok, a session note, a source, a TUI row):
//!
//! - **Text** goes through the shared matcher ([`crate::matcher`]): words
//!   ANDed, `"a phrase"` across line breaks, `-word`, `field:word` scopes,
//!   NFC + case + accent folding, identifier-aware tokens. Every frontmatter
//!   key of a document is a text field named by its key, so a search sees
//!   frontmatter (`123` finds `source: .../issues/123`).
//! - **Where** is one field predicate, the `--where key=[op]value` operators
//!   ([`Op`]) over the values a field holds (a scalar is one value, a list its
//!   items). Any frontmatter key works on any kind; a few keys are resolved
//!   the same way for every kind ([`canonical_key`], [`Subject::values`]):
//!   `kind`, `type`, `tags` (also `tag`), `herd`, `path`.
//! - **Rel** is a yak relation (ready, tangled, needs, due, descendant-of)
//!   or a body check (run-on lines). A relation a kind cannot have is false.
//! - `Not`, `And`, `Or` combine them.
//!
//! The shorthand scopes `tag:` `type:` `status:` `kind:` `herd:` `priority:`
//! in a text query compile to the same [`Where`] equality `--where` uses (so
//! `tag:ui` does not find a `ui-design` tag); any other scope (`title:`,
//! `path:`, `source:`, a custom key) is a word match inside that field.
//!
//! It runs by scanning: nothing here reads files or keeps an index. The index
//! (yaks-9bcd) plugs in behind the same tree.

use std::collections::HashSet;

use crate::doks::Dok;
use crate::matcher::{self, Field, Match, Query};
use crate::model::{Status, Task};

/// What kind of document a subject is: the values of `--kind` and `kind:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Yak,
    Dok,
    Session,
    Source,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Yak, Kind::Dok, Kind::Session, Kind::Source];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Yak => "yak",
            Kind::Dok => "dok",
            Kind::Session => "session",
            Kind::Source => "source",
        }
    }

    /// A kind by name, singular or plural, any case (`yak`, `Doks`).
    pub fn parse(s: &str) -> Option<Kind> {
        let s = s.trim().to_ascii_lowercase();
        let s = s.strip_suffix('s').unwrap_or(&s);
        Kind::ALL.into_iter().find(|k| k.name() == s)
    }
}

/// A `--where` operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// `key=x`: some value equals `x`, folded (case, accents, NFC).
    Eq,
    /// `key=!x`: no value equals `x` (a missing field matches).
    Ne,
    /// `key=~x`: some value contains `x`, folded.
    Contains,
    /// `key=<x` and friends: numerically when both sides are numbers,
    /// otherwise as text (so `YYYY-MM-DD` dates order right).
    Lt,
    Le,
    Gt,
    Ge,
    /// `key=`: the field is missing or empty.
    Empty,
    /// Some value starts with `x`, folded: a shorthand scope while typing
    /// (`status:sha` in the TUI). Not part of the `--where` syntax.
    Prefix,
}

/// One field predicate: `key`, an operator, a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Where {
    /// Canonical ([`canonical_key`]).
    pub key: String,
    pub op: Op,
    /// As given (folded at test time for the folding operators).
    pub value: String,
}

impl Where {
    pub fn new(key: &str, op: Op, value: impl Into<String>) -> Where {
        let key = canonical_key(key);
        let mut value = value.into();
        if key == "kind" {
            if let Some(k) = Kind::parse(&value) {
                value = k.name().to_string();
            }
        }
        Where { key, op, value }
    }

    /// `key=value`, the value starting with an optional operator (see
    /// [`Op`]). A dotted key is an error: fields are flat (yaks-dca5).
    pub fn parse(arg: &str) -> Result<Where, String> {
        let Some((key, expr)) = arg.split_once('=') else {
            return Err(format!("--where {arg:?}: expected key=value"));
        };
        check_key(key).map_err(|why| format!("--where {arg:?}: {why}"))?;
        let (op, value) = parse_expr(expr);
        Ok(Where::new(key, op, value))
    }

    /// Whether a field holding `values` (none: missing) passes.
    pub fn test(&self, values: &[String]) -> bool {
        test_values(self.op, &self.value, values)
    }

    /// The predicate as `--where` takes it, `key=[op]value`: what
    /// [`Where::parse`] reads back (a `Prefix`, which has no `--where`
    /// spelling, reads as equality).
    pub fn arg(&self) -> String {
        let op = match self.op {
            Op::Ne => "!",
            Op::Contains => "~",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
            Op::Eq | Op::Empty | Op::Prefix => "",
        };
        format!("{}={op}{}", self.key, self.value)
    }
}

/// Why `key` cannot be a `--where` key, if it cannot.
pub fn check_key(key: &str) -> Result<(), String> {
    if key.contains('.') {
        return Err(format!(
            "`{key}` is a path into a field; fields are flat, so --where tests only top-level keys"
        ));
    }
    if !crate::store::is_meta_key(key) {
        return Err(format!(
            "`{key}` is not a field name (letters, digits, `_` and `-`; not starting with a digit or `-`)"
        ));
    }
    Ok(())
}

/// The operator at the front of a `--where` value, and the rest.
pub fn parse_expr(expr: &str) -> (Op, &str) {
    if expr.is_empty() {
        return (Op::Empty, "");
    }
    for (p, op) in [
        ("<=", Op::Le),
        (">=", Op::Ge),
        ("!", Op::Ne),
        ("~", Op::Contains),
        ("<", Op::Lt),
        (">", Op::Gt),
    ] {
        if let Some(rest) = expr.strip_prefix(p) {
            return (op, rest);
        }
    }
    (Op::Eq, expr)
}

fn fold(s: &str) -> String {
    matcher::normalize(s.trim()).text().to_string()
}

/// The one rule every `--where` test, `dok query --rows` cell test and
/// shorthand flag goes through.
pub fn test_values(op: Op, x: &str, values: &[String]) -> bool {
    use std::cmp::Ordering;
    let any = |f: &dyn Fn(&str) -> bool| values.iter().any(|v| f(v));
    let compare = |ok: fn(Ordering) -> bool| {
        any(&|v| {
            let ord = match (v.trim().parse::<f64>(), x.trim().parse::<f64>()) {
                (Ok(a), Ok(b)) => a.partial_cmp(&b),
                _ => Some(v.cmp(x)),
            };
            ord.is_some_and(ok)
        })
    };
    match op {
        Op::Empty => values.iter().all(|v| v.trim().is_empty()),
        Op::Eq => {
            let x = fold(x);
            any(&|v| fold(v) == x)
        }
        Op::Ne => {
            let x = fold(x);
            !any(&|v| fold(v) == x)
        }
        Op::Contains => {
            let x = fold(x);
            any(&|v| fold(v).contains(&x))
        }
        Op::Prefix => {
            let x = fold(x);
            any(&|v| fold(v).starts_with(&x))
        }
        Op::Lt => compare(Ordering::is_lt),
        Op::Le => compare(Ordering::is_le),
        Op::Gt => compare(Ordering::is_gt),
        Op::Ge => compare(Ordering::is_ge),
    }
}

/// Whether the farm path `path` is `prefix` or lies under it, by whole path
/// segments: `doks` keeps `doks/x.md`, never `dokstuff/x.md`; `doks/topics`
/// keeps `doks/topics/a.md`. A file named without its `.md` matches too
/// (`web/yaks/web-1a2b`). A leading `/` or `./` and a trailing `/` are
/// ignored; an empty prefix keeps everything. The one rule `--path` (the
/// shared filter, `find`, `dok query`) goes through.
pub fn under(path: &str, prefix: &str) -> bool {
    let p = prefix.trim().trim_start_matches("./").trim_matches('/');
    if p.is_empty() {
        return true;
    }
    let path = path.trim_start_matches('/');
    path == p
        || path
            .strip_prefix(p)
            .is_some_and(|rest| rest.starts_with('/'))
        || path.strip_suffix(".md") == Some(p)
}

/// [`under`] any of `prefixes` (none: everything).
pub fn under_any(path: &str, prefixes: &[String]) -> bool {
    prefixes.is_empty() || prefixes.iter().any(|p| under(path, p))
}

/// The one name a field goes by: lowercased, and the aliases folded
/// (`tag`, `label`, `labels` are `tags`; `depends`, `deps` are `depends_on`;
/// `pr` is `prs`).
pub fn canonical_key(key: &str) -> String {
    let k = key.trim().to_ascii_lowercase();
    match k.as_str() {
        "tag" | "label" | "labels" => "tags".into(),
        "depends" | "deps" => "depends_on".into(),
        "pr" => "prs".into(),
        _ => k,
    }
}

/// The scopes that compile to a [`Where`] equality rather than a word match.
const SHORTHAND: [&str; 6] = ["tags", "type", "status", "kind", "herd", "priority"];

/// A yak relation or a body check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rel {
    /// Hairy, with no unresolved dependency and no open question (`next`).
    Ready,
    /// Hairy, with at least one unresolved dependency (`tangled`).
    Tangled,
    /// A `needs` value is set (any kind that has the field).
    Needs,
    /// Due: open with a readable `due:`, or shorn and about to regrow
    /// ([`crate::recur::next_due`]).
    Due,
    /// The description has run-on lines ([`crate::markdown_lint`]).
    RunOn,
    /// The description or a note has a markdown lint finding
    /// ([`crate::markdown_lint::LintFilter`]).
    Lint(crate::markdown_lint::LintFilter),
    /// Inside the descendant set the [`Ctx`] carries (`--parent-of`).
    InScope,
    /// Not a dead yak (every other document passes): the default scope of a
    /// list.
    Live,
    /// The document's farm path is under one of these prefixes ([`under`]):
    /// `--path`.
    Under(Vec<String>),
}

/// A query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    All,
    Text(Query),
    Where(Where),
    Rel(Rel),
    Not(Box<Node>),
    And(Vec<Node>),
    Or(Vec<Node>),
}

/// What relations need from the rest of the farm.
pub struct Ctx<'a> {
    /// Ids that count as a satisfied dependency (shorn or dead).
    pub resolved: &'a HashSet<&'a str>,
    /// The `--parent-of` descendant set, when there is one.
    pub scope: Option<&'a HashSet<String>>,
    /// The shorn yaks that will regrow, for [`Rel::Due`]; empty when the
    /// caller has no clock to ask ([`crate::recur::upcoming`]).
    pub regrows: &'a crate::recur::Regrows,
}

impl Ctx<'_> {
    /// For subjects that are not yaks: no relation can hold.
    pub fn empty() -> Ctx<'static> {
        static EMPTY: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
        static NONE: std::sync::OnceLock<crate::recur::Regrows> = std::sync::OnceLock::new();
        Ctx {
            resolved: EMPTY.get_or_init(HashSet::new),
            scope: None,
            regrows: NONE.get_or_init(Default::default),
        }
    }
}

/// Something a query is asked about.
pub trait Subject {
    /// The values the field `key` (canonical) holds; empty when missing.
    fn values(&self, key: &str) -> Vec<String>;
    /// The named text fields the matcher searches.
    fn text_fields(&self) -> Vec<Field>;
    /// Every piece of text [`Subject::text_fields`] is made of, borrowed, for
    /// a cheap rejection before the fields are built ([`may_match`]);
    /// `None` skips it.
    fn raw_text(&self) -> Option<Vec<&str>> {
        None
    }
    /// The markdown body (for the run-on check).
    fn body(&self) -> &str {
        ""
    }
    /// The yak, when this is one (relations need it).
    fn task(&self) -> Option<&Task> {
        None
    }
}

impl Node {
    pub fn and(parts: Vec<Node>) -> Node {
        let mut parts: Vec<Node> = parts
            .into_iter()
            .flat_map(|p| match p {
                Node::And(v) => v,
                Node::All => Vec::new(),
                p => vec![p],
            })
            .collect();
        match parts.len() {
            0 => Node::All,
            1 => parts.remove(0),
            _ => Node::And(parts),
        }
    }

    pub fn or(mut parts: Vec<Node>) -> Node {
        match parts.len() {
            0 => Node::All,
            1 => parts.remove(0),
            _ => Node::Or(parts),
        }
    }

    /// Any of `values` in field `key` (an empty list is no constraint).
    pub fn any_of<S: AsRef<str>>(key: &str, values: &[S]) -> Node {
        Node::or(
            values
                .iter()
                .map(|v| Node::Where(Where::new(key, Op::Eq, v.as_ref())))
                .collect(),
        )
    }

    pub fn is_all(&self) -> bool {
        *self == Node::All
    }

    /// Whether the subject passes.
    pub fn eval(&self, s: &dyn Subject, cx: &Ctx) -> bool {
        match self {
            Node::All => true,
            Node::Text(q) => {
                s.raw_text().is_none_or(|raw| may_match(q, &raw)) && q.is_match(&s.text_fields())
            }
            Node::Where(w) => w.test(&s.values(&w.key)),
            Node::Rel(r) => rel(r, s, cx),
            Node::Not(n) => !n.eval(s, cx),
            Node::And(v) => v.iter().all(|n| n.eval(s, cx)),
            Node::Or(v) => v.iter().any(|n| n.eval(s, cx)),
        }
    }

    /// The text clause that decides ranking and hits: the positive text leaf
    /// at the top of the tree (a query compiles at most one).
    pub fn text(&self) -> Option<&Query> {
        match self {
            Node::Text(q) => Some(q),
            Node::And(v) => v.iter().find_map(Node::text),
            _ => None,
        }
    }
}

/// Whether `q` may match a document whose text is all in `raw`: false when
/// an ASCII word of a positive clause starts a word in none of it
/// ([`matcher::rough_fold`] says why that is sound). The cheapest test there
/// is, run before a document's fields are built: the TUI asks it of every
/// document of the farm several times per keystroke.
pub fn may_match(q: &Query, raw: &[&str]) -> bool {
    fn words<'q>(q: &'q Query, out: &mut Vec<&'q str>) {
        match q {
            Query::Text(s) | Query::Field { value: s, .. } => {
                out.extend(s.words.iter().map(String::as_str).filter(|w| w.is_ascii()))
            }
            Query::And(v) => v.iter().for_each(|p| words(p, out)),
            Query::Not(_) | Query::All => {}
        }
    }
    let mut need = Vec::new();
    words(q, &mut need);
    if need.is_empty() {
        return true;
    }
    let folded: Vec<String> = raw.iter().map(|t| matcher::rough_fold(t)).collect();
    need.iter()
        .all(|w| folded.iter().any(|f| matcher::starts_a_word(f, w)))
}

fn rel(r: &Rel, s: &dyn Subject, cx: &Ctx) -> bool {
    let unresolved = |t: &Task| {
        t.depends_on
            .iter()
            .any(|d| !cx.resolved.contains(d.as_str()))
    };
    match r {
        // Both imply `status: hairy` here, once, so every caller (`next`,
        // `tangled`, `list --ready`, the TUI chips) agrees.
        Rel::Ready => s
            .task()
            .is_some_and(|t| t.status == Status::Hairy && !unresolved(t) && !t.awaiting_human()),
        Rel::Tangled => s
            .task()
            .is_some_and(|t| t.status == Status::Hairy && unresolved(t)),
        Rel::Needs => s.values("needs").iter().any(|v| !v.trim().is_empty()),
        Rel::Due => s
            .task()
            .is_some_and(|t| crate::recur::next_due(t, cx.regrows).is_some()),
        Rel::RunOn => crate::markdown_lint::has_run_on(s.body()),
        Rel::Lint(l) => l.matches(s.body()),
        Rel::InScope => match (s.task(), cx.scope) {
            (Some(t), Some(scope)) => scope.contains(&t.id),
            _ => false,
        },
        Rel::Live => s.task().is_none_or(|t| t.status != Status::Dead),
        Rel::Under(prefixes) => s.values("path").iter().any(|p| under_any(p, prefixes)),
    }
}

/// Compile a text query (`fix "the crash" -wip tag:tui`). With
/// `prefix_last` the last word is a prefix (as-you-type: the TUI `/` and
/// the pickers). Shorthand scopes become [`Where`] equalities; every other
/// clause is folded into one matcher query, so a document's fields are
/// normalized once per evaluation.
pub fn text(input: &str, prefix_last: bool) -> Node {
    compile(matcher::parse(input, prefix_last))
}

fn compile(q: Query) -> Node {
    let parts = match q {
        Query::All => return Node::All,
        Query::And(parts) => parts,
        other => vec![other],
    };
    let mut wheres = Vec::new();
    let mut words = Vec::new();
    for p in parts {
        match split(p) {
            Ok(n) => wheres.push(n),
            Err(q) => words.push(q),
        }
    }
    match words.len() {
        0 => {}
        1 => wheres.push(Node::Text(words.remove(0))),
        _ => wheres.push(Node::Text(Query::And(words))),
    }
    Node::and(wheres)
}

/// A shorthand scope as a [`Where`] (`Ok`), or the clause for the matcher
/// with its field name made canonical (`Err`).
fn split(q: Query) -> Result<Node, Query> {
    match q {
        Query::Field { name, value } => {
            let key = canonical_key(&name);
            if SHORTHAND.contains(&key.as_str()) {
                let op = if value.prefix { Op::Prefix } else { Op::Eq };
                Ok(Node::Where(Where::new(&key, op, value.raw)))
            } else {
                Err(Query::Field { name: key, value })
            }
        }
        Query::Not(inner) => match split(*inner) {
            Ok(n) => Ok(Node::Not(Box::new(n))),
            Err(q) => Err(Query::Not(Box::new(q))),
        },
        other => Err(other),
    }
}

/// How strongly a match ranks: an identifier prefix (`yaks-23`, `doks/de`)
/// first, then hits weighted by field (title 4, tags 3, id and path 2,
/// anything else 1). A stand-in for BM25 until the index lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rank {
    pub id_prefix: bool,
    pub score: u32,
}

impl Rank {
    pub fn of(m: &Match, fields: &[Field]) -> Rank {
        let score = m
            .hits
            .iter()
            .map(|h| match fields[h.field].name.as_str() {
                "title" => 4,
                "tags" => 3,
                "id" | "path" => 2,
                _ => 1,
            })
            .sum();
        Rank {
            id_prefix: m.id_prefix,
            score,
        }
    }
}

/// The rank of `s` under `node`'s text clause (the default rank when it has
/// none, or does not match).
pub fn rank(node: &Node, s: &dyn Subject) -> Rank {
    let Some(q) = node.text() else {
        return Rank::default();
    };
    let fields = s.text_fields();
    q.matches(&fields)
        .map(|m| Rank::of(&m, &fields))
        .unwrap_or_default()
}

impl Default for Rank {
    fn default() -> Rank {
        Rank {
            id_prefix: false,
            score: 0,
        }
    }
}

// ------------------------------------------------------------ subjects

/// A frontmatter value as the strings a test reads: a scalar is one, a list
/// its scalar items, a map or null nothing.
fn value_strings(v: Option<crate::fields::Value>) -> Vec<String> {
    use crate::fields::Value;
    match v {
        Some(Value::Plain(s) | Value::Str(s)) => vec![s],
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|i| i.as_str().map(String::from))
            .collect(),
        _ => Vec::new(),
    }
}

fn opt(v: &Option<String>) -> Vec<String> {
    v.iter().cloned().collect()
}

/// The farm-relative directory of a yak's attachments.
pub fn yak_dir(id: &str) -> String {
    crate::store::yak_rel_dir(id)
}

/// The farm-relative path of a yak's file.
pub fn yak_path(id: &str) -> String {
    crate::store::yak_rel(id)
}

impl Subject for Task {
    fn values(&self, key: &str) -> Vec<String> {
        match key {
            "kind" => vec![Kind::Yak.name().into()],
            "path" => vec![yak_path(&self.id)],
            "herd" => vec![crate::store::herd_of(&self.id).to_string()],
            "id" => vec![self.id.clone()],
            "title" => vec![self.title.clone()],
            "status" => vec![self.status.as_str().into()],
            "type" => vec![self.kind.clone()],
            "priority" => vec![self.priority.to_string()],
            "created" => opt(&self.created),
            "parent" => opt(&self.parent),
            "depends_on" => self.depends_on.clone(),
            "tags" => self.tags.clone(),
            "source" => opt(&self.source),
            "prs" => self.prs.clone(),
            "needs" => opt(&self.needs),
            "verify" => opt(&self.verify),
            other => value_strings(self.doc.fields.get(other)),
        }
    }

    fn text_fields(&self) -> Vec<Field> {
        let mut f = vec![
            Field::id("id", self.id.clone()),
            Field::new("title", self.title.clone()),
        ];
        f.extend(self.tags.iter().map(|t| Field::new("tags", t.clone())));
        f.push(Field::new("status", self.status.as_str()));
        f.push(Field::new("type", self.kind.clone()));
        for (k, v) in [
            ("parent", &self.parent),
            ("source", &self.source),
            ("needs", &self.needs),
            ("verify", &self.verify),
        ] {
            if let Some(v) = v {
                f.push(Field::new(k, v.clone()));
            }
        }
        f.extend(
            self.depends_on
                .iter()
                .map(|d| Field::new("depends_on", d.clone())),
        );
        f.extend(self.prs.iter().map(|p| Field::new("prs", p.clone())));
        for (k, v) in self.extra().iter() {
            for s in value_strings(v) {
                f.push(Field::new(canonical_key(k), s));
            }
        }
        f.push(Field::id("path", yak_path(&self.id)));
        f.push(Field::new("body", self.doc.body.clone()));
        f
    }

    fn raw_text(&self) -> Option<Vec<&str>> {
        let mut v = vec![
            self.id.as_str(),
            self.title.as_str(),
            self.kind.as_str(),
            self.status.as_str(),
        ];
        v.extend(self.tags.iter().map(String::as_str));
        v.extend(self.depends_on.iter().map(String::as_str));
        v.extend(self.prs.iter().map(String::as_str));
        for o in [&self.parent, &self.source, &self.needs, &self.verify] {
            v.extend(o.as_deref());
        }
        // The other keys' lines (built-ins there may be stale; the typed
        // fields above are the truth for those, and both are here).
        v.extend(self.doc.fields.lines());
        v.push(&self.doc.body);
        Some(v)
    }

    fn body(&self) -> &str {
        &self.doc.body
    }

    fn task(&self) -> Option<&Task> {
        Some(self)
    }
}

/// A document that is not a yak: a dok, a session note or a source's file,
/// each read as a [`Dok`].
#[derive(Debug, Clone)]
pub struct Doc {
    pub kind: Kind,
    pub dok: Dok,
}

impl Subject for Doc {
    fn values(&self, key: &str) -> Vec<String> {
        match key {
            "kind" => vec![self.kind.name().into()],
            "path" => vec![self.dok.path.clone()],
            "herd" => self.dok.herd().map(String::from).into_iter().collect(),
            "type" => vec![self.dok.kind()],
            "tags" => self.dok.tags(),
            other => value_strings(self.dok.fields.get(other)),
        }
    }

    fn text_fields(&self) -> Vec<Field> {
        let mut f = vec![
            Field::id("path", self.dok.path.clone()),
            Field::new("title", self.dok.title()),
            Field::new("type", self.dok.kind()),
            Field::new("kind", self.kind.name()),
        ];
        f.extend(self.dok.tags().into_iter().map(|t| Field::new("tags", t)));
        for (k, v) in self.dok.fields.iter() {
            if matches!(k, "title" | "type" | "tags") {
                continue;
            }
            for s in value_strings(v) {
                f.push(Field::new(canonical_key(k), s));
            }
        }
        f.push(Field::new("body", self.dok.body.clone()));
        f
    }

    fn raw_text(&self) -> Option<Vec<&str>> {
        let mut v = vec![self.dok.path.as_str(), self.kind.name(), "note"];
        v.extend(self.dok.fields.lines());
        v.push(&self.dok.body);
        Some(v)
    }

    fn body(&self) -> &str {
        &self.dok.body
    }
}

/// Every document of the given kinds but yaks, in kind order then path order:
/// doks, session notes, sources' files.
/// Files `skip` names (farm-relative path) are not read: a caller that knows
/// from the index ([`crate::index::lookup`]) that they cannot match.
pub fn load_docs(
    root: &std::path::Path,
    kinds: &[Kind],
    skip: &dyn Fn(&str) -> bool,
) -> anyhow::Result<Vec<Doc>> {
    use anyhow::Context;
    let read = |rel: &str| -> anyhow::Result<Dok> {
        let path = root.join(rel);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        Ok(Dok::parse(rel, &text))
    };
    let mut out = Vec::new();
    if kinds.contains(&Kind::Dok) {
        for rel in crate::doks::dok_paths(root).iter().filter(|p| !skip(p)) {
            out.push(Doc {
                kind: Kind::Dok,
                dok: read(rel)?,
            });
        }
    }
    if kinds.contains(&Kind::Session) {
        for rel in crate::sessions::paths(root).iter().filter(|p| !skip(p)) {
            out.push(Doc {
                kind: Kind::Session,
                dok: read(rel)?,
            });
        }
    }
    if kinds.contains(&Kind::Source) {
        for s in crate::sources::list(root) {
            let rel = crate::sources::source_file(&s.dir);
            if skip(&rel) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(root.join(&rel)) {
                out.push(Doc {
                    kind: Kind::Source,
                    dok: Dok::parse(&rel, &text),
                });
            }
        }
    }
    Ok(out)
}

/// A subject built from loose parts: a TUI row that is not a yak (a document
/// entry, a shed, a starred place).
pub struct Loose {
    pub kind: Kind,
    /// `(canonical key, values)`.
    pub values: Vec<(&'static str, Vec<String>)>,
    pub fields: Vec<Field>,
}

impl Subject for Loose {
    fn values(&self, key: &str) -> Vec<String> {
        if key == "kind" {
            return vec![self.kind.name().into()];
        }
        self.values
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }

    fn text_fields(&self) -> Vec<Field> {
        self.fields.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yak(id: &str, title: &str) -> Task {
        Task::new(id, title)
    }

    fn ok(node: &Node, s: &dyn Subject) -> bool {
        node.eval(s, &Ctx::empty())
    }

    fn w(arg: &str) -> Node {
        Node::Where(Where::parse(arg).unwrap())
    }

    fn dok(path: &str, text: &str) -> Doc {
        Doc {
            kind: Kind::Dok,
            dok: Dok::parse(path, text),
        }
    }

    fn vals(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    // -- operators ---------------------------------------------------------

    #[test]
    fn where_parses_every_operator() {
        for (arg, op, v) in [
            ("k=x", Op::Eq, "x"),
            ("k=!x", Op::Ne, "x"),
            ("k=~x", Op::Contains, "x"),
            ("k=<x", Op::Lt, "x"),
            ("k=<=x", Op::Le, "x"),
            ("k=>x", Op::Gt, "x"),
            ("k=>=x", Op::Ge, "x"),
            ("k=", Op::Empty, ""),
            ("k==x", Op::Eq, "=x"),
        ] {
            let got = Where::parse(arg).unwrap();
            assert_eq!((got.op, got.value.as_str()), (op, v), "{arg}");
        }
    }

    #[test]
    fn a_dotted_or_bad_key_is_an_error() {
        let e = Where::parse("engagement.coop_pct=>90").unwrap_err();
        assert!(e.contains("fields are flat"), "{e}");
        assert!(Where::parse("=x").is_err());
        assert!(Where::parse("1a=x").is_err());
        assert!(Where::parse("novalue").unwrap_err().contains("key=value"));
    }

    #[test]
    fn eq_and_ne_fold_case_and_accents() {
        assert!(test_values(Op::Eq, "TUI", &vals(&["tui"])));
        assert!(test_values(Op::Eq, "cafe", &vals(&["Café"])));
        assert!(!test_values(Op::Eq, "b", &vals(&["ab"])));
        assert!(!test_values(Op::Ne, "TUI", &vals(&["cli", "tui"])));
        assert!(test_values(Op::Ne, "x", &[]), "missing passes !=");
    }

    #[test]
    fn contains_folds_and_reads_any_item() {
        assert!(test_values(Op::Contains, "heat", &vals(&["Heat Pump"])));
        assert!(test_values(Op::Contains, "PUMP", &vals(&["x", "pump"])));
        assert!(test_values(Op::Contains, "resume", &vals(&["Résumé"])));
        assert!(!test_values(Op::Contains, "x", &[]));
    }

    #[test]
    fn compare_is_numeric_for_numbers_and_textual_for_dates() {
        assert!(test_values(Op::Lt, "10", &vals(&["9"])));
        assert!(!test_values(Op::Gt, "10", &vals(&["9"])));
        assert!(test_values(Op::Ge, "10.5", &vals(&["10.5"])));
        assert!(test_values(Op::Le, "10.50", &vals(&["10.5"])));
        assert!(test_values(Op::Lt, "2026-12-01", &vals(&["2026-11-30"])));
        assert!(!test_values(Op::Lt, "2026-12-01", &vals(&["2026-12-01"])));
        assert!(test_values(Op::Le, "2026-12-01", &vals(&["2026-12-01"])));
        assert!(!test_values(Op::Gt, "1", &[]), "missing never compares");
    }

    #[test]
    fn empty_means_missing_or_blank() {
        assert!(test_values(Op::Empty, "", &[]));
        assert!(test_values(Op::Empty, "", &vals(&[" "])));
        assert!(!test_values(Op::Empty, "", &vals(&["", "x"])));
    }

    #[test]
    fn prefix_is_for_typing_only() {
        assert!(test_values(Op::Prefix, "sha", &vals(&["shaving"])));
        assert!(!test_values(Op::Prefix, "ving", &vals(&["shaving"])));
    }

    // -- keys on every kind -------------------------------------------------

    #[test]
    fn where_reads_typed_yak_fields_and_any_frontmatter_key() {
        let mut t = yak("web-1a2b", "Fix login");
        t.priority = 1;
        t.tags = vec!["ui".into(), "auth".into()];
        t.depends_on = vec!["web-0001".into()];
        t.doc
            .fields
            .set("due", &crate::fields::Value::Plain("2026-12-01".into()));
        assert!(ok(&w("priority=<2"), &t));
        assert!(ok(&w("tag=UI"), &t), "tag is tags, folded");
        assert!(ok(&w("labels=auth"), &t));
        assert!(ok(&w("deps=web-0001"), &t));
        assert!(ok(&w("due=<2027-01-01"), &t));
        assert!(ok(&w("herd=web"), &t));
        assert!(ok(&w("kind=yaks"), &t), "a plural kind is the kind");
        assert!(ok(&w("path=web/yaks/1a/web-1a2b.md"), &t));
        assert!(ok(&w("status=hairy"), &t));
        assert!(ok(&w("verify="), &t));
        assert!(!ok(&w("status=shorn"), &t));
    }

    #[test]
    fn where_reads_dok_fields_with_its_defaults() {
        let d = dok(
            "doks/a.md",
            "---\ntype: appliance\ntitle: A\nrenews: 2026-11-30\ntags: [home, hvac]\n---\n",
        );
        assert!(ok(&w("renews=<2026-12-01"), &d));
        assert!(ok(&w("type=~appl"), &d));
        assert!(ok(&w("tags=!old"), &d));
        assert!(ok(&w("reviewed="), &d));
        assert!(ok(&w("kind=dok"), &d));
        assert!(!ok(&w("kind=yak"), &d));
        let note = dok("doks/b.md", "no frontmatter");
        assert!(ok(&w("type=note"), &note), "no type: reads as note");
    }

    #[test]
    fn a_map_field_matches_nothing_rather_than_erroring() {
        let d = dok("doks/c.md", "---\ntitle: C\nengagement:\n  coop: 93\n---\n");
        assert!(!ok(&w("engagement=~coop"), &d));
        assert!(ok(&w("engagement="), &d), "a map has no scalar value");
    }

    // -- relations ------------------------------------------------------------

    #[test]
    fn relations_need_a_yak_and_the_farm() {
        let mut a = yak("x-0001", "a");
        a.depends_on = vec!["x-0002".into()];
        let resolved: HashSet<&str> = ["x-0002"].into_iter().collect();
        let none: HashSet<&str> = HashSet::new();
        let ready = Node::Rel(Rel::Ready);
        let tangled = Node::Rel(Rel::Tangled);
        let cx = Ctx {
            resolved: &resolved,
            scope: None,
            regrows: &Default::default(),
        };
        assert!(ready.eval(&a, &cx) && !tangled.eval(&a, &cx));
        let cx = Ctx {
            resolved: &none,
            scope: None,
            regrows: &Default::default(),
        };
        assert!(!ready.eval(&a, &cx) && tangled.eval(&a, &cx));
        a.needs = Some("human".into());
        assert!(!ready.eval(
            &a,
            &Ctx {
                resolved: &resolved,
                scope: None,
                regrows: &Default::default()
            }
        ));
        assert!(ok(&Node::Rel(Rel::Needs), &a));
        // A dok has no dependencies: neither ready nor tangled.
        let d = dok("doks/a.md", "---\ntitle: A\nneeds: human\n---\n");
        assert!(!ok(&ready, &d) && !ok(&tangled, &d));
        assert!(
            ok(&Node::Rel(Rel::Needs), &d),
            "needs is a field any kind may have"
        );
        assert!(ok(&Node::Rel(Rel::Live), &d));
        let scope: HashSet<String> = ["x-0001".to_string()].into_iter().collect();
        let cx = Ctx {
            resolved: &none,
            scope: Some(&scope),
            regrows: &Default::default(),
        };
        assert!(Node::Rel(Rel::InScope).eval(&a, &cx));
        assert!(!Node::Rel(Rel::InScope).eval(&d, &cx));
        a.status = Status::Dead;
        assert!(!ok(&Node::Rel(Rel::Live), &a));
    }

    #[test]
    fn run_on_reads_the_body_of_any_kind() {
        let d = dok("doks/a.md", "---\ntitle: A\n---\n\none\ntwo\n");
        assert!(ok(&Node::Rel(Rel::RunOn), &d));
        let d = dok("doks/a.md", "---\ntitle: A\n---\n\none\n\ntwo\n");
        assert!(!ok(&Node::Rel(Rel::RunOn), &d));
    }

    // -- text ---------------------------------------------------------------------

    #[test]
    fn text_sees_frontmatter_and_folds() {
        let mut t = yak("web-1a2b", "Café menu");
        t.source = Some("https://github.com/o/r/issues/123".into());
        t.doc.body = "The renderer panics when the\nnew row wraps.".into();
        assert!(ok(&text("cafe", false), &t));
        assert!(ok(&text("123", false), &t), "source: is searched");
        assert!(ok(&text("source:123", false), &t));
        assert!(!ok(&text("title:123", false), &t));
        assert!(
            ok(&text("\"when the new row\"", false), &t),
            "phrase across a line break"
        );
        assert!(
            !ok(&text("enderer", false), &t),
            "no matching inside a word"
        );
        assert!(ok(&text("rend", true), &t), "the last word as a prefix");
        assert!(!ok(&text("menu -cafe", false), &t));
    }

    #[test]
    fn shorthand_scopes_are_where_equalities() {
        let mut t = yak("web-1a2b", "x");
        t.tags = vec!["ui-design".into(), "TUI".into()];
        assert!(ok(&text("tag:tui", false), &t), "tags fold");
        assert!(
            !ok(&text("tag:ui", false), &t),
            "a tag is equal, not a word of one"
        );
        assert!(ok(&text("tag:ui-design", false), &t));
        assert!(ok(
            &text("status:hairy kind:yak herd:web type:task priority:3", false),
            &t
        ));
        assert!(ok(&text("status:hai", true), &t), "a prefix while typing");
        assert!(!ok(&text("status:hai", false), &t));
        assert!(ok(&text("-status:shorn", false), &t));
        assert_eq!(
            text("tag:x", false),
            Node::Where(Where::new("tags", Op::Eq, "x"))
        );
    }

    #[test]
    fn text_clauses_compile_to_one_matcher_query() {
        let n = text("fix crash -wip title:x status:hairy", false);
        let Node::And(parts) = &n else {
            panic!("{n:?}")
        };
        assert_eq!(parts.len(), 2, "{parts:?}");
        assert!(matches!(parts[0], Node::Where(_)));
        assert!(matches!(parts[1], Node::Text(Query::And(ref v)) if v.len() == 4));
        assert!(text("?!", false).is_all());
    }

    #[test]
    fn text_works_on_every_kind() {
        let d = dok(
            "doks/design/heat.md",
            "---\ntype: topic\ntitle: Heat pumps\nvendor: Mitsubishi\n---\n\nSee issues/123.\n",
        );
        assert!(ok(&text("mitsubishi", false), &d), "any frontmatter key");
        assert!(ok(&text("vendor:mitsubishi", false), &d));
        assert!(ok(&text("type:topic kind:dok", false), &d));
        assert!(ok(&text("path:doks/design", false), &d));
        assert!(ok(&text("issues/123", false), &d));
        let mut s = d.clone();
        s.kind = Kind::Session;
        assert!(ok(&text("kind:session", false), &s));
        assert!(!ok(&text("kind:dok", false), &s));
    }

    #[test]
    fn rank_puts_id_prefixes_then_title_hits_first() {
        let a = yak("yaks-23c9", "something else");
        let mut b = yak("yaks-0001", "search ranking");
        b.doc.body = "mentions yaks-23c9".into();
        let n = text("yaks-23", true);
        assert!(rank(&n, &a) > rank(&n, &b));
        let n = text("ranking", false);
        let mut c = yak("yaks-0002", "other");
        c.doc.body = "ranking".into();
        assert!(
            rank(&n, &b) > rank(&n, &c),
            "a title hit outranks a body hit"
        );
    }

    #[test]
    fn kind_names_parse_singular_or_plural() {
        assert_eq!(Kind::parse("Yaks"), Some(Kind::Yak));
        assert_eq!(Kind::parse("session"), Some(Kind::Session));
        assert_eq!(Kind::parse("sources"), Some(Kind::Source));
        assert_eq!(Kind::parse("bug"), None);
    }
}

#[cfg(test)]
mod bench {
    use super::*;

    /// `cargo test --release query::bench -- --ignored --nocapture` with
    /// `YAKS_BENCH_FARM` set: per-document cost of a text query.
    #[test]
    #[ignore]
    fn text_query_cost() {
        let Ok(root) = std::env::var("YAKS_BENCH_FARM") else {
            return;
        };
        let root = std::path::PathBuf::from(root);
        let tasks = crate::store::load(
            &root,
            &[Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead],
        )
        .unwrap();
        for q in ["zzzqqq", "m", "matcher", "query tree"] {
            let n = text(q, true);
            let t0 = std::time::Instant::now();
            let hits = tasks.iter().filter(|t| n.eval(*t, &Ctx::empty())).count();
            let dt = t0.elapsed();
            let t1 = std::time::Instant::now();
            let raw = tasks
                .iter()
                .filter(|t| {
                    t.raw_text()
                        .is_some_and(|r| may_match(n.text().unwrap(), &r))
                })
                .count();
            let dr = t1.elapsed();
            eprintln!("{q:12} eval {hits:4} in {dt:?}; may_match {raw:4} in {dr:?}");
        }
        let docs = load_docs(&root, &[Kind::Dok, Kind::Session, Kind::Source], &|_| false).unwrap();
        for q in ["zzzqqq", "m", "matcher"] {
            let n = text(q, true);
            let t0 = std::time::Instant::now();
            let hits = docs.iter().filter(|d| n.eval(*d, &Ctx::empty())).count();
            eprintln!(
                "docs {q:12} eval {hits:4}/{} in {:?}",
                docs.len(),
                t0.elapsed()
            );
        }
    }
}
