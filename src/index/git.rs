//! What the index asks git: the farm's `HEAD`, the commit history as a map of
//! path to modified time, which files are dirty.
//!
//! Every path is relative to the farm root (`git --relative` from the farm
//! directory, so a farm that sits below the repository top, or is a branch
//! worktree, reads the same). Read-only: never takes a lock (`--no-optional-locks`).
//!
//! A commit with a `Mechanical:` trailer (migrations, rewrites, bulk renames)
//! is not a modification: it is skipped, so the time of a file is the last
//! commit that changed it on purpose.

use anyhow::{Result, bail};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The trailer that marks a commit as mechanical (any value).
pub const MECHANICAL_TRAILER: &str = "Mechanical";

/// What one pass of the log found, newest commit first.
#[derive(Default)]
pub struct Times {
    /// Path to the time of the last commit that changed it and is not
    /// mechanical: the file's modified time.
    pub edited: HashMap<String, i64>,
    /// Path to the time of the last mechanical commit that touched it: the
    /// time of a file nothing but migrations ever changed.
    pub mechanical: HashMap<String, i64>,
}

pub struct Git {
    root: PathBuf,
    /// The farm's path below the repository top (`""`, or `sub/dir/`).
    prefix: String,
    /// The full `HEAD` commit.
    pub head: String,
}

fn run(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(root)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(out.stdout)
}

impl Git {
    /// The git facts of the farm at `root`; `None` when it is not in a
    /// repository or the repository has no commit yet (the index then falls
    /// back to file times).
    pub fn open(root: &Path) -> Option<Git> {
        let out = run(root, &["rev-parse", "--show-prefix", "HEAD"]).ok()?;
        let text = String::from_utf8_lossy(&out);
        let mut lines = text.lines();
        let prefix = lines.next()?.to_string();
        let head = lines.next()?.trim().to_string();
        (!head.is_empty()).then_some(Git {
            root: root.to_path_buf(),
            prefix,
            head,
        })
    }

    /// Whether `sha` is an ancestor of `HEAD` (or is it).
    pub fn is_ancestor(&self, sha: &str) -> bool {
        run(&self.root, &["merge-base", "--is-ancestor", sha, "HEAD"]).is_ok()
    }

    /// The time of every path the history touched: one pass of `git log
    /// --name-only`, over `since..HEAD` when `since` is given (an incremental
    /// refresh reads only the commits it has not seen), else over all of
    /// history. Paths of deleted files are in it too; the caller looks up the
    /// files it has.
    pub fn log(&self, since: Option<&str>) -> Result<Times> {
        let format = format!(
            "--format=%x01%ct%x02%(trailers:key={MECHANICAL_TRAILER},valueonly,separator=%x2c)"
        );
        let range = since.map(|s| format!("{s}..{}", self.head));
        let mut args = vec![
            "log",
            "--no-renames",
            "--name-only",
            "-z",
            "--relative",
            &format,
        ];
        if let Some(r) = &range {
            args.push(r);
        }
        let out = run(&self.root, &args)?;
        let mut times = Times::default();
        for rec in parse_log(&out) {
            let map = if rec.mechanical {
                &mut times.mechanical
            } else {
                &mut times.edited
            };
            for p in rec.paths {
                map.entry(p).or_insert(rec.time);
            }
        }
        Ok(times)
    }

    /// The modified time of one path from its own history (`git log -- path`):
    /// the last non-mechanical commit touching it. For the few files whose
    /// time the incremental pass cannot know (they were dirty at the last
    /// refresh and are committed now).
    pub fn last_modified(&self, path: &str) -> Option<i64> {
        let format = format!(
            "--format=%x01%ct%x02%(trailers:key={MECHANICAL_TRAILER},valueonly,separator=%x2c)"
        );
        let out = run(
            &self.root,
            &["log", "--no-renames", "-z", &format, "--", path],
        )
        .ok()?;
        parse_log(&out)
            .into_iter()
            .find(|r| !r.mechanical)
            .map(|r| r.time)
    }

    /// Which of `paths` differ from `HEAD` (modified, staged or untracked):
    /// their time is the file's own. A few paths are asked about by name
    /// (`diff-index` and `ls-files`, about 30 ms: `git status` scans the whole
    /// tree for untracked files and costs 200 ms on a farm this size); many
    /// are one `status`.
    pub fn dirty_among(&self, paths: &HashSet<String>) -> Result<HashSet<String>> {
        if paths.is_empty() {
            return Ok(HashSet::new());
        }
        if paths.len() > NAMED_LIMIT {
            let all = self.dirty()?;
            return Ok(paths.iter().filter(|p| all.contains(*p)).cloned().collect());
        }
        let names: Vec<&str> = paths.iter().map(String::as_str).collect();
        let named = |cmd: &[&str]| -> Result<Vec<String>> {
            let mut args = vec!["--literal-pathspecs"];
            args.extend_from_slice(cmd);
            args.push("--");
            args.extend(&names);
            let out = run(&self.root, &args)?;
            Ok(out
                .split(|b| *b == 0)
                .filter(|e| !e.is_empty())
                .map(|e| String::from_utf8_lossy(e).into_owned())
                .collect())
        };
        let mut dirty: HashSet<String> =
            named(&["diff-index", "--name-only", "--relative", "-z", "HEAD"])?
                .into_iter()
                .collect();
        // Not tracked at all: new, so not in the commit either.
        let tracked: HashSet<String> = named(&["ls-files", "-z", "--cached"])?
            .into_iter()
            .collect();
        dirty.extend(paths.iter().filter(|p| !tracked.contains(*p)).cloned());
        Ok(dirty)
    }

    /// Every file that differs from `HEAD`, by one `git status`.
    fn dirty(&self) -> Result<HashSet<String>> {
        let out = run(
            &self.root,
            &[
                "status",
                "--porcelain=v1",
                "-z",
                "--untracked-files=all",
                "--no-renames",
                "--",
                ".",
            ],
        )?;
        let mut set = HashSet::new();
        for entry in out.split(|b| *b == 0).filter(|e| e.len() > 3) {
            let path = String::from_utf8_lossy(&entry[3..]).into_owned();
            if let Some(rel) = path.strip_prefix(self.prefix.as_str()) {
                set.insert(rel.to_string());
            }
        }
        Ok(set)
    }
}

/// More paths than this are asked about with one `git status`.
const NAMED_LIMIT: usize = 100;

struct Record {
    time: i64,
    mechanical: bool,
    paths: Vec<String>,
}

/// Records of `%x01<time>%x02<trailers>` then, `-z`, `\0`-separated names
/// (the first one preceded by a newline).
fn parse_log(out: &[u8]) -> Vec<Record> {
    let text = String::from_utf8_lossy(out);
    text.split('\u{1}')
        .filter(|r| !r.is_empty())
        .filter_map(|rec| {
            let (time, rest) = rec.split_once('\u{2}')?;
            let mut parts = rest.split('\0');
            let trailer = parts.next().unwrap_or("");
            let paths = parts
                .map(|p| p.trim_start_matches('\n'))
                .filter(|p| !p.is_empty())
                .map(String::from)
                .collect();
            Some(Record {
                time: time.trim().parse().ok()?,
                mechanical: !trailer.trim().is_empty(),
                paths,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_names_trailers_and_empty_commits() {
        let raw = "\u{1}300\u{2}Mechanical: yes\n\0\nsub/b.md\0\u{1}200\u{2}\0\na.md\0b.md\0\u{1}100\u{2}\0";
        let recs = parse_log(raw.as_bytes());
        assert_eq!(recs.len(), 3);
        assert!(recs[0].mechanical);
        assert_eq!(recs[0].paths, ["sub/b.md"]);
        assert!(!recs[1].mechanical);
        assert_eq!(
            (recs[1].time, &recs[1].paths[..]),
            (200, &["a.md".to_string(), "b.md".to_string()][..])
        );
        assert!(recs[2].paths.is_empty());
    }
}
