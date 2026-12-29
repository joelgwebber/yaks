//! Writing yak files and the edits that read then write one: the atomic
//! write ([`write`]), status moves, dependencies and reparenting.
//!
//! This module used to hold every farm concern; yaks-f734 split it by
//! concern (design: `/doks/design/architecture-boundaries.md`, slice 5):
//!
//! - [`crate::discovery`]: finding the farm and its git facts (`farm_git`).
//! - [`crate::layout`]: the path rules (`yak_rel_dir` writes a yak's path,
//!   `yak_path_parts` reads it), listing and loading yak files, ids.
//! - [`crate::farmconfig`]: `config.yaml` and `yaks init`.
//! - [`crate::farmlock`]: the farm lock and the per-change commit on release.
//! - [`crate::farmschema`]: the schema number and its refusals.
//! - [`crate::notes`]: the note format and the note texts commands write.
//! - [`crate::times`]: timestamps and durations.
//!
//! Everything is re-exported here for now, so `store::x` still resolves; new
//! code names the owning module.
//!
//! A yak file is a [`crate::document::Document`] read through the typed view
//! [`Task`] (`Task::parse`, `Task::render`); the frontmatter is
//! [`crate::fields::Fields`], the one parser and writer every farm file uses.

use crate::model::{Status, Task};
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

// What used to live here (yaks-f734), re-exported so `store::x` resolves.
pub use crate::discovery::*;
pub use crate::farmconfig::*;
pub use crate::farmschema::*;
pub use crate::layout::*;
pub use crate::notes::*;
pub use crate::times::*;

/// Persistence: a task's file written to a temp file and renamed into place.
/// The text is [`Task::render`].
pub mod write {
    use super::*;

    /// Write a task to its one path, `root/<herd>/yaks/<id>.md` ([`task_path`]),
    /// atomically (temp + rename).
    pub fn save(root: &Path, t: &Task) -> Result<PathBuf> {
        let path = task_path(root, &t.id);
        let dir = path.parent().unwrap_or(root);
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        atomic_write(&path, &t.render())?;
        Ok(path)
    }

    pub fn atomic_write(path: &Path, text: &str) -> Result<()> {
        let dir = path.parent().context("path has no parent directory")?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .context("path has no file name")?;
        let tmp = dir.join(format!(".{}.{}.tmp", name, std::process::id()));
        fs::write(&tmp, text).with_context(|| format!("writing {}", tmp.display()))?;
        fs::rename(&tmp, path).with_context(|| format!("renaming into {}", path.display()))?;
        Ok(())
    }
}

/// Result of a status move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveOutcome {
    Moved,
    AlreadyThere,
    NotFound,
}

/// Locate a task's file by id, with its status: the flat `<root>/<id>.md`
/// (status read from its frontmatter).
pub fn find_task_file(root: &Path, id: &str) -> Option<(Status, PathBuf)> {
    let p = task_path(root, id);
    if !p.is_file() {
        return None;
    }
    let status = fs::read_to_string(&p)
        .ok()
        .and_then(|text| Task::parse(&text))
        .map_or(Status::Hairy, |t| t.status);
    Some((status, p))
}

/// Move a task to `dest`: set its `status:` field and rewrite it in place
/// with a bumped `updated`; the file does not move. A no-op when the task is
/// already at `dest`.
///
/// Every real move also appends a transition entry to the body, in the note
/// shape (`▸ <ts> [<actor>]` or `#### <ts>`) + `moved: <from> -> <to>` (see
/// [`transition_text`]), so the file alone says who moved the yak and when;
/// `actor` is resolved by the caller (see `actor::resolve`). The caller holds
/// the farm lock.
pub fn move_task(root: &Path, id: &str, dest: Status, actor: Option<&str>) -> Result<MoveOutcome> {
    move_task_with(root, id, dest, actor, &[])
}

/// [`move_task`], with `extra` metadata on its entry after `kind`/`from`/`to`
/// (`child: <id>` on a parent that `shave` moved for its child, yaks-cfa6).
pub fn move_task_with(
    root: &Path,
    id: &str,
    dest: Status,
    actor: Option<&str>,
    extra: &[(&str, &str)],
) -> Result<MoveOutcome> {
    let path = task_path(root, id);
    if !path.is_file() {
        return Ok(MoveOutcome::NotFound);
    }
    // One read: the status that says "already there" and the task to rewrite
    // come from the same parse (a file that does not parse counts as hairy for
    // the first, and is an error for the second, as `find_task_file` has it).
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let parsed = Task::parse(&text);
    let status = parsed.as_ref().map_or(Status::Hairy, |t| t.status);
    if status == dest {
        return Ok(MoveOutcome::AlreadyThere);
    }
    let mut task = parsed.with_context(|| format!("parsing {} before move", path.display()))?;
    let now = now_iso();
    // The harness's thread id, when there is one, ties the move to the thread
    // that made it, whatever name it used (yaks-5d1c).
    let thread = crate::actor::harness_thread();
    let mut meta = vec![
        ("kind", "move"),
        ("from", status.as_str()),
        ("to", dest.as_str()),
    ];
    meta.extend_from_slice(extra);
    if let Some(t) = thread.as_deref() {
        meta.push(("thread", t));
    }
    task.body = append_note_meta_in(
        NoteShape::of_farm(root),
        &task.body,
        &now,
        actor,
        &meta,
        &transition_text(status, dest),
    );
    task.status = dest;
    write::save(root, &task)?;
    Ok(MoveOutcome::Moved)
}

/// Load a single task by id (see [`find_task_file`]).
pub fn load_task_by_id(root: &Path, id: &str) -> Result<Option<Task>> {
    let path = task_path(root, id);
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(Task::parse(&text))
}

/// Outcome of a dependency edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepOutcome {
    Added,
    AlreadyDep,
    Removed,
    NotDep,
    TaskNotFound,
    DepNotFound,
}

/// Add `dep` to `id`'s depends_on (dep must exist; no-op if already present).
pub fn add_dep(root: &Path, id: &str, dep: &str) -> Result<DepOutcome> {
    let Some(mut task) = load_task_by_id(root, id)? else {
        return Ok(DepOutcome::TaskNotFound);
    };
    if find_task_file(root, dep).is_none() {
        return Ok(DepOutcome::DepNotFound);
    }
    if task.depends_on.iter().any(|d| d == dep) {
        return Ok(DepOutcome::AlreadyDep);
    }
    task.depends_on.push(dep.to_string());
    write::save(root, &task)?;
    Ok(DepOutcome::Added)
}

/// Remove `dep` from `id`'s depends_on (no existence check on dep, per Python).
pub fn remove_dep(root: &Path, id: &str, dep: &str) -> Result<DepOutcome> {
    let Some(mut task) = load_task_by_id(root, id)? else {
        return Ok(DepOutcome::TaskNotFound);
    };
    if !task.depends_on.iter().any(|d| d == dep) {
        return Ok(DepOutcome::NotDep);
    }
    task.depends_on.retain(|d| d != dep);
    write::save(root, &task)?;
    Ok(DepOutcome::Removed)
}

/// Outcome of a reparent attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reparent {
    Done { new_parent: Option<String> },
    Error(String),
}

/// Repoint `id` under `new_parent` (None promotes to top-level). Mirrors
/// yaklib.reparent: guards self/missing/descendant/no-op cases.
pub fn reparent(root: &Path, id: &str, new_parent: Option<String>) -> Result<Reparent> {
    let all = load(
        root,
        &[Status::Hairy, Status::Shaving, Status::Shorn, Status::Dead],
    )?;
    let Some(task) = all.iter().find(|t| t.id == id) else {
        return Ok(Reparent::Error(format!("task {id} not found")));
    };
    let old_parent = task.parent.clone();
    if let Some(np) = &new_parent {
        if np == id {
            return Ok(Reparent::Error(
                "cannot reparent a task under itself".into(),
            ));
        }
        if !all.iter().any(|t| &t.id == np) {
            return Ok(Reparent::Error(format!("parent task {np} not found")));
        }
        if crate::filter::descendant_ids(&all, id, true).contains(np.as_str()) {
            return Ok(Reparent::Error(
                "cannot reparent under own descendant".into(),
            ));
        }
        if old_parent.as_deref() == Some(np.as_str()) {
            return Ok(Reparent::Error(format!("{id} is already a child of {np}")));
        }
    } else if old_parent.is_none() {
        return Ok(Reparent::Error(format!("{id} is already a top-level task")));
    }
    let mut t = task.clone();
    t.parent = new_parent.clone();
    write::save(root, &t)?;
    Ok(Reparent::Done { new_parent })
}

#[cfg(test)]
mod tests {
    #[test]
    fn farm_relative_reads_both_layouts() {
        use super::farm_relative as rel;
        assert_eq!(rel(".yaks/h/yaks/h-1.md"), "h/yaks/h-1.md");
        assert_eq!(rel("sub/.yaks/h/yaks/h-1.md"), "h/yaks/h-1.md");
        assert_eq!(rel("h/yaks/h-1.md"), "h/yaks/h-1.md");
        assert_eq!(rel("config.yaml"), "config.yaml");
        assert_eq!(rel(".yaks"), ".yaks");
        assert_eq!(rel(".yaks/"), "");
        assert_eq!(rel(".gitattributes"), ".gitattributes");
    }

    /// yaks-0370: `attach --caption` writes the markdown title; a plain link
    /// is unchanged, and a caption cannot break out of its quotes.
    #[test]
    fn attachment_link_titled_writes_an_escaped_title() {
        use super::attachment_link_titled as link;
        assert_eq!(link("y-1", "a.png", None), "![a](y-1/a.png)");
        assert_eq!(link("y-1", "a.png", Some("  ")), "![a](y-1/a.png)");
        assert_eq!(
            link("y-1", "my shot.png", Some("The login page\non mobile")),
            "![my shot](y-1/my%20shot.png \"The login page on mobile\")"
        );
        assert_eq!(
            link("y-1", "log.txt", Some("say \"hi\" \\ now")),
            "[log](y-1/log.txt \"say \\\"hi\\\" \\\\ now\")"
        );
    }

    /// yaks-c69d: `min_version:` warns an older binary (and only an older one).
    #[test]
    fn min_version_warns_only_an_older_yaks() {
        use super::{min_version_notice, read_config};
        let dir = std::env::temp_dir().join(format!("yaks-minver-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let with = |text: &str| {
            std::fs::write(dir.join("config.yaml"), text).unwrap();
            min_version_notice(&dir)
        };
        assert_eq!(with("herd: t\n"), None, "no floor, no warning");
        assert_eq!(with("min_version: 0.0.1\n"), None, "older floor");
        let have = crate::skills::version();
        assert_eq!(with(&format!("min_version: {have}\n")), None, "equal floor");
        let msg = with("min_version: \"v999.0.0\"\n").expect("a newer floor warns");
        assert!(msg.contains("999.0.0 or newer"), "{msg}");
        assert!(msg.contains(&format!("(this is {have})")), "{msg}");
        assert!(msg.contains("npm i -g @j15r/yaks@latest"), "{msg}");
        assert_eq!(read_config(&dir).min_version.as_deref(), Some("999.0.0"));
    }

    #[test]
    fn sync_interval_parses_seconds_and_units_and_off() {
        use super::{DEFAULT_SYNC_INTERVAL, parse_sync_interval, read_config};
        use std::time::Duration;
        let secs = |n| Some(Some(Duration::from_secs(n)));
        assert_eq!(parse_sync_interval("90"), secs(90));
        assert_eq!(parse_sync_interval("30s"), secs(30));
        assert_eq!(parse_sync_interval(" 5m "), secs(300));
        assert_eq!(parse_sync_interval("2H"), secs(7200));
        for off in ["0", "0m", "off", "OFF", "false"] {
            assert_eq!(parse_sync_interval(off), Some(None), "{off}");
        }
        for bad in ["", "soon", "-5", "5x", "m", "1.5m"] {
            assert_eq!(parse_sync_interval(bad), None, "{bad}");
        }
        // Through the config: absent -> 5m; set; off; a typo keeps the default.
        let dir = std::env::temp_dir().join(format!("yaks-syncint-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let read = |text: &str| {
            std::fs::write(dir.join("config.yaml"), text).unwrap();
            read_config(&dir).sync_interval
        };
        assert_eq!(read("herd: t\n"), Some(DEFAULT_SYNC_INTERVAL));
        assert_eq!(DEFAULT_SYNC_INTERVAL, Duration::from_secs(300));
        assert_eq!(read("sync_interval: 30s\n"), Some(Duration::from_secs(30)));
        assert_eq!(read("sync_interval: off\n"), None);
        assert_eq!(read("sync_interval: 0\n"), None);
        assert_eq!(
            read("sync_interval: \"5m\" # why\n"),
            Some(Duration::from_secs(300))
        );
        assert_eq!(read("sync_interval: soon\n"), Some(DEFAULT_SYNC_INTERVAL));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn timezone_is_a_farm_wide_iana_name_and_a_bad_one_falls_back_with_a_warning() {
        use super::{read_config, timezone_notice};
        use crate::zone::Zone;
        let dir = std::env::temp_dir().join(format!("yaks-tz-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let read = |text: &str| {
            std::fs::write(dir.join("config.yaml"), text).unwrap();
            read_config(&dir)
        };
        // Absent: the machine's zone, no warning.
        let c = read("herd: t\n");
        assert_eq!((c.timezone.clone(), c.zone()), (None, Zone::Machine));
        assert_eq!(timezone_notice(&dir), None);
        // Named: the compiled-in database's zone; quotes are fine.
        let c = read("timezone: \"America/New_York\"\n");
        assert_eq!(c.zone(), Zone::parse("America/New_York").unwrap());
        assert_eq!(timezone_notice(&dir), None);
        // Farm-wide: a herd block's `timezone:` is not read.
        let c = read("herds:\n  web:\n    timezone: Asia/Tokyo\n");
        assert_eq!((c.timezone.clone(), c.zone()), (None, Zone::Machine));
        // Unknown: the machine's zone, and a warning that names the value.
        let c = read("timezone: Mars/Olympus\n");
        assert_eq!(c.zone(), Zone::Machine);
        let msg = timezone_notice(&dir).expect("an unknown zone warns");
        assert!(
            msg.contains("Mars/Olympus") && msg.contains("machine"),
            "{msg}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::*;
    use crate::model::Status;

    fn sample() -> Task {
        Task {
            id: "yaksrs-6b8c".into(),
            title: "Task model: full fields + serialize (round-trip)".into(),
            kind: "task".into(),
            priority: 2,
            status: Status::Shaving,
            created: Some("2026-08-19T00:00:00Z".into()),
            parent: Some("yaksrs-6e21".into()),
            tags: vec!["rust".into()],
            depends_on: vec!["yaksrs-aaaa".into(), "yaksrs-bbbb".into()],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: crate::document::Document::new(
                "",
                Default::default(),
                "First line.\n\n---\n\u{25b8} 2026-08-19T02:00:00Z\nA note with an apostrophe: don't panic.",
            ),
        }
    }

    #[test]
    fn round_trip_preserves_all_fields() {
        let t = sample();
        let text = t.render();
        let parsed = Task::parse(&text).expect("should parse");
        assert_eq!(parsed, t);
    }

    #[test]
    fn prs_round_trip_as_a_block_list_after_source_and_parse_inline() {
        let mut t = sample();
        t.source = Some("https://example.com/PROJ-1".into());
        t.prs = vec![
            "https://github.com/o/r/pull/1".into(),
            "https://github.com/o/r/pull/2".into(),
        ];
        let text = t.render();
        assert!(
            text.contains(
                "source: https://example.com/PROJ-1\nprs:\n- https://github.com/o/r/pull/1\n\
                 - https://github.com/o/r/pull/2\n"
            ),
            "{text}"
        );
        assert_eq!(Task::parse(&text).unwrap(), t);

        // Inline form parses to the same list; an empty list is omitted.
        let inline = text.replace(
            "prs:\n- https://github.com/o/r/pull/1\n- https://github.com/o/r/pull/2\n",
            "prs: [https://github.com/o/r/pull/1, 'https://github.com/o/r/pull/2']\n",
        );
        assert_eq!(Task::parse(&inline).unwrap().prs, t.prs);
        t.prs.clear();
        assert!(!t.render().contains("prs:"));
    }

    /// Every yak file under `$YAKS_ROUNDTRIP_DIR` (a farm, or several) parses
    /// and every other markdown file as a [`crate::document::Document`] (a
    /// dok, session note, source, schema, attachment), and writes it back
    /// **in place** through the same writers the commands use. Run it on a
    /// copy of a farm that is a git checkout; `git diff --stat` there must
    /// be empty (yaks-8fb0's zero-diff gate):
    ///
    /// ```sh
    /// cp -R "$(yaks path)/." /tmp/rt && \
    ///   YAKS_ROUNDTRIP_DIR=/tmp/rt cargo test real_farms_round_trip -- --ignored \
    ///   && git -C /tmp/rt diff --stat
    /// ```
    ///
    /// It also checks that each yak re-parses equal and that a one-field edit
    /// changes only that key's lines. Ignored: run by hand.
    #[test]
    #[ignore]
    fn real_farms_round_trip() {
        let Ok(dir) = std::env::var("YAKS_ROUNDTRIP_DIR") else {
            return;
        };
        let mut stack = vec![PathBuf::from(dir)];
        let (mut yaks, mut docs, mut bad) = (0, 0, Vec::new());
        while let Some(d) = stack.pop() {
            for e in fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.file_name().is_some_and(|n| n == ".git") {
                    continue;
                }
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                if p.extension() != Some("md".as_ref()) {
                    continue;
                }
                let Ok(text) = fs::read_to_string(&p) else {
                    continue;
                };
                let in_yaks = p.parent().and_then(|x| x.file_name()) == Some("yaks".as_ref());
                if let Some(t) = Task::parse(&text).filter(|_| in_yaks) {
                    yaks += 1;
                    let again = Task::parse(&t.render()).unwrap();
                    if again != t {
                        bad.push(format!("{}: re-parse differs", p.display()));
                    }
                    // An edit of one field changes only that key's lines.
                    let mut edited = t.clone();
                    edited.priority = if t.priority == 1 { 2 } else { 1 };
                    let changed: Vec<String> = diff_lines(&text, &edited.render());
                    if !(changed.len() == 2
                        && changed.iter().all(|l| l[1..].starts_with("priority: "))
                        || changed.len() == 1 && changed[0].starts_with("+priority: "))
                    {
                        bad.push(format!(
                            "{}: a priority edit changed {changed:?}",
                            p.display()
                        ));
                    }
                    // Saved the way every command saves a yak, at its own path.
                    write::atomic_write(&p, &t.render()).unwrap();
                } else {
                    docs += 1;
                    let rel = p.to_string_lossy().to_string();
                    let dok = crate::doks::Dok::parse(&rel, &text);
                    write::atomic_write(&p, &dok.render()).unwrap();
                }
            }
        }
        eprintln!("{yaks} yaks and {docs} other documents loaded and saved in place");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// The lines of `a` and `b` that differ, `-` and `+` prefixed (a
    /// multiset difference: enough to say which lines an edit touched).
    fn diff_lines(a: &str, b: &str) -> Vec<String> {
        let mut left: Vec<&str> = a.lines().collect();
        let mut out = Vec::new();
        for l in b.lines() {
            match left.iter().position(|x| *x == l) {
                Some(i) => {
                    left.remove(i);
                }
                None => out.push(format!("+{l}")),
            }
        }
        out.extend(left.into_iter().map(|l| format!("-{l}")));
        out
    }

    #[test]
    fn nested_keys_of_an_unknown_field_never_shadow_built_in_ones() {
        let text = "---\nid: t-1\ntitle: real\nstatus: hairy\ntype: task\npriority: 3\nsources:\n  - id: file\n    title: nested\n    status: shorn\n---\n";
        let t = Task::parse(text).unwrap();
        assert_eq!(
            (t.id.as_str(), t.title.as_str(), t.status),
            ("t-1", "real", Status::Hairy)
        );
        assert_eq!(
            t.fields.get("sources").unwrap().to_json(),
            serde_json::json!([{"id": "file", "title": "nested", "status": "shorn"}])
        );
        assert_eq!(t.render(), text);
    }

    #[test]
    fn prs_do_not_disturb_unknown_frontmatter() {
        let text = "---\nid: t-1\ntitle: x\ntype: task\npriority: 3\nprs:\n- https://g/pull/1\n\
            assignee: alice\nreviewers:\n- bob\n---\n\nbody\n";
        let t = Task::parse(text).unwrap();
        assert_eq!(t.prs, ["https://g/pull/1"]);
        assert_eq!(
            t.extra().lines().collect::<Vec<_>>(),
            ["assignee: alice", "reviewers:", "- bob"]
        );
        let again = Task::parse(&t.render()).unwrap();
        assert_eq!(again, t);
    }

    #[test]
    fn verify_field_round_trips() {
        let mut t = sample();
        // A ': ' and apostrophes force YAML quoting; the round-trip must be exact.
        t.verify = Some("cargo test -- --ignored && echo 'ok: done'".into());
        let text = t.render();
        let parsed = Task::parse(&text).expect("should parse");
        assert_eq!(parsed.verify, t.verify);
        assert_eq!(parsed, t);
    }

    #[test]
    fn unknown_frontmatter_survives_a_round_trip() {
        // A farm written by a newer/other tool: fields this binary doesn't model,
        // both scalar and block-style, plus a real note. None may be dropped.
        let text = "---\n\
            id: yaksrs-9f0a\n\
            title: forward compat\n\
            type: task\n\
            priority: 3\n\
            assignee: alice\n\
            reviewers:\n\
            - bob\n\
            - carol\n\
            ---\n\
            Body.\n";
        let parsed = Task::parse(text).expect("should parse");
        // Unknown keys are captured verbatim, not lost to the `_ =>` arm.
        assert_eq!(
            parsed.extra().lines().collect::<Vec<_>>(),
            vec!["assignee: alice", "reviewers:", "- bob", "- carol"]
        );
        // ...and a re-render keeps them (after the known fields) and re-parses equal.
        let rendered = parsed.render();
        assert!(rendered.contains("assignee: alice"), "{rendered}");
        assert!(
            rendered.contains("reviewers:\n- bob\n- carol\n"),
            "{rendered}"
        );
        assert_eq!(Task::parse(&rendered).unwrap(), parsed);
    }

    #[test]
    fn timestamps_quoted_priority_plain_id_plain() {
        let text = sample().render();
        assert!(
            text.contains("\ncreated: '2026-08-19T00:00:00Z'\n"),
            "{text}"
        );
        assert!(text.contains("\npriority: 2\n"), "{text}");
        assert!(text.contains("\nid: yaksrs-6b8c\n"), "{text}");
        // Title has ": " so it must be single-quoted.
        assert!(text.contains("\ntitle: 'Task model: full fields"), "{text}");
        // Block list at column 0.
        assert!(
            text.contains("\ndepends_on:\n- yaksrs-aaaa\n- yaksrs-bbbb\n"),
            "{text}"
        );
    }

    #[test]
    fn quoting_escapes_apostrophes_and_round_trips() {
        // ": " forces single-quoting; the inner apostrophe must be doubled ('').
        let mut t = sample();
        t.title = "it's: a tricky one".into();
        let text = t.render();
        assert!(text.contains("title: 'it''s: a tricky one'"), "{text}");
        let parsed = Task::parse(&text).unwrap();
        assert_eq!(parsed.title, "it's: a tricky one");
    }

    #[test]
    fn plain_when_safe() {
        // Punctuation that does NOT require quoting stays plain and round-trips.
        let mut t = sample();
        t.title = "don't \"stop\" now".into();
        let text = t.render();
        assert!(text.contains("title: don't \"stop\" now\n"), "{text}");
        let parsed = Task::parse(&text).unwrap();
        assert_eq!(parsed.title, "don't \"stop\" now");
    }
}

#[cfg(test)]
mod move_tests {
    use super::*;
    use crate::model::Status;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root() -> PathBuf {
        let mut p = std::env::temp_dir();
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        p.push(format!("yaksrs-test-{}-{}", std::process::id(), n));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn task(id: &str, status: Status) -> Task {
        Task {
            id: id.into(),
            title: "move me".into(),
            kind: "task".into(),
            priority: 3,
            status,
            created: Some("2026-01-01T00:00:00Z".into()),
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
    fn config_parses_verify_map_and_block_closes() {
        let root = temp_root();
        // A key AFTER the nested verify block (inline_images) must still parse — i.e.
        // the non-indented line closes the block.
        fs::write(
            root.join("config.yaml"),
            "prefix: yaks\nverify:\n  ui: cargo test docshots\n  cli: cargo test -p yaks\n  default: cargo test --workspace\ninline_images: false\n",
        )
        .unwrap();
        let c = read_config(&root);
        assert_eq!(c.prefix, "yaks");
        assert!(
            !c.inline_images,
            "inline_images after the verify block still parsed"
        );
        assert_eq!(
            c.verify.get("ui").map(String::as_str),
            Some("cargo test docshots")
        );
        assert_eq!(
            c.verify.get("cli").map(String::as_str),
            Some("cargo test -p yaks")
        );
        assert_eq!(
            c.verify.get("default").map(String::as_str),
            Some("cargo test --workspace")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn declare_herds_inserts_in_block_and_preserves_overrides() {
        // yaks-095a: adding a herd to an existing `herds:` block must land
        // INSIDE the block and leave comments + per-herd overrides intact.
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "herd: core\nverify:\n  default: cargo test\n\n# declared herds\nherds:\n  core:\n    default_priority: 1\n    verify:\n      default: make check\ninline_images: true\n",
        )
        .unwrap();
        let added = declare_herds(&root, &["web".to_string(), "core".to_string()]).unwrap();
        assert_eq!(added, vec!["web".to_string()], "only the new herd is added");
        let text = fs::read_to_string(root.join("config.yaml")).unwrap();
        // Landed inside the block: before the next top-level key.
        let web_i = text.lines().position(|l| l.trim() == "web:").unwrap();
        let next_i = text
            .lines()
            .position(|l| l.starts_with("inline_images"))
            .unwrap();
        assert!(web_i < next_i, "herd entry inside the block:\n{text}");
        // Comments and the per-herd override survive, and both herds resolve.
        assert!(text.contains("# declared herds"));
        let c = read_config(&root);
        assert_eq!(c.known_herds(), vec!["core".to_string(), "web".to_string()]);
        assert_eq!(c.default_priority_for("core"), 1);
        assert_eq!(
            c.resolve_verify(&[], Some("core")),
            Some("make check".to_string())
        );
        // Still the global lever for the new herd (cascade intact).
        assert_eq!(
            c.resolve_verify(&[], Some("web")),
            Some("cargo test".to_string())
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn declare_herds_seeds_a_new_block_with_existing_herds() {
        // With no `herds:` block, materializing one must also list the farm's
        // current herds (its default herd + prefixes on disk), or the pickers
        // would suddenly see only the merged-in herd.
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "herd: core\ninline_images: true\n",
        )
        .unwrap();
        write::save(
            &root,
            &crate::model::Task {
                id: "ops-0001".into(),
                title: "t".into(),
                kind: "task".into(),
                priority: 3,
                status: Status::Hairy,
                created: None,
                parent: None,
                tags: vec![],
                depends_on: vec![],
                source: None,
                prs: Vec::new(),
                needs: None,
                verify: None,
                doc: Default::default(),
            },
        )
        .unwrap();
        let added = declare_herds(&root, &["web".to_string()]).unwrap();
        assert_eq!(added, vec!["web".to_string()]);
        let known = read_config(&root).known_herds();
        assert_eq!(
            known,
            vec!["core".to_string(), "ops".to_string(), "web".to_string()],
            "new block keeps the config herd and on-disk prefixes"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn config_ignores_comments_inside_blocks() {
        // Regression (yaks-451d): an inline `#` comment inside the verify: (or
        // herds:) block must NOT terminate the block. Before the fix, the
        // comment line — having no `key: value` — reset the parser to Top, so
        // every entry after it (here cli/default) was silently dropped and
        // `yaks verify` failed to resolve a lever.
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "herd: yaks\n# a top-level comment\nverify:\n  # ui is the gate\n  ui: cargo test -p yaks\n  cli: cargo test -p yaks\n  default: cargo test --workspace\nherds:\n  # the real herd\n  yaks:\n  test:\n    # per-herd lever\n    verify:\n      default: echo test-lever\n",
        )
        .unwrap();
        let c = read_config(&root);
        assert_eq!(c.prefix, "yaks");
        // Every verify entry survives the interleaved comments.
        assert_eq!(
            c.verify.get("ui").map(String::as_str),
            Some("cargo test -p yaks")
        );
        assert_eq!(
            c.verify.get("cli").map(String::as_str),
            Some("cargo test -p yaks")
        );
        assert_eq!(
            c.verify.get("default").map(String::as_str),
            Some("cargo test --workspace")
        );
        // The herds: block and its per-herd verify also survive.
        assert_eq!(
            c.known_herds(),
            vec!["test".to_string(), "yaks".to_string()]
        );
        assert_eq!(
            c.resolve_verify(&[], Some("test")),
            Some("echo test-lever".to_string())
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn config_resolve_verify_precedence() {
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "verify:\n  ui: UI\n  cli: CLI\n  default: DEF\n",
        )
        .unwrap();
        let c = read_config(&root);
        // First of the yak's labels with an entry wins (label order, not config order).
        assert_eq!(
            c.resolve_verify(&["cli".into(), "ui".into()], None)
                .as_deref(),
            Some("CLI")
        );
        // No matching label -> the `default` entry.
        assert_eq!(
            c.resolve_verify(&["docs".into()], None).as_deref(),
            Some("DEF")
        );
        assert_eq!(c.resolve_verify(&[], None).as_deref(), Some("DEF"));
        let _ = fs::remove_dir_all(&root);

        // With no `default`, an unmatched label resolves to nothing.
        let root2 = temp_root();
        fs::write(root2.join("config.yaml"), "verify:\n  ui: UI\n").unwrap();
        let c2 = read_config(&root2);
        assert_eq!(c2.resolve_verify(&["docs".into()], None), None);
        assert_eq!(
            c2.resolve_verify(&["ui".into()], None).as_deref(),
            Some("UI")
        );
        let _ = fs::remove_dir_all(&root2);
    }

    #[test]
    fn config_parses_herds_and_cascades_global_to_herd() {
        let root = temp_root();
        fs::write(
            root.join("config.yaml"),
            "prefix: core\ndefault_type: task\ndefault_priority: 3\nverify:\n  default: cargo test\nherds:\n  core:\n    default_priority: 1\n    verify:\n      default: cargo test --workspace\n  web:\n    default_type: feature\n",
        )
        .unwrap();
        let c = read_config(&root);
        assert_eq!(c.known_herds(), vec!["core".to_string(), "web".to_string()]);
        // Scalars cascade global -> herd.
        assert_eq!(c.default_priority_for("core"), 1); // herd override
        assert_eq!(c.default_priority_for("web"), 3); // inherits global
        assert_eq!(c.default_type_for("web"), "feature"); // herd override
        assert_eq!(c.default_type_for("core"), "task"); // inherits global
        // verify cascades per lookup key: herd default, else global default.
        assert_eq!(
            c.resolve_verify(&[], Some("core")).as_deref(),
            Some("cargo test --workspace")
        );
        assert_eq!(
            c.resolve_verify(&[], Some("web")).as_deref(),
            Some("cargo test")
        );
        assert_eq!(c.resolve_verify(&[], None).as_deref(), Some("cargo test"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn move_edits_status_in_place_and_bumps_updated() {
        let root = temp_root();
        write::save(&root, &task("yaksrs-mv01", Status::Hairy)).unwrap();
        let path = task_path(&root, "yaksrs-mv01");
        assert!(path.is_file());

        assert_eq!(
            move_task(&root, "yaksrs-mv01", Status::Shaving, None).unwrap(),
            MoveOutcome::Moved
        );
        // The file stays put; only its `status:` changes (no `updated:`
        // stamp since schema 11).
        assert!(path.is_file());
        assert!(!root.join("shaving").exists() && !root.join("hairy").exists());

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("\nstatus: shaving\n"), "{text}");
        // The parser takes the status from the file, not the fallback.
        let moved = Task::parse(&text).unwrap();
        assert_eq!(moved.status, Status::Shaving);
        assert!(!text.contains("updated:"), "{text}");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn move_is_noop_when_already_there_and_reports_missing() {
        let root = temp_root();
        write::save(&root, &task("yaksrs-mv02", Status::Shorn)).unwrap();
        assert_eq!(
            move_task(&root, "yaksrs-mv02", Status::Shorn, None).unwrap(),
            MoveOutcome::AlreadyThere
        );
        assert_eq!(
            move_task(&root, "does-not-exist", Status::Hairy, None).unwrap(),
            MoveOutcome::NotFound
        );
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod graph_tests {
    use super::*;
    use crate::model::Status;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root() -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "yaksrs-graph-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn mk(root: &Path, id: &str, parent: Option<&str>) {
        let t = Task {
            id: id.into(),
            title: id.into(),
            kind: "task".into(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            parent: parent.map(String::from),
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Default::default(),
        };
        write::save(root, &t).unwrap();
    }

    #[test]
    fn dep_add_remove_lifecycle() {
        let root = temp_root();
        mk(&root, "yaksrs-a", None);
        mk(&root, "yaksrs-b", None);
        assert_eq!(
            add_dep(&root, "yaksrs-a", "yaksrs-b").unwrap(),
            DepOutcome::Added
        );
        assert_eq!(
            add_dep(&root, "yaksrs-a", "yaksrs-b").unwrap(),
            DepOutcome::AlreadyDep
        );
        assert_eq!(
            add_dep(&root, "yaksrs-a", "ghost").unwrap(),
            DepOutcome::DepNotFound
        );
        assert_eq!(
            add_dep(&root, "ghost", "yaksrs-b").unwrap(),
            DepOutcome::TaskNotFound
        );
        assert_eq!(
            load_task_by_id(&root, "yaksrs-a")
                .unwrap()
                .unwrap()
                .depends_on,
            vec!["yaksrs-b".to_string()]
        );
        assert_eq!(
            remove_dep(&root, "yaksrs-a", "yaksrs-b").unwrap(),
            DepOutcome::Removed
        );
        assert_eq!(
            remove_dep(&root, "yaksrs-a", "yaksrs-b").unwrap(),
            DepOutcome::NotDep
        );
        assert!(
            load_task_by_id(&root, "yaksrs-a")
                .unwrap()
                .unwrap()
                .depends_on
                .is_empty()
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reparent_rules() {
        let root = temp_root();
        mk(&root, "yaksrs-p", None);
        mk(&root, "yaksrs-c", None);
        mk(&root, "yaksrs-g", Some("yaksrs-c")); // g is a child of c
        assert!(matches!(
            reparent(&root, "yaksrs-c", Some("yaksrs-c".into())).unwrap(),
            Reparent::Error(_)
        ));
        assert!(matches!(
            reparent(&root, "yaksrs-c", Some("ghost".into())).unwrap(),
            Reparent::Error(_)
        ));
        assert!(matches!(
            reparent(&root, "yaksrs-c", Some("yaksrs-g".into())).unwrap(),
            Reparent::Error(_)
        ));
        assert_eq!(
            reparent(&root, "yaksrs-c", Some("yaksrs-p".into())).unwrap(),
            Reparent::Done {
                new_parent: Some("yaksrs-p".into())
            }
        );
        assert_eq!(
            load_task_by_id(&root, "yaksrs-c")
                .unwrap()
                .unwrap()
                .parent
                .as_deref(),
            Some("yaksrs-p")
        );
        assert!(matches!(
            reparent(&root, "yaksrs-c", Some("yaksrs-p".into())).unwrap(),
            Reparent::Error(_)
        ));
        assert_eq!(
            reparent(&root, "yaksrs-c", None).unwrap(),
            Reparent::Done { new_parent: None }
        );
        assert!(matches!(
            reparent(&root, "yaksrs-c", None).unwrap(),
            Reparent::Error(_)
        ));
        let _ = fs::remove_dir_all(&root);
    }
}
