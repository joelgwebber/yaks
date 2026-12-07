//! The farm's git merge driver (yaks-4a53, yaks-4c8c): merges three versions
//! of one farm document so its fields always stay well formed.
//!
//! - A yak (a file under `<herd>/yaks/`) merges field by field ([`merge`]).
//! - Any other farm markdown file (a dok, a source's text) merges its
//!   frontmatter by the same field rule and its body as text
//!   ([`merge_document`]).
//! - Prose (a yak's description, a dok body) merges with `git merge-file`;
//!   when both sides changed the same lines, the conflict markers stay in the
//!   prose and the merge still succeeds, so the farm stays readable and a
//!   human or agent resolves the text afterwards (`yaks conflicts` lists such
//!   files, and doctor reports them).
//!
//! `merge=union` merges two concurrent notes on one yak without a conflict but
//! leaves two `updated:` lines (an invalid file); a text merge of the
//! frontmatter conflicts on any shared line. This driver merges the parsed yak
//! instead, field by field (see [`merge`]), and a scalar both sides changed
//! differently never fails the merge: ours is kept and the other side's value
//! is recorded in an attributed note, so the farm stays valid and a human
//! resolves at leisure.
//!
//! Registered per repository by [`ensure_registered`] (a `.gitattributes` rule
//! plus `merge.yaks.driver` config) and invoked by git as
//! `yaks merge-driver %O %A %B %P`, which is [`run`].

use crate::fields::{Fields, Value};
use crate::model::Task;
use crate::store::{self, NoteEntry};
use anyhow::{Context, Result, bail};
use std::path::Path;

/// The actor of the note a merge conflict is recorded under.
const ACTOR: &str = "merge-driver";

/// The `.gitattributes` line routing farm markdown files to the driver, for a
/// farm whose files sit under `prefix` in the repository (`".yaks/"`, or `""`
/// at the branch root: [`crate::store::FarmGit::prefix`]).
pub fn attr_line(prefix: &str) -> String {
    format!("{prefix}**/*.md merge=yaks")
}

/// The result of merging three versions of one yak file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    /// The merged file text: a valid yak, never conflict markers.
    pub text: String,
    /// The fields both sides changed differently (ours kept, the other side
    /// recorded in a `merge-driver` note appended to `text`). Empty for a clean
    /// merge.
    pub conflicts: Vec<String>,
}

/// What the three-way rule did with one value.
fn three<T: PartialEq + Clone>(base: &T, ours: &T, theirs: &T) -> (T, bool) {
    if ours == theirs || theirs == base {
        (ours.clone(), false)
    } else if ours == base {
        (theirs.clone(), false)
    } else {
        (ours.clone(), true)
    }
}

/// Items of `ours` and `theirs`, minus what either side removed from `base`:
/// `base` ∪ each side's additions − each side's removals. Ours' order first.
fn merge_list<T: PartialEq + Clone>(base: &[T], ours: &[T], theirs: &[T]) -> Vec<T> {
    let mut out: Vec<T> = ours
        .iter()
        .filter(|x| !(base.contains(x) && !theirs.contains(x)))
        .cloned()
        .collect();
    for x in theirs {
        if !ours.contains(x) && !base.contains(x) && !out.contains(x) {
            out.push(x.clone());
        }
    }
    out
}

/// The merged note log: the union of both sides' entries, deduped by exact
/// entry, ordered by timestamp (stable: ours first on a tie); an entry in
/// `base` that either side dropped stays dropped. The one rule for every kind
/// with the notes capability.
fn union_notes(base: &[NoteEntry], ours: &[NoteEntry], theirs: &[NoteEntry]) -> Vec<NoteEntry> {
    let mut notes: Vec<NoteEntry> = ours.to_vec();
    for n in theirs {
        if !ours.contains(n) {
            notes.push(n.clone());
        }
    }
    notes.retain(|n| !(base.contains(n) && !(ours.contains(n) && theirs.contains(n))));
    notes.sort_by(|a, b| a.ts.cmp(&b.ts));
    notes
}

/// The body of a merged document: `desc` (the text before the notes) and
/// `notes`, in one shape (the new one when any side has it).
fn rebuild_body(desc: String, notes: &[NoteEntry], bodies: [&str; 3]) -> String {
    let shape = if bodies
        .iter()
        .any(|b| store::body_shape(b) == Some(store::NoteShape::New))
    {
        store::NoteShape::New
    } else {
        store::NoteShape::Old
    };
    let mut body = desc;
    for n in notes {
        body = store::append_entry_in(shape, &body, n);
    }
    body
}

/// One frontmatter key both sides changed differently: ours was kept.
#[derive(Debug, Clone)]
struct FieldClash {
    key: String,
    /// Each side's raw text for the key (`None`: that side removed it).
    ours: Option<String>,
    theirs: Option<String>,
}

/// A key's raw text shown as its value on one line, for a message: a
/// scalar's text, else the lines after the colon joined.
fn show_raw(v: &Option<String>) -> String {
    if let Some(s) = v
        .as_deref()
        .and_then(crate::fields::parse_raw)
        .and_then(|v| v.as_str().map(String::from))
    {
        return s;
    }
    match v {
        Some(l) => l
            .lines()
            .map(|s| s.trim())
            .collect::<Vec<_>>()
            .join(" ")
            .splitn(2, ':')
            .nth(1)
            .unwrap_or("")
            .trim()
            .to_string(),
        None => "(none)".to_string(),
    }
}

/// The list a key's raw text holds, when it holds one.
fn as_list(raw: &Option<String>) -> Option<Vec<Value>> {
    match crate::fields::parse_raw(raw.as_ref()?)? {
        Value::List(items) => Some(items),
        _ => None,
    }
}

/// Two raw entries that hold the same value (or the same text). A scalar is
/// its text, however it is quoted (`A yak` and `'A yak'` are the same).
fn same_value(a: &Option<String>, b: &Option<String>) -> bool {
    fn unquoted(v: Value) -> Value {
        match v {
            Value::Str(s) => Value::Plain(s),
            Value::List(items) => Value::List(items.into_iter().map(unquoted).collect()),
            Value::Map(e) => Value::Map(e.into_iter().map(|(k, v)| (k, unquoted(v))).collect()),
            other => other,
        }
    }
    let value = |s: &str| crate::fields::parse_raw(s).map(unquoted);
    match (a, b) {
        (Some(a), Some(b)) => a == b || value(a).is_some_and(|v| value(b) == Some(v)),
        (None, None) => true,
        _ => false,
    }
}

/// Merge frontmatter fields, the one rule for a yak's fields and a
/// dok's frontmatter. Starts from ours (so its comments and order stay) and,
/// key by key: the side that changed a key wins (a removal included); a list
/// both sides changed merges as a set (`base` plus each side's additions minus
/// each side's removals); any other value both sides changed differently keeps
/// ours and is returned as a clash. Keys only theirs added go at the end.
/// `skip` keys are left as ours has them (the caller merges them).
fn merge_fields(b: &Fields, o: &Fields, t: &Fields, skip: &[&str]) -> (Fields, Vec<FieldClash>) {
    let raw = |f: &Fields, k: &str| f.raw(k).map(String::from);
    let mut keys: Vec<String> = o.keys().map(String::from).collect();
    for k in t.keys() {
        if !keys.iter().any(|x| x == k) {
            keys.push(k.to_string());
        }
    }
    // A key both sides removed is gone from both; nothing to visit.
    let mut out = o.clone();
    let mut clashes = Vec::new();
    for k in keys.iter().filter(|k| !skip.contains(&k.as_str())) {
        let (bv, ov, tv) = (raw(b, k), raw(o, k), raw(t, k));
        // The three-way rule over values: a side that only rewrote a value's
        // text (requoted it, a flow list as a block) did not change it. The
        // side that changed it gives its text; otherwise ours' text stays.
        let ours_changed = !same_value(&bv, &ov);
        let theirs_changed = !same_value(&bv, &tv);
        let clash = ours_changed && theirs_changed && !same_value(&ov, &tv);
        let mut v = if theirs_changed && !ours_changed {
            tv.clone()
        } else {
            ov.clone()
        };
        if clash {
            // A side without the key holds the empty list (a yak drops an
            // emptied `tags:` or `prs:` key), when the others hold lists.
            let list = |v: &Option<String>| match v {
                None => Some(Vec::new()),
                some => as_list(some),
            };
            let (bl, ol, tl) = (list(&bv), list(&ov), list(&tv));
            let any_list = [&bv, &ov, &tv]
                .iter()
                .any(|v| v.is_some() && as_list(v).is_some());
            match (ol, tl) {
                (Some(ol), Some(tl)) if bl.is_some() && any_list => {
                    let merged = merge_list(&bl.unwrap_or_default(), &ol, &tl);
                    let flow = ov.as_ref().is_some_and(|l| !l.contains('\n'));
                    let mut f = Fields::default();
                    if flow {
                        f.set_flow(k, &Value::List(merged));
                    } else {
                        f.set(k, &Value::List(merged));
                    }
                    v = f.raw(k).map(String::from);
                }
                _ => clashes.push(FieldClash {
                    key: k.clone(),
                    ours: ov.clone(),
                    theirs: tv.clone(),
                }),
            }
        }
        match v {
            Some(lines) => out.set_raw(k, lines),
            None => {
                out.remove(k);
            }
        }
    }
    (out, clashes)
}

/// Labels on the conflict markers [`merge_text`] leaves.
const HERE: &str = "here";
const THERE: &str = "other side";

/// Three-way merge of prose with `git merge-file`. Returns the merged text and
/// whether it holds conflict markers (both sides changed the same lines; each
/// side's version is kept between `<<<<<<< here` and `>>>>>>> other side`).
/// `None` when git cannot merge them (binary content, git missing).
pub fn merge_text(base: &str, ours: &str, theirs: &str) -> Option<(String, bool)> {
    if ours == theirs || theirs == base {
        return Some((ours.to_string(), false));
    }
    if ours == base {
        return Some((theirs.to_string(), false));
    }
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("yaks-merge-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let write = |name: &str, text: &str| -> Option<std::path::PathBuf> {
        let p = dir.join(name);
        std::fs::write(&p, text).ok()?;
        Some(p)
    };
    let result = (|| {
        let (o, b, t) = (
            write("ours", ours)?,
            write("base", base)?,
            write("theirs", theirs)?,
        );
        let out = crate::git::command(crate::git::Env::Inherit)
            .args(["merge-file", "-p", "-L", HERE, "-L", "base", "-L", THERE])
            .args([&o, &b, &t])
            .output()
            .ok()?;
        // Exit status: 0 clean, the number of conflicts (capped at 127), or
        // negative (shown as 128 and up) on an error.
        let code = out.status.code()?;
        if !(0..128).contains(&code) {
            return None;
        }
        Some((String::from_utf8(out.stdout).ok()?, code > 0))
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// Merge two edits of a description (text with no trailing newline).
fn merge_description(base: &str, ours: &str, theirs: &str) -> Option<(String, bool)> {
    let nl = |s: &str| {
        if s.is_empty() {
            String::new()
        } else {
            format!("{s}\n")
        }
    };
    let (text, conflict) = merge_text(&nl(base), &nl(ours), &nl(theirs))?;
    Some((text.trim_end().to_string(), conflict))
}

/// Merge `ours` and `theirs`, two edits of `base`, into one valid yak file.
///
/// - Notes: the union of both sides' entries, deduped by exact entry, ordered
///   by timestamp (stable: ours first on a tie); an entry in `base` that either
///   side dropped stays dropped.
/// - Description: merged as text ([`merge_text`]); lines both sides changed
///   are kept from each between conflict markers.
/// - `updated`: the later of the two. `tags`, `depends_on`, `prs`: `base` plus each
///   side's additions minus each side's removals.
/// - Every other field (title, status, type, priority, parent, source, needs,
///   verify, created, other keys): the side that changed it wins; both
///   differently: ours kept. A list in another key merges like `tags`.
///
/// Each conflict is one line of a single `merge-driver` note appended to the
/// merged yak, so nothing is lost silently. An empty `base` (both sides added
/// the file) is the empty yak. When any input is not a yak the result is
/// `ours` unchanged (what [`run`] reports as a git conflict instead).
#[allow(dead_code)] // the pure core; `run` is what the command calls
pub fn merge(base: &str, ours: &str, theirs: &str) -> Merged {
    try_merge(base, ours, theirs).unwrap_or_else(|| Merged {
        text: ours.to_string(),
        conflicts: Vec::new(),
    })
}

fn parse(text: &str) -> Option<Task> {
    crate::model::Task::parse(text)
}

/// Whether both sides added this path (an empty base) as yaks with different
/// `created:` stamps: two yaks that drew the same id on two machines, which
/// must not become one file (yaks-0b10). `yaks sync` renames one before it
/// rebases; this is the net under a plain `git pull`.
fn two_yaks_one_id(base: &str, ours: &str, theirs: &str) -> bool {
    base.trim().is_empty()
        && matches!((parse(ours), parse(theirs)), (Some(o), Some(t)) if o.created != t.created)
}

fn try_merge(base: &str, ours: &str, theirs: &str) -> Option<Merged> {
    if two_yaks_one_id(base, ours, theirs) {
        return None;
    }
    let o = parse(ours)?;
    let t = parse(theirs)?;
    // Both sides adding the file hands us an empty base: nothing in common.
    let b = if base.trim().is_empty() {
        crate::document::Document::default()
    } else {
        parse(base)?.doc
    };

    // Every frontmatter key, built-in or not, by the one field rule;
    // `updated:` (retired at schema 11, so only in a file from before the
    // migration) is the later of the two sides' (below), never a clash.
    let (fields, field_clashes) = merge_fields(&b.fields, &o.fields, &t.fields, &["updated"]);
    // (field, ours, theirs) for every value both sides changed differently.
    let mut clashes: Vec<(String, String, String)> = field_clashes
        .iter()
        .map(|c| (c.key.clone(), show_raw(&c.ours), show_raw(&c.theirs)))
        .collect();

    let stamp = |d: &crate::document::Document| {
        d.fields
            .get("updated")
            .and_then(|v| v.as_str().map(String::from))
    };
    let updated = std::cmp::max(stamp(&o.doc), stamp(&t.doc));

    // Body: description by the same three-way rule, then the notes.
    let (bd, od, td) = (
        store::description(&b.body),
        store::description(&o.body),
        store::description(&t.body),
    );
    // Merged as text; if git cannot, ours is kept and theirs quoted in the note.
    let (desc, desc_markers, desc_quote) = match merge_description(&bd, &od, &td) {
        Some((d, markers)) => (d, markers, false),
        None => {
            let (d, clash) = three(&bd, &od, &td);
            (d, false, clash)
        }
    };
    let desc_clash = desc_markers || desc_quote;

    let (bn, on, tn) = (
        store::parse_notes(&b.body),
        store::parse_notes(&o.body),
        store::parse_notes(&t.body),
    );
    let mut notes = union_notes(&bn, &on, &tn);

    let mut conflicts: Vec<String> = clashes.iter().map(|(f, _, _)| f.clone()).collect();
    if desc_clash {
        conflicts.push("description".to_string());
    }
    if !conflicts.is_empty() {
        let mut lines: Vec<String> = clashes
            .iter()
            .map(|(f, ov, tv)| {
                format!("merge conflict: {f} was {ov} here, {tv} on the other side; kept {ov}")
            })
            .collect();
        if desc_markers {
            lines.push(
                "merge conflict: description was changed here and on the other side; \
                 both versions are kept between conflict markers: edit it to resolve"
                    .to_string(),
            );
        }
        if desc_quote {
            let quoted: Vec<String> = td.lines().map(|l| format!("> {l}")).collect();
            lines.push(format!(
                "merge conflict: description was changed here and on the other side; \
                 kept this one. The other side's:\n\n{}",
                quoted.join("\n")
            ));
        }
        let ts = store::now_iso();
        notes.push(NoteEntry {
            ts,
            actor: Some(ACTOR.to_string()),
            meta: Vec::new(),
            text: lines.join("\n"),
        });
    }

    // One shape for the merged body: the new one when any side has it (the
    // sides' notes are already in one list), else the old.
    let body = rebuild_body(desc, &notes, [&o.body, &t.body, &b.body]);
    // The merged file is ours' document with the merged fields and body; its
    // typed view is re-read from them.
    let mut doc = o.doc.clone();
    doc.fields = fields;
    // `fields` kept ours' `updated:` line; theirs' wins when it is later.
    if updated.is_some() && updated != stamp(&o.doc) {
        if let Some(raw) = t.doc.fields.raw("updated") {
            doc.fields.set_raw("updated", raw.to_string());
        }
    }
    doc.body = body;
    let merged = Task::from_document(doc)?;
    Some(Merged {
        text: merged.render(),
        conflicts,
    })
}

/// The frontmatter key a dok records field clashes under: a list of
/// `{field, theirs}`, the other side's value of a field both sides set
/// differently (ours was kept). Doctor and `yaks conflicts` report it;
/// remove an entry once settled.
pub const DOK_CONFLICTS_KEY: &str = "merge_conflicts";

/// Merge three versions of a farm document that is not a yak: a dok, a
/// source's text, any markdown file. With frontmatter on both sides, fields
/// merge by the shared rule ([`merge_fields`]); a value both sides set
/// differently keeps ours and adds `{field, theirs}` to `merge_conflicts:`.
/// The body (or the whole file, without frontmatter) merges as text, keeping
/// conflict markers where both sides changed the same lines. A kind with the
/// notes capability (`notes`: a dok, [`crate::kinds::Cap::Notes`]) merges its
/// body as a yak's: the text before the notes as text, the notes unioned by
/// timestamp, so two appended notes never conflict. `conflicts`
/// names the clashing fields, and `body` when markers were left. `None` when
/// the text cannot be merged (binary content).
pub fn merge_document(base: &str, ours: &str, theirs: &str, notes: bool) -> Option<Merged> {
    use crate::doks::Dok;
    let (o, t) = (Dok::parse("", ours), Dok::parse("", theirs));
    if !(o.has_frontmatter() && t.has_frontmatter()) {
        let (text, markers) = merge_text(base, ours, theirs)?;
        let conflicts = if markers {
            vec!["body".to_string()]
        } else {
            Vec::new()
        };
        return Some(Merged { text, conflicts });
    }
    let b = if base.trim().is_empty() {
        Dok::parse("", "---\n---\n")
    } else {
        Dok::parse("", base)
    };
    let (mut fields, clashes) = merge_fields(&b.fields, &o.fields, &t.fields, &[DOK_CONFLICTS_KEY]);

    // Clash records: both sides' existing ones, then the new ones.
    let records = |f: &Fields| -> Vec<Value> {
        f.get(DOK_CONFLICTS_KEY)
            .map(|v| v.as_list().into_iter().cloned().collect())
            .unwrap_or_default()
    };
    let mut list = merge_list(
        &records(&b.fields),
        &records(&o.fields),
        &records(&t.fields),
    );
    for c in &clashes {
        let theirs = match &c.theirs {
            Some(text) => {
                crate::fields::parse_raw(text).unwrap_or_else(|| Value::Str(show_raw(&c.theirs)))
            }
            None => Value::Plain("(none)".to_string()),
        };
        let rec = Value::Map(vec![
            ("field".to_string(), Value::Plain(c.key.clone())),
            ("theirs".to_string(), theirs),
        ]);
        if !list.contains(&rec) {
            list.push(rec);
        }
    }
    let same_as = |f: &Fields| records(f) == list;
    if same_as(&o.fields) {
        // Ours' lines, untouched.
    } else if same_as(&t.fields) && !list.is_empty() {
        fields.set_raw(
            DOK_CONFLICTS_KEY,
            t.fields.raw(DOK_CONFLICTS_KEY).unwrap_or_default(),
        );
    } else if list.is_empty() {
        fields.remove(DOK_CONFLICTS_KEY);
    } else {
        fields.set(DOK_CONFLICTS_KEY, &Value::List(list));
    }

    // The body as text, each side as its content plus a final newline (so git
    // sees whole lines); the merged document keeps ours' framing.
    let any_notes = notes
        && [&b.body, &o.body, &t.body]
            .iter()
            .any(|body| store::body_shape(body).is_some());
    let (body, markers) = if any_notes {
        let (desc, markers) = merge_description(
            &store::description(&b.body),
            &store::description(&o.body),
            &store::description(&t.body),
        )?;
        let log = union_notes(
            &store::parse_notes(&b.body),
            &store::parse_notes(&o.body),
            &store::parse_notes(&t.body),
        );
        (
            rebuild_body(desc, &log, [&o.body, &t.body, &b.body]),
            markers,
        )
    } else {
        merge_description(&b.body, &o.body, &t.body)?
    };
    let mut dok = o;
    dok.fields = fields;
    dok.body = body;
    let mut conflicts: Vec<String> = clashes.into_iter().map(|c| c.key).collect();
    if markers {
        conflicts.push("body".to_string());
    }
    Some(Merged {
        text: dok.render(),
        conflicts,
    })
}

/// Whether repository path `path` is where a yak lives (`<herd>/yaks/<s1>/<id>.md`,
/// or the unsharded path of schemas 6 to 10, at the branch root or under
/// `.yaks/`: [`crate::store::yak_path_parts`]): such a file must merge as a yak
/// or not at all.
fn is_yak_path(path: &str) -> bool {
    matches!(
        crate::store::yak_path_parts(crate::store::farm_relative(path)),
        Some((_, None))
    )
}

/// Whether the farm file at repository path `path` (text `ours`) is of a kind
/// with the notes capability: a dok or release dok. `path` may carry the
/// `.yaks/` prefix of a farm that lives in a checkout's tree.
fn has_notes(path: &str, ours: &str) -> bool {
    let rel = path.strip_prefix(".yaks/").unwrap_or(path);
    let dok = crate::doks::Dok::parse(rel, ours);
    crate::kinds::of_path(rel, Some(&dok)).is_some_and(|k| k.has(crate::kinds::Cap::Notes))
}

/// What `yaks merge-driver %O %A %B %P` does: merge the three files git hands
/// over and write the result to `ours` (`%A`). Returns the process exit code:
/// 0 for a merged file, conflicts included (recorded in the file: a note, a
/// `merge_conflicts:` entry, or markers in the prose); 1 when it cannot be
/// merged (a file in a yaks directory that is not a yak, binary content),
/// leaving `ours` untouched so git reports a conflict for that path. An I/O
/// error is an `Err`.
pub fn run(base: &Path, ours: &Path, theirs: &Path, path: &str) -> Result<i32> {
    let read = |p: &Path| -> Result<Option<String>> {
        let bytes = std::fs::read(p).with_context(|| format!("reading {}", p.display()))?;
        Ok(String::from_utf8(bytes).ok())
    };
    let (Some(b), Some(o), Some(t)) = (read(base)?, read(ours)?, read(theirs)?) else {
        eprintln!("yaks merge-driver: {path}: not text, left for a manual merge");
        return Ok(1);
    };
    let yak = is_yak_path(path);
    let merged = if yak {
        try_merge(&b, &o, &t)
    } else {
        merge_document(&b, &o, &t, has_notes(path, &o))
    };
    let Some(m) = merged else {
        let what = if yak && two_yaks_one_id(&b, &o, &t) {
            "two different yaks were added under this id (their `created:` differ); \
             `yaks sync` renames one before it rebases"
        } else if yak {
            "not a yak file"
        } else {
            "cannot be merged as text"
        };
        eprintln!("yaks merge-driver: {path}: {what}, left for a manual merge");
        return Ok(1);
    };
    std::fs::write(ours, &m.text).with_context(|| format!("writing {}", ours.display()))?;
    if !m.conflicts.is_empty() {
        let prose = ["description", "body"];
        let fields: Vec<&str> = m
            .conflicts
            .iter()
            .map(String::as_str)
            .filter(|c| !prose.contains(c))
            .collect();
        if !fields.is_empty() {
            let where_ = if yak { "a note" } else { "merge_conflicts:" };
            eprintln!(
                "yaks merge-driver: {path}: both sides changed {}; kept this side, \
                 the other recorded in {where_}",
                fields.join(", ")
            );
        }
        if m.conflicts.iter().any(|c| prose.contains(&c.as_str())) {
            eprintln!(
                "yaks merge-driver: {path}: both sides changed the same lines; \
                 conflict markers left in the text (`yaks conflicts` lists them)"
            );
        }
    }
    Ok(0)
}

fn git_config(worktree: &Path, key: &str) -> Option<String> {
    let out = crate::git::command(crate::git::Env::Inherit)
        .arg("-C")
        .arg(worktree)
        .args(["config", "--get", key])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn set_git_config(worktree: &Path, key: &str, value: &str) -> Result<()> {
    if git_config(worktree, key).as_deref() == Some(value) {
        return Ok(());
    }
    let out = crate::git::command(crate::git::Env::Inherit)
        .arg("-C")
        .arg(worktree)
        .args(["config", key, value])
        .output()
        .context("running git config")?;
    if !out.status.success() {
        bail!(
            "git config {key}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(())
}

/// The driver command line: plain `yaks`, resolved on `PATH` when git runs
/// it, when the `yaks` there is this very binary (the normal case: an
/// installed yaks). Pinning an absolute path would break every later merge
/// once that binary moves (a reinstall elsewhere, a deleted build tree), and
/// git then reports each yak file as a conflict. Only a binary run from
/// outside `PATH` (a dev build, a test) pins its own path, shell-quoted when
/// needed.
fn driver_command() -> Result<String> {
    let exe = std::env::current_exe().context("locating the yaks executable")?;
    if on_path_as_yaks(&exe) {
        return Ok("yaks merge-driver %O %A %B %P".to_string());
    }
    let exe = exe.to_string_lossy();
    let plain = exe
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-+:\\".contains(c));
    let exe = if plain {
        exe.to_string()
    } else {
        format!("'{}'", exe.replace('\'', r"'\''"))
    };
    Ok(format!("{exe} merge-driver %O %A %B %P"))
}

/// Make sure the farm worktree at `worktree` (the git top-level holding
/// `.yaks/`) merges yak files with the yaks driver: the `.gitattributes` rule
/// on the farm branch and the repository's `merge.yaks.driver` config.
/// Idempotent; changes nothing that is already in place.
pub fn ensure_registered(worktree: &Path) -> Result<()> {
    // The rule follows where the farm sits in the repository, so a farm moved
    // to the branch root is not given the `.yaks/` rule back by its next sync.
    let prefix = crate::store::farm_root_in(worktree)
        .map(|r| if r == worktree { "" } else { ".yaks/" })
        .unwrap_or(".yaks/");
    let want = attr_line(prefix);
    let attrs = worktree.join(".gitattributes");
    let text = match std::fs::read_to_string(&attrs) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e).with_context(|| format!("reading {}", attrs.display())),
    };
    // A rule in either form is the rule: a farm part-way through the schema-9
    // move holds the old one until the migration commit rewrites it.
    if !text
        .lines()
        .any(|l| l.trim() == want || l.trim() == attr_line(".yaks/") || l.trim() == attr_line(""))
    {
        let sep = if text.is_empty() || text.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        store::write::atomic_write(&attrs, &format!("{text}{sep}{want}\n"))?;
    }
    set_git_config(worktree, "merge.yaks.name", "yaks yak-file merge")?;
    set_git_config(worktree, "merge.yaks.driver", &driver_command()?)?;
    Ok(())
}

/// Whether `yaks` on `PATH` is `exe` (same file, after resolving links).
fn on_path_as_yaks(exe: &Path) -> bool {
    let Ok(me) = std::fs::canonicalize(exe) else {
        return false;
    };
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path)
        .map(|d| d.join(if cfg!(windows) { "yaks.exe" } else { "yaks" }))
        .find(|p| p.is_file())
        .and_then(|p| std::fs::canonicalize(p).ok())
        .is_some_and(|p| p == me)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Status;
    use std::process::Command;

    fn yak(status: &str, extra_fm: &str, body: &str) -> String {
        format!(
            "---\nid: t-1111\ntitle: A yak\nstatus: {status}\ntype: task\npriority: 3\n\
             created: 2026-01-01T00:00:00Z\nupdated: 2026-01-01T00:00:00Z\n{extra_fm}---\n\n{body}\n"
        )
    }

    fn with_updated(text: &str, ts: &str) -> String {
        text.replace("updated: 2026-01-01T00:00:00Z", &format!("updated: {ts}"))
    }

    fn note(ts: &str, who: &str, text: &str) -> String {
        format!("\n\n---\n\u{25b8} {ts} [{who}]\n\n{text}")
    }

    /// [`note`] in the new shape (schema 9).
    fn note_new(ts: &str, who: &str, text: &str) -> String {
        format!("\n\n#### {ts}\n\n*{who}*\n\n{text}")
    }

    fn parsed(m: &Merged) -> Task {
        assert!(!m.text.contains("<<<<<<<") && !m.text.contains(">>>>>>>"));
        assert_eq!(m.text.matches("\nupdated:").count(), 1, "{}", m.text);
        parse(&m.text).expect("merged text parses as a yak")
    }

    #[test]
    fn two_different_notes_are_both_kept_in_time_order() {
        let base = yak("hairy", "", "Desc");
        let a = with_updated(
            &yak(
                "hairy",
                "",
                &format!("Desc{}", note("2026-01-02T00:00:00Z", "a", "from a")),
            ),
            "2026-01-02T00:00:00Z",
        );
        let b = with_updated(
            &yak(
                "hairy",
                "",
                &format!("Desc{}", note("2026-01-01T12:00:00Z", "b", "from b")),
            ),
            "2026-01-01T12:00:00Z",
        );
        let m = merge(&base, &a, &b);
        assert!(m.conflicts.is_empty());
        let t = parsed(&m);
        // A pre-schema-11 `updated:` is the later side's, never a clash.
        assert_eq!(
            t.fields
                .get("updated")
                .and_then(|v| v.as_str().map(String::from))
                .as_deref(),
            Some("2026-01-02T00:00:00Z")
        );
        let notes = store::parse_notes(&t.body);
        assert_eq!(
            notes.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
            ["from b", "from a"]
        );
        assert_eq!(store::description(&t.body), "Desc");
    }

    /// The merge tests above, in the new note shape: the merged file keeps the
    /// shape, holds each note once, in time order, and never mixes shapes.
    #[test]
    fn the_new_note_shape_merges_like_the_old() {
        let base = yak("hairy", "", "Desc");
        let a = with_updated(
            &yak(
                "hairy",
                "",
                &format!("Desc{}", note_new("2026-01-02T00:00:00Z", "a", "from a")),
            ),
            "2026-01-02T00:00:00Z",
        );
        let b = with_updated(
            &yak(
                "hairy",
                "",
                &format!("Desc{}", note_new("2026-01-01T12:00:00Z", "b", "from b")),
            ),
            "2026-01-01T12:00:00Z",
        );
        let m = merge(&base, &a, &b);
        assert!(m.conflicts.is_empty());
        let t = parsed(&m);
        let notes = store::parse_notes(&t.body);
        assert_eq!(
            notes.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
            ["from b", "from a"]
        );
        assert_eq!(notes[0].actor.as_deref(), Some("b"));
        assert_eq!(store::description(&t.body), "Desc");
        assert_eq!(store::body_shape(&t.body), Some(store::NoteShape::New));
        assert!(!t.body.contains('\u{25b8}'), "{}", t.body);

        // A note both sides hold is kept once; a base note stays.
        let shared = note_new("2026-01-01T01:00:00Z", "x", "shared");
        let base = yak("hairy", "", &format!("Desc{shared}"));
        let side = yak(
            "hairy",
            "",
            &format!("Desc{shared}{}", note_new("2026-01-02T00:00:00Z", "a", "n")),
        );
        let t = parsed(&merge(&base, &side, &side));
        assert_eq!(store::parse_notes(&t.body).len(), 2);

        // A note dropped by one side stays dropped.
        let dropped = yak("hairy", "", "Desc");
        let t = parsed(&merge(&base, &dropped, &base));
        assert_eq!(store::parse_notes(&t.body).len(), 0);

        // A scalar clash records its note, in the shape of the body's notes.
        let base = yak("hairy", "", &format!("Desc{shared}"));
        let a = yak("shaving", "", &format!("Desc{shared}"));
        let b = yak("shorn", "", &format!("Desc{shared}"));
        let m = merge(&base, &a, &b);
        assert_eq!(m.conflicts, ["status"]);
        let t = parsed(&m);
        let notes = store::parse_notes(&t.body);
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[1].actor.as_deref(), Some("merge-driver"));
        assert_eq!(store::body_shape(&t.body), Some(store::NoteShape::New));
        assert!(!t.body.contains('\u{25b8}'), "{}", t.body);
    }

    /// Notes with metadata survive a merge in the new shape, and a merge of an
    /// old-shape side with a new-shape one (a migrated clone) writes one shape.
    #[test]
    fn metadata_and_mixed_sides_merge_to_one_shape() {
        let moved = "\n\n#### 2026-01-02T00:00:00Z\n\n*a · kind: move · from: hairy · to: shaving*\n\nmoved: hairy -> shaving";
        let base = yak("hairy", "", "Desc");
        let a = yak("shaving", "", &format!("Desc{moved}"));
        let t = parsed(&merge(&base, &a, &base));
        let notes = store::parse_notes(&t.body);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].get("to"), Some("shaving"));
        assert_eq!(notes[0].actor.as_deref(), Some("a"));

        let old_side = yak(
            "hairy",
            "",
            &format!("Desc{}", note("2026-01-03T00:00:00Z", "o", "old side")),
        );
        let new_side = yak(
            "hairy",
            "",
            &format!("Desc{}", note_new("2026-01-04T00:00:00Z", "n", "new side")),
        );
        for (ours, theirs) in [(&old_side, &new_side), (&new_side, &old_side)] {
            let t = parsed(&merge(&base, ours, theirs));
            let notes = store::parse_notes(&t.body);
            assert_eq!(
                notes.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
                ["old side", "new side"]
            );
            assert_eq!(store::body_shape(&t.body), Some(store::NoteShape::New));
        }
    }

    #[test]
    fn a_note_both_sides_hold_is_kept_once_and_base_notes_stay() {
        let shared = note("2026-01-01T01:00:00Z", "x", "shared");
        let base = yak("hairy", "", &format!("Desc{shared}"));
        let a = yak(
            "hairy",
            "",
            &format!("Desc{shared}{}", note("2026-01-02T00:00:00Z", "a", "n")),
        );
        let b = yak(
            "hairy",
            "",
            &format!("Desc{shared}{}", note("2026-01-02T00:00:00Z", "a", "n")),
        );
        let t = parsed(&merge(&base, &a, &b));
        assert_eq!(store::parse_notes(&t.body).len(), 2);
    }

    #[test]
    fn one_side_changing_a_scalar_wins_without_a_conflict() {
        let base = yak("hairy", "", "Desc");
        let a = yak("shaving", "", "Desc");
        let m = merge(&base, &a, &base);
        assert!(m.conflicts.is_empty());
        assert_eq!(parsed(&m).status, Status::Shaving);
        let m = merge(&base, &base, &a);
        assert_eq!(parsed(&m).status, Status::Shaving);
    }

    #[test]
    fn a_scalar_changed_both_ways_keeps_ours_and_records_a_note() {
        let base = yak("hairy", "", "Desc");
        let a = yak("shaving", "", "Desc");
        let b = yak("shorn", "", "Desc");
        let m = merge(&base, &a, &b);
        assert_eq!(m.conflicts, ["status"]);
        let t = parsed(&m);
        assert_eq!(t.status, Status::Shaving);
        let notes = store::parse_notes(&t.body);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].actor.as_deref(), Some("merge-driver"));
        assert_eq!(
            notes[0].text,
            "merge conflict: status was shaving here, shorn on the other side; kept shaving"
        );
    }

    #[test]
    fn several_conflicting_fields_are_one_note_one_line_each() {
        let base = yak("hairy", "", "Desc");
        let a = yak("shaving", "", "Desc").replace("title: A yak", "title: Ours");
        let b = yak("shorn", "", "Desc").replace("title: A yak", "title: Theirs");
        let m = merge(&base, &a, &b);
        assert_eq!(m.conflicts, ["title", "status"]);
        let t = parsed(&m);
        let notes = store::parse_notes(&t.body);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].text.lines().count(), 2, "{}", notes[0].text);
    }

    #[test]
    fn labels_add_on_one_side_and_remove_on_the_other() {
        let base = yak("hairy", "tags: [x, y]\n", "Desc");
        let a = yak("hairy", "tags: [x, y, z]\n", "Desc"); // adds z
        let b = yak("hairy", "tags: [y]\ndepends_on: [t-2222]\n", "Desc"); // drops x
        let t = parsed(&merge(&base, &a, &b));
        assert_eq!(t.tags, ["y", "z"]);
        assert_eq!(t.depends_on, ["t-2222"]);
    }

    #[test]
    fn prs_added_on_both_sides_both_survive() {
        let a_url = "https://github.com/o/r/pull/1";
        let b_url = "https://github.com/o/r/pull/2";
        let base = yak("hairy", "", "Desc");
        let a = yak("hairy", &format!("prs:\n- {a_url}\n"), "Desc");
        let b = yak("hairy", &format!("prs: [{b_url}]\n"), "Desc");
        let m = merge(&base, &a, &b);
        assert!(m.conflicts.is_empty());
        assert_eq!(parsed(&m).prs, [a_url, b_url]);

        // A removal on one side and an unrelated add on the other combine.
        let base = yak("hairy", &format!("prs: [{a_url}]\n"), "Desc");
        let a = yak("hairy", "", "Desc"); // drops pull/1
        let b = yak("hairy", &format!("prs: [{a_url}, {b_url}]\n"), "Desc");
        assert_eq!(parsed(&merge(&base, &a, &b)).prs, [b_url]);
    }

    #[test]
    fn a_description_changed_on_one_side_wins() {
        let base = yak("hairy", "", "Old");
        let a = yak("hairy", "", "New");
        let m = merge(&base, &base, &a);
        assert!(m.conflicts.is_empty());
        assert_eq!(store::description(&parsed(&m).body), "New");
        let m = merge(&base, &a, &base);
        assert_eq!(store::description(&parsed(&m).body), "New");
    }

    #[test]
    fn a_description_changed_both_ways_keeps_both_between_markers() {
        let base = yak("hairy", "", "Old");
        let m = merge(&base, &yak("hairy", "", "Mine"), &yak("hairy", "", "Yours"));
        assert_eq!(m.conflicts, ["description"]);
        let t = parse(&m.text).expect("still a yak");
        assert_eq!(
            store::description(&t.body),
            "<<<<<<< here\nMine\n=======\nYours\n>>>>>>> other side"
        );
        let notes = store::parse_notes(&t.body);
        assert_eq!(notes.len(), 1);
        assert!(
            notes[0].text.contains("conflict markers"),
            "{}",
            notes[0].text
        );
    }

    #[test]
    fn description_edits_to_different_lines_both_land() {
        let base = yak("hairy", "", "one\n\ntwo\n\nthree");
        let a = yak("hairy", "", "ONE\n\ntwo\n\nthree");
        let b = yak("hairy", "", "one\n\ntwo\n\nTHREE");
        let m = merge(&base, &a, &b);
        assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
        assert_eq!(store::description(&parsed(&m).body), "ONE\n\ntwo\n\nTHREE");
    }

    #[test]
    fn an_extra_list_field_both_sides_changed_merges_as_a_set() {
        let base = yak("hairy", "aliases: [a]\n", "Desc");
        let a = yak("hairy", "aliases: [a, b]\n", "Desc");
        let b = yak("hairy", "aliases: [c]\n", "Desc");
        let m = merge(&base, &a, &b);
        assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
        let t = parsed(&m);
        assert_eq!(
            t.extra().without(&["updated"]).lines().collect::<Vec<_>>(),
            ["aliases: [b, c]"]
        );
    }

    #[test]
    fn a_side_that_only_requoted_a_value_did_not_change_it() {
        let base = yak("hairy", "", "Desc");
        // Ours writes the title quoted (same value); theirs changes it.
        let a = base.replace("title: A yak", "title: 'A yak'");
        let b = base.replace("title: A yak", "title: Renamed");
        let m = merge(&base, &a, &b);
        assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
        assert_eq!(parsed(&m).title, "Renamed");
        // Theirs only requoted it: ours' change and text stand, nothing else
        // in the file moves.
        let m = merge(&base, &b, &a);
        assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
        assert_eq!(m.text, b);
    }

    fn dok(front: &str, body: &str) -> String {
        format!("---\ntype: topic\ntitle: Dok\n{front}---\n\n{body}\n")
    }

    #[test]
    fn a_dok_merges_fields_by_rule_and_body_as_text() {
        let base = dok("tags: [x]\nstatus: draft\n", "# P\n\none\n\ntwo\n");
        let a = dok("tags: [x, y]\nstatus: draft\n", "# P\n\nONE\n\ntwo\n");
        let b = dok("tags: [x, z]\nstatus: final\n", "# P\n\none\n\nTWO\n");
        let m = merge_document(&base, &a, &b, true).unwrap();
        assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
        assert_eq!(
            m.text,
            "---\ntype: topic\ntitle: Dok\ntags: [x, y, z]\nstatus: final\n---\n\n# P\n\nONE\n\nTWO\n\n"
        );
    }

    #[test]
    fn a_dok_field_both_sides_set_keeps_ours_and_records_theirs() {
        let base = dok("status: draft\n", "Body");
        let a = dok("status: review\n", "Body");
        let b = dok("status: final\n", "Body");
        let m = merge_document(&base, &a, &b, true).unwrap();
        assert_eq!(m.conflicts, ["status"]);
        assert_eq!(
            m.text,
            "---\ntype: topic\ntitle: Dok\nstatus: review\nmerge_conflicts:\n  - {field: status, theirs: final}\n---\n\nBody\n"
        );
        // Merging the same again (a rebase replaying it) adds nothing.
        let again = merge_document(&a, &m.text, &b, true).unwrap();
        assert_eq!(
            again.text.matches("field: status").count(),
            1,
            "{}",
            again.text
        );
    }

    #[test]
    fn a_dok_body_both_sides_changed_keeps_markers_and_valid_frontmatter() {
        let base = dok("", "line");
        let m = merge_document(&base, &dok("", "mine"), &dok("", "yours"), true).unwrap();
        assert_eq!(m.conflicts, ["body"]);
        let p = crate::doks::Dok::parse("doks/p.md", &m.text);
        assert_eq!(p.title(), "Dok");
        assert_eq!(
            p.body,
            "<<<<<<< here\nmine\n=======\nyours\n>>>>>>> other side"
        );
    }

    #[test]
    fn a_file_without_frontmatter_merges_as_text() {
        let m = merge_document("a\nb\nc\n", "A\nb\nc\n", "a\nb\nC\n", true).unwrap();
        assert_eq!(m.text, "A\nb\nC\n");
        assert!(m.conflicts.is_empty());
    }

    #[test]
    fn run_merges_a_dok_by_its_path() {
        let dir = std::env::temp_dir().join(format!("yaks-md-dok-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (b, o, t) = (dir.join("b"), dir.join("o"), dir.join("t"));
        std::fs::write(&b, dok("", "x")).unwrap();
        std::fs::write(&o, dok("", "mine")).unwrap();
        std::fs::write(&t, dok("", "yours")).unwrap();
        assert_eq!(run(&b, &o, &t, ".yaks/doks/topics/p.md").unwrap(), 0);
        assert!(
            std::fs::read_to_string(&o)
                .unwrap()
                .contains("<<<<<<< here")
        );
    }

    #[test]
    fn unknown_frontmatter_keys_merge_per_key() {
        let base = yak("hairy", "foo: 1\n", "Desc");
        let a = yak("hairy", "foo: 2\nbar: 5\n", "Desc");
        let b = yak("hairy", "foo: 1\nbaz: 7\n", "Desc");
        let m = merge(&base, &a, &b);
        assert!(m.conflicts.is_empty());
        let t = parsed(&m);
        assert_eq!(
            t.extra().without(&["updated"]).lines().collect::<Vec<_>>(),
            ["foo: 2", "bar: 5", "baz: 7"]
        );
    }

    #[test]
    fn an_empty_base_merges_as_both_sides_adding_the_file() {
        let a = yak("hairy", "tags: [a]\n", "Desc");
        let b = yak("hairy", "tags: [b]\n", "Desc");
        let m = merge("", &a, &b);
        assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
        assert_eq!(parsed(&m).tags, ["a", "b"]);
    }

    #[test]
    fn two_added_yaks_with_different_created_are_left_as_a_conflict() {
        let a = yak("hairy", "", "Desc");
        let b = a.replace(
            "created: 2026-01-01T00:00:00Z",
            "created: 2026-02-02T00:00:00Z",
        );
        assert!(try_merge("", &a, &b).is_none());
        // The same yak added on both sides (same `created:`) still merges, and
        // so does a yak with a real base, whatever its stamps.
        assert!(try_merge("", &a, &a).is_some());
        assert!(try_merge(&a, &a, &b).is_some());
    }

    #[test]
    fn a_non_yak_input_falls_back_to_ours_and_reports_none_merged() {
        let base = "prefix: t\n";
        assert!(try_merge(base, "prefix: t\n", "prefix: u\n").is_none());
        let yakk = yak("hairy", "", "Desc");
        assert!(try_merge(&yakk, &yakk, "prefix: u\n").is_none());
        assert_eq!(merge(base, "ours\n", "theirs\n").text, "ours\n");
    }

    #[test]
    fn run_writes_ours_and_exits_one_for_a_non_yak() {
        let dir = std::env::temp_dir().join(format!("yaks-md-run-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (b, o, t) = (dir.join("b"), dir.join("o"), dir.join("t"));
        std::fs::write(&b, "x: 1\n").unwrap();
        std::fs::write(&o, "x: 2\n").unwrap();
        std::fs::write(&t, "x: 3\n").unwrap();
        // A non-yak at a yak's path (sharded or the older unsharded one).
        assert_eq!(run(&b, &o, &t, ".yaks/h/yaks/h-1111.md").unwrap(), 1);
        assert_eq!(run(&b, &o, &t, "h/yaks/11/h-1111.md").unwrap(), 1);
        assert_eq!(std::fs::read_to_string(&o).unwrap(), "x: 2\n");
        let base = yak("hairy", "", "Desc");
        std::fs::write(&b, &base).unwrap();
        std::fs::write(&o, yak("shaving", "", "Desc")).unwrap();
        std::fs::write(&t, yak("shorn", "", "Desc")).unwrap();
        assert_eq!(run(&b, &o, &t, "t/yaks/11/t-1111.md").unwrap(), 0);
        assert!(
            std::fs::read_to_string(&o)
                .unwrap()
                .contains("merge conflict")
        );
    }

    /// The rule follows the layout (schema 9): a farm at the branch root gets
    /// `**/*.md merge=yaks`, never the `.yaks/` one back, and a rule in either
    /// form counts as present so a sync mid-migration adds no second one.
    #[test]
    fn ensure_registered_follows_the_farm_layout() {
        let mk = |tag: &str, files: &[(&str, &str)]| {
            let dir =
                std::env::temp_dir().join(format!("yaks-md-layout-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let out = Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(["init", "-q"])
                .output()
                .unwrap();
            assert!(out.status.success());
            for (p, t) in files {
                let p = dir.join(p);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, t).unwrap();
            }
            dir
        };
        let read = |d: &Path| std::fs::read_to_string(d.join(".gitattributes")).unwrap();

        let root = mk("root", &[("config.yaml", "herd: y\n"), ("schema", "9\n")]);
        ensure_registered(&root).unwrap();
        ensure_registered(&root).unwrap();
        assert_eq!(read(&root), "**/*.md merge=yaks\n");

        let nested = mk("nested", &[(".yaks/config.yaml", "herd: y\n")]);
        ensure_registered(&nested).unwrap();
        assert_eq!(read(&nested), ".yaks/**/*.md merge=yaks\n");

        // Part-way through the move: the farm is at the root, the old rule is
        // still in the file. No second rule is added.
        let mid = mk(
            "mid",
            &[
                ("config.yaml", "herd: y\n"),
                (".gitattributes", ".yaks/**/*.md merge=yaks\n"),
            ],
        );
        ensure_registered(&mid).unwrap();
        assert_eq!(read(&mid), ".yaks/**/*.md merge=yaks\n");
        for d in [root, nested, mid] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn ensure_registered_writes_the_rule_and_config_once() {
        let dir = std::env::temp_dir().join(format!("yaks-md-reg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}");
            String::from_utf8(out.stdout).unwrap()
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join(".gitattributes"), "*.png binary").unwrap(); // no newline
        ensure_registered(&dir).unwrap();
        ensure_registered(&dir).unwrap();
        let attrs = std::fs::read_to_string(dir.join(".gitattributes")).unwrap();
        // No farm here yet: the default is the `.yaks/` layout's rule.
        assert_eq!(attrs, "*.png binary\n.yaks/**/*.md merge=yaks\n");
        assert_eq!(
            git(&["config", "merge.yaks.name"]).trim(),
            "yaks yak-file merge"
        );
        let driver = git(&["config", "merge.yaks.driver"]);
        let exe = std::env::current_exe().unwrap();
        assert_eq!(
            driver.trim(),
            format!("{} merge-driver %O %A %B %P", exe.display())
        );
        assert_eq!(
            git(&["config", "--get-all", "merge.yaks.driver"])
                .lines()
                .count(),
            1
        );
    }
}
