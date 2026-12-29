//! Asking the terminal what images it can show, without leaving a reader behind (yaks-4f0b).
//!
//! `Picker::from_query_stdio` writes its queries and reads the answers in a thread it spawns, with a
//! blocking `read` of stdin. When the terminal does not answer in time (tmux without passthrough
//! never answers the graphics query; a terminal that answers nothing never answers any), the call
//! returns at its timeout but the thread stays blocked in `read`. The next key the person types
//! goes to that thread, which discards it and exits: the first `q` of a session did nothing, and
//! the second quit.
//!
//! The thread cannot be cancelled and the library has no way to say "give up", and fd 0 cannot be
//! swapped under it (the library takes the terminal's modes from fd 0, and crossterm's reader has
//! already registered it). So the query is made only when it will be answered: the library's last
//! question is a status report (`CSI 5 n`), whose answer ends its thread, so the same question is
//! asked first, by the same route (wrapped for tmux, as the library wraps its own), and a terminal
//! that does not answer it in the time the library would have waited is not asked the rest. Such a
//! terminal gets the half-block fallback the failed query would have ended in anyway, after the
//! same wait, with nothing left reading.
//!
//! Off unix this is the plain call.

use ratatui_image::picker::Picker;
use std::time::Duration;

/// The library's own wait for an answer (`QueryStdioOptions::timeout`).
const ANSWER_WAIT: Duration = Duration::from_secs(2);

/// What the terminal says it can show, or `None` when it could not be asked or did not say (the
/// caller keeps its half-block fallback).
pub(crate) fn picker() -> Option<Picker> {
    // Built first for what it does: in tmux it turns passthrough on for this pane, which the query
    // needs, and it says whether the query will be wrapped for tmux.
    let halfblocks = Picker::halfblocks();
    #[cfg(unix)]
    if !unix::answers_status_report(halfblocks.tmux_detected(), ANSWER_WAIT) {
        return None;
    }
    let _ = &halfblocks;
    Picker::from_query_stdio().ok()
}

#[cfg(unix)]
mod unix {
    use std::time::{Duration, Instant};

    /// The status report's answer: `CSI 0 n`.
    const ANSWER: &[u8] = b"\x1b[0n";

    /// Whether the terminal answers `CSI 5 n` within `wait`, asked the way the library asks (in
    /// tmux, wrapped to pass through to the outer terminal). Reads from fd 0, which the caller has
    /// in raw mode; reads up to and including the answer, nothing after it. Anything the person
    /// types while it waits is lost, as it is while the library's own query waits.
    ///
    /// True also when fd 0 is not a terminal: there is nothing to wait for, and the library's
    /// query will not wait either.
    pub(super) fn answers_status_report(tmux: bool, wait: Duration) -> bool {
        use std::io::Write;
        // SAFETY: a plain query of fd 0.
        if unsafe { libc::isatty(0) } == 0 {
            return true;
        }
        let ask: &[u8] = if tmux {
            b"\x1bPtmux;\x1b\x1b[5n\x1b\\"
        } else {
            b"\x1b[5n"
        };
        let mut out = std::io::stdout();
        if out.write_all(ask).and_then(|_| out.flush()).is_err() {
            return false;
        }
        let deadline = Instant::now() + wait;
        let mut seen: Vec<u8> = Vec::new();
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            let mut fd = libc::pollfd {
                fd: 0,
                events: libc::POLLIN,
                revents: 0,
            };
            let ms = left.as_millis().min(i32::MAX as u128) as libc::c_int;
            // SAFETY: one valid pollfd.
            let ready = unsafe { libc::poll(&mut fd, 1, ms) };
            if ready < 0 {
                if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return false;
            }
            if ready == 0 {
                return false;
            }
            if fd.revents & libc::POLLIN == 0 {
                return false; // hung up
            }
            // One byte at a time: the answer ends at its last byte, and nothing past it is read.
            let mut b = 0u8;
            // SAFETY: a one-byte buffer.
            let n = unsafe { libc::read(0, (&mut b as *mut u8).cast(), 1) };
            if n <= 0 {
                return false;
            }
            seen.push(b);
            if seen.ends_with(ANSWER) {
                return true;
            }
        }
    }
}
