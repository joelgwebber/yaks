//! The farms on this machine, and the farms of directories you name
//! (yaks-9cbd): a building block for anything that works across farms (a
//! "which project" picker, the TUI following a link into another repository,
//! `yaks farms`).
//!
//! Two sources, one listing ([`Farms`]):
//!
//! - **This machine's farms** ([`Farms::on_machine`]): every farm worktree under
//!   the farms base ([`discovery::farms_base`]), the directory every
//!   [`discovery::farm_home`] is in. That is every farm ever used here, dead
//!   ones included: a worktree whose repository has since been deleted (a
//!   throwaway repo, yaks-257f), or a directory that holds no farm, is skipped,
//!   never an error.
//! - **Directories you name** ([`Farms::of_dirs`]): each is resolved through
//!   normal discovery ([`discovery::discover_with`], what `yaks -C <dir> path`
//!   does, except that `$YAKS_DIR` does not apply: a directory names its own
//!   repository's farm). A directory that is in no repository, or whose
//!   repository has no farm, resolves to none. Many directories of one farm
//!   give it once.
//!
//! Either way a farm is one [`FarmInfo`]: where it is, the code checkout it
//! serves, its name, its `origin` URL and its herds. The listing is sorted by
//! name, then by path.
//!
//! **The lookups are an API** for the callers that need "which farm is this
//! repository's, or this herd's" (the TUI opening a link into a neighbour,
//! yaks-38ed, yaks-ad4c). [`Farms::by_repo_url`] and [`Farms::by_herd`] are
//! pure reads of a listing the caller holds: they touch no disk and no git, return
//! every farm that matches (a herd name, the default `yak` above all, is not
//! unique across farms, and a caller must say what it does with two), and
//! cache nothing. Building the listing is the cost: a few git calls per live
//! farm (run side by side) and none for a dead one, so a caller that follows many links keeps one
//! listing for its session and rebuilds it when the farms change. The inbox
//! counts are not part of it: [`FarmInfo::inbox`] loads that farm's yaks, so
//! only the caller that shows counts pays for them.
//!
//! Everything here is a read. It never creates a farm worktree and never takes
//! a farm lock.

use crate::discovery;
use crate::entries::{self, Container};
use crate::farm::{Farm, Issue, IssueKind, OpenError};
use crate::farmconfig::read_config;
use crate::filter::FilterSpec;
use crate::gitrepo;
use crate::hosting::normalize_remote_url;
use crate::locate::Space;
use crate::neighbors::{Foreign, Home};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// One farm: what `yaks farms` prints a row of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarmInfo {
    /// The farm root, what `yaks path` prints (the farm branch's worktree, or
    /// its `.yaks/` on the old layout), canonical.
    pub root: PathBuf,
    /// The code checkout the farm serves, for `yaks -C <checkout>`: the main
    /// worktree of the repository the farm worktree belongs to. `None` when the
    /// repository has no checkout here (Delta's managed bare repository, or a
    /// checkout deleted since).
    pub checkout: Option<PathBuf>,
    /// What a person calls the farm: the repository's name from its `origin`
    /// URL, else the checkout's directory name, else the farm directory's.
    pub name: String,
    /// `remote.origin.url` of the repository as configured, if it has one.
    pub origin: Option<String>,
    /// The herds the farm's `config.yaml` knows ([`Config::known_herds`]): the
    /// declared ones, sorted, else its one default herd.
    ///
    /// [`Config::known_herds`]: crate::farmconfig::Config::known_herds
    pub herds: Vec<String>,
}

/// The yaks of a farm that wait on someone, as `yaks inbox` counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inbox {
    /// Open questions (`needs: human`).
    pub human: usize,
    /// Answered or requested, not yet picked up (`needs: agent`).
    pub agent: usize,
}

impl FarmInfo {
    /// The farm at `root` (a farm root, [`discovery::farm_root_in`]), or `None`
    /// when git no longer finds the repository it belongs to: a dead worktree.
    fn read(root: &Path) -> Option<FarmInfo> {
        let root = gitrepo::canonical(root);
        let host = gitrepo::host(&root)?;
        let checkout = gitrepo::host_checkout(&host);
        let origin = gitrepo::repo_config(&root, "remote.origin.url");
        let name = origin
            .as_deref()
            .and_then(normalize_remote_url)
            .and_then(|id| discovery::identity_name(&id).map(str::to_string))
            .or_else(|| dir_name(checkout.as_deref()?))
            .or_else(|| {
                // The worktree's name, whether the farm is its root or its `.yaks/`.
                let top = if root.file_name().is_some_and(|n| n == ".yaks") {
                    root.parent()?
                } else {
                    &root
                };
                dir_name(top)
            })
            .unwrap_or_else(|| "farm".to_string());
        let herds = read_config(&root).known_herds();
        Some(FarmInfo {
            root,
            checkout,
            name,
            origin,
            herds,
        })
    }

    /// This farm opened for reading. `Err` says why it cannot be (a schema
    /// newer than this yaks, or one that needs `yaks migrate`); the farm is
    /// still listed.
    pub fn open(&self) -> Result<Farm, String> {
        Farm::at(&self.root).map_err(|e| match e {
            OpenError::NoFarm(m) | OpenError::OldLayout(m) | OpenError::NeedsMigration(m) => m,
            OpenError::SchemaTooNew { found, supported } => {
                format!("schema v{found} is newer than this yaks supports (v{supported})")
            }
        })
    }

    /// The inbox counts of this farm: loads its yaks, so it costs what
    /// `yaks inbox` does. `Err` is [`FarmInfo::open`]'s, or why its yaks could
    /// not be loaded.
    pub fn inbox(&self) -> Result<Inbox, String> {
        let rows = self
            .open()?
            .inbox(FilterSpec::default())
            .map_err(|e| format!("{e:#}"))?;
        Ok(Inbox {
            human: rows.iter().filter(|t| t.awaiting_human()).count(),
            agent: rows.iter().filter(|t| t.awaiting_agent()).count(),
        })
    }

    /// This farm's repository as the key [`Farms::by_repo_url`] compares:
    /// `origin` without scheme, user, port or `.git`.
    fn repo_key(&self) -> Option<String> {
        self.origin.as_deref().and_then(normalize_remote_url)
    }
}

fn dir_name(p: &Path) -> Option<String> {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
}

/// A set of farms, sorted by name then path, each farm once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Farms(Vec<FarmInfo>);

impl Farms {
    /// Every live farm under the farms base of this machine
    /// ([`discovery::farms_base`]).
    pub fn on_machine() -> Farms {
        Farms::under(&discovery::farms_base())
    }

    /// Every live farm checked out directly under `base`. A missing or
    /// unreadable `base` holds none.
    pub fn under(base: &Path) -> Farms {
        let roots = entries::list(&Container::Dir(base.to_path_buf()), "")
            .into_iter()
            .filter(|e| e.is_dir && !e.archive)
            .map(|e| base.join(e.name))
            // The dead are told apart without starting git: most of a
            // long-lived machine's farm directories are (yaks-257f).
            .filter(|d| crate::git::git_dir_exists(d))
            .filter_map(|d| discovery::farm_root_in(&d));
        Farms::of_roots(roots)
    }

    /// The farm each of `dirs` belongs to, through normal discovery, each
    /// farm once. A directory with no farm adds none.
    pub fn of_dirs(dirs: &[PathBuf]) -> Farms {
        Farms::resolve(dirs).0
    }

    /// [`Farms::of_dirs`], and the directories that resolved to no farm (not a
    /// directory, in no repository, or a repository without a farm), for a
    /// caller that says so.
    pub fn resolve(dirs: &[PathBuf]) -> (Farms, Vec<&Path>) {
        let mut roots = Vec::new();
        let mut missed = Vec::new();
        for d in dirs {
            match discovery::discover_with(d, None) {
                Ok(f) => roots.push(f.root),
                Err(_) => missed.push(d.as_path()),
            }
        }
        (Farms::of_roots(roots.into_iter()), missed)
    }

    fn of_roots(roots: impl Iterator<Item = PathBuf>) -> Farms {
        let mut once: Vec<PathBuf> = Vec::new();
        for root in roots {
            let canonical = gitrepo::canonical(&root);
            if !once.contains(&canonical) {
                once.push(canonical);
            }
        }
        // Each farm costs a few git calls and they are independent: read them
        // side by side (a thread per farm; a machine has tens, not thousands,
        // of live ones, the dead having been dropped before this).
        let mut farms: Vec<FarmInfo> = std::thread::scope(|s| {
            once.iter()
                .map(|r| s.spawn(|| FarmInfo::read(r)))
                .collect::<Vec<_>>()
                .into_iter()
                .filter_map(|h| h.join().ok().flatten())
                .collect()
        });
        farms.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.root.cmp(&b.root)));
        Farms(farms)
    }

    /// A listing of `infos`, as a test makes one without git.
    #[cfg(test)]
    pub(crate) fn from_infos(infos: Vec<FarmInfo>) -> Farms {
        Farms(infos)
    }

    pub fn iter(&self) -> std::slice::Iter<'_, FarmInfo> {
        self.0.iter()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The farms of the repository at `url`, spelled any way: `https://github.com/o/r`,
    /// `https://github.com/o/r.git` and `git@github.com:o/r.git` find the same
    /// farms, by the rule that names a farm home (`normalize_remote_url`:
    /// scheme, user, port, a trailing `/` or `.git` do not matter, the host's case
    /// does not, the path's does). It is the repository's URL, not a page
    /// of it. A farm without an `origin` is found by no URL. A pure read.
    pub fn by_repo_url(&self, url: &str) -> Vec<&FarmInfo> {
        let Some(want) = normalize_remote_url(url) else {
            return Vec::new();
        };
        self.0
            .iter()
            .filter(|f| f.repo_key().as_deref() == Some(want.as_str()))
            .collect()
    }

    /// Where the repository a link into another farm names is on this machine
    /// (yaks-38ed): its farm worktree and, for a link that reads code, its
    /// checkout. `Err` is the reason it cannot be read here, a few words for a
    /// status line: no farm of that repository, or no checkout of it.
    ///
    /// A repository can have more than one farm here (two worktrees of its
    /// branch): a yak's own herd picks the one that knows it, and then the
    /// first by name and path, the order of this listing. A pure read.
    pub fn home_of(&self, f: &Foreign) -> Result<Home, String> {
        let url = format!("https://{}/{}", f.repo.host, f.repo.path);
        let found = self.by_repo_url(&url);
        let herd = match f.local_link() {
            crate::links::Link::Yak { id, .. } => Some(crate::layout::herd_of(&id).to_string()),
            _ => None,
        };
        let farm = found
            .iter()
            .find(|i| herd.as_ref().is_some_and(|h| i.herds.contains(h)))
            .or_else(|| found.first())
            .ok_or_else(|| format!("{} is not checked out here", f.repo.path))?;
        let code =
            if f.needs_code() {
                Some(farm.checkout.clone().ok_or_else(|| {
                    format!("{} has a farm here but no code checkout", f.repo.path)
                })?)
            } else {
                farm.checkout.clone()
            };
        Ok(Home {
            farm: farm.root.clone(),
            code,
        })
    }

    /// The farms that know `herd` (an id prefix, `yaks` for `yaks-9cbd`). More
    /// than one farm may; the caller decides. A pure read.
    pub fn by_herd(&self, herd: &str) -> Vec<&FarmInfo> {
        self.0
            .iter()
            .filter(|f| f.herds.iter().any(|h| h == herd))
            .collect()
    }
}

impl<'a> IntoIterator for &'a Farms {
    type Item = &'a FarmInfo;
    type IntoIter = std::slice::Iter<'a, FarmInfo>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// `doctor`'s check of the links into a neighbour whose repository is on this
/// machine (yaks-38ed): a `broken-link` for each that names a file or yak the
/// local copy lacks. A neighbour that is not checked out here is not checked,
/// and neither is a commit (a checkout may simply not have fetched it): never a
/// finding. The machine's farms are listed only when a document has such a
/// link, and once.
pub fn neighbor_link_issues(farm: &Farm, cwd: &Path) -> Vec<Issue> {
    let space = Space::new(farm.root(), crate::links::code_base(farm.root(), Some(cwd)));
    let Ok(edges) = crate::links::edges(farm.root()) else {
        return Vec::new();
    };
    let mut listing: Option<Farms> = None;
    let mut out = Vec::new();
    for e in edges {
        let crate::links::Link::Url(_) = &e.link else {
            continue;
        };
        let crate::links::Link::Foreign(f) = space.read_url(e.link.clone()) else {
            continue;
        };
        let farms = listing.get_or_insert_with(Farms::on_machine);
        let Ok(home) = farms.home_of(&f) else {
            continue;
        };
        if home.has(&f) == Some(false) {
            out.push(Issue {
                kind: IssueKind::BrokenLink,
                message: format!(
                    "{}:L{}: ({}) not in the copy of {} on this machine",
                    e.from, e.line, e.dest, f.repo.path
                ),
                ids: vec![e.from],
            });
        }
    }
    out
}

/// One row of `yaks farms`: a farm and its inbox counts.
pub struct Row<'a> {
    pub farm: &'a FarmInfo,
    pub inbox: Result<Inbox, String>,
}

/// The rows of `farms`, reading each farm's inbox.
pub fn rows(farms: &Farms) -> Vec<Row<'_>> {
    farms
        .iter()
        .map(|farm| Row {
            farm,
            inbox: farm.inbox(),
        })
        .collect()
}

/// The text of `yaks farms`: one line per farm, columns aligned: name, herds,
/// inbox, the code checkout (`-` for none), the farm path.
pub fn render(rows: &[Row<'_>]) -> String {
    let cells: Vec<[String; 5]> = rows
        .iter()
        .map(|r| {
            let inbox = match &r.inbox {
                Ok(i) => format!("{} human, {} agent", i.human, i.agent),
                Err(_) => "inbox unreadable".to_string(),
            };
            [
                r.farm.name.clone(),
                r.farm.herds.join(","),
                inbox,
                r.farm
                    .checkout
                    .as_deref()
                    .map_or("-".to_string(), |c| c.display().to_string()),
                r.farm.root.display().to_string(),
            ]
        })
        .collect();
    let width = |col: usize| {
        cells
            .iter()
            .map(|c| c[col].chars().count())
            .max()
            .unwrap_or(0)
    };
    let widths = [width(0), width(1), width(2), width(3)];
    let mut out = String::new();
    for c in &cells {
        for (i, w) in widths.iter().enumerate() {
            out.push_str(&format!("{:w$}  ", c[i]));
        }
        out.push_str(&c[4]);
        out.push('\n');
    }
    out
}

/// The `--json` of `yaks farms`: an array, one object per farm, every key
/// always present (`null` for none): `name`, `farm` (the farm root),
/// `checkout`, `origin`, `herds`, `inbox` (`{awaiting_human, awaiting_agent}`,
/// or `null` when the farm cannot be read) and `error` (why, or `null`).
pub fn to_json(rows: &[Row<'_>]) -> Value {
    Value::Array(
        rows.iter()
            .map(|r| {
                let (inbox, error) = match &r.inbox {
                    Ok(i) => (
                        json!({"awaiting_human": i.human, "awaiting_agent": i.agent}),
                        Value::Null,
                    ),
                    Err(e) => (Value::Null, json!(e)),
                };
                json!({
                    "name": r.farm.name,
                    "farm_path": r.farm.root,
                    "checkout": r.farm.checkout,
                    "origin": r.farm.origin,
                    "herds": r.farm.herds,
                    "inbox": inbox,
                    "error": error,
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Status, Task};
    use crate::store;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    /// A fresh scratch dir under the system temp dir (outside any repository).
    fn scratch() -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "yaks-farms-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        gitrepo::canonical(&p)
    }

    fn git(dir: &Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    /// A code repo `<base>/<name>` (with `origin` when given) and its farm
    /// branch checked out at `<base>/farms/<name>-0001`, the herd `herd`:
    /// `(code, farm worktree)`.
    fn repo_with_farm(
        base: &Path,
        name: &str,
        origin: Option<&str>,
        herd: &str,
    ) -> (PathBuf, PathBuf) {
        let code = base.join(name);
        fs::create_dir_all(&code).unwrap();
        git(&code, &["init", "-q", "-b", "main"]);
        fs::write(code.join("a.txt"), "x\n").unwrap();
        git(&code, &["add", "."]);
        git(&code, &["commit", "-q", "-m", "code"]);
        if let Some(url) = origin {
            git(&code, &["remote", "add", "origin", url]);
        }
        let wt = base.join("farms").join(format!("{name}-0001"));
        fs::create_dir_all(wt.parent().unwrap()).unwrap();
        git(
            &code,
            &[
                "worktree",
                "add",
                "-q",
                "--orphan",
                "-b",
                "yaks",
                &wt.display().to_string(),
            ],
        );
        fs::write(wt.join("config.yaml"), format!("herd: {herd}\n")).unwrap();
        fs::write(wt.join("schema"), format!("{}\n", store::SCHEMA)).unwrap();
        git(&wt, &["add", "."]);
        git(&wt, &["commit", "-q", "-m", "seed"]);
        (code, wt)
    }

    fn yak(id: &str, needs: Option<&str>, status: Status) -> Task {
        Task {
            id: id.into(),
            title: format!("title {id}"),
            kind: "task".into(),
            priority: 3,
            status,
            created: Some("2026-01-01T00:00:00Z".into()),
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: needs.map(str::to_string),
            verify: None,
            doc: Default::default(),
        }
    }

    /// Every path below `dir` (but git's own), for "it wrote nothing".
    fn tree(dir: &Path) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in fs::read_dir(&d).unwrap().flatten() {
                if e.file_name() == ".git" {
                    continue;
                }
                out.push(e.path().display().to_string());
                if e.path().is_dir() {
                    stack.push(e.path());
                }
            }
        }
        out.sort();
        out
    }

    #[test]
    fn lists_live_farms_and_skips_dead_ones_and_other_directories() {
        let base = scratch();
        let (code, wt) =
            repo_with_farm(&base, "alpha", Some("https://github.com/o/alpha.git"), "al");
        // Dead: the repository the worktree belongs to is gone.
        let (gone, _) = repo_with_farm(&base, "gone", None, "go");
        fs::remove_dir_all(&gone).unwrap();
        // Not farms: an empty directory, a plain file, a directory with a
        // checkout of no farm.
        fs::create_dir_all(base.join("farms/empty")).unwrap();
        fs::write(base.join("farms/file.txt"), "x").unwrap();
        let (_, plain) = repo_with_farm(&base, "plain", None, "pl");
        fs::remove_file(plain.join("config.yaml")).unwrap();
        fs::remove_file(plain.join("schema")).unwrap();

        let farms = Farms::under(&base.join("farms"));
        let got: Vec<_> = farms.iter().collect();
        assert_eq!(got.len(), 1, "{got:#?}");
        let f = got[0];
        assert_eq!(f.name, "alpha");
        assert_eq!(f.root, gitrepo::canonical(&wt));
        assert_eq!(
            f.checkout.as_deref(),
            Some(gitrepo::canonical(&code).as_path())
        );
        assert_eq!(f.origin.as_deref(), Some("https://github.com/o/alpha.git"));
        assert_eq!(f.herds, vec!["al".to_string()]);
        // A base that does not exist holds nothing.
        assert!(Farms::under(&base.join("nope")).is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_farm_without_origin_is_named_by_its_checkout() {
        let base = scratch();
        repo_with_farm(&base, "solo", None, "s");
        let farms = Farms::under(&base.join("farms"));
        assert_eq!(farms.iter().next().unwrap().name, "solo");
        assert!(farms.by_repo_url("https://github.com/o/solo").is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn one_repository_is_found_by_any_spelling_of_its_url() {
        let base = scratch();
        repo_with_farm(&base, "alpha", Some("https://github.com/o/alpha.git"), "al");
        repo_with_farm(&base, "beta", Some("git@github.com:o/beta.git"), "be");
        let farms = Farms::under(&base.join("farms"));
        for url in [
            "https://github.com/o/alpha",
            "https://github.com/o/alpha.git",
            "git@github.com:o/alpha.git",
            "ssh://git@GitHub.com/o/alpha/",
        ] {
            let hit = farms.by_repo_url(url);
            assert_eq!(hit.len(), 1, "{url}");
            assert_eq!(hit[0].name, "alpha", "{url}");
        }
        assert_eq!(
            farms.by_repo_url("https://github.com/o/beta")[0].name,
            "beta"
        );
        for url in [
            "https://github.com/o/alph",
            "https://github.com/p/alpha",
            "",
            "  ",
        ] {
            assert!(farms.by_repo_url(url).is_empty(), "{url:?}");
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_herd_is_found_in_every_farm_that_knows_it() {
        let base = scratch();
        repo_with_farm(&base, "alpha", None, "shared");
        let (_, wt) = repo_with_farm(&base, "beta", None, "shared");
        fs::write(
            wt.join("config.yaml"),
            "herd: shared\nherds:\n  shared: {}\n  extra: {}\n",
        )
        .unwrap();
        repo_with_farm(&base, "gamma", None, "other");
        let farms = Farms::under(&base.join("farms"));
        let names = |herd: &str| -> Vec<String> {
            farms.by_herd(herd).iter().map(|f| f.name.clone()).collect()
        };
        assert_eq!(names("shared"), ["alpha", "beta"]);
        assert_eq!(names("extra"), ["beta"]);
        assert_eq!(names("other"), ["gamma"]);
        assert!(names("nobody").is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn the_inbox_counts_both_sides_whatever_the_status_and_a_farm_that_cannot_be_read_keeps_its_row()
     {
        let base = scratch();
        let (_, wt) = repo_with_farm(&base, "alpha", None, "al");
        store::write::save(&wt, &yak("al-0001", Some("human"), Status::Hairy)).unwrap();
        store::write::save(&wt, &yak("al-0002", Some("human"), Status::Shorn)).unwrap();
        store::write::save(&wt, &yak("al-0003", Some("agent"), Status::Shaving)).unwrap();
        store::write::save(&wt, &yak("al-0004", None, Status::Hairy)).unwrap();
        let (_, newer) = repo_with_farm(&base, "newer", None, "ne");
        fs::write(newer.join("schema"), "999\n").unwrap();
        let farms = Farms::under(&base.join("farms"));
        let r = rows(&farms);
        let by = |n: &str| r.iter().find(|r| r.farm.name == n).unwrap();
        assert_eq!(by("alpha").inbox, Ok(Inbox { human: 2, agent: 1 }));
        let err = by("newer").inbox.clone().unwrap_err();
        assert!(err.contains("999"), "{err}");
        let v = to_json(&r);
        let alpha = &v[0];
        assert_eq!(
            alpha["inbox"],
            json!({"awaiting_human": 2, "awaiting_agent": 1})
        );
        assert!(alpha["error"].is_null() && alpha["origin"].is_null());
        assert!(v[1]["inbox"].is_null() && v[1]["error"].is_string());
        let text = render(&r);
        assert!(
            text.contains("2 human, 1 agent") && text.contains("inbox unreadable"),
            "{text}"
        );
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn named_directories_resolve_through_discovery_once_each() {
        let base = scratch();
        let (code, wt) = repo_with_farm(&base, "alpha", None, "al");
        // The code repo finds its farm branch's worktree wherever it is: it
        // need not be under the farms base.
        fs::create_dir_all(code.join("src")).unwrap();
        let outside = base.join("not-a-repo");
        fs::create_dir_all(&outside).unwrap();
        let farms = Farms::of_dirs(&[
            code.clone(),
            code.join("src"),
            outside,
            base.join("missing"),
        ]);
        assert_eq!(farms.len(), 1, "{farms:#?}");
        assert_eq!(farms.iter().next().unwrap().root, gitrepo::canonical(&wt));
        assert!(Farms::of_dirs(&[]).is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn listing_and_lookups_write_nothing() {
        let base = scratch();
        let (code, _) = repo_with_farm(&base, "alpha", Some("https://github.com/o/alpha"), "al");
        let before = (tree(&base.join("farms")), tree(&code));
        let farms = Farms::under(&base.join("farms"));
        farms.by_repo_url("https://github.com/o/alpha");
        farms.by_herd("al");
        rows(&farms);
        Farms::of_dirs(&[code.clone()]);
        assert_eq!((tree(&base.join("farms")), tree(&code)), before);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_neighbours_home_is_its_farm_and_checkout_or_why_not() {
        let base = scratch();
        let (code, wt) = repo_with_farm(&base, "nb", Some("git@github.com:o/nb.git"), "nb");
        let farms = Farms::under(&base.join("farms"));
        let at = |url: &str| Foreign::from_url(url, &[]).unwrap();
        // A farm path needs the farm alone; a code path needs the checkout too.
        let yak = at("https://github.com/o/nb/blob/yaks/nb/yaks/00/nb-0007.md");
        let home = farms.home_of(&yak).unwrap();
        assert_eq!(home.farm, gitrepo::canonical(&wt));
        let code_link = at("https://github.com/o/nb/blob/HEAD/a.txt");
        let home = farms.home_of(&code_link).unwrap();
        assert_eq!(home.code, Some(gitrepo::canonical(&code)));
        // Another repository: not here, and the reason names it.
        let other = at("https://github.com/o/other/blob/HEAD/a.txt");
        assert_eq!(
            farms.home_of(&other),
            Err("o/other is not checked out here".to_string())
        );
        // A farm whose code checkout is gone still serves a yak, not code.
        let lone = Farms::from_infos(
            farms
                .iter()
                .cloned()
                .map(|mut i| {
                    i.checkout = None;
                    i
                })
                .collect(),
        );
        assert!(lone.home_of(&yak).is_ok());
        assert!(
            lone.home_of(&code_link)
                .unwrap_err()
                .contains("no code checkout")
        );
        let _ = fs::remove_dir_all(&base);
    }
}
