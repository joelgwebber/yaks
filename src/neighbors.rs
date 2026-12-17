//! Links into other farms (yaks-1588, design `/doks/design/writing-links.md`
//! section 3).
//!
//! A farm lists its **neighbours** in `config.yaml` (`neighbors:`, read into
//! [`crate::farmconfig::Config::neighbors`]): a name, the neighbour's
//! repository URL, the herds it holds and its farm branch. Three things use
//! the setting, and one needs none:
//!
//! - **Writing.** A short form, `potemkin-30c8` (a yak of a neighbour's herd),
//!   `potemkin:/doks/x.md`, `potemkin:code:src/a.rs@3f2a9c1:12` or
//!   `potemkin:commit:5b68be59`, is stored as the neighbour's host URL with the
//!   link text unchanged ([`Neighbors::written`], [`Foreign::url`]), so a
//!   markdown host and the TUI both show the short form. The part after
//!   `potemkin:` is a link in the neighbour's own vocabulary, read by
//!   [`crate::links::parse`].
//! - **Linting and `doctor`**: a bare neighbour id is a finding, a malformed
//!   entry a warning ([`problems`]).
//! - **Reading needs no setting.** A host URL whose path has the farm layout
//!   (`<herd>/yaks/<s1>/<id>.md`, `doks/...` on the branch `yaks`) or that is a
//!   commit, file or directory page of any recognised host is read by its shape
//!   alone ([`Foreign::from_url`]) as a [`Foreign`]: [`Foreign::label`] is the
//!   short form a person reads. Following one locally is yaks-38ed.
//!
//! Relations (parent, dependencies) stay farm-local: nothing here touches them.

use crate::farmconfig::Config;
use crate::hosting::{At, Frag, Repo, Seen};
use crate::layout;
use crate::links::{self, Anchor, Link};

/// What a link into another repository names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    Commit(String),
    /// A file or directory (`dir`) at a branch or a commit.
    Path {
        at: At,
        path: String,
        dir: bool,
        anchor: Option<Anchor>,
    },
}

/// A link into another repository (a neighbour's farm or code), known by the
/// repository's host URL and what the URL names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreign {
    pub repo: Repo,
    pub what: What,
}

/// The branch an unpinned `code:` path of a neighbour is read at: the host
/// resolves `HEAD` to the repository's default branch, which a URL cannot name.
pub const CODE_REF: &str = "HEAD";

/// The top-level farm directories a repo-relative path can start with.
const FARM_DIRS: &[&str] = &["doks", "sources", "sessions"];

/// Whether a repo-relative path has the shape of a farm's: a yak's file or
/// attachment (`<herd>/yaks/<s1>/<id>.md`), or under a farm directory.
fn farm_shaped(path: &str) -> bool {
    layout::yak_path_parts(path).is_some()
        || path
            .split('/')
            .next()
            .is_some_and(|d| FARM_DIRS.contains(&d))
}

impl Foreign {
    /// What `url` names by its shape alone (no setting), or `None` for a URL
    /// that is not a commit, file or directory page of a recognised host.
    /// `known` are the repositories a farm declares, so that a custom domain
    /// they name is recognised ([`Repo::read_any`]).
    pub fn from_url(url: &str, known: &[Repo]) -> Option<Foreign> {
        let (repo, seen) = Repo::read_any(url, known, farm_shaped)?;
        let what = match seen {
            Seen::Commit(sha) => What::Commit(sha),
            Seen::Path {
                at,
                path,
                dir,
                lines,
                heading,
            } => What::Path {
                at,
                path,
                dir,
                anchor: match (lines, heading) {
                    (Some((a, b)), _) => Some(Anchor::Lines(a, b)),
                    (None, Some(h)) => links::parse_anchor(&h),
                    (None, None) => None,
                },
            },
        };
        Some(Foreign { repo, what })
    }

    /// The host URL: what is stored in a document. `image` asks for the URL
    /// that serves a file's bytes (what an `<img>` loads).
    pub fn url(&self, image: bool) -> String {
        match &self.what {
            What::Commit(sha) => self.repo.commit_url(sha),
            What::Path {
                at,
                path,
                dir: true,
                ..
            } => self.repo.tree_url(at.as_ref(), path),
            What::Path {
                at, path, anchor, ..
            } => {
                if image {
                    let name = match at {
                        At::Branch(s) | At::Commit(s) => s,
                    };
                    return self.repo.raw_url(name, path);
                }
                let frag = match anchor {
                    None => Frag::None,
                    Some(Anchor::Lines(a, b)) => Frag::Lines(*a, *b),
                    Some(Anchor::Heading(h)) => Frag::Heading(h.clone()),
                };
                self.repo.file_url(at.as_ref(), path, &frag)
            }
        }
    }

    /// The neighbour's name when it is the repository's last path segment
    /// (`potemkin` for `fullstorydev/potemkin`): what a label uses, since a
    /// URL alone does not say what a farm calls it.
    fn repo_name(&self) -> &str {
        self.repo.path.rsplit('/').next().unwrap_or(&self.repo.path)
    }

    /// Whether the path is the neighbour's farm (its branch `yaks`, or a path
    /// shaped like a farm's) rather than its code.
    fn is_farm(at: &At, path: &str) -> bool {
        farm_shaped(path)
            || matches!(at, At::Branch(b) if b == crate::farmconfig::DEFAULT_NEIGHBOR_BRANCH)
    }

    /// The short form a person reads, the one the written link had:
    /// `potemkin-30c8`, `potemkin:/doks/x.md#setup`, `potemkin:code:src/a.rs:L3@3f2a9c1`,
    /// `potemkin:commit:5b68be5`. Display only: [`Neighbors::written`] reads
    /// the written forms, and a label for a branch other than the neighbour's
    /// default says which (`@main`).
    pub fn label(&self) -> String {
        let name = self.repo_name();
        let (at, path, dir, anchor) = match &self.what {
            What::Commit(sha) => return format!("{name}:commit:{}", &sha[..sha.len().min(7)]),
            What::Path {
                at,
                path,
                dir,
                anchor,
            } => (at, path, *dir, anchor),
        };
        let pin = match at {
            At::Commit(c) => format!("@{}", &c[..c.len().min(7)]),
            At::Branch(b) if b == CODE_REF || (Self::is_farm(at, path) && b == "yaks") => {
                String::new()
            }
            At::Branch(b) => format!("@{b}"),
        };
        let slash = if dir && !path.ends_with('/') { "/" } else { "" };
        if let Some((id, tail)) = layout::yak_path_parts(path.trim_end_matches('/')) {
            let tail = tail
                .map(|t| format!("/{}", t.trim_end_matches('/')))
                .unwrap_or_default();
            let note = match anchor {
                Some(Anchor::Heading(h)) => format!("#{h}"),
                _ => String::new(),
            };
            return format!("{id}{tail}{slash}{note}{pin}");
        }
        let line = match anchor {
            Some(Anchor::Lines(a, b)) if a == b => format!(":L{a}"),
            Some(Anchor::Lines(a, b)) => format!(":L{a}-L{b}"),
            Some(Anchor::Heading(h)) => format!("#{h}"),
            None => String::new(),
        };
        if Self::is_farm(at, path) {
            format!("{name}:/{path}{slash}{line}{pin}")
        } else {
            format!("{name}:code:{path}{slash}{line}{pin}")
        }
    }
}

/// One neighbour, its `config.yaml` entry with the repository recognised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Neighbor {
    pub name: String,
    pub repo: Repo,
    pub herds: Vec<String>,
    pub branch: String,
}

/// A farm's neighbours, those of its entries that are well-formed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Neighbors(Vec<Neighbor>);

/// Names that would read as a link scheme or a prefix of the grammar.
const RESERVED_NAMES: &[&str] = &["code", "commit", "mailto", "http", "https", "file"];

/// Why `name` cannot name a neighbour, if it cannot.
fn bad_name(name: &str) -> Option<String> {
    let ok = !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'));
    if !ok {
        return Some(format!(
            "neighbors: {name:?} is not a name (letters, digits, `-`, `_`, `.`)"
        ));
    }
    RESERVED_NAMES.contains(&name).then(|| {
        format!("neighbors: {name} is a link scheme of yaks, so it cannot name a neighbour")
    })
}

/// The repository of one `neighbors:` entry, or why not.
fn repo_of(e: &crate::farmconfig::NeighborConfig) -> Result<Repo, String> {
    Repo::from_remote(&e.url, e.host.as_deref())
        .map_err(|why| format!("neighbors: {}: url: {why}", e.name))
}

impl Neighbors {
    /// The neighbours `cfg` declares. An entry with a bad name or an
    /// unrecognised URL is left out ([`problems`] says so), and a herd two
    /// entries claim belongs to the first.
    pub fn of(cfg: &Config) -> Neighbors {
        let mut out: Vec<Neighbor> = Vec::new();
        for e in &cfg.neighbors {
            if bad_name(&e.name).is_some() || out.iter().any(|n| n.name == e.name) {
                continue;
            }
            let Ok(repo) = repo_of(e) else { continue };
            let herds = e
                .herds
                .iter()
                .filter(|h| !out.iter().any(|n| n.herds.contains(h)))
                .cloned()
                .collect();
            out.push(Neighbor {
                name: e.name.clone(),
                repo,
                herds,
                branch: e.branch.clone(),
            });
        }
        Neighbors(out)
    }

    /// The neighbours of the farm at `root`.
    pub fn at(root: &std::path::Path) -> Neighbors {
        Neighbors::of(&crate::farmconfig::read_config(root))
    }

    pub fn by_name(&self, name: &str) -> Option<&Neighbor> {
        self.0.iter().find(|n| n.name == name)
    }

    pub fn by_herd(&self, herd: &str) -> Option<&Neighbor> {
        self.0.iter().find(|n| n.herds.iter().any(|h| h == herd))
    }

    /// The repositories, for [`Foreign::from_url`].
    pub fn repos(&self) -> Vec<Repo> {
        self.0.iter().map(|n| n.repo.clone()).collect()
    }

    /// Whether `word` is the id of a yak of a neighbour's herd: its herd is
    /// one a neighbour holds, and a tail of four or more hex digits (what
    /// yaks makes ids of) follows, so prose like `potemkin-farm` is not one. Says
    /// nothing of whether that yak exists (the neighbour's farm is not here).
    pub fn yak_id(&self, word: &str) -> Option<&Neighbor> {
        let (herd, tail) = word.split_once('-')?;
        let tail_ok = tail.len() >= 4 && tail.bytes().all(|b| b.is_ascii_hexdigit());
        let n = self.by_herd(herd).filter(|_| tail_ok)?;
        Some(n)
    }

    /// The link a written short form names, or `None` for any other
    /// destination (a URL, a local link, an unknown neighbour: left as
    /// written). `is_local` says whether a bare word is a yak of this farm,
    /// which a neighbour's herd never overrides.
    pub fn written(&self, dest: &str, is_local: impl Fn(&str) -> bool) -> Option<Foreign> {
        let dest = dest.trim();
        if self.0.is_empty() || dest.contains("://") {
            return None;
        }
        let (body, frag) = match dest.split_once('#') {
            Some((b, f)) => (b, Some(f)),
            None => (dest, None),
        };
        // A yak: `potemkin-30c8`, `potemkin-30c8#<note>`.
        if let Some(n) = self.yak_id(body).filter(|_| !is_local(body)) {
            let anchor = match frag {
                None => None,
                Some(f) => Some(Anchor::Heading(links::slug_note_anchor(f)?)),
            };
            return Some(Foreign {
                repo: n.repo.clone(),
                what: What::Path {
                    at: At::Branch(n.branch.clone()),
                    path: layout::yak_rel(body),
                    dir: false,
                    anchor,
                },
            });
        }
        // `<name>:` and then a link as that farm's own yaks would write it.
        let (name, rest) = body.split_once(':')?;
        let n = self.by_name(name)?;
        if !(rest.starts_with('/') || rest.starts_with("code:") || rest.starts_with("commit:")) {
            return None;
        }
        let inner = match frag {
            Some(f) => format!("{rest}#{f}"),
            None => rest.to_string(),
        };
        let at = |rev: Option<String>, default: &str| match rev {
            Some(r) => At::Commit(r),
            None => At::Branch(default.to_string()),
        };
        let what = match links::parse(&inner, links::From::Cli, |_| false) {
            Link::Commit { sha } => What::Commit(sha),
            Link::Farm { path, rev, anchor } => What::Path {
                at: at(rev, &n.branch),
                dir: path.ends_with('/'),
                path: path.trim_end_matches('/').to_string(),
                anchor,
            },
            Link::Code { path, rev, anchor } => What::Path {
                at: at(rev, CODE_REF),
                dir: path.ends_with('/'),
                path: path.trim_end_matches('/').to_string(),
                anchor,
            },
            _ => return None,
        };
        Some(Foreign {
            repo: n.repo.clone(),
            what,
        })
    }
}

/// What is wrong with the `neighbors:` of `cfg`, one line each: an entry that
/// could not be read, a bad name or URL, a herd two neighbours claim, or one
/// this farm holds itself (`local_herds`). Advice for `doctor`.
pub fn problems(cfg: &Config, local_herds: &[String]) -> Vec<String> {
    let mut out = cfg.neighbor_problems.clone();
    let mut claimed: Vec<(&str, &str)> = Vec::new();
    for (i, e) in cfg.neighbors.iter().enumerate() {
        out.extend(bad_name(&e.name));
        if cfg.neighbors[..i].iter().any(|p| p.name == e.name) {
            out.push(format!("neighbors: {} is listed twice", e.name));
        }
        if let Err(why) = repo_of(e) {
            out.push(why);
        }
        for h in &e.herds {
            if let Some((other, _)) = claimed.iter().find(|(_, c)| c == h) {
                out.push(format!(
                    "neighbors: the herd {h} is claimed by {other} and by {}",
                    e.name
                ));
            } else if local_herds.contains(h) {
                out.push(format!(
                    "neighbors: {}: the herd {h} is also a herd of this farm (its yaks win)",
                    e.name
                ));
            }
            claimed.push((&e.name, h));
        }
    }
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farmconfig::NeighborConfig;

    fn cfg(entries: &[(&str, &str, &[&str])]) -> Config {
        let mut c = crate::farmconfig::read_config(std::path::Path::new("/nonexistent"));
        c.neighbors = entries
            .iter()
            .map(|(name, url, herds)| NeighborConfig {
                name: name.to_string(),
                url: url.to_string(),
                herds: if herds.is_empty() {
                    vec![name.to_string()]
                } else {
                    herds.iter().map(|h| h.to_string()).collect()
                },
                branch: "yaks".into(),
                host: None,
            })
            .collect();
        c
    }

    fn potemkin() -> Neighbors {
        Neighbors::of(&cfg(&[(
            "potemkin",
            "https://github.com/fullstorydev/potemkin",
            &[],
        )]))
    }

    fn stored(n: &Neighbors, dest: &str) -> Option<String> {
        n.written(dest, |_| false).map(|f| f.url(false))
    }

    const P: &str = "https://github.com/fullstorydev/potemkin";

    #[test]
    fn each_written_form_is_the_neighbours_host_url() {
        let n = potemkin();
        for (dest, want) in [
            (
                "potemkin-30c8",
                format!("{P}/blob/yaks/potemkin/yaks/30/potemkin-30c8.md"),
            ),
            (
                "potemkin-30c8#2026-12-17T03:14:03Z",
                format!("{P}/blob/yaks/potemkin/yaks/30/potemkin-30c8.md#2026-12-17t031403z"),
            ),
            (
                "potemkin:/doks/design/x.md",
                format!("{P}/blob/yaks/doks/design/x.md"),
            ),
            (
                "potemkin:/doks/design/x.md#setup",
                format!("{P}/blob/yaks/doks/design/x.md#setup"),
            ),
            (
                "potemkin:/doks/design/x.md@5b68be59",
                format!("{P}/blob/5b68be59/doks/design/x.md"),
            ),
            (
                "potemkin:code:village/todo/checks/captures/",
                format!("{P}/tree/HEAD/village/todo/checks/captures"),
            ),
            (
                "potemkin:code:src/a.rs:12-20",
                format!("{P}/blob/HEAD/src/a.rs#L12-L20"),
            ),
            (
                "potemkin:code:src/a.rs@3f2a9c1#L3",
                format!("{P}/blob/3f2a9c1/src/a.rs#L3"),
            ),
            ("potemkin:commit:5B68BE59", format!("{P}/commit/5b68be59")),
        ] {
            assert_eq!(stored(&n, dest).as_deref(), Some(want.as_str()), "{dest}");
        }
        // An image is the URL that serves its bytes.
        let f = n
            .written("potemkin:code:a/x.png@3f2a9c1", |_| false)
            .unwrap();
        assert_eq!(f.url(true), format!("{P}/raw/3f2a9c1/a/x.png"));
    }

    #[test]
    fn what_is_not_a_neighbours_link_is_left_alone() {
        let n = potemkin();
        for dest in [
            "other-30c8",
            "other:/doks/x.md",
            "potemkin-30c",
            "potemkin:",
            "potemkin:../x",
            "potemkin:yaks-1588",
            "https://github.com/fullstorydev/potemkin/commit/5b68be59",
            "code:src/a.rs",
            "commit:5b68be59",
            "/doks/x.md",
            "potemkin-30c8#not-a-note",
        ] {
            assert_eq!(stored(&n, dest), None, "{dest}");
        }
        // A yak of this farm is this farm's, whatever herd a neighbour holds.
        assert_eq!(potemkin().written("potemkin-30c8", |_| true), None);
        assert_eq!(
            Neighbors::default().written("potemkin-30c8", |_| false),
            None
        );
    }

    #[test]
    fn a_stored_url_reads_back_as_the_short_form_by_shape() {
        // No setting: `known` is empty.
        for (url, label) in [
            (
                format!("{P}/blob/yaks/potemkin/yaks/30/potemkin-30c8.md"),
                "potemkin-30c8",
            ),
            (
                format!("{P}/blob/yaks/potemkin/yaks/30/potemkin-30c8.md#2026-12-17t031403z"),
                "potemkin-30c8#2026-12-17t031403z",
            ),
            (
                format!("{P}/blob/yaks/doks/design/x.md#setup"),
                "potemkin:/doks/design/x.md#setup",
            ),
            (
                format!("{P}/blob/5b68be59f3/doks/design/x.md"),
                "potemkin:/doks/design/x.md@5b68be5",
            ),
            (
                format!("{P}/tree/HEAD/village/todo/checks/captures"),
                "potemkin:code:village/todo/checks/captures/",
            ),
            (
                format!("{P}/blob/HEAD/src/a.rs#L12-L20"),
                "potemkin:code:src/a.rs:L12-L20",
            ),
            (
                format!("{P}/blob/main/src/a.rs"),
                "potemkin:code:src/a.rs@main",
            ),
            (format!("{P}/commit/5b68be59"), "potemkin:commit:5b68be5"),
            // A branch with a slash, cut where the farm starts.
            (
                format!("{P}/blob/feat/farm/doks/x.md"),
                "potemkin:/doks/x.md@feat/farm",
            ),
            (
                "https://gitlab.com/g/s/r/-/blob/abc1234/src/a.rs#L3".to_string(),
                "r:code:src/a.rs:L3@abc1234",
            ),
            (
                "https://codeberg.org/o/r/src/branch/yaks/doks/x.md".to_string(),
                "r:/doks/x.md",
            ),
        ] {
            let f = Foreign::from_url(&url, &[]).unwrap_or_else(|| panic!("{url}"));
            assert_eq!(f.label(), label, "{url}");
        }
        for url in [
            P.to_string(),
            format!("{P}/pulls"),
            format!("{P}/issues/3"),
            "https://example.com/o/r/blob/main/a.rs".to_string(),
            "https://github.com/o".to_string(),
            format!("{P}/commit/notasha"),
        ] {
            assert_eq!(Foreign::from_url(&url, &[]), None, "{url}");
        }
    }

    #[test]
    fn written_forms_and_their_urls_round_trip() {
        let n = potemkin();
        for dest in [
            "potemkin-30c8",
            "potemkin:/doks/design/x.md#setup",
            "potemkin:/doks/design/x.md@5b68be59",
            "potemkin:code:village/todo/",
            "potemkin:code:src/a.rs@3f2a9c1#L3-L9",
            "potemkin:commit:5b68be59",
        ] {
            let f = n.written(dest, |_| false).unwrap();
            assert_eq!(Foreign::from_url(&f.url(false), &[]), Some(f), "{dest}");
        }
    }

    #[test]
    fn a_custom_domain_is_read_through_its_declared_host() {
        let mut c = cfg(&[("pot", "https://git.example.com/o/pot", &["pot", "tater"])]);
        assert!(
            !problems(&c, &[]).is_empty(),
            "an unrecognised host is reported"
        );
        c.neighbors[0].host = Some("gitlab".into());
        assert_eq!(problems(&c, &[]), Vec::<String>::new());
        let n = Neighbors::of(&c);
        assert_eq!(
            stored(&n, "tater-0a1b").as_deref(),
            Some("https://git.example.com/o/pot/-/blob/yaks/tater/yaks/0a/tater-0a1b.md")
        );
        let url = "https://git.example.com/o/pot/-/blob/yaks/doks/x.md";
        assert_eq!(Foreign::from_url(url, &[]), None);
        let f = Foreign::from_url(url, &n.repos()).unwrap();
        assert_eq!(f.label(), "pot:/doks/x.md");
    }

    #[test]
    fn problems_name_the_entry_and_the_herd() {
        let c = cfg(&[
            ("potemkin", "https://github.com/o/potemkin", &[]),
            ("code", "https://github.com/o/c", &[]),
            ("other", "https://github.com/o/other", &["potemkin", "yaks"]),
            ("local", "not a url", &[]),
        ]);
        let p = problems(&c, &["yaks".to_string()]).join("\n");
        assert!(p.contains("code is a link scheme"), "{p}");
        assert!(
            p.contains("potemkin is claimed by potemkin and by other"),
            "{p}"
        );
        assert!(
            p.contains("the herd yaks is also a herd of this farm"),
            "{p}"
        );
        assert!(p.contains("neighbors: local: url:"), "{p}");
        // The good entry still works; a herd it was first to claim stays its.
        let n = Neighbors::of(&c);
        assert_eq!(n.by_herd("potemkin").unwrap().name, "potemkin");
        assert!(n.by_name("code").is_none() && n.by_name("local").is_none());
    }

    #[test]
    fn config_reads_block_and_flow_maps() {
        let dir = std::env::temp_dir().join(format!("yaks-neigh-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let read = |text: &str| {
            std::fs::write(dir.join("config.yaml"), text).unwrap();
            crate::farmconfig::read_config(&dir)
        };
        let block = read(
            "herd: yaks\nneighbors:\n  potemkin:\n    url: https://github.com/fullstorydev/potemkin\n  \
             sightmap:\n    url: https://github.com/sightmap/sightmap\n    herds: [sightmap, sm]\n    \
             branch: farm\n    host: github\nherds:\n  yaks:\ndefault_priority: 2\n",
        );
        assert_eq!(block.neighbor_problems, Vec::<String>::new());
        assert_eq!(block.neighbors.len(), 2);
        assert_eq!(block.neighbors[0].herds, ["potemkin"]);
        assert_eq!(block.neighbors[0].branch, "yaks");
        assert_eq!(block.neighbors[1].herds, ["sightmap", "sm"]);
        assert_eq!(block.neighbors[1].branch, "farm");
        assert_eq!(block.neighbors[1].host.as_deref(), Some("github"));
        // What follows the block still reads, and the block did not leak.
        assert_eq!(block.default_priority, 2);
        assert_eq!(block.known_herds(), ["yaks"]);
        let flow = read("neighbors: {potemkin: {url: https://github.com/fullstorydev/potemkin}}\n");
        assert_eq!(flow.neighbors, block.neighbors[..1]);
        for (text, why) in [
            ("neighbors:\n  a:\n    branch: x\n", "no `url:`"),
            (
                "neighbors:\n  a:\n    url: u\n    herds: []\n",
                "names no herd",
            ),
            ("neighbors: nope\n", "not a map"),
        ] {
            let c = read(text);
            assert!(c.neighbor_problems.join("\n").contains(why), "{text}");
        }
        assert!(read("herd: x\n").neighbors.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
