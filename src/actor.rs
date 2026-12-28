//! Resolving the actor a note or block should be attributed to. Shared by the
//! CLI (the global `--as`, [`set_explicit`]) and the TUI (auto-attributed comments) so
//! both surfaces agree on one precedence: an explicit value wins, then
//! `$YAKS_ACTOR` (a harness/coordinator can pin it once per worker), then the
//! checkout's own `git config yaks.actor` (`yaks whoami --set`, yaks-5d1c: a
//! name that survives harnesses whose every command is a fresh shell), then
//! the identity a known harness exposes in its environment (see [`HARNESSES`]),
//! then the git `user.name` (free attribution for interactive human use).
//! `None` writes a bare, unattributed note. Attribution, never ownership.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// The global `--as <actor>` (yaks-b2e9): set once by the CLI after parsing,
/// so every resolution in the process, a handler's, a per-change commit's
/// trailer, the TUI's, sees it as the explicit value.
static EXPLICIT: OnceLock<String> = OnceLock::new();

/// Record the global `--as` value. The first call wins; the CLI makes one.
pub fn set_explicit(name: &str) {
    let _ = EXPLICIT.set(name.to_string());
}

/// The global `--as` value, when one was given.
pub fn explicit() -> Option<&'static str> {
    EXPLICIT.get().map(String::as_str)
}

/// The git config key holding this checkout's actor name.
pub const CONFIG_KEY: &str = "yaks.actor";

/// Where a resolved actor came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// `--as`.
    Explicit,
    /// `$YAKS_ACTOR`.
    Env,
    /// `git config yaks.actor` in this checkout.
    Config,
    /// Derived from a harness's environment (a Delta thread title or id, a Pi session id).
    Harness,
    /// The git `user.name`.
    GitUser,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Explicit => "--as",
            Source::Env => "$YAKS_ACTOR",
            Source::Config => "git config yaks.actor",
            Source::Harness => "harness environment",
            Source::GitUser => "git user.name",
        }
    }
}

/// Set once by the CLI (never the TUI, which owns the terminal): a write whose
/// actor was derived from a harness then says so on stderr, once.
static WARN_DERIVED: AtomicBool = AtomicBool::new(false);
static WARNED: AtomicBool = AtomicBool::new(false);

/// Turn on the one-time stderr hint for harness-derived actors (CLI only).
pub fn warn_on_derived() {
    WARN_DERIVED.store(true, Ordering::Relaxed);
}

/// Longest harness-supplied name kept in a stamp; longer titles are cut.
const MAX_HARNESS_NAME: usize = 40;

/// Harness identities, in priority order: `(env var, stamp prefix)`. The first
/// var that is set and non-empty names the actor as `<prefix><value>`; the
/// prefix marks a derived, non-human actor. Supporting another harness is one
/// more line here.
const HARNESSES: &[(&str, &str)] = &[
    ("DELTA_THREAD_TITLE", "delta:"),
    ("DELTA_CURRENT_THREAD_ID", "delta:"),
    // Pi puts the session that ran a command in the environment of its agent's bash
    // tool only: a person's `!` commands and Pi's own process do not have it, so a
    // human working in Pi keeps their git name. Each (sub-agent) session has its own.
    ("PI_SESSION_ID", "pi:"),
];

/// Trim to a non-empty owned string, or `None`. An actor is written inside
/// `[ ]` on a note's marker line and read back by splitting at the LAST `" ["`
/// (`store::split_note_head`), so brackets and line breaks in a name would corrupt
/// the stamp (a thread title like `Fix [bug] in x` read back as `bug] in x`).
/// They are replaced here, for every source, so any actor round-trips.
fn clean(s: &str) -> Option<String> {
    let t: String = s
        .trim()
        .chars()
        .map(|c| match c {
            '[' => '(',
            ']' => ')',
            '\n' | '\r' => ' ',
            c => c,
        })
        .collect();
    let t = t.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// Collapse whitespace runs to single spaces and cut to `MAX_HARNESS_NAME`
/// characters (re-trimming a cut that lands on a space).
fn tidy_harness_name(s: &str) -> Option<String> {
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = collapsed.chars().take(MAX_HARNESS_NAME).collect();
    clean(&cut)
}

/// A UUID cut to its last 8 hex digits, lower-cased: `01a2b35a-88e5-75f0-9fa1-32bdd76260b2`
/// gives `d76260b2`. A UUIDv7 (Pi's session ids) starts with a millisecond timestamp, so the
/// first digits are shared by every session started in the same minute; the tail is random.
/// Eight digits are enough to tell sessions apart in a farm, and are found in the session's
/// file name. Anything not shaped like a UUID is `None`.
fn short_uuid(s: &str) -> Option<String> {
    let s = s.trim();
    let b = s.as_bytes();
    let dashes = [8, 13, 18, 23];
    let ok = b.len() == 36
        && b.iter().enumerate().all(|(i, c)| {
            if dashes.contains(&i) {
                *c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        });
    ok.then(|| s[28..].to_ascii_lowercase())
}

/// The actor derived from the first harness variable that yields a name. A
/// title that starts with a worker name (`door-2: add doors`, the spawn-title
/// convention in `yaks-coordinating`) gives just that name (`delta:door-2`):
/// stable across renames of the rest of the title, and the worker's own name
/// rather than a sentence.
fn harness_actor(get: impl Fn(&str) -> Option<String>) -> Option<String> {
    HARNESSES.iter().find_map(|(var, prefix)| {
        let raw = get(var)?;
        let name = short_uuid(&raw)
            .or_else(|| title_name(&raw))
            .or_else(|| tidy_harness_name(&raw))?;
        Some(format!("{prefix}{name}"))
    })
}

/// The leading `<name>:` of a title, when it is one token of letters, digits,
/// `.`, `_` or `-` (at most 32 characters) followed by `: ` (or the end):
/// `door-2: add doors` -> `door-2`. `Trial 4A: x` has a space, so `None`.
fn title_name(title: &str) -> Option<String> {
    let (head, rest) = title.trim().split_once(':')?;
    let ok = !head.is_empty()
        && head.chars().count() <= 32
        && head
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && (rest.is_empty() || rest.starts_with(char::is_whitespace));
    ok.then(|| head.to_string())
}

/// Thread-id variables, in priority order: `$YAKS_THREAD` (any harness can set
/// it) wins over Delta's `$DELTA_CURRENT_THREAD_ID`.
const THREAD_VARS: &[&str] = &["YAKS_THREAD", "DELTA_CURRENT_THREAD_ID"];

/// The stable id of this conversation, if the harness exposes one (`$YAKS_THREAD`,
/// else Delta's thread id): recorded as `thread:` metadata on state moves and
/// session notes and shown by `yaks whoami`, so a name can be traced back to
/// the thread that wrote it (yaks-5d1c, yaks-8003). An empty value is unset.
pub fn harness_thread() -> Option<String> {
    thread_from(|var| std::env::var(var).ok())
}

/// [`harness_thread`] over an injectable environment.
fn thread_from(get: impl Fn(&str) -> Option<String>) -> Option<String> {
    THREAD_VARS.iter().find_map(|var| {
        get(var)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    })
}

/// Resolve the actor: `--as`/explicit → `$YAKS_ACTOR` → harness identity
/// (`delta:<thread title>`, else `delta:<thread id>`) → git `user.name`.
/// Best-effort — never fails, returning `None` when nothing is configured.
/// Without any of the first three, an agent running under the human's git
/// identity is stamped with the human's name.
pub fn resolve(explicit: Option<&str>) -> Option<String> {
    let (name, source) = resolve_detail(explicit)?;
    if source == Source::Harness
        && WARN_DERIVED.load(Ordering::Relaxed)
        && !WARNED.swap(true, Ordering::Relaxed)
    {
        eprintln!(
            "yaks: stamping this as `{name}`, derived from the harness; name yourself once with \
             `yaks whoami --set <name>` (or YAKS_ACTOR=<name> on every command)"
        );
    }
    Some(name)
}

/// [`resolve`] plus where the name came from (`yaks whoami`).
pub fn resolve_detail(explicit: Option<&str>) -> Option<(String, Source)> {
    resolve_full(
        explicit.or(self::explicit()),
        std::env::var("YAKS_ACTOR").ok().as_deref(),
        repo_actor,
        |var| std::env::var(var).ok(),
        git_user_name,
    )
}

/// The two git config reads of [`resolve_detail`], once per process: they name
/// the checkout's actor, which a process does not change under itself, and a
/// TUI save resolves it on every write (yaks-15e4, a `git config` each time).
/// The environment and the explicit name are still read live, as before.
fn repo_actor() -> Option<String> {
    use crate::git::facts::{self, ProcessFact};
    facts::process(ProcessFact::RepoActor, || {
        git_config(&["config", "--get", CONFIG_KEY])
    })
}

fn git_user_name() -> Option<String> {
    use crate::git::facts::{self, ProcessFact};
    facts::process(ProcessFact::GitUser, || {
        git_config(&["config", "user.name"])
    })
}

/// Drop the cached checkout actor, so the next resolve reads the config again.
fn forget_repo_actor() {
    use crate::git::facts::{self, Forget, ProcessFact};
    facts::forget(Forget::Process(ProcessFact::RepoActor));
}

/// Precedence core, decoupled from the environment and git for testability.
fn resolve_full(
    explicit: Option<&str>,
    env: Option<&str>,
    config: impl FnOnce() -> Option<String>,
    harness_env: impl Fn(&str) -> Option<String>,
    git: impl FnOnce() -> Option<String>,
) -> Option<(String, Source)> {
    let tag = |s| move |n| (n, s);
    explicit
        .and_then(clean)
        .map(tag(Source::Explicit))
        .or_else(|| env.and_then(clean).map(tag(Source::Env)))
        .or_else(|| config().as_deref().and_then(clean).map(tag(Source::Config)))
        .or_else(|| harness_actor(harness_env).map(tag(Source::Harness)))
        .or_else(|| git().map(tag(Source::GitUser)))
}

#[cfg(test)]
fn resolve_with(
    explicit: Option<&str>,
    env: Option<&str>,
    harness_env: impl Fn(&str) -> Option<String>,
    git: impl FnOnce() -> Option<String>,
) -> Option<String> {
    resolve_full(explicit, env, || None, harness_env, git).map(|(n, _)| n)
}

/// A git config value read in the cwd's repository (worktree config
/// included), or `None` if git is absent or the key unset.
fn git_config(args: &[&str]) -> Option<String> {
    let out = crate::git::command(crate::git::Env::Inherit)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
        .as_deref()
        .and_then(clean)
}

/// Store `name` as this checkout's actor (`yaks whoami --set`). Written where
/// it applies to this checkout only: the repository's own config for a clone
/// or a primary checkout, the worktree's config (`extensions.worktreeConfig`)
/// for a linked `git worktree`, whose plain config is shared with the others.
/// Returns which file it went to.
pub fn set_config(cwd: &std::path::Path, name: &str) -> anyhow::Result<&'static str> {
    use anyhow::{Context, bail};
    let name = clean(name).context("an actor name cannot be empty")?;
    let git = |args: &[&str]| -> anyhow::Result<String> {
        let out = crate::git::command(crate::git::Env::Inherit)
            .arg("-C")
            .arg(cwd)
            .args(args)
            .output()
            .context("running git")?;
        if !out.status.success() {
            bail!(
                "git {}: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let git_dir = git(&["rev-parse", "--absolute-git-dir"])
        .context("`yaks whoami --set` needs a git checkout")?;
    let common = git(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
    let linked = crate::gitrepo::canonical(std::path::Path::new(&git_dir))
        != crate::gitrepo::canonical(std::path::Path::new(&common));
    // The written name is what `repo_actor` reads: forget the cached value so
    // this process sees it at once.
    let written = if linked {
        git(&["config", "extensions.worktreeConfig", "true"])?;
        git(&["config", "--worktree", CONFIG_KEY, &name])?;
        Ok("this worktree's git config")
    } else {
        git(&["config", "--local", CONFIG_KEY, &name])?;
        Ok("this checkout's git config")
    };
    forget_repo_actor();
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git() -> Option<String> {
        Some("git-name".to_string())
    }

    /// An actor must survive being stamped on a note marker line and parsed back
    /// out unchanged, whatever a harness (or `--as`) hands us.
    #[test]
    fn every_actor_round_trips_through_the_note_stamp() {
        let env = [("DELTA_THREAD_TITLE", "Fix [bug] in the parser")];
        let names = [
            resolve_with(Some("x [y]"), None, |_| None, || None).unwrap(),
            resolve_with(None, None, vars(&env), || None).unwrap(),
            resolve_with(Some("a]b [c"), None, |_| None, || None).unwrap(),
            resolve_with(Some("two\nlines"), None, |_| None, || None).unwrap(),
        ];
        assert_eq!(names[1], "delta:Fix (bug) in the parser");
        for actor in names {
            let head = format!("2026-10-04T00:00:00Z [{actor}]");
            let (ts, parsed) = crate::store::split_note_head(&head);
            assert_eq!(ts, "2026-10-04T00:00:00Z");
            assert_eq!(
                parsed.as_deref(),
                Some(actor.as_str()),
                "{actor:?} did not round-trip"
            );
        }
    }

    /// A fake environment from `(var, value)` pairs.
    fn vars<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn checkout_config_sits_between_env_and_the_harness() {
        let h = vars(&[("DELTA_THREAD_TITLE", "My thread")]);
        let cfg = || Some("door-2".to_string());
        assert_eq!(
            resolve_full(None, Some("env"), cfg, &h, git),
            Some(("env".into(), Source::Env))
        );
        assert_eq!(
            resolve_full(None, None, cfg, &h, git),
            Some(("door-2".into(), Source::Config))
        );
        assert_eq!(
            resolve_full(None, None, || Some("  ".into()), &h, git),
            Some(("delta:My thread".into(), Source::Harness))
        );
        assert_eq!(
            resolve_full(None, None, || None, vars(&[]), git),
            Some(("git-name".into(), Source::GitUser))
        );
    }

    #[test]
    fn a_title_that_starts_with_a_worker_name_gives_just_the_name() {
        let derived = |t: &str| harness_actor(vars(&[("DELTA_THREAD_TITLE", t)]));
        assert_eq!(derived("door-2: add doors"), Some("delta:door-2".into()));
        assert_eq!(derived("tex_1.b: x"), Some("delta:tex_1.b".into()));
        assert_eq!(derived("herd:"), Some("delta:herd".into()));
        // Not one token, or no space after the colon: the whole title, as before.
        assert_eq!(derived("Trial 4A: add"), Some("delta:Trial 4A: add".into()));
        assert_eq!(derived("http://x"), Some("delta:http://x".into()));
        assert_eq!(derived("Web Deploy v0"), Some("delta:Web Deploy v0".into()));
    }

    #[test]
    fn explicit_beats_env_beats_harness_beats_git() {
        let h = vars(&[("DELTA_THREAD_TITLE", "My thread")]);
        // Explicit wins over everything.
        assert_eq!(
            resolve_with(Some("flag"), Some("env"), &h, git),
            Some("flag".into())
        );
        // Empty/whitespace explicit falls through to $YAKS_ACTOR.
        assert_eq!(
            resolve_with(Some("  "), Some("env"), &h, git),
            Some("env".into())
        );
        // $YAKS_ACTOR beats the harness identity.
        assert_eq!(resolve_with(None, Some("env"), &h, git), Some("env".into()));
        // Empty $YAKS_ACTOR falls through to the harness identity.
        assert_eq!(
            resolve_with(None, Some(" "), &h, git),
            Some("delta:My thread".into())
        );
        // Harness identity beats git.
        assert_eq!(
            resolve_with(None, None, &h, git),
            Some("delta:My thread".into())
        );
        // No harness -> git.
        assert_eq!(
            resolve_with(None, None, vars(&[]), git),
            Some("git-name".into())
        );
        // Nothing anywhere -> None (bare, unattributed note).
        assert_eq!(resolve_with(None, None, vars(&[]), || None), None);
    }

    #[test]
    fn delta_title_is_preferred_over_thread_id() {
        let h = vars(&[
            ("DELTA_THREAD_TITLE", "Trial 4A: add yaks path"),
            ("DELTA_CURRENT_THREAD_ID", "abc123"),
        ]);
        assert_eq!(
            harness_actor(h),
            Some("delta:Trial 4A: add yaks path".into())
        );
    }

    #[test]
    fn delta_thread_id_is_used_when_title_missing_or_blank() {
        let id = ("DELTA_CURRENT_THREAD_ID", "abc123");
        assert_eq!(harness_actor(vars(&[id])), Some("delta:abc123".into()));
        assert_eq!(
            harness_actor(vars(&[("DELTA_THREAD_TITLE", " \t\n "), id])),
            Some("delta:abc123".into())
        );
        assert_eq!(
            harness_actor(vars(&[("DELTA_THREAD_TITLE", ""), id])),
            Some("delta:abc123".into())
        );
    }

    #[test]
    fn yaks_thread_wins_over_the_delta_thread_id() {
        let delta = ("DELTA_CURRENT_THREAD_ID", "abc123");
        assert_eq!(thread_from(vars(&[delta])), Some("abc123".into()));
        assert_eq!(
            thread_from(vars(&[("YAKS_THREAD", " hearth-9 "), delta])),
            Some("hearth-9".into())
        );
        // Empty or blank `$YAKS_THREAD` is unset: the Delta id still applies.
        assert_eq!(
            thread_from(vars(&[("YAKS_THREAD", "  "), delta])),
            Some("abc123".into())
        );
        assert_eq!(thread_from(vars(&[("YAKS_THREAD", "x")])), Some("x".into()));
        assert_eq!(thread_from(vars(&[])), None);
    }

    #[test]
    fn no_delta_env_means_no_harness_actor() {
        assert_eq!(harness_actor(vars(&[])), None);
        assert_eq!(
            harness_actor(vars(&[
                ("DELTA_THREAD_TITLE", " "),
                ("DELTA_CURRENT_THREAD_ID", ""),
            ])),
            None
        );
    }

    #[test]
    fn harness_title_collapses_whitespace_and_truncates_to_40_chars() {
        assert_eq!(
            harness_actor(vars(&[("DELTA_THREAD_TITLE", "  a \n  b\t\tc  ")])),
            Some("delta:a b c".into())
        );
        let long = "x".repeat(60);
        assert_eq!(
            harness_actor(vars(&[("DELTA_THREAD_TITLE", &long)])),
            Some(format!("delta:{}", "x".repeat(40)))
        );
        // A cut landing on a space is re-trimmed; multibyte chars are not split.
        let spaced = format!("{} tail", "y".repeat(39));
        assert_eq!(
            harness_actor(vars(&[("DELTA_THREAD_TITLE", &spaced)])),
            Some(format!("delta:{}", "y".repeat(39)))
        );
        let wide = "é".repeat(45);
        assert_eq!(
            harness_actor(vars(&[("DELTA_THREAD_TITLE", &wide)])),
            Some(format!("delta:{}", "é".repeat(40)))
        );
    }
    #[test]
    fn a_pi_session_id_names_the_actor_by_its_random_tail() {
        let id = "01a2b35a-88e5-75f0-9fa1-32bdd76260b2";
        assert_eq!(
            harness_actor(vars(&[("PI_SESSION_ID", id)])),
            Some("pi:d76260b2".into())
        );
        // Two sessions started in the same minute share the timestamp head, not the tail.
        let sibling = "01a2b35a-88f1-7a3c-8e07-5c1e4b9f0a11";
        assert_ne!(
            harness_actor(vars(&[("PI_SESSION_ID", sibling)])),
            harness_actor(vars(&[("PI_SESSION_ID", id)]))
        );
        // Surrounding whitespace and upper case do not change the name.
        assert_eq!(
            harness_actor(vars(&[(
                "PI_SESSION_ID",
                " 01A2B35A-88E5-75F0-9FA1-32BDD76260B2 \n"
            )])),
            Some("pi:d76260b2".into())
        );
    }

    #[test]
    fn only_uuid_shaped_values_are_shortened() {
        assert_eq!(
            short_uuid("01a2b35a-88e5-75f0-9fa1-32bdd76260b2").as_deref(),
            Some("d76260b2")
        );
        for not in [
            "",
            "abc",
            "01a2b35a88e575f09fa132bdd76260b2",      // no dashes
            "01a2b35a-88e5-75f0-9fa1-32bdd76260b",   // one short
            "01a2b35a-88e5-75f0-9fa1-32bdd76260bz",  // not hex
            "01a2b35a-88e5-75f0-9fa1-32bdd76260b2x", // one long
            "01a2b35a_88e5-75f0-9fa1-32bdd76260b2",  // wrong separator
        ] {
            assert_eq!(short_uuid(not), None, "{not:?}");
        }
        // A Pi id that is not a UUID is kept whole, like any harness value.
        assert_eq!(
            harness_actor(vars(&[("PI_SESSION_ID", "session-7")])),
            Some("pi:session-7".into())
        );
        // A Delta id keeps its old behaviour: truncated, never shortened.
        let delta = "ksQQ1MVZfHitQDmfYXn7SMD7LpLOAMJEmpIBxBCg_8DSgeNASrgoPHtnOl5O";
        assert_eq!(
            harness_actor(vars(&[("DELTA_CURRENT_THREAD_ID", delta)])),
            Some(format!("delta:{}", &delta[..40]))
        );
    }

    #[test]
    fn pi_sits_after_delta_and_before_git_and_never_beats_a_chosen_name() {
        let id = "01a2b35a-88e5-75f0-9fa1-32bdd76260b2";
        let pi_env = [("PI_SESSION_ID", id)];
        let pi = vars(&pi_env);
        // No other source: the Pi session names the agent, where git would name the human.
        assert_eq!(
            resolve_with(None, None, &pi, git).as_deref(),
            Some("pi:d76260b2")
        );
        // A Delta thread that is also a Pi session keeps its Delta name.
        let both_env = [
            ("DELTA_THREAD_TITLE", "door-2: add doors"),
            ("PI_SESSION_ID", id),
        ];
        let both = vars(&both_env);
        assert_eq!(
            resolve_with(None, None, both, git).as_deref(),
            Some("delta:door-2")
        );
        // `--as` and `$YAKS_ACTOR` still win, as everywhere.
        assert_eq!(
            resolve_with(Some("me"), None, &pi, git).as_deref(),
            Some("me")
        );
        assert_eq!(
            resolve_with(None, Some("worker-1"), &pi, git).as_deref(),
            Some("worker-1")
        );
        // An unset or blank session id falls through to git.
        assert_eq!(
            resolve_with(None, None, vars(&[("PI_SESSION_ID", "  ")]), git).as_deref(),
            Some("git-name")
        );
        assert_eq!(
            resolve_with(None, None, vars(&[]), git).as_deref(),
            Some("git-name")
        );
    }
}
