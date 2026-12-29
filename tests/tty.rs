//! The TUI on a real terminal: a pseudo-terminal, the real binary, real keys (yaks-4f0b).
//!
//! The headless frames cannot show this: what goes wrong happens between the terminal and the
//! program (the startup queries, who reads the keys), so it needs a tty. Unix only.
#![cfg(unix)]

mod common;
use common::Repo;
use std::io::{Read, Write};
use std::os::fd::{FromRawFd, RawFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// A pseudo-terminal pair: the master side is "the terminal", the slave is what the program gets.
fn open_pty() -> (std::fs::File, std::fs::File) {
    // SAFETY: the libc calls below are checked; the fds are wrapped in `File`s that close them.
    unsafe {
        let master: RawFd = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(master >= 0, "posix_openpt");
        assert_eq!(libc::grantpt(master), 0);
        assert_eq!(libc::unlockpt(master), 0);
        let name = libc::ptsname(master);
        assert!(!name.is_null());
        let slave: RawFd = libc::open(name, libc::O_RDWR | libc::O_NOCTTY);
        assert!(slave >= 0, "open slave");
        let size = libc::winsize {
            ws_row: 28,
            ws_col: 62,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        libc::ioctl(slave, libc::TIOCSWINSZ as _, &size);
        (
            std::fs::File::from_raw_fd(master),
            std::fs::File::from_raw_fd(slave),
        )
    }
}

/// `yaks tui --open <id>` on a pty. The terminal answers the status report (`CSI 5 n`) when
/// `answers` is set, and nothing else: no colours, no graphics, as with a plain terminal.
struct Session {
    child: Child,
    master: std::fs::File,
    out: Vec<u8>,
    answers: bool,
}

impl Session {
    fn start(r: &Repo, id: &str, answers: bool) -> Session {
        let (master, slave) = open_pty();
        // `YAKS_TTY_BIN=<path>` runs another build, to see a test fail against the old one.
        let bin = std::env::var("YAKS_TTY_BIN")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| assert_cmd::cargo::cargo_bin("yaks"));
        let mut cmd = Command::new(bin);
        cmd.args(["tui", "--open", id])
            .current_dir(&r.dir)
            .env("XDG_DATA_HOME", common::data_home(&r.dir))
            .env("XDG_CACHE_HOME", common::cache_home(&r.dir))
            .env("YAKS_SKILLS_AUTOSYNC", "0")
            .env("YAKS_ACTOR", "tester")
            .env("TERM", "xterm-256color")
            .env_remove("TMUX")
            .stdin(Stdio::from(slave.try_clone().unwrap()))
            .stdout(Stdio::from(slave.try_clone().unwrap()))
            .stderr(Stdio::from(slave));
        // SAFETY: only async-signal-safe calls between fork and exec.
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY as _, 0);
                Ok(())
            });
        }
        let child = cmd.spawn().expect("spawn yaks tui");
        // The master is read without blocking: the loop below polls it.
        // SAFETY: a plain fcntl on an fd we own.
        unsafe {
            use std::os::fd::AsRawFd;
            let fd = master.as_raw_fd();
            let fl = libc::fcntl(fd, libc::F_GETFL);
            libc::fcntl(fd, libc::F_SETFL, fl | libc::O_NONBLOCK);
        }
        Session {
            child,
            master,
            out: Vec::new(),
            answers,
        }
    }

    /// Read what the program wrote, answering the status report if this terminal does.
    fn pump(&mut self) {
        let mut buf = [0u8; 8192];
        loop {
            match self.master.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    self.out.extend_from_slice(&buf[..n]);
                    if self.answers {
                        let asks = buf[..n].windows(4).filter(|w| *w == b"\x1b[5n").count();
                        for _ in 0..asks {
                            let _ = self.master.write_all(b"\x1b[0n");
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
    }

    /// Pump until `text` has been drawn, or `limit` passes.
    fn wait_for(&mut self, text: &str, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        while Instant::now() < end {
            self.pump();
            if String::from_utf8_lossy(&self.out).contains(text) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        false
    }

    /// Whether the program has exited within `limit` (pumping, so it never blocks on a full pty).
    fn exits_within(&mut self, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        while Instant::now() < end {
            self.pump();
            if let Ok(Some(_)) = self.child.try_wait() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        false
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn farm(tag: &str) -> (Repo, String) {
    let r = Repo::new(tag);
    let id = r.create("A yak to look at", "task", None);
    (r, id)
}

/// The first key after startup is the program's: a terminal that does not answer the startup
/// queries used to leave a reader on stdin that took it (the first `q` did nothing, the second
/// quit). Needs the terminal to be silent, so it takes as long as startup does (about 6 s).
#[test]
fn the_first_key_after_startup_is_not_lost_on_a_silent_terminal() {
    let (r, id) = farm("tty-silent");
    let mut s = Session::start(&r, &id, false);
    assert!(
        s.wait_for("Esc:quit", Duration::from_secs(20)),
        "no first frame:\n{}",
        String::from_utf8_lossy(&s.out)
    );
    // Well after the frame: not a key that raced the startup.
    std::thread::sleep(Duration::from_millis(1500));
    s.master.write_all(b"q").unwrap();
    assert!(
        s.exits_within(Duration::from_secs(3)),
        "one `q` after the first frame did not quit"
    );
}

/// A terminal that answers the status report gets the image query, which finishes (its answer
/// ends the library's thread), and the key is not lost.
#[test]
fn a_terminal_that_answers_gets_the_query_and_the_first_key() {
    let (r, id) = farm("tty-answers");
    let mut s = Session::start(&r, &id, true);
    assert!(s.wait_for("Esc:quit", Duration::from_secs(20)));
    std::thread::sleep(Duration::from_millis(1000));
    s.master.write_all(b"q").unwrap();
    assert!(
        s.exits_within(Duration::from_secs(3)),
        "one `q` did not quit"
    );
}
