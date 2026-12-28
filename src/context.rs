//! `yaks context` (yaks-c720): one read-only command that orients a session in a farm.
//!
//! A session used to start with five or six round trips (the version, who am I, the farm's sync
//! state, the inbox, what is ready), each a command the farm could answer from the same files.
//! This is that answer in one: the farm and where it stands against its upstream, the actor and
//! why, the yaks this actor has claimed, what waits on a human or an agent, what is ready and
//! what is overdue, and what to read. It is harness-neutral: a Pi extension, a hook in another
//! harness or a wrapper script reads the same document.
//!
//! Everything here is built from what the farm already says, with the same definitions as the
//! commands it summarises (`tick`, `sheds`, `status`, `inbox`, `next`): [`build`] is pure over
//! loaded yaks, so it is testable with a fixed clock. It never fetches, syncs or writes.

use crate::model::{Status, Task};
use crate::status::SyncState;
use crate::zone::Zone;
use crate::{actor, json, notes, query, recur, sheds};
use chrono::{DateTime, Utc};
use serde_json::{Map, Value, json};

/// Rows listed per section unless `--limit` says otherwise: the digest stays a screenful.
pub const DEFAULT_LIMIT: usize = 5;

/// One yak, summarised: enough to choose it, and to ask `yaks show` for the rest. Not the whole
/// document: a digest that carried each yak's notes would no longer fit a session start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub status: Status,
    pub kind: String,
    pub priority: u8,
    /// `human` or `agent`, when the yak waits on someone.
    pub needs: Option<String>,
    /// For a yak awaiting an agent: `answered` or `requested`.
    pub why: Option<&'static str>,
    /// Its `due:`, as written.
    pub due: Option<String>,
}

impl Row {
    fn of(t: &Task) -> Row {
        Row {
            id: t.id.clone(),
            title: t.title.clone(),
            status: t.status,
            kind: t.kind.clone(),
            priority: t.priority,
            needs: t.needs.clone(),
            why: notes::agent_why(t).map(|w| w.as_str()),
            due: recur::due(t).map(|d| d.render()),
        }
    }
}

/// A section of the digest: how many yaks in all, and the first few.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub count: usize,
    pub rows: Vec<Row>,
}

impl Section {
    fn of<'a>(tasks: impl IntoIterator<Item = &'a Task>, limit: usize) -> Section {
        let all: Vec<&Task> = tasks.into_iter().collect();
        Section {
            count: all.len(),
            rows: all.into_iter().take(limit).map(Row::of).collect(),
        }
    }
}

/// A yak this actor holds (`shaving`, claimed by it), with the time of its newest note on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub row: Row,
    pub last: String,
}

/// Who the writes of this session are stamped as, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Actor {
    pub name: String,
    /// Where the name came from (`--as`, `$YAKS_ACTOR`, `git user.name`, a harness environment, ...).
    pub source: &'static str,
    /// Derived from a harness's environment rather than chosen: a name nobody picked.
    pub derived: bool,
    /// The harness thread this runs in, when it is in one.
    pub thread: Option<String>,
    /// What yaks would say on stderr about this name (a name another worker's notes already carry).
    pub warnings: Vec<String>,
}

/// The farm, and where it stands. Nothing here fetches: it is as of the last fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarmInfo {
    pub path: String,
    /// The farm branch; `None` for a farm that is not one.
    pub branch: Option<String>,
    pub herds: Vec<String>,
    pub sync: Option<SyncState>,
    /// Changed farm files git does not have yet; `None` when git could not say.
    pub uncommitted: Option<usize>,
}

/// A document worth reading at the start of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pointer {
    pub path: String,
    pub why: &'static str,
}

#[derive(Debug, Clone)]
pub struct Context {
    pub version: &'static str,
    pub contract: u32,
    pub limit: usize,
    pub farm: FarmInfo,
    pub actor: Option<Actor>,
    pub claims: Vec<Claim>,
    pub awaiting_human: Section,
    pub awaiting_agent: Section,
    /// Ready to shave and waiting on nobody, most urgent first; what the inbox lists is left out.
    pub next: Section,
    /// How many of the ready yaks there are at each priority (`(1, 0)` entries are left out).
    pub next_by_priority: Vec<(u8, usize)>,
    pub overdue: Section,
    /// Yaks being shaved that this actor does not hold.
    pub shaving_others: usize,
    pub read: Vec<Pointer>,
}

/// What [`build`] reads, loaded by the caller.
pub struct Inputs<'a> {
    /// Every open yak (hairy or shaving).
    pub open: &'a [Task],
    /// The yaks with a `needs:`, in the order `yaks inbox` lists them.
    pub inbox: &'a [Task],
    /// The yaks ready to shave, in the order `yaks next` lists them.
    pub ready: &'a [Task],
    pub farm: FarmInfo,
    pub actor: Option<Actor>,
    pub read: Vec<Pointer>,
    pub now: DateTime<Utc>,
    pub zone: Zone,
    pub limit: usize,
}

/// The digest. Pure.
pub fn build(i: Inputs) -> Context {
    let claims: Vec<Claim> = i
        .actor
        .as_ref()
        .and_then(|a| {
            sheds::build(i.open, i.now)
                .into_iter()
                .find(|s| s.name == a.name)
        })
        .map(|shed| {
            shed.working()
                .filter_map(|t| {
                    let task = i.open.iter().find(|o| o.id == t.id)?;
                    Some(Claim {
                        row: Row::of(task),
                        last: t.last.clone(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let overdue = {
        use crate::lens::{Facts, Sort, SortKey};
        let late: Vec<Task> = i
            .open
            .iter()
            .filter(|t| recur::is_overdue(t, i.now, i.zone))
            .cloned()
            .collect();
        // Most overdue first, as `tick` lists them.
        crate::lens::sorted(late, Sort::by(SortKey::Due), |t| Facts::yak(t, i.zone))
    };
    // Ready, and waiting on nobody: a yak in the inbox is listed there, and is not what a session
    // starts on. Most urgent first, then by id so the order does not wander.
    let mut ready: Vec<&Task> = i.ready.iter().filter(|t| t.needs.is_none()).collect();
    ready.sort_by(|a, b| (a.priority, &a.id).cmp(&(b.priority, &b.id)));
    let mut next_by_priority: Vec<(u8, usize)> = Vec::new();
    for t in &ready {
        match next_by_priority.last_mut() {
            Some((p, n)) if *p == t.priority => *n += 1,
            _ => next_by_priority.push((t.priority, 1)),
        }
    }
    let mine = claims.len();
    let shaving_others = i
        .open
        .iter()
        .filter(|t| t.status == Status::Shaving)
        .count()
        .saturating_sub(mine);
    Context {
        version: env!("CARGO_PKG_VERSION"),
        contract: json::CONTRACT,
        limit: i.limit,
        farm: i.farm,
        actor: i.actor,
        claims,
        awaiting_human: Section::of(i.inbox.iter().filter(|t| t.awaiting_human()), i.limit),
        awaiting_agent: Section::of(i.inbox.iter().filter(|t| t.awaiting_agent()), i.limit),
        next: Section::of(ready, i.limit),
        next_by_priority,
        overdue: Section::of(&overdue, i.limit),
        shaving_others,
        read: i.read,
    }
}

/// The actor of this process, as `yaks whoami` says it, for the farm at `root`.
pub fn current_actor(root: &std::path::Path) -> Option<Actor> {
    let (name, source) = actor::resolve_detail(None)?;
    let thread = actor::harness_thread();
    let warnings = sheds::reuse_warning(root, &name, thread.as_deref())
        .into_iter()
        .collect();
    Some(Actor {
        name,
        source: source.as_str(),
        derived: source == actor::Source::Harness,
        thread,
        warnings,
    })
}

// ---- text ------------------------------------------------------------------------------------

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

fn line(r: &Row) -> String {
    let mut s = format!("{} p{} {} {}", r.id, r.priority, r.kind, clip(&r.title, 78));
    let mut marks: Vec<String> = Vec::new();
    if let Some(w) = r.why {
        marks.push(w.to_string());
    }
    if let Some(d) = &r.due {
        marks.push(format!("due {d}"));
    }
    if !marks.is_empty() {
        s.push_str(&format!(" ({})", marks.join(", ")));
    }
    s
}

fn more(sec: &Section, command: &str) -> Option<String> {
    (sec.count > sec.rows.len())
        .then(|| format!("  … {} more: `{command}`", sec.count - sec.rows.len()))
}

/// The digest as text, a screenful: what a person or an agent reads first.
pub fn render(c: &Context) -> String {
    let mut o = String::new();
    o.push_str(&format!(
        "yaks {} (JSON contract {})\n",
        c.version, c.contract
    ));

    let mut farm = vec![c.farm.path.clone()];
    if let Some(b) = &c.farm.branch {
        farm.push(format!("branch {b}"));
    }
    if !c.farm.herds.is_empty() {
        farm.push(format!(
            "{} {}",
            if c.farm.herds.len() == 1 {
                "herd"
            } else {
                "herds"
            },
            c.farm.herds.join(", ")
        ));
    }
    o.push_str(&format!("farm   {}\n", farm.join(" · ")));
    if let Some(s) = &c.farm.sync {
        let against = match &s.upstream {
            None => "not published (no upstream)".to_string(),
            Some(u) if s.ahead == 0 && s.behind == 0 => format!("in step with {u}"),
            Some(u) => format!("{} ahead, {} behind {u}", s.ahead, s.behind),
        };
        let dirty = match c.farm.uncommitted {
            Some(0) => "nothing uncommitted".to_string(),
            Some(n) => format!("{n} uncommitted"),
            None => "uncommitted: unknown".to_string(),
        };
        o.push_str(&format!(
            "sync   {against} (as of the last fetch) · {dirty}\n"
        ));
    }

    match &c.actor {
        None => o.push_str("you    no name: notes are written unattributed\n"),
        Some(a) => {
            let derived = if a.derived {
                ", derived: nobody chose it"
            } else {
                ""
            };
            o.push_str(&format!("you    {} (from {}{derived})\n", a.name, a.source));
            for w in &a.warnings {
                o.push_str(&format!("       warning: {w}\n"));
            }
        }
    }

    let others = match c.shaving_others {
        0 => String::new(),
        n => format!(" · {n} held by others (`yaks sheds`)"),
    };
    if c.claims.is_empty() {
        o.push_str(&format!("shaving  nothing of yours{others}\n"));
    } else {
        o.push_str(&format!("shaving  yours{others}:\n"));
        for k in &c.claims {
            o.push_str(&format!("  {}\n", line(&k.row)));
        }
    }

    o.push_str(&format!(
        "inbox  {} awaiting a human, {} awaiting an agent\n",
        c.awaiting_human.count, c.awaiting_agent.count
    ));
    for (who, sec, cmd) in [
        ("human", &c.awaiting_human, "yaks inbox --for human"),
        ("agent", &c.awaiting_agent, "yaks inbox --for agent"),
    ] {
        for r in &sec.rows {
            o.push_str(&format!("  {who}  {}\n", line(r)));
        }
        if let Some(m) = more(sec, cmd) {
            o.push_str(&format!("{m}\n"));
        }
    }

    if c.next.count == 0 {
        o.push_str("next   nothing ready\n");
    } else {
        let by: Vec<String> = c
            .next_by_priority
            .iter()
            .map(|(p, n)| format!("p{p} {n}"))
            .collect();
        o.push_str(&format!(
            "next   {} ready ({})\n",
            c.next.count,
            by.join(" · ")
        ));
        for r in &c.next.rows {
            o.push_str(&format!("  {}\n", line(r)));
        }
        if let Some(m) = more(&c.next, "yaks next") {
            o.push_str(&format!("{m}\n"));
        }
    }

    if c.overdue.count > 0 {
        // A yak already listed above (in the inbox, or yours) is not listed twice.
        let shown: std::collections::BTreeSet<&str> = c
            .claims
            .iter()
            .map(|k| &k.row)
            .chain(&c.awaiting_human.rows)
            .chain(&c.awaiting_agent.rows)
            .map(|r| r.id.as_str())
            .collect();
        let fresh: Vec<&Row> = c
            .overdue
            .rows
            .iter()
            .filter(|r| !shown.contains(r.id.as_str()))
            .collect();
        let above = c.overdue.rows.len() - fresh.len();
        let note = if above > 0 {
            format!(" ({above} listed above)")
        } else {
            String::new()
        };
        o.push_str(&format!("overdue  {}{note}\n", c.overdue.count));
        for r in fresh {
            o.push_str(&format!("  {}\n", line(r)));
        }
        if let Some(m) = more(&c.overdue, "yaks list --due") {
            o.push_str(&format!("{m}\n"));
        }
    }

    for p in &c.read {
        o.push_str(&format!(
            "read   /{}: {} (`yaks peek /{}`)\n",
            p.path, p.why, p.path
        ));
    }
    o
}

// ---- json ------------------------------------------------------------------------------------

fn row_value(r: &Row) -> Value {
    let mut m = Map::new();
    m.insert("id".into(), json!(r.id));
    m.insert("path".into(), json!(query::yak_path(&r.id)));
    m.insert("title".into(), json!(r.title));
    m.insert("status".into(), json!(json::status_str(r.status)));
    m.insert("type".into(), json!(r.kind));
    m.insert("priority".into(), json!(r.priority));
    if let Some(n) = &r.needs {
        m.insert("needs".into(), json!(n));
    }
    if let Some(w) = r.why {
        m.insert("why".into(), json!(w));
    }
    if let Some(d) = &r.due {
        m.insert("due".into(), json!(d));
    }
    Value::Object(m)
}

fn section_value(s: &Section) -> Value {
    json!({"count": s.count, "rows": s.rows.iter().map(row_value).collect::<Vec<_>>()})
}

/// The digest as JSON: the contract shape (docs/cli.md, "JSON contract").
pub fn to_json(c: &Context) -> Value {
    json!({
        "version": c.version,
        "contract": c.contract,
        "limit": c.limit,
        "farm": {
            "path": c.farm.path,
            "branch": c.farm.branch,
            "herds": c.farm.herds,
            "sync": c.farm.sync.as_ref().map(|s| json!({
                "upstream": s.upstream,
                "ahead": s.ahead,
                "behind": s.behind,
            })),
            "uncommitted": c.farm.uncommitted,
        },
        "actor": c.actor.as_ref().map(|a| json!({
            "name": a.name,
            "source": a.source,
            "derived": a.derived,
            "thread": a.thread,
            "warnings": a.warnings,
        })),
        "claims": c.claims.iter().map(|k| {
            let mut v = row_value(&k.row);
            if let Value::Object(m) = &mut v {
                m.insert("last_note".into(), json!(k.last));
            }
            v
        }).collect::<Vec<_>>(),
        "inbox": {
            "awaiting_human": section_value(&c.awaiting_human),
            "awaiting_agent": section_value(&c.awaiting_agent),
        },
        "next": {
            "count": c.next.count,
            "by_priority": c.next_by_priority.iter().map(|(p, n)| json!({"priority": p, "count": n})).collect::<Vec<_>>(),
            "rows": c.next.rows.iter().map(row_value).collect::<Vec<_>>(),
        },
        "overdue": section_value(&c.overdue),
        "shaving_others": c.shaving_others,
        "read": c.read.iter().map(|p| json!({"path": p.path, "why": p.why})).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::Value as F;

    fn task(id: &str, title: &str, status: Status) -> Task {
        Task {
            id: id.into(),
            title: title.into(),
            kind: "task".into(),
            priority: 2,
            status,
            created: None,
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: vec![],
            needs: None,
            verify: None,
            doc: Default::default(),
        }
    }

    fn due(t: &mut Task, d: &str) {
        t.fields.set(recur::DUE, &F::Plain(d.into()));
    }

    fn inputs<'a>(open: &'a [Task], inbox: &'a [Task], ready: &'a [Task]) -> Inputs<'a> {
        Inputs {
            open,
            inbox,
            ready,
            farm: FarmInfo {
                path: "/farm".into(),
                branch: Some("yaks".into()),
                herds: vec!["yak".into()],
                sync: Some(SyncState {
                    branch: "yaks".into(),
                    upstream: Some("origin/yaks".into()),
                    ahead: 1,
                    behind: 0,
                }),
                uncommitted: Some(0),
            },
            actor: Some(Actor {
                name: "pi:d76260b2".into(),
                source: "harness environment",
                derived: true,
                thread: None,
                warnings: vec![],
            }),
            read: vec![Pointer {
                path: "doks/lessons.md".into(),
                why: "how to work in this project",
            }],
            now: "2026-12-28T12:00:00Z".parse().unwrap(),
            zone: Zone::default(),
            limit: 2,
        }
    }

    #[test]
    fn sections_count_everything_and_list_the_first_few() {
        let ready: Vec<Task> = (0..5)
            .map(|n| task(&format!("y-{n}"), &format!("yak {n}"), Status::Hairy))
            .collect();
        let c = build(inputs(&ready, &[], &ready));
        assert_eq!(c.next.count, 5);
        assert_eq!(
            c.next.rows.len(),
            2,
            "the limit caps the rows, not the count"
        );
        let text = render(&c);
        assert!(text.contains("next   5 ready (p2 5)"), "{text}");
        assert!(text.contains("… 3 more: `yaks next`"), "{text}");
    }

    #[test]
    fn next_is_most_urgent_first_and_leaves_out_what_the_inbox_lists() {
        let mut low = task("y-a", "low", Status::Hairy);
        low.priority = 4;
        let mut high = task("y-z", "high", Status::Hairy);
        high.priority = 1;
        let mut mid2 = task("y-b", "mid b", Status::Hairy);
        mid2.priority = 2;
        let mut mid1 = task("y-c", "mid c", Status::Hairy);
        mid1.priority = 2;
        let mut asked = task("y-ask", "asked", Status::Hairy);
        asked.priority = 1;
        asked.needs = Some("agent".into());
        let ready = vec![low, high, mid2, mid1, asked];
        let mut inp = inputs(&ready, &[], &ready);
        inp.limit = 3;
        let c = build(inp);
        let ids: Vec<&str> = c.next.rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(
            ids,
            ["y-z", "y-b", "y-c"],
            "priority first, then id; y-ask is not here"
        );
        assert_eq!(
            c.next.count, 4,
            "the yak waiting on someone is not counted either"
        );
        assert_eq!(c.next_by_priority, vec![(1, 1), (2, 2), (4, 1)]);
        assert!(render(&c).contains("next   4 ready (p1 1 · p2 2 · p4 1)"));
    }

    #[test]
    fn overdue_does_not_repeat_what_the_inbox_already_lists() {
        let mut chore = task("y-chore", "tidy", Status::Hairy);
        chore.needs = Some("agent".into());
        due(&mut chore, "2026-12-01");
        let mut plain = task("y-plain", "plain", Status::Hairy);
        due(&mut plain, "2026-12-02");
        let open = vec![chore, plain];
        let mut inp = inputs(&open, &open, &[]);
        inp.limit = 10;
        let c = build(inp);
        assert_eq!(c.overdue.count, 2, "the data keeps both");
        let text = render(&c);
        assert!(text.contains("overdue  2 (1 listed above)"), "{text}");
        assert_eq!(
            text.matches("y-chore").count(),
            1,
            "once, in the inbox: {text}"
        );
        assert_eq!(text.matches("y-plain").count(), 1, "{text}");
    }

    #[test]
    fn it_says_how_many_yaks_others_are_shaving() {
        let mine = {
            let mut t = task("y-mine", "mine", Status::Shaving);
            t.body = "#### 2026-12-28T10:00:00Z\n\n*pi:d76260b2 · kind: move · from: hairy · to: shaving*\n\nmoved: hairy -> shaving\n".into();
            t
        };
        let open = vec![
            mine,
            task("y-1", "theirs", Status::Shaving),
            task("y-2", "theirs too", Status::Shaving),
            task("y-3", "not started", Status::Hairy),
        ];
        let c = build(inputs(&open, &[], &[]));
        assert_eq!(c.shaving_others, 2);
        assert!(
            render(&c).contains("yours · 2 held by others (`yaks sheds`):"),
            "{}",
            render(&c)
        );
    }

    #[test]
    fn the_inbox_splits_into_a_human_and_an_agent_side() {
        let mut ask = task("y-1", "which colour", Status::Hairy);
        ask.needs = Some("human".into());
        let mut req = task("y-2", "tidy the doks", Status::Hairy);
        req.needs = Some("agent".into());
        let open = vec![ask.clone(), req.clone()];
        let c = build(inputs(&open, &open, &[]));
        assert_eq!((c.awaiting_human.count, c.awaiting_agent.count), (1, 1));
        assert_eq!(c.awaiting_agent.rows[0].id, "y-2");
        assert_eq!(c.awaiting_human.rows[0].needs.as_deref(), Some("human"));
    }

    #[test]
    fn overdue_lists_open_yaks_past_their_due_date_most_overdue_first() {
        let mut a = task("y-late", "a", Status::Hairy);
        due(&mut a, "2026-12-20");
        let mut b = task("y-later", "b", Status::Hairy);
        due(&mut b, "2026-12-10");
        let mut soon = task("y-soon", "c", Status::Hairy);
        due(&mut soon, "2027-01-20");
        let mut done = task("y-done", "d", Status::Shorn);
        due(&mut done, "2026-12-01");
        let open = vec![a, b, soon];
        let mut inp = inputs(&open, &[], &[]);
        inp.limit = 10;
        let c = build(inp);
        let ids: Vec<&str> = c.overdue.rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(
            ids,
            ["y-later", "y-late"],
            "{done:?} is not open, soon is not due"
        );
        assert_eq!(c.overdue.rows[0].due.as_deref(), Some("2026-12-10"));
    }

    #[test]
    fn claims_are_the_shaving_yaks_this_actor_holds() {
        let mine = {
            let mut t = task("y-mine", "mine", Status::Shaving);
            t.body = "#### 2026-12-28T10:00:00Z\n\n*pi:d76260b2 · kind: move · from: hairy · to: shaving*\n\nmoved: hairy -> shaving\n".into();
            t
        };
        let theirs = {
            let mut t = task("y-theirs", "theirs", Status::Shaving);
            t.body = "#### 2026-12-28T10:00:00Z\n\n*someone-else · kind: move · from: hairy · to: shaving*\n\nmoved: hairy -> shaving\n".into();
            t
        };
        let open = vec![mine, theirs];
        let c = build(inputs(&open, &[], &[]));
        let ids: Vec<&str> = c.claims.iter().map(|k| k.row.id.as_str()).collect();
        assert_eq!(ids, ["y-mine"], "only what this actor claimed");
        assert!(c.claims[0].last.starts_with("2026-12-28"));
        // No name, no claims.
        let mut inp = inputs(&open, &[], &[]);
        inp.actor = None;
        assert!(build(inp).claims.is_empty());
    }

    #[test]
    fn the_text_is_short_and_says_what_it_does_not_know() {
        let c = build(inputs(&[], &[], &[]));
        let text = render(&c);
        assert!(
            text.lines().count() <= 12,
            "a quiet farm is a few lines:\n{text}"
        );
        assert!(text.contains("1 ahead, 0 behind origin/yaks"), "{text}");
        assert!(
            text.contains("pi:d76260b2 (from harness environment, derived: nobody chose it)"),
            "{text}"
        );
        assert!(text.contains("next   nothing ready"), "{text}");
        assert!(text.contains("read   /doks/lessons.md"), "{text}");
        let mut inp = inputs(&[], &[], &[]);
        inp.actor = None;
        inp.farm.sync = None;
        inp.farm.uncommitted = None;
        let text = render(&build(inp));
        assert!(
            text.contains("no name: notes are written unattributed"),
            "{text}"
        );
        assert!(
            !text.contains("sync "),
            "no sync line when git cannot say: {text}"
        );
    }

    #[test]
    fn the_json_has_the_contract_keys() {
        let mut ask = task("y-1", "which colour", Status::Hairy);
        ask.needs = Some("human".into());
        let open = vec![ask];
        let c = build(inputs(&open, &open, &open));
        let v = to_json(&c);
        for k in [
            "version",
            "contract",
            "limit",
            "farm",
            "actor",
            "claims",
            "inbox",
            "next",
            "overdue",
            "shaving_others",
            "read",
        ] {
            assert!(v.get(k).is_some(), "missing {k}: {v}");
        }
        assert_eq!(v["contract"], json::CONTRACT);
        assert_eq!(v["farm"]["sync"]["ahead"], 1);
        assert_eq!(v["actor"]["derived"], true);
        assert_eq!(v["inbox"]["awaiting_human"]["count"], 1);
        let row = &v["inbox"]["awaiting_human"]["rows"][0];
        for k in ["id", "path", "title", "status", "type", "priority", "needs"] {
            assert!(row.get(k).is_some(), "row missing {k}: {row}");
        }
        assert_eq!(row["path"], query::yak_path("y-1"));
    }
}
