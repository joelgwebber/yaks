//! `yaks sync` (yaks-e3b2): commit the farm, rebase it onto its remote farm
//! branch, push it. The one command that moves a farm branch between machines
//! and teammates.
//!
//! Runs in the farm's own worktree whatever the cwd, like `yaks commit`. Each
//! step can be skipped (`--no-commit`, `--no-pull`, `--no-push`), so the
//! half-syncs are the same command. The rebase relies on the yak-file merge
//! driver ([`crate::mergedriver`]), which this registers first, so concurrent
//! edits to one yak merge into a valid yak instead of conflicting. A farm
//! marked private ([`crate::privatefarm::is_private`]) is never pushed.
//!
//! Nothing is automatic: yaks commits and syncs only when asked (yaks-472e).

use crate::{commit, mergedriver, privatefarm, relocate, status, store};
use anyhow::{Context, Result, bail};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Output;

/// What to do: every step unless skipped.
#[derive(Debug, Default, Clone)]
pub struct Opts {
    pub no_commit: bool,
    pub no_pull: bool,
    pub no_push: bool,
    /// `-m`: the commit message (else the generated one).
    pub message: Option<String>,
    /// Run the `git` that talks to the remote or rewrites the branch with no
    /// terminal to ask on ([`crate::git::detached`]): a missing credential is an
    /// error, not a prompt. Set by the TUI, whose terminal a prompt would take
    /// over (yaks-b578); `yaks sync` on a command line leaves it off and prompts.
    pub detached: bool,
}

/// One line per step, in order, and where the branch ended up.
#[derive(Debug, Default)]
pub struct Report {
    pub lines: Vec<String>,
    pub state: Option<status::SyncState>,
}

impl Report {
    fn say(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }

    pub fn render(&self) -> String {
        let mut s = String::new();
        for l in &self.lines {
            s.push_str("sync: ");
            s.push_str(l);
            s.push('\n');
        }
        if let Some(st) = &self.state {
            s.push_str(&st.line());
            s.push('\n');
        }
        s
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<Output> {
    git_in(dir, args, false)
}

/// [`git`], with no terminal to ask on when `detached` ([`Opts::detached`]).
fn git_in(dir: &Path, args: &[&str], detached: bool) -> Result<Output> {
    let mut c = crate::git::command(crate::git::Env::NoRepoNoIndex);
    c.arg("-C").arg(dir).args(args);
    if detached {
        crate::git::detached(&mut c);
    }
    c.output()
        .with_context(|| format!("running git {}", args.join(" ")))
}

fn ok(dir: &Path, args: &[&str]) -> Result<String> {
    ok_in(dir, args, false)
}

fn ok_in(dir: &Path, args: &[&str], detached: bool) -> Result<String> {
    let out = git_in(dir, args, detached)?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn line(dir: &Path, args: &[&str]) -> Option<String> {
    ok(dir, args).ok().filter(|s| !s.is_empty())
}

/// The farm's worktree (the git top-level holding `root`) and its branch.
/// Refuses a farm that is not on its own branch.
fn farm_worktree(root: &Path) -> Result<(PathBuf, String)> {
    let Some(fg) = store::farm_git(root) else {
        bail!(
            "{} is not on its own farm branch, so there is nothing for `yaks sync` to do: \
             start a farm branch with `yaks init`",
            root.display()
        );
    };
    Ok((fg.top, fg.branch))
}

/// The remote the farm branch syncs with: its configured `branch.<b>.remote`,
/// else `origin`; `None` when that remote does not exist.
fn remote_of(top: &Path, branch: &str) -> Option<String> {
    crate::gitrepo::remote_of(top, branch)
}

/// Fetch `branch` from `remote`. `Ok(false)` when the remote has no such
/// branch yet (a farm never published).
fn fetch(top: &Path, remote: &str, branch: &str, detached: bool) -> Result<bool> {
    let heads = ok_in(top, &["ls-remote", "--heads", remote, branch], detached)?;
    if heads.is_empty() {
        return Ok(false);
    }
    ok_in(
        top,
        &[
            "fetch",
            "-q",
            remote,
            &format!("+refs/heads/{branch}:refs/remotes/{remote}/{branch}"),
        ],
        detached,
    )?;
    Ok(true)
}

/// Bring `<remote>/<branch>` into the farm branch: a rebase, so the history
/// stays linear. A rebase that stops is aborted (the branch is left exactly as
/// it was) and reported with the conflicting paths. Returns how many remote
/// commits were brought in.
///
/// It is a merge instead when `merge` is set (a yak was just renamed for an id
/// clash, see [`repair_id_clashes`]) or the unpublished history already holds a
/// merge from such a round: a rebase replays the commit that added the clashing
/// yak under its old id, and that is the clash again. A merge compares trees,
/// where the renamed yak never had the old id.
fn rebase(top: &Path, remote: &str, branch: &str, merge: bool, detached: bool) -> Result<usize> {
    let upstream = format!("{remote}/{branch}");
    let range = format!("HEAD..{upstream}");
    let behind: usize = ok(top, &["rev-list", "--count", &range])?
        .parse()
        .unwrap_or(0);
    if behind == 0 {
        return Ok(0);
    }
    let merges: usize = line(
        top,
        &[
            "rev-list",
            "--count",
            "--merges",
            &format!("{upstream}..HEAD"),
        ],
    )
    .and_then(|n| n.parse().ok())
    .unwrap_or(0);
    let merge = merge || merges > 0;
    let mut args = identity_fallback(top);
    if merge {
        args.extend(
            ["merge", "-q", "--no-edit", "-m"]
                .map(String::from)
                .into_iter()
                .chain([format!("yaks: merge {upstream}"), upstream.clone()]),
        );
    } else {
        args.extend(["rebase".to_string(), "-q".to_string(), upstream.clone()]);
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = git_in(top, &args, detached)?;
    if !out.status.success() {
        let conflicts = line(top, &["diff", "--name-only", "--diff-filter=U"]).unwrap_or_default();
        let (verb, undo) = if merge {
            ("merging", "merge")
        } else {
            ("rebasing", "rebase")
        };
        let _ = git_in(top, &[undo, "--abort"], detached);
        bail!(
            "{verb} the farm branch onto {upstream} stopped on a conflict the \
             yak merge driver cannot settle{}; nothing changed (the {undo} was \
             aborted). Resolve it by hand in {}: `git {undo} {upstream}`, fix \
             the files, `git {undo} --continue`, then `yaks sync`",
            if conflicts.is_empty() {
                String::new()
            } else {
                format!(" ({})", conflicts.replace('\n', ", "))
            },
            top.display()
        );
    }
    Ok(behind)
}

/// The id of the yak file at `path` (`<herd>/yaks/<s1>/<id>.md`, git's path
/// from the farm root: [`store::yak_path_parts`]), `None` for any other path.
fn yak_id(path: &str) -> Option<&str> {
    match store::yak_path_parts(path)? {
        (id, None) => Some(id),
        _ => None,
    }
}

/// The yak files `tip` added since `base`, as paths relative to `root`.
fn added_yaks(root: &Path, base: &str, tip: &str) -> Result<BTreeSet<String>> {
    let out = ok(
        root,
        &[
            "diff",
            "--name-only",
            "-z",
            "--relative",
            "--no-renames",
            "--diff-filter=A",
            base,
            tip,
        ],
    )?;
    Ok(out
        .split('\0')
        .filter(|p| yak_id(p).is_some())
        .map(String::from)
        .collect())
}

/// The `created:` stamp of the yak at `path` in `rev`.
fn created_at(root: &Path, rev: &str, path: &str) -> Result<Option<String>> {
    let text = ok(root, &["show", &format!("{rev}:./{path}")])?;
    Ok(crate::model::Task::parse(&text).and_then(|t| t.created))
}

/// Two machines can mint one random id between syncs (yaks-0b10): the same yak
/// path added on both sides since their merge base, with a different
/// `created:`, is two yaks. Before the pull brings the other one in, rename the
/// local one to a fresh id through the rewrite engine ([`relocate::run`], which
/// updates every local reference), in a commit of its own. Returns the
/// `(old, new)` ids. The farm lock is held by the caller.
fn repair_id_clashes(root: &Path, upstream: &str) -> Result<Vec<(String, String)>> {
    let Some(base) = line(root, &["merge-base", "HEAD", upstream]) else {
        return Ok(Vec::new());
    };
    let theirs = added_yaks(root, &base, upstream)?;
    let mut clashes = Vec::new();
    for path in added_yaks(root, &base, "HEAD")?.intersection(&theirs) {
        if created_at(root, "HEAD", path)? != created_at(root, upstream, path)? {
            clashes.push(yak_id(path).unwrap_or_default().to_string());
        }
    }
    if clashes.is_empty() {
        return Ok(Vec::new());
    }
    // A fresh id must not be taken by either side.
    let listing = ok(root, &["ls-tree", "-r", "--name-only", "-z", upstream, "."])?;
    let mut taken: BTreeSet<String> = listing
        .split('\0')
        .filter_map(yak_id)
        .map(String::from)
        .collect();
    let mut renames = Vec::new();
    for old in clashes {
        let new = loop {
            let id = store::generate_id(root, store::herd_of(&old))?;
            if taken.insert(id.clone()) {
                break id;
            }
        };
        renames.push((old, new));
    }
    let moves = renames
        .iter()
        .map(|(old, new)| relocate::Move::Yak {
            old: old.clone(),
            new: new.clone(),
        })
        .collect();
    // The rename and its commit change no yak's meaning.
    let _mechanical = crate::autocommit::mechanical("sync id clash");
    relocate::run(root, moves, false)?;
    let list = renames
        .iter()
        .map(|(o, n)| format!("{o} to {n}"))
        .collect::<Vec<_>>()
        .join(", ");
    let actor = crate::actor::resolve_detail(None).map(|(n, _)| n);
    commit::run_as(
        root,
        Some(&format!(
            "yaks: renamed {list} (another machine minted the same id)"
        )),
        false,
        actor.as_deref(),
    )?;
    Ok(renames)
}

/// `-c user.name=… -c user.email=…` for a repository with no committer
/// identity configured (a fresh machine, CI), so the rebase can rewrite
/// commits; nothing when one is set, which then stays the committer.
fn identity_fallback(top: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for (key, value) in [("user.name", "yaks"), ("user.email", "yaks@localhost")] {
        if line(top, &["config", "--get", key]).is_none() {
            out.push("-c".to_string());
            out.push(format!("{key}={value}"));
        }
    }
    out
}

/// Push the farm branch, creating the remote branch (same name) and setting
/// the upstream on the first publish. `Ok(false)` when the remote rejected it
/// as not a fast-forward (it moved since the fetch).
fn push(top: &Path, remote: &str, branch: &str, detached: bool) -> Result<bool> {
    let out = git_in(
        top,
        &["push", "-q", "-u", remote, &format!("{branch}:{branch}")],
        detached,
    )?;
    if out.status.success() {
        return Ok(true);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    if err.contains("non-fast-forward") || err.contains("fetch first") || err.contains("rejected") {
        return Ok(false);
    }
    bail!("git push {remote} {branch}: {}", err.trim());
}

/// Commits on the farm branch its remote branch lacks (all of them when the
/// remote has none).
fn unpublished(top: &Path, remote: &str, branch: &str) -> usize {
    let range = if line(
        top,
        &["rev-parse", "--verify", "-q", &format!("{remote}/{branch}")],
    )
    .is_some()
    {
        format!("{remote}/{branch}..HEAD")
    } else {
        "HEAD".to_string()
    };
    line(top, &["rev-list", "--count", &range])
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// Sync the farm at `root`: register the merge driver, commit, pull
/// (fetch + rebase), push; each step as `opts` allows.
///
/// A farm behind this yaks' schema is only caught up ([`catch_up`]): it is
/// either behind its upstream, which another machine migrated, or it needs
/// `yaks migrate`. Nothing is committed, rebased or pushed in the old shape.
pub fn run(root: &Path, opts: &Opts) -> Result<Report> {
    let (top, branch) = farm_worktree(root)?;
    let mut r = Report::default();
    if let store::SchemaStatus::Older(v) = store::schema_status(root) {
        catch_up(root, &top, &branch, v, opts.detached, &mut r)?;
        r.state = status::sync_state(root);
        return Ok(r);
    }

    // The driver must be in place before anything merges, and its
    // `.gitattributes` rule is committed on the branch below so every clone
    // merges yak files the same way.
    mergedriver::ensure_registered(&top)?;
    commit_gitattributes(&top, &mut r)?;

    if opts.no_commit {
        r.say("commit skipped (--no-commit)");
    } else {
        // Held for the commit only (the lock is not re-entrant, and `pull`
        // takes it again), so a writer cannot interleave (yaks-879e).
        let outcome = {
            let _lock = crate::farmlock::lock_for_commit(root)?;
            commit::run(root, opts.message.as_deref(), false)?
        };
        match outcome {
            commit::Outcome::Nothing => r.say("nothing to commit"),
            commit::Outcome::Done(plan) => r.say(format!(
                "committed {} {}",
                plan.commit.as_deref().unwrap_or("?"),
                plan.message
            )),
        }
    }

    let Some(remote) = remote_of(&top, &branch) else {
        r.say(format!(
            "no remote to sync with (the branch has no `branch.{branch}.remote` and there is no \
             `origin`); add one with `git -C {} remote add origin <url>`",
            top.display()
        ));
        r.state = status::sync_state(root);
        return Ok(r);
    };
    let private = privatefarm::is_private(&top);

    // A dirty farm cannot be rebased; with --no-commit the uncommitted edits
    // stay put and the pull is skipped rather than fail half-way.
    // The whole worktree top, which is the farm in either layout (`.yaks/` and
    // `.gitattributes` before the layout move). Not `.agents/`: skills
    // installed from inside the worktree are untracked, and no part of the farm.
    let dirty = !ok(
        &top,
        &["status", "--porcelain", "--", ".", ":(exclude).agents"],
    )?
    .is_empty();
    let mut pulled = false;
    if opts.no_pull {
        r.say("pull skipped (--no-pull)");
    } else if dirty {
        r.say("pull skipped: the farm has uncommitted changes (run without --no-commit, or `yaks commit` first)");
    } else {
        pull(&top, &remote, &branch, root, opts.detached, &mut r)?;
        pulled = true;
    }

    if opts.no_push {
        r.say("push skipped (--no-push)");
    } else if private {
        r.say("push skipped: this farm is private (`yaks.private`; `yaks private --off` to publish it)");
    } else if unpublished(&top, &remote, &branch) == 0
        && line(
            top.as_path(),
            &["rev-parse", "--verify", "-q", &format!("{remote}/{branch}")],
        )
        .is_some()
    {
        r.say(format!("nothing to push: {remote}/{branch} has everything"));
    } else {
        let n = unpublished(&top, &remote, &branch);
        let mut pushed = push(&top, &remote, &branch, opts.detached)?;
        if !pushed && pulled {
            // The remote moved between our fetch and our push: one more round.
            r.say(format!("{remote}/{branch} moved meanwhile; pulling again"));
            pull(&top, &remote, &branch, root, opts.detached, &mut r)?;
            pushed = push(&top, &remote, &branch, opts.detached)?;
        }
        if !pushed {
            bail!(
                "{remote} rejected the push of {branch} (it has commits this farm lacks); run \
                 `yaks sync` again{}",
                if opts.no_pull {
                    " without --no-pull"
                } else {
                    ""
                }
            );
        }
        r.say(format!("pushed {n} commit(s) to {remote}/{branch}"));
    }
    r.state = status::sync_state(root);
    Ok(r)
}

/// Commit the farm branch's `.gitattributes` (the merge-driver rule
/// [`mergedriver::ensure_registered`] writes) when it is new or changed, so
/// every clone of the branch merges yak files the same way. Only that file.
fn commit_gitattributes(top: &Path, r: &mut Report) -> Result<()> {
    if ok(top, &["status", "--porcelain", "--", ".gitattributes"])?.is_empty() {
        return Ok(());
    }
    ok(top, &["add", "--", ".gitattributes"])?;
    let mut args = identity_fallback(top);
    args.extend(
        [
            "commit",
            "-q",
            "--only",
            "-m",
            "yaks: merge yak files with the yaks merge driver",
            "--",
            ".gitattributes",
        ]
        .map(String::from),
    );
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    ok(top, &args)?;
    r.say("committed .gitattributes (the yak merge-driver rule)");
    Ok(())
}

/// The schema marker of `<remote>/<branch>` as last fetched (either layout:
/// `schema` at the root, else `.yaks/schema`).
fn upstream_schema(top: &Path, upstream: &str) -> Option<u32> {
    ["schema", ".yaks/schema"].iter().find_map(|file| {
        line(top, &["show", &format!("{upstream}:{file}")])
            .and_then(|s| s.trim().parse::<u32>().ok())
    })
}

/// `yaks sync` on a farm at schema `v`, behind this yaks (yaks-07ff): fetch,
/// and when the upstream is already on a newer schema (another machine ran
/// `yaks migrate`) fast-forward to it. Refuses, touching nothing, when the
/// farm has uncommitted changes or commits of its own on the old schema
/// (they cannot be replayed onto the migrated shape), and when the upstream
/// is not newer (the farm needs `yaks migrate`, a human's call).
fn catch_up(
    root: &Path,
    top: &Path,
    branch: &str,
    v: u32,
    detached: bool,
    r: &mut Report,
) -> Result<()> {
    let migrate = format!(
        "this farm is on schema {v} and this yaks writes schema {}: it needs `yaks migrate` \
         (`--dry-run` shows what changes; a human decides when, see the yaks skill)",
        store::SCHEMA
    );
    let Some(remote) = remote_of(top, branch) else {
        bail!("{migrate}; there is no remote to catch up from");
    };
    if !fetch(top, &remote, branch, detached)? {
        bail!("{migrate}; {remote} has no {branch} branch to catch up from");
    }
    let upstream = format!("{remote}/{branch}");
    let theirs = match upstream_schema(top, &upstream) {
        Some(theirs) if theirs > v => theirs,
        _ => bail!("{migrate}; {upstream} is on the same schema, so nobody has migrated it yet"),
    };
    let dirty = !ok(
        top,
        &["status", "--porcelain", "--", ".", ":(exclude).agents"],
    )?
    .is_empty();
    let own = unpublished(top, &remote, branch);
    if dirty || own > 0 {
        let (what, how) = if dirty {
            ("uncommitted changes".to_string(), "status".to_string())
        } else {
            (
                format!("{own} commit(s) of its own"),
                format!("log {upstream}.."),
            )
        };
        bail!(
            "{upstream} is already migrated, but this farm has {what} on the old schema, which \
             cannot be replayed onto it: ask a human (`git -C {} {how}` shows them)",
            top.display()
        );
    }
    // Writers wait while the files move under them.
    let _lock = crate::farmlock::lock_uncommitted(root)?;
    let behind = line(top, &["rev-list", "--count", &format!("HEAD..{upstream}")])
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0);
    ok(top, &["merge", "--ff-only", "-q", &upstream])?;
    r.say(format!(
        "caught up: fast-forwarded {behind} commit(s) from {upstream}, which another machine \
         migrated to schema {theirs}"
    ));
    Ok(())
}

fn pull(
    top: &Path,
    remote: &str,
    branch: &str,
    root: &Path,
    detached: bool,
    r: &mut Report,
) -> Result<()> {
    if !fetch(top, remote, branch, detached)? {
        r.say(format!(
            "{remote} has no {branch} branch yet: nothing to pull"
        ));
        return Ok(());
    }
    // Writers wait while the rebase rewrites the files under them.
    let _lock = crate::farmlock::lock_uncommitted(root)?;
    let upstream = format!("{remote}/{branch}");
    let renamed = repair_id_clashes(root, &upstream)?;
    for (old, new) in &renamed {
        r.say(format!(
            "renamed {old} to {new}: {upstream} holds a different yak under that id"
        ));
    }
    match rebase(top, remote, branch, !renamed.is_empty(), detached)? {
        0 => r.say(format!("up to date with {remote}/{branch}")),
        n => r.say(format!("pulled {n} commit(s) from {remote}/{branch}")),
    }
    Ok(())
}
