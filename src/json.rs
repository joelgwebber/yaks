//! JSON rendering for `--json`. Output shapes are stable, pinned by golden
//! snapshot tests and, for the documents, by `tests/json_contract.rs`.
//! serde_json's `preserve_order` keeps key order deterministic.
//!
//! One shape per document kind (yaks-e3b1): [`task_value`] is a yak and
//! [`dok_value_hashed`] is a dok, session note, source or release dok, and
//! every command that prints a document builds it here. The keys every kind
//! has (`kind`, `path`, `title`, `tags`, `fields`) come first, the kind's own
//! after. The shapes are a contract (`docs/cli.md`, "JSON contract"): a key is
//! only added, and [`CONTRACT`] goes up when one is.
//!
//! Pure rendering: takes typed results from `farm` and returns `Value`s.

use std::path::Path;

use serde_json::{Map, Value, json};

use crate::farm::Stats;
use crate::kinds;
use crate::model::{Status, Task};
use crate::rollup::Group;
use crate::zone::Zone;

/// The JSON contract's number (`yaks api`): bumped whenever a contract shape
/// gains a key or changes, so a harness can test `contract >= N` once at start.
/// Removing or renaming a key also needs a release note.
pub const CONTRACT: u32 = 2;

/// `yaks api --json`: the version and the contract number.
pub fn api_value() -> Value {
    json!({"version": env!("CARGO_PKG_VERSION"), "contract": CONTRACT})
}

fn status_str(s: Status) -> &'static str {
    match s {
        Status::Hairy => "hairy",
        Status::Shaving => "shaving",
        Status::Shorn => "shorn",
        Status::Dead => "dead",
    }
}

/// Canonical JSON object for a yak: the common document keys (`kind`, `path`,
/// `title`, `tags`, `fields`) and the yak's own. `extra` is the old name for
/// the frontmatter `fields` does not repeat; kept for one release.
pub fn task_value(t: &Task, zone: Zone) -> Value {
    let mut m = Map::new();
    m.insert("kind".into(), json!(kinds::YAK.name));
    m.insert("path".into(), json!(crate::query::yak_path(&t.id)));
    m.insert("status".into(), json!(status_str(t.status)));
    m.insert("id".into(), json!(t.id));
    m.insert("title".into(), json!(t.title));
    m.insert("type".into(), json!(t.kind));
    m.insert("priority".into(), json!(t.priority));
    if let Some(c) = &t.created {
        m.insert("created".into(), json!(c));
    }
    if let Some(u) = &t.updated {
        m.insert("updated".into(), json!(u));
    }
    if let Some(p) = &t.parent {
        m.insert("parent".into(), json!(p));
    }
    if !t.depends_on.is_empty() {
        m.insert("depends_on".into(), json!(t.depends_on));
    }
    m.insert("tags".into(), json!(t.tags));
    if let Some(s) = &t.source {
        m.insert("source".into(), json!(s));
    }
    if !t.prs.is_empty() {
        m.insert("prs".into(), json!(t.prs));
    }
    if let Some(n) = &t.needs {
        m.insert("needs".into(), json!(n));
    }
    // Every frontmatter field, parsed, as for every other kind. One the parser
    // can't read is left out here; it still round-trips.
    m.insert("fields".into(), t.doc.fields.to_json());
    // The fields that are not built-in (`commit:`, `due:`, a hand-added key):
    // what `fields` replaces, kept one release.
    if !t.extra().is_empty() {
        m.insert("extra".into(), t.extra().to_json());
    }
    // Derived from `due` and the clock, so only present when true.
    if crate::recur::is_overdue(t, chrono::Utc::now(), zone) {
        m.insert("overdue".into(), json!(true));
    }
    let body = t.body.trim();
    if !body.is_empty() {
        m.insert("description".into(), json!(body));
    }
    Value::Object(m)
}

/// `regrow-due --json`: what regrew (or would, on a dry run) and what was held.
pub fn regrow_due_value(r: &crate::recur::Report, dry_run: bool) -> Value {
    json!({
        "dry_run": dry_run,
        "regrew": r.regrew.iter().map(|g| json!({
            "id": g.id,
            "title": g.title,
            "occurrence": g.plan.occurrence.render(),
            "skipped": g.plan.skipped,
            "due": g.plan.due.render(),
            "reopened": g.reopened,
            "wake": g.plan.wake,
            "awaiting": g.awaiting.as_ref().map(|a| json!({"who": a.who, "already": a.already})),
        })).collect::<Vec<_>>(),
        "held": r.held.iter().map(|(id, why)| json!({"id": id, "reason": why})).collect::<Vec<_>>(),
    })
}

/// `inbox --json`: the canonical task objects plus the derived `replied` flag.
pub fn inbox_array(tasks: &[&Task], zone: Zone) -> Value {
    Value::Array(
        tasks
            .iter()
            .map(|t| {
                let mut v = task_value(t, zone);
                if let Value::Object(m) = &mut v {
                    m.insert("replied".into(), json!(crate::store::is_replied(t)));
                    // Why it awaits an agent (`answered`|`requested`), else null.
                    let why = crate::store::agent_why(t).map(|w| w.as_str());
                    m.insert("why".into(), json!(why));
                }
                v
            })
            .collect(),
    )
}

pub fn tasks_array(tasks: &[Task], zone: Zone) -> Value {
    Value::Array(tasks.iter().map(|t| task_value(t, zone)).collect())
}

/// JSON for a freshly created task: the canonical task object plus `file`,
/// its on-disk path on this machine, for scripting `create --json` (`path` is
/// the farm-relative one, as for every document; before the contract it held
/// the absolute path).
pub fn create_value(t: &Task, file: &Path, zone: Zone) -> Value {
    let mut v = task_value(t, zone);
    if let Value::Object(m) = &mut v {
        m.insert("file".into(), json!(file.display().to_string()));
    }
    v
}

/// A body's notes as `show --json` lists them (`ts`, `actor`, `meta`, `text`):
/// one shape for every kind with the notes capability. `None` for a body with
/// none.
fn notes_value(body: &str) -> Option<Value> {
    let notes = crate::store::parse_notes(body);
    if notes.is_empty() {
        return None;
    }
    Some(Value::Array(
        notes
            .iter()
            .map(|n| json!({"ts": n.ts, "actor": n.actor, "meta": meta_value(&n.meta), "text": n.text}))
            .collect(),
    ))
}

/// A note's metadata as a JSON object, in file order.
fn meta_value(meta: &[(String, String)]) -> Value {
    Value::Object(meta.iter().map(|(k, v)| (k.clone(), json!(v))).collect())
}

pub fn log_array(entries: &[crate::farm::LogEntry]) -> Value {
    Value::Array(
        entries
            .iter()
            .map(|e| {
                json!({"timestamp": e.ts, "id": e.id, "title": e.title, "actor": e.actor, "meta": meta_value(&e.meta), "note": e.note})
            })
            .collect(),
    )
}

pub fn tangled_array(items: &[(Task, Vec<String>)], zone: Zone) -> Value {
    Value::Array(
        items
            .iter()
            .map(|(t, un)| {
                let mut v = task_value(t, zone);
                if let Value::Object(m) = &mut v {
                    m.insert("unresolved_deps".into(), json!(un));
                }
                v
            })
            .collect(),
    )
}

pub fn show_value(t: &Task, children: &[Task], zone: Zone) -> Value {
    let mut v = task_value(t, zone);
    if let Value::Object(m) = &mut v {
        if let Some(notes) = notes_value(&t.body) {
            m.insert("notes".into(), notes);
        }
        if !children.is_empty() {
            let kids: Vec<Value> = children
                .iter()
                .map(|c| {
                    json!({
                        "kind": kinds::YAK.name,
                        "path": crate::query::yak_path(&c.id),
                        "id": c.id,
                        "status": status_str(c.status),
                        "title": c.title,
                    })
                })
                .collect();
            m.insert("children".into(), Value::Array(kids));
        }
    }
    v
}

pub fn stats_value(s: &Stats) -> Value {
    let mut bt = Map::new();
    for (k, v) in &s.by_type {
        bt.insert(k.clone(), json!(v));
    }
    let mut bp = Map::new();
    for (k, v) in &s.by_priority {
        bp.insert(k.to_string(), json!(v));
    }
    json!({
        "total": s.total,
        "hairy": s.hairy,
        "shaving": s.shaving,
        "shorn": s.shorn,
        "by_type": Value::Object(bt),
        "by_priority": Value::Object(bp),
    })
}

pub fn rollup_value(groups: &[Group]) -> Value {
    Value::Array(
        groups
            .iter()
            .map(|g| {
                let yaks: Vec<Value> = g
                    .yaks
                    .iter()
                    .map(|y| {
                        json!({
                            "id": y.task.id,
                            "status": status_str(y.task.status),
                            "title": y.task.title,
                            "inherited": y.inherited_from.is_some(),
                            "inherited_from": y.inherited_from,
                        })
                    })
                    .collect();
                json!({"source": g.source, "tracker": g.tracker, "key": g.key, "yaks": yaks})
            })
            .collect(),
    )
}

pub fn doctor_array(issues: &[crate::farm::Issue]) -> Value {
    Value::Array(
        issues
            .iter()
            .map(|i| json!({"kind": i.kind.code(), "message": i.message, "ids": i.ids}))
            .collect(),
    )
}

/// A document (dok, session note, source or release dok) for `--json`: its
/// `kind`, farm-relative `path`, `type` (the document's own `type:`), `title`,
/// `description` (or null), `herd` (or null), `tags`, every frontmatter field
/// parsed under `fields`, and with `body` its markdown body and, for a kind
/// with notes (a dok), its `notes` as a yak's `show --json` lists them. A source also
/// has `media_type`, `resource` and `dir` (the stem of `path`, the old key of
/// `source list --json`, kept one release).
pub fn dok_value(p: &crate::doks::Dok, body: bool) -> Value {
    dok_value_hashed(p, body, None)
}

/// [`dok_value`] with, when `hash` is given, the file's `hash` (the one
/// `update --if-hash` checks) after `path`.
pub fn dok_value_hashed(p: &crate::doks::Dok, body: bool, hash: Option<&str>) -> Value {
    let kind = kinds::of_path(&p.path, Some(p)).unwrap_or(&kinds::DOK);
    let mut m = Map::new();
    m.insert("kind".into(), json!(kind.name));
    m.insert("path".into(), json!(p.path));
    if let Some(h) = hash {
        m.insert("hash".into(), json!(h));
    }
    m.insert("type".into(), json!(p.kind()));
    m.insert("title".into(), json!(p.title()));
    m.insert("description".into(), json!(p.description()));
    m.insert("herd".into(), json!(p.herd()));
    m.insert("tags".into(), json!(p.tags()));
    m.insert("fields".into(), p.fields.to_json());
    if *kind == kinds::SOURCE {
        m.insert(
            "media_type".into(),
            json!(p.str_field("media_type").unwrap_or_default()),
        );
        m.insert(
            "resource".into(),
            json!(crate::sources::resource_of(&p.fields)),
        );
        m.insert(
            "dir".into(),
            json!(p.path.strip_suffix(".md").unwrap_or(&p.path)),
        );
    }
    if body {
        m.insert("body".into(), json!(p.file_body()));
        if kind.has(kinds::Cap::Notes)
            && let Some(notes) = notes_value(&p.body)
        {
            m.insert("notes".into(), notes);
        }
    }
    Value::Object(m)
}

/// A source as the document it is (its file, no body), for `source list`.
pub fn source_value(s: &crate::sources::Source) -> Value {
    let page = crate::doks::Dok::new(crate::sources::source_file(&s.dir), s.fields.clone(), "");
    dok_value(&page, false)
}

pub fn print(v: &Value) -> anyhow::Result<()> {
    println!("{}", serde_json::to_string_pretty(v)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task() -> Task {
        Task {
            id: "yak-0001".into(),
            title: "a title".into(),
            kind: "feature".into(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            updated: None,
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Default::default(),
        }
    }

    #[test]
    fn task_value_surfaces_extra_when_present() {
        let mut t = task();
        t.fields = crate::fields::Fields::parse("wat: foo\ncommit: [3f2a9c1]");
        let v = task_value(&t, Zone::Machine);
        assert_eq!(v["extra"], json!({"wat": "foo", "commit": ["3f2a9c1"]}));
    }

    #[test]
    fn task_value_omits_extra_when_empty() {
        // No unmodeled fields => no `extra` key at all (keeps existing goldens).
        let v = task_value(&task(), Zone::Machine);
        assert!(v.get("extra").is_none());
    }
}
