//! Terminal lifecycle + the event loop: `run` (the public entry point),
//! `event_loop`, the `.yaks/` filesystem watcher, and raw-mode `setup`/`restore`.
//! Split out of `tui.rs` (yaks-b1cc / b1cc/8). `use super::*` inherits `tui.rs`'s
//! scope (App, handle_key, render, the crossterm/notify imports, …).

use super::*;
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture};
pub fn run(mut app: App) -> Result<()> {
    let (mut term, kitty) = setup()?;
    // Learn the terminal's colours for the highlight bands (yaks-48e9); like the
    // picker query below, it needs raw mode and runs before any event is read.
    toque::theme::init("YAKS_THEME");
    // Ask the terminal which image protocol it speaks and its cell size. Needs
    // raw mode and must run before any event is read; a terminal that does not
    // answer keeps the half-block fallback (yaks-4305).
    if let Ok(picker) = ratatui_image::picker::Picker::from_query_stdio() {
        app.picker = picker;
    }
    let res = event_loop(&mut term, &mut app, kitty);
    // An editor still open as the loop ends (it failed) keeps its text.
    app.flush_open_draft();
    let _ = restore(kitty);
    // After the terminal is back, so a wait shows as a message, not a frozen UI.
    app.finish_commits();
    crate::clipboard::release();
    res
}

fn event_loop(
    term: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
    kitty: bool,
) -> Result<()> {
    // Best-effort filesystem watch on the farm's `.yaks/` tree so external edits
    // (including the user's own, from another process) refresh the UI. Kept
    // alive for the loop's duration; `_watcher` must not be dropped early.
    let watch_path = app.farm.as_ref().map(|h| h.root().to_path_buf());
    let (_watcher, rx) = setup_watcher(watch_path);
    // What moved since the last reload (yaks-c3f9): the watcher's paths, or
    // everything after an interval sync.
    let mut pending = crate::changeset::ChangeSet::default();
    // When the last external reload ran. A reload costs ~0.2 s on a large farm
    // (yaks-6959), so a burst of changes is applied at most once per
    // `RELOAD_GAP`, not once per event.
    let mut last_reload: Option<std::time::Instant> = None;
    loop {
        // The interval sync (yaks-f0db): collect a finished one (its pull
        // rewrote yak files, so reload) and start a due one. Never blocks.
        if app.tick_auto_sync(std::time::Instant::now()) {
            pending.merge(crate::changeset::ChangeSet::everything());
        }
        // Apply external changes only while idle (no overlay), so we never yank
        // data out from under an open editor/picker mid-interaction, and no
        // sooner than `RELOAD_GAP` after the last one. A reload that is due
        // early stays dirty and runs when the gap has passed.
        let now = std::time::Instant::now();
        let gap_passed = last_reload.is_none_or(|t| now.duration_since(t) >= RELOAD_GAP);
        if !pending.is_empty() && gap_passed && matches!(app.overlay, Overlay::None) {
            app.apply(&pending.take(), crate::tui::refresh::Keep::Selection);
            last_reload = Some(std::time::Instant::now());
        }
        // A per-change commit that failed under the last write: say so (the
        // file is written; `W` commits it).
        if let Some(e) = crate::farm::Farm::take_commit_error() {
            app.notification = Some(e);
        }
        // The Sheds tab's background scan: pick up a finished one, start a
        // due one. Never blocks (yaks-98f1).
        app.settle_sheds(false);
        // The index's background refresh likewise (yaks-7183).
        app.settle_index(false);
        // The sync chip a deferred commit held back (yaks-768f).
        app.settle_commits();
        term.draw(|f| render(app, f))?;
        // A `W`/`U` commit or sync queued by the last key: its `committing…` /
        // `syncing…` frame is now on screen, so run it (blocking) and redraw.
        if app.pending_farm_op.is_some() {
            app.run_pending_farm_op();
            continue;
        }
        // Record the main-area height (minus tab + help lines) for paging.
        let h = term.size()?.height;
        app.page = h.saturating_sub(2).max(1);
        app.detail_page = h.saturating_sub(3).max(1);
        // Block for input, but wake periodically to service filesystem events.
        // Then drain whatever else is already queued before redrawing: one
        // frame per burst, not per key, so a paste arriving as a keystroke
        // stream isn't echoed at one char per full redraw (yaks-f2aa).
        if event::poll(Duration::from_millis(250))? {
            let first = event::read()?;
            pump_events(app, first, Duration::from_millis(50), || {
                if event::poll(Duration::ZERO)? {
                    event::read().map(Some)
                } else {
                    Ok(None)
                }
            })?;
        }
        // An editor queued by following a source link (yaks-da5e): run it on
        // the real terminal, then take the screen back.
        if let Some(cmd) = app.pending_editor.take() {
            run_suspended(term, kitty, &cmd)?;
        }
        // Coalesce any pending fs notifications into one deferred refresh.
        if let Some(rx) = &rx {
            while let Ok(paths) = rx.try_recv() {
                for p in paths {
                    pending.add(p);
                }
            }
        }
        if app.quit {
            break;
        }
    }
    Ok(())
}

/// Whether a filesystem event is a change to the farm's content, the kind that
/// reloads the TUI. Access and metadata events are not, and neither are writes
/// under a `.git` directory: git writes there on every read (`index.lock`, the
/// fsmonitor cookies), so counting them makes each reload's own `git status`
/// fire the next reload (yaks-6959). A linked worktree's `.git` is a file, not a
/// directory, but its name is the same, so the test is the same.
fn is_farm_change(kind: &EventKind, paths: &[PathBuf]) -> bool {
    let content = match kind {
        EventKind::Create(_) | EventKind::Remove(_) => true,
        EventKind::Modify(ModifyKind::Metadata(_)) => false,
        EventKind::Modify(_) => true,
        _ => false, // Access / Any / Other
    };
    content
        && !paths
            .iter()
            .any(|p| matches!(crate::layout::classify(p), crate::layout::PathClass::Vcs(_)))
}

/// The least time between two external reloads (yaks-6959).
const RELOAD_GAP: Duration = Duration::from_millis(1000);

/// Set up a recursive watcher on `path`, returning the watcher (which the caller
/// must keep alive) and a receiver that yields the paths of each
/// content-changing event ([`is_farm_change`]). Best-effort: any failure yields `(None, None)` and the
/// TUI just won't auto-refresh.
fn setup_watcher(
    path: Option<PathBuf>,
) -> (Option<RecommendedWatcher>, Option<Receiver<Vec<PathBuf>>>) {
    let Some(path) = path else {
        return (None, None);
    };
    let (tx, rx) = mpsc::channel();
    let handler = move |res: notify::Result<notify::Event>| {
        if let Ok(ev) = res
            && is_farm_change(&ev.kind, &ev.paths)
        {
            let _ = tx.send(ev.paths);
        }
    };
    let mut watcher = match notify::recommended_watcher(handler) {
        Ok(w) => w,
        Err(_) => return (None, None),
    };
    if watcher.watch(&path, RecursiveMode::Recursive).is_err() {
        return (None, None);
    }
    (Some(watcher), Some(rx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{CreateKind, DataChange, MetadataKind, RemoveKind};

    fn p(s: &str) -> Vec<PathBuf> {
        vec![PathBuf::from(s)]
    }

    #[test]
    fn a_farm_file_change_reloads() {
        assert!(is_farm_change(
            &EventKind::Modify(ModifyKind::Data(DataChange::Any)),
            &p("/farm/family/yaks/91/family-9135.md"),
        ));
        assert!(is_farm_change(
            &EventKind::Create(CreateKind::File),
            &p("/farm/doks/new.md"),
        ));
        assert!(is_farm_change(
            &EventKind::Remove(RemoveKind::File),
            &p("/farm/doks/old.md"),
        ));
    }

    #[test]
    fn git_writes_do_not_reload() {
        // The events a `git status` makes (yaks-6959): its lock file and the
        // fsmonitor cookies, created and removed on every read.
        for path in [
            "/farm/.git/index.lock",
            "/farm/.git/fsmonitor--daemon/cookies/52813-76834",
            "/farm/.git/FETCH_HEAD",
            "/farm/.git/objects/ab/cdef",
            // A linked worktree's `.git` is a file, not a directory.
            "/farm/.git/worktrees/x/index.lock",
        ] {
            assert!(
                !is_farm_change(&EventKind::Create(CreateKind::File), &p(path)),
                "{path} should not reload"
            );
            assert!(
                !is_farm_change(&EventKind::Remove(RemoveKind::File), &p(path)),
                "{path} should not reload"
            );
        }
    }

    #[test]
    fn access_and_metadata_events_do_not_reload() {
        assert!(!is_farm_change(
            &EventKind::Modify(ModifyKind::Metadata(MetadataKind::Extended)),
            &p("/farm/doks/a.md"),
        ));
        assert!(!is_farm_change(
            &EventKind::Access(notify::event::AccessKind::Any),
            &p("/farm/doks/a.md"),
        ));
    }

    #[test]
    fn a_name_that_only_contains_git_is_a_farm_file() {
        assert!(is_farm_change(
            &EventKind::Create(CreateKind::File),
            &p("/farm/doks/.github-notes.md"),
        ));
    }
}

// -- terminal lifecycle ---------------------------------------------------

/// Hand the terminal to `cmd` (an editor) and take it back when it exits:
/// leave the alternate screen and raw mode, wait for it, re-enter, and force a
/// full repaint. A failure to start it is not fatal; the TUI carries on.
fn run_suspended(
    term: &mut Terminal<CrosstermBackend<Stdout>>,
    kitty: bool,
    cmd: &source::ExternalCmd,
) -> Result<()> {
    restore(kitty)?;
    #[allow(clippy::disallowed_methods)] // the user's external command
    let _ = std::process::Command::new(&cmd.program)
        .args(&cmd.args)
        .status();
    enter_modes()?;
    term.clear()?;
    Ok(())
}

fn setup() -> Result<(Terminal<CrosstermBackend<Stdout>>, bool)> {
    let kitty = enter_modes()?;
    let term = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore(kitty);
        prev(info);
    }));
    Ok((term, kitty))
}

/// Raw mode, alternate screen, mouse, paste and keyboard-enhancement flags;
/// returns whether the kitty keyboard protocol is on. [`restore`] undoes it.
fn enter_modes() -> Result<bool> {
    enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen)?;
    // Mouse capture (yaks-97a2): wheel + clicks. Most terminals still do native
    // text selection with Shift held while capture is on.
    let _ = execute!(out, EnableMouseCapture);
    // Bracketed paste: a terminal paste arrives as one `Event::Paste` we insert
    // in bulk, instead of a keystroke per char (yaks-f2aa).
    let _ = execute!(out, EnableBracketedPaste);
    let kitty = supports_keyboard_enhancement().unwrap_or(false);
    if kitty {
        let _ = execute!(
            out,
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        );
    }
    Ok(kitty)
}

fn restore(kitty: bool) -> Result<()> {
    let mut out = io::stdout();
    if kitty {
        let _ = execute!(out, PopKeyboardEnhancementFlags);
    }
    let _ = execute!(out, DisableMouseCapture);
    let _ = execute!(out, DisableBracketedPaste);
    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
