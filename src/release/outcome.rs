//! What came of a yak (yaks-bda5, design `/doks/design/changelog.md`,
//! "Archaeology, later"): its status, its closing note and the release that
//! shipped it. `yaks refs <dok> --incoming` shows it for each yak that links
//! the dok; the TUI can call the same functions.
//!
//! Nothing here is stored. The **closing note** is [`closing_note`]'s rule.
//! The **release** is the earliest release tag whose history holds a commit
//! that names the yak, by the rule of `yaks release changes` (a non-merge
//! commit whose message holds the yak's id, or whose sha the yak's notes
//! record: [`super::naming`]). [`releases_of`] finds it for any number of yaks
//! with one `git log` over the release tags, never a git call per yak.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Result, bail};

use super::{Commit, git, naming, recorded_shas, tag_glob};
use crate::changeline;
use crate::farm::Farm;
use crate::links::Edge;
use crate::locate::Space;
use crate::model::{Status, Task};
use crate::store::{self, NoteEntry};

/// A yak's closing note: the last word on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closing {
    pub ts: String,
    pub actor: Option<String>,
    pub text: String,
}

impl Closing {
    /// The first line, cut to `max` characters, for a one-line listing.
    pub fn headline(&self, max: usize) -> String {
        let line = self
            .text
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or_default();
        if line.chars().count() <= max {
            return line.to_string();
        }
        let cut: String = line.chars().take(max.saturating_sub(1)).collect();
        format!("{}...", cut.trim_end())
    }
}

/// What came of one yak.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YakOutcome {
    pub id: String,
    pub title: String,
    pub status: Status,
    /// `None` for a yak still open, and for a finished one nobody wrote to.
    pub closing: Option<Closing>,
    /// The release tag that shipped it; `None` when no release has it (or
    /// [`Outcomes::releases_checked`] is false).
    pub release: Option<String>,
}

/// [`of_yaks`]'s answer.
#[derive(Debug, Clone, Default)]
pub struct Outcomes {
    /// Whether releases were looked up: false when the farm has no code
    /// repository to read them from (every `release` is then `None`, which
    /// does not mean "unreleased").
    pub releases_checked: bool,
    yaks: HashMap<String, YakOutcome>,
}

impl Outcomes {
    pub fn get(&self, id: &str) -> Option<&YakOutcome> {
        self.yaks.get(id)
    }
}

/// Split the edges that link a document into one group per referring yak (in
/// first-seen order, its links in order) and the rest (attachments, doks,
/// session notes), which keep a row each. A yak's edge has a bare id in
/// `from`; every other source is a path.
pub fn group_by_yak(edges: &[Edge]) -> (Vec<(&str, Vec<&Edge>)>, Vec<&Edge>) {
    let mut yaks: Vec<(&str, Vec<&Edge>)> = Vec::new();
    let mut rest = Vec::new();
    for e in edges {
        if e.from.contains('/') {
            rest.push(e);
        } else if let Some((_, links)) = yaks.iter_mut().find(|(id, _)| *id == e.from) {
            links.push(e);
        } else {
            yaks.push((&e.from, vec![e]));
        }
    }
    (yaks, rest)
}

/// A note that says something: a plain note, or a change line that is not the
/// `--no-change` marker. Bookkeeping is not: a status move, a `verify`,
/// `landed`, `ask`/`answer`/`pickup`, `checkpoint`, ... note.
fn says_something(n: &NoteEntry) -> bool {
    let text = n.text.trim();
    if text.is_empty() || store::is_transition_text(text) {
        return false;
    }
    match n.kind() {
        None => true,
        Some(changeline::KIND) => n.get("section").map(str::trim) != Some(changeline::NONE),
        Some(_) => false,
    }
}

/// The closing note of a finished yak: its last note that says something
/// ([`says_something`]), whenever it was written. That is the verdict of a
/// shorn yak (`yaks shorn` writes the change line with the shear, and a later
/// word from whoever landed it comes after) and the reason for a dead one
/// (`yaks slaughter` writes only the move, so the reason is the note before
/// it). A yak still hairy or shaving has none: its notes are work in progress.
pub fn closing_note(task: &Task) -> Option<Closing> {
    if !matches!(task.status, Status::Shorn | Status::Dead) {
        return None;
    }
    let n = store::parse_notes(&task.body)
        .into_iter()
        .rfind(says_something)?;
    Some(Closing {
        ts: n.ts,
        actor: n.actor,
        text: n.text.trim().to_string(),
    })
}

/// A release tag and where its commit sits in the `git log` listing.
type Tag<'a> = (usize, &'a str);

/// The earlier of two tags. A larger listing position is earlier (a parent is
/// listed after its children); on a tie the smaller name.
fn earlier<'a>(a: Option<Tag<'a>>, b: Option<Tag<'a>>) -> Option<Tag<'a>> {
    match (a, b) {
        (Some(a), Some(b)) => {
            let key = |t: Tag| (t.0, std::cmp::Reverse(t.1.to_string()));
            Some(if key(b) > key(a) { b } else { a })
        }
        (a, b) => a.or(b),
    }
}

/// The earliest release tag holding a commit that names each of `ids`, for
/// the ids that have one. `recorded` gives the shas a yak's notes record.
///
/// One `git log --tags=<glob>` lists every commit the release tags reach,
/// children before parents, with the tags on each. Walking that list, a
/// commit passes the earliest tag that reaches it on to its parents, and a
/// tag on the commit itself is earlier than any that came through its
/// children. A yak's release is the earliest of its commits' (merge commits
/// name nothing, but pass tags on).
pub fn releases_of(
    repo: &Path,
    glob: &str,
    ids: &HashSet<&str>,
    recorded: &dyn Fn(&str) -> Vec<String>,
) -> Result<HashMap<String, String>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let out = git(
        repo,
        &[
            "log",
            &format!("--tags={glob}"),
            &format!("--decorate-refs=refs/tags/{glob}"),
            "--date-order",
            "--format=%H%x1f%P%x1f%D%x1f%B%x1e",
            "--",
        ],
    )?;
    if !out.status.success() {
        bail!(
            "git log of the release tags failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let text = String::from_utf8_lossy(&out.stdout);
    struct Rec<'a> {
        sha: &'a str,
        parents: Vec<&'a str>,
        tags: Vec<&'a str>,
        message: &'a str,
    }
    let recs: Vec<Rec> = text
        .split('\x1e')
        .filter_map(|r| {
            let mut f = r.trim_start_matches('\n').splitn(4, '\x1f');
            let sha = f.next().filter(|s| !s.is_empty())?;
            let parents = f.next()?.split_whitespace().collect();
            let tags = f
                .next()?
                .split(", ")
                .filter_map(|d| d.strip_prefix("tag: "))
                .collect();
            Some(Rec {
                sha,
                parents,
                tags,
                message: f.next().unwrap_or_default(),
            })
        })
        .collect();
    let at: HashMap<&str, usize> = recs.iter().enumerate().map(|(i, r)| (r.sha, i)).collect();

    // Per commit, the earliest tag reaching it.
    let mut release: Vec<Option<Tag>> = vec![None; recs.len()];
    for (i, r) in recs.iter().enumerate() {
        let mut mine = release[i];
        for t in &r.tags {
            mine = earlier(mine, Some((i, t)));
        }
        release[i] = mine;
        for p in &r.parents {
            if let Some(&pi) = at.get(p) {
                release[pi] = earlier(release[pi], mine);
            }
        }
    }

    // Membership: the non-merge commits, by the rule of `release changes`.
    let plain: Vec<usize> = (0..recs.len())
        .filter(|&i| recs[i].parents.len() < 2)
        .collect();
    let commits: Vec<Commit> = plain
        .iter()
        .map(|&i| {
            let r = &recs[i];
            Commit {
                sha: r.sha.to_string(),
                short: r.sha.chars().take(7).collect(),
                subject: r.message.lines().next().unwrap_or_default().to_string(),
                message: r.message.to_string(),
            }
        })
        .collect();
    let mut out = HashMap::new();
    for (id, named) in naming(ids, &commits, recorded) {
        let best = named
            .iter()
            .fold(None, |best, &c| earlier(best, release[plain[c]]));
        if let Some((_, tag)) = best {
            out.insert(id.to_string(), tag.to_string());
        }
    }
    Ok(out)
}

/// What came of each yak in `ids` (ids that are not yaks are left out), run
/// from `cwd`. Reads each yak's file for its status and closing note; the
/// release lookup is one `git log` ([`releases_of`]), skipped (and
/// [`Outcomes::releases_checked`] false) when `cwd` is in no code checkout or
/// git cannot read the release tags. With no yak, no git runs at all.
pub fn of_yaks(farm: &Farm, cwd: &Path, ids: &[String]) -> Result<Outcomes> {
    let mut tasks: Vec<Task> = Vec::new();
    for id in ids {
        if let Some(t) = store::load_task_by_id(farm.root(), id)? {
            tasks.push(t);
        }
    }
    let mut out = Outcomes::default();
    if tasks.is_empty() {
        return Ok(out);
    }
    let mut release: HashMap<String, String> = HashMap::new();
    if let Some(repo) = farm.code_repo(cwd) {
        let space = Space::new(farm.root(), Some(repo.clone()));
        let by_id: HashMap<&str, &Task> = tasks.iter().map(|t| (t.id.as_str(), t)).collect();
        let known: HashSet<&str> = by_id.keys().copied().collect();
        let recorded = |id: &str| recorded_shas(by_id[id], &space);
        if let Ok(found) = releases_of(&repo, &tag_glob(&repo), &known, &recorded) {
            release = found;
            out.releases_checked = true;
        }
    }
    for t in tasks {
        out.yaks.insert(
            t.id.clone(),
            YakOutcome {
                closing: closing_note(&t),
                release: release.remove(&t.id),
                id: t.id,
                title: t.title,
                status: t.status,
            },
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::{From, Link};

    fn task(status: Status, notes: &[(&[(&str, &str)], &str)]) -> Task {
        let mut body = String::from("Description.");
        for (i, (meta, text)) in notes.iter().enumerate() {
            let ts = format!("2026-01-01T00:00:{i:02}Z");
            body = store::append_note_meta(&body, &ts, Some("a"), meta, text);
        }
        Task {
            id: "y-one".into(),
            title: "One".into(),
            kind: "task".into(),
            priority: 3,
            status,
            created: None,
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: vec![],
            needs: None,
            verify: None,
            doc: crate::document::Document::new("", Default::default(), body),
        }
    }

    const MOVE: &[(&str, &str)] = &[("kind", "move")];
    const CHANGE: &[(&str, &str)] = &[("kind", "change")];
    const NONE: &[(&str, &str)] = &[("kind", "change"), ("section", "none")];
    const LANDED: &[(&str, &str)] = &[("kind", "landed")];

    #[test]
    fn a_shorn_yaks_closing_note_is_its_last_word_after_the_bookkeeping() {
        let t = task(
            Status::Shorn,
            &[
                (&[], "work"),
                (MOVE, "moved: shaving -> shorn"),
                (CHANGE, "The change line."),
                (&[], "Verdict, later."),
                (LANDED, "landed: abc"),
            ],
        );
        assert_eq!(closing_note(&t).unwrap().text, "Verdict, later.");
        // No word after the shear: the change line is the verdict; a
        // `--no-change` marker is not.
        let t = task(
            Status::Shorn,
            &[
                (&[], "work"),
                (MOVE, "moved: shaving -> shorn"),
                (CHANGE, "Line."),
            ],
        );
        assert_eq!(closing_note(&t).unwrap().text, "Line.");
        let t = task(
            Status::Shorn,
            &[
                (&[], "work"),
                (MOVE, "moved: shaving -> shorn"),
                (NONE, "No user-facing change."),
            ],
        );
        assert_eq!(closing_note(&t).unwrap().text, "work");
    }

    #[test]
    fn a_dead_yaks_closing_note_is_the_reason_before_the_slaughter() {
        let t = task(
            Status::Dead,
            &[
                (&[], "Superseded by y-two."),
                (MOVE, "moved: hairy -> dead"),
            ],
        );
        assert_eq!(closing_note(&t).unwrap().text, "Superseded by y-two.");
        let t = task(Status::Dead, &[(MOVE, "moved: hairy -> dead")]);
        assert_eq!(closing_note(&t), None);
    }

    #[test]
    fn an_open_yak_has_no_closing_note() {
        let t = task(Status::Shaving, &[(&[], "progress")]);
        assert_eq!(closing_note(&t), None);
    }

    #[test]
    fn the_headline_is_the_first_line_cut_to_fit() {
        let c = Closing {
            ts: String::new(),
            actor: None,
            text: "\nFirst line is long enough to cut.\nSecond.".into(),
        };
        assert_eq!(c.headline(100), "First line is long enough to cut.");
        assert_eq!(c.headline(10), "First lin...");
    }

    #[test]
    fn edges_group_by_yak_and_keep_other_sources_as_rows() {
        let edge = |from: &str, line: usize| Edge {
            from: from.into(),
            line,
            dest: "/doks/x.md".into(),
            link: crate::links::parse("/doks/x.md", From::Yak, |_| false),
        };
        assert!(matches!(edge("a", 1).link, Link::Farm { .. }));
        let edges = vec![
            edge("y-b", 1),
            edge("doks/d.md", 3),
            edge("y-a", 2),
            edge("y-b", 9),
            edge("y-a/att.md", 4),
        ];
        let (yaks, rest) = group_by_yak(&edges);
        let ids: Vec<(&str, Vec<usize>)> = yaks
            .iter()
            .map(|(id, l)| (*id, l.iter().map(|e| e.line).collect()))
            .collect();
        assert_eq!(ids, [("y-b", vec![1, 9]), ("y-a", vec![2])]);
        assert_eq!(rest.iter().map(|e| e.line).collect::<Vec<_>>(), [3, 4]);
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
            .args(args)
            .current_dir(dir)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn commit(dir: &Path, msg: &str) -> String {
        git(dir, &["commit", "-q", "--allow-empty", "-m", msg]);
        git(dir, &["rev-parse", "HEAD"])
    }

    #[test]
    fn a_yak_is_released_by_the_earliest_tag_holding_a_commit_that_names_it() {
        let dir = std::env::temp_dir().join(format!("yaks-outcome-rel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q", "-b", "main"]);
        commit(&dir, "initial");
        git(&dir, &["tag", "v0.1.0"]);
        commit(&dir, "y-ship: the feature");
        let quiet = commit(&dir, "quiet fix");
        commit(&dir, "y-both: first");
        // A side branch merged in before v0.2.0: its commit belongs to v0.2.0.
        git(&dir, &["checkout", "-q", "-b", "side"]);
        commit(&dir, "y-merged: on a branch");
        git(&dir, &["checkout", "-q", "main"]);
        commit(&dir, "main moves on");
        git(
            &dir,
            &[
                "merge",
                "-q",
                "--no-ff",
                "-m",
                "Merge side (y-mergemsg)",
                "side",
            ],
        );
        git(&dir, &["tag", "v0.2.0"]);
        commit(&dir, "y-both: again");
        commit(&dir, "y-late: after v0.2.0");
        git(&dir, &["tag", "v0.3.0"]);
        commit(&dir, "y-open: after the last tag");
        git(&dir, &["tag", "other-tag"]);

        let ids: HashSet<&str> = [
            "y-ship",
            "y-quiet",
            "y-both",
            "y-merged",
            "y-mergemsg",
            "y-late",
            "y-open",
            "y-none",
        ]
        .into_iter()
        .collect();
        let recorded = |id: &str| -> Vec<String> {
            if id == "y-quiet" {
                vec![quiet.clone()]
            } else {
                vec![]
            }
        };
        let got = releases_of(&dir, "v*", &ids, &recorded).unwrap();
        let tag = |id: &str| got.get(id).map(String::as_str);
        assert_eq!(tag("y-ship"), Some("v0.2.0"));
        assert_eq!(tag("y-quiet"), Some("v0.2.0"), "named by a recorded sha");
        assert_eq!(tag("y-both"), Some("v0.2.0"), "the earliest of its commits");
        assert_eq!(tag("y-merged"), Some("v0.2.0"), "a merged branch's commit");
        assert_eq!(tag("y-mergemsg"), None, "a merge commit names no yak");
        assert_eq!(tag("y-late"), Some("v0.3.0"));
        assert_eq!(tag("y-open"), None, "no release tag has it");
        assert_eq!(tag("y-none"), None);
        // Another glob is another set of releases.
        let got = releases_of(&dir, "other-*", &ids, &recorded).unwrap();
        assert_eq!(got.get("y-open").map(String::as_str), Some("other-tag"));
        assert_eq!(got.get("y-ship").map(String::as_str), Some("other-tag"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
