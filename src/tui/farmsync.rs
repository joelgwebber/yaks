//! The farm's git state in the TUI (yaks-ce5d): a chip on the tab row saying
//! what the farm has that git does not (uncommitted yaks) and where the farm
//! branch stands against its upstream, plus the two keys that act on it —
//! `W` commits the farm, `U` syncs it (`yaks commit` / `yaks sync`).
//!
//! The chip is read from local git only (never a fetch) when the farm is
//! loaded, reloaded or acted on, and `W`/`U` commit and sync only on the key.
//! The one thing that runs by itself is the interval sync ([`AutoSync`],
//! yaks-f0db): every `sync_interval` the event loop starts `yaks sync` on a
//! background thread, so upstream changes show up with no key pressed.
//! `use super::*` inherits `tui.rs`'s scope.

use super::*;
use crate::status::SyncState;
use crate::{commit, store, sync};
use std::sync::mpsc::TryRecvError;
use std::time::Instant;

/// What the chip shows: the farm's uncommitted yak count and, for a farm that
/// is a branch, its standing against the upstream. A farm that is not a farm
/// branch has no `sync` part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FarmSync {
    /// Yaks plus other farm files (config, ...) git does not have yet.
    pub dirty: usize,
    pub sync: Option<SyncState>,
}

impl FarmSync {
    /// Read the farm at `root` (local git only). `None` for a farm outside git
    /// (nothing is tracked) or when git cannot say: no chip then.
    ///
    /// Counts the changes the way `yaks status` does ([`status::collect`]:
    /// `yaks + other` of the classified changes) without its per-yak diff
    /// against HEAD, which would cost a `git show` per dirty yak on every
    /// reload.
    pub(crate) fn read(farm: &crate::farm::Farm) -> Option<FarmSync> {
        // One `git status` for both: its branch header carries the standing.
        let s = farm.standing()?;
        Some(FarmSync {
            dirty: s.dirty,
            sync: s.sync,
        })
    }

    /// The chip's segments, in order, each with whether it is a warning:
    /// `● 3 uncommitted`, `not published`, `↑2`, `↓1` (the warning). Empty
    /// when the farm is clean and up to date. `compact` is the short form for
    /// a tab row with little room: `●3`, `unpub`.
    pub(crate) fn segments(&self, compact: bool) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        if self.dirty > 0 {
            out.push((
                if compact {
                    format!("●{}", self.dirty)
                } else {
                    format!("● {} uncommitted", self.dirty)
                },
                false,
            ));
        }
        if let Some(s) = &self.sync {
            if s.upstream.is_none() {
                out.push((
                    if compact { "unpub" } else { "not published" }.to_string(),
                    false,
                ));
            }
            if s.ahead > 0 {
                out.push((format!("↑{}", s.ahead), false));
            }
            if s.behind > 0 {
                out.push((format!("↓{}", s.behind), true));
            }
        }
        out
    }
}

/// The interval sync's state: when the next one is due, the one running (on a
/// background thread, so the UI never waits for the network), and the last
/// failure shown (so a failing remote says so once, not every tick).
pub(crate) struct AutoSync {
    /// `None`: off (`sync_interval: off`, or `YAKS_NO_AUTOSYNC`, or no farm).
    pub interval: Option<Duration>,
    next: Instant,
    running: Option<Receiver<Result<(), String>>>,
    last_error: Option<String>,
}

impl AutoSync {
    pub(crate) fn off() -> Self {
        AutoSync {
            interval: None,
            next: Instant::now(),
            running: None,
            last_error: None,
        }
    }

    /// Syncing every `interval` from `now`; off when `disabled` (the
    /// `YAKS_NO_AUTOSYNC` switch, see [`autosync_disabled_by_env`]).
    pub(crate) fn new(interval: Option<Duration>, disabled: bool, now: Instant) -> Self {
        AutoSync {
            interval: interval.filter(|_| !disabled),
            next: interval.map_or(now, |i| now + i),
            running: None,
            last_error: None,
        }
    }

    /// Whether a tick at `now` should start a sync: it is on, due, and none is
    /// running. (The farm and UI conditions are [`App::tick_auto_sync`]'s.)
    pub(crate) fn due(&self, now: Instant) -> bool {
        self.interval.is_some() && self.running.is_none() && now >= self.next
    }

    fn postpone(&mut self, now: Instant) {
        if let Some(i) = self.interval {
            self.next = now + i;
        }
    }
}

/// `YAKS_NO_AUTOSYNC=1` (anything but empty, `0` or `false`) keeps the TUI
/// from syncing by itself: tests and headless runs set it.
pub(crate) fn autosync_disabled_by_env() -> bool {
    autosync_disabled(std::env::var("YAKS_NO_AUTOSYNC").ok().as_deref())
}

fn autosync_disabled(value: Option<&str>) -> bool {
    value.is_some_and(|v| !matches!(v.trim(), "" | "0" | "false"))
}

/// A farm operation a key asked for. Run by the event loop after the frame
/// that shows its `committing…` / `syncing…` notification is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FarmOp {
    Commit,
    Sync,
}

impl App {
    /// Re-read the chip's state from git. Cheap (local git, no fetch); called
    /// wherever the farm is (re)loaded.
    ///
    /// While a deferred commit is still landing (yaks-768f) the farm's git
    /// state is half-way, so the chip would show the write as uncommitted and
    /// `git status` would compete with the commit for the index: it is left
    /// as it is and read when the commit is done ([`App::settle_commits`]).
    pub(crate) fn refresh_farm_sync(&mut self) {
        let Some(f) = &self.farm else {
            return;
        };
        if f.commits_pending() {
            self.farm_sync_stale = true;
            return;
        }
        self.farm_sync = FarmSync::read(f);
        self.farm_sync_stale = false;
    }

    /// Read the chip that a deferred commit held back, once it has landed.
    /// Cheap; the event loop calls it every tick.
    pub(crate) fn settle_commits(&mut self) {
        if self.farm_sync_stale {
            self.refresh_farm_sync();
        }
    }

    /// The app is exiting: let the last deferred commit land rather than cut
    /// it off half-made.
    pub(crate) fn finish_commits(&self) {
        let Some(f) = &self.farm else {
            return;
        };
        if f.commits_pending() {
            eprintln!("yaks: finishing the last commit…");
        }
        f.wait_for_commits();
    }

    /// `W` / `U`: queue `op` and say so; the event loop draws that frame, then
    /// calls [`App::run_pending_farm_op`]. A no-op without a farm.
    pub(crate) fn request_farm_op(&mut self, op: FarmOp) {
        if self.farm.is_none() {
            return;
        }
        self.notification = Some(match op {
            FarmOp::Commit => "committing…".to_string(),
            FarmOp::Sync => "syncing…".to_string(),
        });
        self.pending_farm_op = Some(op);
    }

    /// One turn of the event loop for the interval sync. Collects a finished
    /// background sync (a failure becomes the notification, once per distinct
    /// message), and starts one when it is due, the UI is idle (no overlay, no
    /// queued `W`/`U`) and the farm has a remote. Returns whether a sync just
    /// finished, so the caller reloads the farm (a pull rewrites yak files).
    ///
    /// A private farm pulls but never pushes (`no_push`); `sync::run` would
    /// skip the push anyway, this keeps it from even trying.
    pub(crate) fn tick_auto_sync(&mut self, now: Instant) -> bool {
        // A finished sync may have pulled others' shears: reopen what recurs.
        let finished = if self.collect_auto_sync(now, false) {
            if !self.warn_newer_schema() {
                self.regrow_due();
            }
            true
        } else {
            false
        };
        if !self.auto_sync.due(now)
            || !matches!(self.overlay, Overlay::None)
            || self.pending_farm_op.is_some()
        {
            return finished;
        }
        let Some(farm) = self.farm.clone() else {
            return finished;
        };
        self.auto_sync.postpone(now);
        if !farm.has_remote() {
            // No sync to wait for: the tick itself is the clock.
            return self.regrow_due() || finished;
        }
        let opts = sync::Opts {
            no_push: farm.is_private(),
            // A credential prompt would take the TUI's terminal (yaks-b578).
            detached: true,
            ..sync::Opts::default()
        };
        let (tx, rx) = mpsc::channel();
        self.auto_sync.running = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(farm.sync(&opts).map(|_| ()).map_err(|e| e.to_string()));
        });
        finished
    }

    /// Reopen the recurring yaks whose next occurrence has arrived
    /// (`yaks regrow-due`, yaks-2fc5): at load and on each auto-sync tick. The
    /// clock lives outside yaks; the TUI is one harness that calls it. Local
    /// and cheap (a read, then a write per yak that regrows); a failure is
    /// not worth interrupting for. True when something regrew, so the caller
    /// reloads.
    pub(crate) fn regrow_due(&mut self) -> bool {
        let Some(farm) = &self.farm else {
            return false;
        };
        let actor = crate::actor::resolve(None);
        let Ok(report) = farm.regrow_due(chrono::Utc::now(), false, actor.as_deref()) else {
            return false;
        };
        if report.regrew.is_empty() {
            return false;
        }
        self.notification = Some(regrew_notice(&report));
        true
    }

    /// Take a finished background sync's result (waiting for it when `wait`).
    /// True when one finished.
    fn collect_auto_sync(&mut self, now: Instant, wait: bool) -> bool {
        let Some(rx) = &self.auto_sync.running else {
            return false;
        };
        let result = if wait {
            rx.recv().map_err(|_| TryRecvError::Disconnected)
        } else {
            rx.try_recv()
        };
        let result = match result {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("the sync thread stopped".to_string()),
        };
        self.auto_sync.running = None;
        self.auto_sync.postpone(now);
        match result {
            Ok(()) => self.auto_sync.last_error = None,
            Err(e) => {
                let msg = one_line(&format!("auto-sync failed: {e}"));
                if self.auto_sync.last_error.as_deref() != Some(&msg) {
                    self.notification = Some(msg.clone());
                }
                self.auto_sync.last_error = Some(msg);
            }
        }
        true
    }

    /// Run the queued commit/sync synchronously (sync touches the network),
    /// reload, and leave a one-line result in the notification.
    pub(crate) fn run_pending_farm_op(&mut self) {
        let Some(op) = self.pending_farm_op.take() else {
            return;
        };
        let Some(farm) = self.farm.clone() else {
            return;
        };
        let result = match op {
            FarmOp::Commit => farm.commit_all().map(|outcome| match outcome {
                commit::Outcome::Nothing => "nothing to commit".to_string(),
                commit::Outcome::Done(plan) => format!(
                    "committed {} {}",
                    plan.commit.as_deref().unwrap_or("?"),
                    plan.message.lines().next().unwrap_or_default()
                ),
            }),
            FarmOp::Sync => farm
                .sync(&sync::Opts {
                    detached: true,
                    ..sync::Opts::default()
                })
                .map(|report| {
                    report
                        .render()
                        .lines()
                        .rfind(|l| !l.trim().is_empty())
                        .unwrap_or("synced")
                        .to_string()
                }),
        };
        // A sync can rewrite yak files (the rebase), so re-read them too.
        self.apply_write(crate::tui::refresh::Keep::Selection);
        self.notification = Some(match result {
            Ok(line) => one_line(&line),
            Err(e) => one_line(&format!("error: {e}")),
        });
        self.warn_newer_schema();
    }

    /// After a pull: if it brought in a farm on a newer schema (another
    /// machine ran `yaks migrate`), say so. Every write is already refused
    /// under the farm lock ([`crate::farmlock::lock`]); this tells the user why, and
    /// that this TUI needs an upgraded yaks and a restart (yaks-9786). True
    /// when it warned.
    pub(crate) fn warn_newer_schema(&mut self) -> bool {
        let Some(why) = self
            .farm
            .as_ref()
            .and_then(|f| store::newer_schema_refusal(f.root()))
        else {
            return false;
        };
        self.notification = Some(one_line(&format!("read-only: {why}")));
        true
    }
}

/// `regrew yaks-ab12: Check the salt`, or a count for several.
pub(super) fn regrew_notice(r: &crate::recur::Report) -> String {
    match r.regrew.as_slice() {
        [one] => {
            // A woken yak says who it now waits on, so the notice is not the
            // only place that tells you it wants you.
            let waits = match &one.awaiting {
                Some(a) if !a.already => format!(" (awaiting {})", a.who),
                _ => String::new(),
            };
            one_line(&format!("regrew {}: {}{waits}", one.id, one.title))
        }
        many => format!("regrew {} recurring yaks", many.len()),
    }
}

/// Collapse a message to one line (newlines become spaces).
fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::test_support::*;

    /// How long a write holds the UI thread, with its per-change commit on
    /// that thread and deferred to a worker (yaks-768f): the real TUI shears
    /// the yak under the cursor and the time of the `Enter` is taken, each
    /// deferred write isolated by waiting for its commit, as a user who
    /// pauses between edits. Run it with
    /// `YAKS_BENCH_FARM=<scratch clone> cargo test --release -p yaks
    /// deferred_commit_bench -- --ignored --nocapture`.
    ///
    /// It WRITES to that farm: a scratch clone made for the purpose (a farm on
    /// its `yaks` branch checked out), never a real one.
    #[test]
    #[ignore = "timing; writes to the farm named by YAKS_BENCH_FARM, a scratch clone"]
    fn deferred_commit_bench() {
        let Ok(root) = std::env::var("YAKS_BENCH_FARM") else {
            return;
        };
        let Ok(farm) = crate::farm::Farm::at(Path::new(&root)) else {
            panic!("YAKS_BENCH_FARM is not a farm: {root}")
        };
        let mut app = App::with_farm(farm).unwrap();
        // No background index build or scan competing with the timing.
        app.index.scan = false;
        app.sheds.scan = false;
        crate::autocommit::set_coalesce(false);
        press(&mut app, "2"); // Hairy
        press(&mut app, "j");
        let commits = || -> usize {
            let out = crate::git::command(crate::git::Env::NoRepo)
                .arg("-C")
                .arg(&root)
                .args(["rev-list", "--count", "HEAD"])
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout)
                .trim()
                .parse()
                .unwrap_or(0)
        };
        let mut times: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
        let (mut i, mut tries) = (0, 0);
        // A row the shear does nothing on (a header, a parent that asks about
        // its family) is not a write: step to the next row and try again.
        while i < 8 && tries < 80 {
            tries += 1;
            let deferred = i % 2 == 1;
            crate::autocommit::set_deferred(deferred);
            let before = commits();
            press(&mut app, "S");
            press(&mut app, "n");
            let t = std::time::Instant::now();
            enter_key(&mut app);
            let held = t.elapsed().as_secs_f64() * 1e3;
            let f = app.farm.as_ref().unwrap();
            let pending = f.commits_pending();
            f.wait_for_commits();
            let landed = t.elapsed().as_secs_f64() * 1e3;
            app.settle_commits();
            if commits() == before {
                esc_key(&mut app);
                esc_key(&mut app);
                press(&mut app, "j");
                continue;
            }
            println!(
                "  write {i}: {:8}  UI thread held {held:7.0} ms, commit landed after {landed:7.0} ms (pending when Enter returned: {pending})",
                if deferred { "deferred" } else { "inline" },
            );
            if i >= 2 {
                times[usize::from(deferred)].push(held);
            }
            i += 1;
        }
        crate::autocommit::set_deferred(false);
        for (name, v) in ["inline", "deferred"].into_iter().zip(times.iter_mut()) {
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            println!(
                "{name:>9}: median UI-thread hold {:7.0} ms (n={})",
                v[v.len() / 2],
                v.len()
            );
        }
    }

    /// yaks-768f: while a deferred commit is landing the chip is not read (the
    /// farm's git state is half-way, and `git status` would compete with the
    /// commit for the index); it is read once the commit is done.
    #[test]
    fn the_chip_waits_for_a_deferred_commit_to_land() {
        let (proj, mut app, origin) = published_farm();
        app.farm_sync = None;
        let hold = crate::farm::Farm::hold_commit_pending();
        app.refresh_farm_sync();
        assert!(
            app.farm_sync.is_none(),
            "not read while a commit is landing"
        );
        assert!(app.farm_sync_stale, "but remembered as wanted");
        drop(hold);
        // Another test's worker may still hold the process-wide count for a
        // moment: wait, rather than assume the next tick sees it free.
        let deadline = Instant::now() + Duration::from_secs(60);
        while app.farm_sync_stale && Instant::now() < deadline {
            app.settle_commits();
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(!app.farm_sync_stale, "read once the commit landed");
        assert!(app.farm_sync.is_some(), "and the chip is there");
        cleanup(&proj);
        let _ = std::fs::remove_dir_all(origin);
    }

    fn git_in(dir: &Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    /// A scratch directory next to `proj` for one thing a test makes beside it
    /// (an origin, another clone). `temp_farm` names `proj` by pid and a
    /// counter, so deriving the sibling from it is unique per run and per
    /// test: a fixed name was shared by every concurrent `cargo test` on the
    /// machine (yaks-06cd). Callers remove it when the test ends.
    fn sibling(proj: &Path, what: &str) -> PathBuf {
        let name = proj.file_name().unwrap().to_string_lossy().into_owned();
        proj.with_file_name(format!("{name}-{what}"))
    }

    /// Remove what `published_farm` and the test made beside it.
    fn cleanup(proj: &Path) {
        for d in [
            proj.to_path_buf(),
            sibling(proj, "origin.git"),
            sibling(proj, "other"),
        ] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// A farm that is the branch `yaks` of its own repo, published to a bare
    /// origin; returns (project dir, the TUI on it, origin dir).
    fn published_farm() -> (PathBuf, App, PathBuf) {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let origin = sibling(&proj, "origin.git");
        git_in(&proj, &["init", "-q", "-b", "yaks"]);
        git_in(&proj, &["config", "user.name", "t"]);
        git_in(&proj, &["config", "user.email", "t@t"]);
        git_in(&proj, &["add", "."]);
        git_in(&proj, &["commit", "-q", "-m", "init"]);
        git_in(&proj, &["init", "-q", "--bare", origin.to_str().unwrap()]);
        git_in(
            &proj,
            &["remote", "add", "origin", origin.to_str().unwrap()],
        );
        git_in(&proj, &["push", "-q", "-u", "origin", "yaks"]);
        (proj, App::with_farm(farm).unwrap(), origin)
    }

    /// Tick until the background sync (if any) has finished; the final
    /// `finished` result. The sync is a thread running several `git`
    /// processes, so how long it takes depends on the machine's load: the
    /// wait is a wall-clock deadline, generous enough for a loaded machine
    /// (a count of 25 ms polls gave up after 10 s of sleeping and failed
    /// under parallel builds, yaks-06cd), and fails the test rather than hang.
    fn settle_auto_sync(app: &mut App, start: Instant) -> bool {
        let deadline = Instant::now() + Duration::from_secs(120);
        let mut i = 0;
        while Instant::now() < deadline {
            let now = start + Duration::from_millis(i);
            let finished = app.tick_auto_sync(now);
            if finished || app.auto_sync.running.is_none() {
                return finished;
            }
            std::thread::sleep(Duration::from_millis(25));
            i += 1;
        }
        panic!("the interval sync did not finish within 120 s");
    }

    #[test]
    fn env_switch_reads_like_a_flag() {
        assert!(!autosync_disabled(None));
        for off in ["", "0", "false", " 0 "] {
            assert!(!autosync_disabled(Some(off)), "{off:?}");
        }
        for on in ["1", "true", "yes"] {
            assert!(autosync_disabled(Some(on)), "{on:?}");
        }
    }

    #[test]
    fn due_only_when_on_idle_and_the_interval_has_passed() {
        let t0 = Instant::now();
        let every = Duration::from_secs(60);
        let a = AutoSync::new(Some(every), false, t0);
        assert!(!a.due(t0));
        assert!(!a.due(t0 + Duration::from_secs(59)));
        assert!(a.due(t0 + every));
        // Off by config, off by the env switch.
        assert!(!AutoSync::new(None, false, t0).due(t0 + every));
        assert!(!AutoSync::new(Some(every), true, t0).due(t0 + every));
        assert!(!AutoSync::off().due(t0 + every));
        // One already running is never joined by a second.
        let mut running = AutoSync::new(Some(every), false, t0);
        running.running = Some(mpsc::channel().1);
        assert!(!running.due(t0 + every));
    }

    #[test]
    fn a_farm_with_no_remote_never_starts_a_sync() {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        git_in(&proj, &["init", "-q", "-b", "yaks"]);
        let mut app = App::with_farm(farm).unwrap();
        let t0 = Instant::now();
        app.auto_sync = AutoSync::new(Some(Duration::from_secs(1)), false, t0);
        let due = t0 + Duration::from_secs(1);
        assert!(!app.tick_auto_sync(due));
        assert!(app.auto_sync.running.is_none());
        assert!(app.notification.is_none());
        // The tick was spent: the next try is one interval later, not every frame.
        assert!(!app.auto_sync.due(due));
        assert!(app.auto_sync.due(due + Duration::from_secs(1)));
    }

    #[test]
    fn an_open_overlay_or_queued_op_holds_the_sync_until_idle() {
        let (proj, mut app, _origin) = published_farm();
        let t0 = Instant::now();
        app.auto_sync = AutoSync::new(Some(Duration::from_secs(1)), false, t0);
        let due = t0 + Duration::from_secs(1);
        app.overlay = Overlay::Confirm {
            prompt: "?".into(),
            action: ConfirmAction::Slaughter("t0".into()),
        };
        app.tick_auto_sync(due);
        assert!(app.auto_sync.running.is_none());
        assert!(app.auto_sync.due(due), "still due once the overlay closes");
        app.overlay = Overlay::None;
        app.pending_farm_op = Some(FarmOp::Commit);
        app.tick_auto_sync(due);
        assert!(app.auto_sync.running.is_none());
        app.pending_farm_op = None;
        app.tick_auto_sync(due);
        assert!(app.auto_sync.running.is_some(), "idle: it starts");
        settle_auto_sync(&mut app, due);
        cleanup(&proj);
    }

    #[test]
    fn a_commit_pushed_from_another_clone_appears_after_a_tick() {
        let (proj, mut app, origin) = published_farm();
        assert_eq!(app.all.len(), 1);

        // Another machine adds a yak and pushes it.
        let other = sibling(&proj, "other");
        let _ = std::fs::remove_dir_all(&other);
        git_in(
            &proj,
            &[
                "clone",
                "-q",
                "-b",
                "yaks",
                origin.to_str().unwrap(),
                other.to_str().unwrap(),
            ],
        );
        git_in(&other, &["config", "user.name", "o"]);
        git_in(&other, &["config", "user.email", "o@t"]);
        store::write::save(
            &other.join(".yaks"),
            &task("t9", "from afar", Status::Hairy, 3, None),
        )
        .unwrap();
        git_in(&other, &["add", "."]);
        git_in(&other, &["commit", "-q", "-m", "yaks: add t9"]);
        git_in(&other, &["push", "-q", "origin", "yaks"]);
        assert!(
            app.farm_sync
                .as_ref()
                .is_some_and(|f| f.sync.as_ref().is_some_and(|s| s.behind == 0))
        );

        // A short interval, and nothing pressed: the tick pulls it in.
        let t0 = Instant::now();
        app.auto_sync = AutoSync::new(Some(Duration::from_millis(10)), false, t0);
        assert!(!app.tick_auto_sync(t0), "not due yet");
        let due = t0 + Duration::from_millis(10);
        assert!(!app.tick_auto_sync(due), "starting is not finishing");
        assert!(app.auto_sync.running.is_some());
        assert!(settle_auto_sync(&mut app, due));
        app.apply_write(crate::tui::refresh::Keep::Selection); // the loop's reload after `finished`
        assert!(
            app.all.iter().any(|t| t.id == "t9"),
            "the pulled yak is listed"
        );
        assert!(app.notification.is_none(), "a clean sync is silent");
        assert_eq!(
            app.farm_sync
                .as_ref()
                .and_then(|f| f.sync.as_ref())
                .map(|s| s.behind),
            Some(0)
        );
        cleanup(&proj);
    }

    #[test]
    fn a_private_farm_pulls_but_does_not_push() {
        let (proj, mut app, origin) = published_farm();
        git_in(&proj, &["config", "--bool", "yaks.private", "true"]);
        // A local commit the origin lacks: a private farm keeps it local.
        git_in(
            &proj,
            &["commit", "-q", "--allow-empty", "-m", "local only"],
        );
        let t0 = Instant::now();
        app.auto_sync = AutoSync::new(Some(Duration::from_millis(1)), false, t0);
        let due = t0 + Duration::from_millis(1);
        app.tick_auto_sync(due);
        settle_auto_sync(&mut app, due);
        let ahead = std::process::Command::new("git")
            .arg("-C")
            .arg(&origin)
            .args(["log", "--oneline", "yaks"])
            .output()
            .unwrap();
        assert!(!String::from_utf8_lossy(&ahead.stdout).contains("local only"));
        cleanup(&proj);
    }

    #[test]
    fn a_failing_remote_says_so_once_not_every_tick() {
        let (proj, mut app, origin) = published_farm();
        // The remote goes away.
        std::fs::remove_dir_all(&origin).unwrap();
        let every = Duration::from_millis(1);
        let t0 = Instant::now();
        app.auto_sync = AutoSync::new(Some(every), false, t0);
        let mut at = t0 + every;
        app.tick_auto_sync(at);
        settle_auto_sync(&mut app, at);
        let first = app.notification.clone().expect("the failure is shown");
        assert!(first.starts_with("auto-sync failed: "), "{first}");
        assert!(!first.contains('\n'));
        // The same failure on the next tick stays quiet.
        app.notification = None;
        at += Duration::from_secs(1);
        app.tick_auto_sync(at);
        settle_auto_sync(&mut app, at);
        assert!(app.notification.is_none(), "{:?}", app.notification);
        // Once the remote is back, a clean tick forgets the error, so a later
        // failure is shown again.
        git_in(&proj, &["init", "-q", "--bare", origin.to_str().unwrap()]);
        at += Duration::from_secs(1);
        app.tick_auto_sync(at);
        settle_auto_sync(&mut app, at);
        assert!(app.auto_sync.last_error.is_none());
        cleanup(&proj);
    }

    /// yaks-9786: another machine migrates the farm to a newer schema and
    /// pushes; after this TUI's interval sync pulls it, the TUI says it is
    /// read-only and every write is refused, naming the upgrade.
    #[test]
    fn a_pulled_newer_schema_makes_the_tui_read_only() {
        let (proj, mut app, origin) = published_farm();
        let other = sibling(&proj, "other");
        let _ = std::fs::remove_dir_all(&other);
        git_in(
            &proj,
            &[
                "clone",
                "-q",
                "-b",
                "yaks",
                origin.to_str().unwrap(),
                other.to_str().unwrap(),
            ],
        );
        git_in(&other, &["config", "user.name", "o"]);
        git_in(&other, &["config", "user.email", "o@t"]);
        std::fs::write(
            other.join(".yaks/schema"),
            format!("{}\n", store::SCHEMA + 1),
        )
        .unwrap();
        git_in(&other, &["add", "."]);
        git_in(&other, &["commit", "-q", "-m", "yaks: migrate"]);
        git_in(&other, &["push", "-q", "origin", "yaks"]);

        let t0 = Instant::now();
        app.auto_sync = AutoSync::new(Some(Duration::from_millis(1)), false, t0);
        let due = t0 + Duration::from_millis(1);
        app.tick_auto_sync(due);
        assert!(settle_auto_sync(&mut app, due));
        let note = app.notification.clone().expect("the TUI says why");
        assert!(note.starts_with("read-only: "), "{note}");
        assert!(note.contains("npm i -g @j15r/yaks@latest"), "{note}");

        let farm = app.farm.as_ref().unwrap();
        let err = farm
            .transition("t0", Status::Shaving, None)
            .expect_err("a write into a newer-schema farm is refused");
        assert!(err.to_string().contains("newer than this yaks"), "{err}");
        let t0_file = std::fs::read_to_string(store::task_path(farm.root(), "t0")).unwrap();
        assert!(t0_file.contains("status: hairy"), "nothing was written");
        cleanup(&proj);
    }
}
