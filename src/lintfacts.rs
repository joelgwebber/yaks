//! The facts [`crate::markdown_lint`] confirms its findings by (yaks-87b1):
//! the yaks of one farm, the commits and tracked files of its code checkout,
//! and the documents on its disk.
//!
//! Each fact is asked once and remembered for the life of the value, so a
//! command that lints many texts (`list --lint`) reads the farm's ids and runs
//! `git ls-files` once. The commits of a text are asked in one
//! `git cat-file --batch-check`. Without a code checkout the commit and repo
//! path questions answer nothing: no finding rather than a guess.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Mutex, OnceLock};

use crate::entries::{self, Container, Node};
use crate::markdown_lint::{Facts, FarmHit, RepoPath};
use crate::{doks, git, links, store};

/// The tracked files of the code checkout, and every directory above them.
type Tracked = (HashSet<String>, HashSet<String>);

pub struct FarmFacts {
    root: PathBuf,
    /// The code checkout, found from the current directory on first use.
    code: OnceLock<Option<PathBuf>>,
    ids: OnceLock<HashSet<String>>,
    neighbors: OnceLock<crate::neighbors::Neighbors>,
    tracked: OnceLock<Option<Tracked>>,
    /// Hex words already asked about, and whether each is a commit.
    commits: Mutex<HashMap<String, bool>>,
}

impl FarmFacts {
    /// Facts of the farm at `root`, its code checkout found from the current
    /// directory ([`links::code_base`]).
    pub fn new(root: &Path) -> FarmFacts {
        FarmFacts::build(root, OnceLock::new())
    }

    /// Facts with `code` as the code checkout (`None`: there is none).
    pub fn with_code(root: &Path, code: Option<PathBuf>) -> FarmFacts {
        FarmFacts::build(root, OnceLock::from(code))
    }

    fn build(root: &Path, code: OnceLock<Option<PathBuf>>) -> FarmFacts {
        FarmFacts {
            root: root.to_path_buf(),
            code,
            ids: OnceLock::new(),
            neighbors: OnceLock::new(),
            tracked: OnceLock::new(),
            commits: Mutex::new(HashMap::new()),
        }
    }

    fn code(&self) -> Option<&Path> {
        self.code
            .get_or_init(|| {
                let cwd = std::env::current_dir().ok();
                // A `YAKS_DIR` farm outside a farm branch has its parent
                // directory for a code checkout ([`links::code_base`]), which
                // is no checkout when the farm sits in a scratch directory:
                // then the checkout is the working directory's, as for any
                // other farm.
                links::code_base(&self.root, cwd.as_deref())
                    .filter(|base| toplevel(base).is_some_and(|t| same_dir(&t, base)))
                    .or_else(|| {
                        let top = toplevel(cwd.as_deref()?)?;
                        (!same_dir(&top, &self.root)).then_some(top)
                    })
            })
            .as_deref()
    }

    fn tracked(&self) -> Option<&Tracked> {
        self.tracked
            .get_or_init(|| {
                let out = git::command(git::Env::NoRepo)
                    .arg("-C")
                    .arg(self.code()?)
                    .args(["ls-files", "-z"])
                    .output()
                    .ok()
                    .filter(|o| o.status.success())?;
                let mut files = HashSet::new();
                let mut dirs = HashSet::new();
                for f in String::from_utf8_lossy(&out.stdout).split('\0') {
                    if f.is_empty() {
                        continue;
                    }
                    let mut end = 0;
                    while let Some(i) = f[end..].find('/') {
                        end += i;
                        dirs.insert(f[..end].to_string());
                        end += 1;
                    }
                    files.insert(f.to_string());
                }
                Some((files, dirs))
            })
            .as_ref()
    }

    /// The hit for the existing farm path `rel` (a trailing `/`: a directory).
    fn hit(&self, rel: &str) -> FarmHit {
        let bare = rel.trim_end_matches('/');
        if let Some((id, None)) = links::yak_file_parts(bare) {
            return FarmHit {
                path: rel.to_string(),
                label: id.to_string(),
                dest: id.to_string(),
            };
        }
        let title = (!rel.ends_with('/'))
            .then(|| doks::load(&self.root, rel).ok().flatten())
            .flatten()
            .map(|d| d.title())
            .filter(|t| !t.is_empty() && !t.contains(['[', ']', '\n']));
        FarmHit {
            path: rel.to_string(),
            label: title.unwrap_or_else(|| rel.to_string()),
            dest: format!("/{rel}"),
        }
    }
}

impl Facts for FarmFacts {
    fn yak_exists(&self, id: &str) -> bool {
        self.ids
            .get_or_init(|| store::all_ids(&self.root))
            .contains(id)
    }

    fn neighbor_yak(&self, id: &str) -> bool {
        self.neighbors
            .get_or_init(|| crate::neighbors::Neighbors::at(&self.root))
            .yak_id(id)
            .is_some()
    }

    fn commits(&self, words: &[String]) -> HashSet<String> {
        let Some(code) = self.code() else {
            return HashSet::new();
        };
        let mut known = self.commits.lock().unwrap_or_else(|e| e.into_inner());
        let ask: Vec<&String> = words.iter().filter(|w| !known.contains_key(*w)).collect();
        if !ask.is_empty() {
            let found = batch_check(code, &ask).unwrap_or_default();
            for (w, is) in ask.into_iter().zip(found) {
                known.insert(w.clone(), is);
            }
        }
        words
            .iter()
            .filter(|w| known.get(*w).copied().unwrap_or(false))
            .cloned()
            .collect()
    }

    fn repo_path(&self, path: &str) -> Option<RepoPath> {
        let (files, dirs) = self.tracked()?;
        if files.contains(path) {
            Some(RepoPath::File)
        } else if dirs.contains(path) {
            Some(RepoPath::Dir)
        } else {
            None
        }
    }

    fn farm_path(&self, path: &str, cut: bool) -> Option<FarmHit> {
        if !entries::safe_rel(path) {
            return None;
        }
        let c = Container::Dir(self.root.clone());
        if !cut {
            let rel = path.trim_end_matches('/');
            return match entries::stat(&c, rel)? {
                Node::File(_) if !path.ends_with('/') => Some(self.hit(rel)),
                // A single segment (`doks`) is a word, not a place.
                Node::Dir if rel.contains('/') => Some(self.hit(&format!("{rel}/"))),
                _ => None,
            };
        }
        let (dir, prefix) = path.rsplit_once('/')?;
        if prefix.is_empty() {
            return None;
        }
        let mut names = entries::list(&c, dir)
            .into_iter()
            .filter(|e| e.name.starts_with(prefix));
        let (first, second) = (names.next()?, names.next());
        if second.is_some() {
            return None;
        }
        let slash = if first.is_dir { "/" } else { "" };
        Some(self.hit(&format!("{dir}/{}{slash}", first.name)))
    }
}

/// The top-level directory of the git work tree holding `dir`.
fn toplevel(dir: &Path) -> Option<PathBuf> {
    let out = git::command(git::Env::NoRepo)
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--show-toplevel"])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
}

fn same_dir(a: &Path, b: &Path) -> bool {
    a.canonicalize()
        .ok()
        .is_some_and(|a| Some(a) == b.canonicalize().ok())
}

/// For each of `words` in order, whether it names a commit of the repository
/// at `code`: one `git cat-file --batch-check`, `<word>^{commit}` per line
/// (an ambiguous or non-commit word answers `missing` or `ambiguous`, never a
/// commit line).
fn batch_check(code: &Path, words: &[&String]) -> Option<Vec<bool>> {
    let mut child = git::command(git::Env::NoRepo)
        .arg("-C")
        .arg(code)
        .args(["cat-file", "--batch-check"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut input = String::new();
    for w in words {
        input.push_str(&format!("{w}^{{commit}}\n"));
    }
    child.stdin.take()?.write_all(input.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    (lines.len() == words.len()).then(|| {
        lines
            .iter()
            .map(|l| l.split(' ').nth(1) == Some("commit"))
            .collect()
    })
}
