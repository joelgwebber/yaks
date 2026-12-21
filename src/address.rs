//! What a verb's argument names (yaks-f30c, design
//! `/doks/design/one-document-model.md` section 11): `show`, `update`, `mv`,
//! `refs`, `path`, `attach` and `attachment` take a yak id or the farm path of
//! any document, and this is the one place that tells them apart.
//!
//! - A yak id (`yaks-1a2b`), or a yak's own file (`yaks/yaks/yaks-1a2b.md`,
//!   `/yaks/yaks/yaks-1a2b.md`), is a yak.
//! - A farm path, with or without the leading `/` (`doks/x.md`,
//!   `sessions/2026/11/n.md`, `sources/YYYY/MM/<id>`), is the document of the kind
//!   [`kinds::of_path`] gives it. A source is found by its bare
//!   `<date>-<sha8>` id, with or without `.md` ([`locate::farm_file_in`]).
//! - The `.md` may be left off any of them, as a yak's id leaves it off and as
//!   the document's own attachment directory does: `doks/x`, `doks/x/` and
//!   `yaks/yaks/1a/yaks-1a2b` name `doks/x.md` and `yaks/yaks/1a/yaks-1a2b.md`
//!   when that file exists. For command-line arguments only: a link keeps its
//!   `.md` (yaks-082a), so a markdown host follows it.
//! - A path on this machine inside the farm (what `yaks path` prints) reads as
//!   its farm path.
//!
//! Whether the yak or document exists is the caller's question
//! ([`Address::exists`]): each verb says "no such ..." in its own words.

use crate::kinds::{self, Kind};
use crate::{doks, links, locate, store};
use anyhow::{Result, bail};
use std::path::{Path, PathBuf};

/// A yak, or a farm document by its farm-relative path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Address {
    Yak(String),
    Doc { rel: String, kind: &'static Kind },
}

impl Address {
    pub fn kind(&self) -> &'static Kind {
        match self {
            Address::Yak(_) => &kinds::YAK,
            Address::Doc { kind, .. } => kind,
        }
    }

    /// The id or the farm path, as messages name it.
    pub fn label(&self) -> &str {
        match self {
            Address::Yak(id) => id,
            Address::Doc { rel, .. } => rel,
        }
    }

    /// The yak's id, when it is one.
    pub fn yak(&self) -> Option<&str> {
        match self {
            Address::Yak(id) => Some(id),
            Address::Doc { .. } => None,
        }
    }

    /// The file on disk (whether or not it exists).
    pub fn file(&self, root: &Path) -> PathBuf {
        match self {
            Address::Yak(id) => store::task_path(root, id),
            Address::Doc { rel, .. } => root.join(rel),
        }
    }

    pub fn exists(&self, root: &Path) -> bool {
        self.file(root).is_file()
    }

    /// Its attachment directory, farm-relative with no trailing `/`: a yak's
    /// `<herd>/yaks/<id>`, a document's sibling named like its file without
    /// `.md` (`doks/x.md` -> `doks/x`). `None` for a kind without
    /// attachments (a source).
    pub fn attachment_dir(&self) -> Option<String> {
        if !self.kind().has(kinds::Cap::Attachments) {
            return None;
        }
        Some(match self {
            Address::Yak(id) => store::yak_rel_dir(id),
            Address::Doc { rel, .. } => rel.strip_suffix(".md").unwrap_or(rel).to_string(),
        })
    }

    /// The kind's name with its article, for messages (`a dok`, `a source`).
    pub fn a_kind(&self) -> String {
        match self.kind().name {
            "session" => "a session note".to_string(),
            n => format!("a {n}"),
        }
    }
}

/// A farm path with a `/` in it and no `.md`, with or without a trailing `/`,
/// as the file `<path>.md` when that file exists and `<path>` is not a file
/// itself (`doks/x/`, the document's attachment directory, names `doks/x.md`);
/// otherwise the path without its trailing `/`. A source with no `.md` is left
/// to [`locate::farm_file_in`], which also finds it by its bare id.
fn with_extension(root: &Path, rel: String) -> String {
    let bare = rel.trim_end_matches('/');
    if !bare.contains('/') || bare.ends_with(".md") {
        return rel;
    }
    let md = format!("{bare}.md");
    if root.join(&md).is_file() && !root.join(bare).is_file() {
        md
    } else {
        bare.to_string()
    }
}

/// Read `arg` as an [`Address`] in the farm at `root`. Refuses an argument that
/// is neither a yak id nor a farm document's path, naming the forms it takes.
pub fn parse(root: &Path, arg: &str) -> Result<Address> {
    let raw = arg.trim();
    let p = Path::new(raw);
    // A path on this machine inside the farm: its farm path. The path itself
    // may be the document's attachment directory, or not exist: its `.md`
    // beside it names the document just the same.
    let farm_rel = p
        .is_absolute()
        .then(|| {
            let md = PathBuf::from(format!("{}.md", raw.trim_end_matches('/')));
            [p, md.as_path()]
                .into_iter()
                .find(|q| q.exists())
                .and_then(|q| {
                    let abs = crate::gitrepo::canonical(q);
                    abs.strip_prefix(crate::gitrepo::canonical(root))
                        .ok()
                        .map(|r| r.to_string_lossy().replace('\\', "/"))
                })
        })
        .flatten();
    let rel = farm_rel.unwrap_or_else(|| doks::normalize(raw));
    let rel = with_extension(root, rel);
    if !rel.contains('/') && !rel.ends_with(".md") && !rel.is_empty() {
        return Ok(Address::Yak(rel));
    }
    if let Some((id, None)) = links::yak_file_parts(&rel) {
        return Ok(Address::Yak(id.to_string()));
    }
    let rel = locate::farm_file_in(root, &rel).into_owned();
    let dok = doks::is_dok_path(&rel)
        .then(|| doks::load(root, &rel).ok().flatten())
        .flatten();
    match kinds::of_path(&rel, dok.as_ref()) {
        Some(kind) => Ok(Address::Doc { rel, kind }),
        None => bail!(
            "{arg}: not a yak id or the farm path of a document (a dok `doks/x.md`, \
             a session note `sessions/YYYY/MM/x.md`, a source `sources/YYYY/MM/<id>`; \
             the `.md` may be left off when that file exists: `doks/x`)"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn farm(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("yaks-address-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("doks/releases")).unwrap();
        std::fs::create_dir_all(root.join("sources/2026/11")).unwrap();
        std::fs::write(
            root.join("doks/releases/v1.md"),
            "---\ntype: release\n---\n",
        )
        .unwrap();
        std::fs::write(
            root.join("sources/2026/11/2026-11-03-81364278-a-paper.md"),
            "---\ntitle: x\n---\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn every_form_names_its_kind() {
        let root = farm("forms");
        let kind = |a: &str| parse(&root, a).unwrap().kind().name;
        assert_eq!(
            parse(&root, "yaks-1a2b").unwrap(),
            Address::Yak("yaks-1a2b".into())
        );
        assert_eq!(
            parse(&root, "/yaks/yaks/yaks-1a2b.md").unwrap(),
            Address::Yak("yaks-1a2b".into())
        );
        assert_eq!(kind("doks/x.md"), "dok");
        assert_eq!(kind("/web/doks/x.md"), "dok");
        assert_eq!(kind("doks/releases/v1.md"), "release");
        assert_eq!(kind("sessions/2026/11/me-1.md"), "session");
        // A source by its bare id, with or without `.md`, finds its slug.
        for s in [
            "sources/2026/11/2026-11-03-81364278",
            "sources/2026/11/2026-11-03-81364278.md",
        ] {
            assert_eq!(
                parse(&root, s).unwrap().label(),
                "sources/2026/11/2026-11-03-81364278-a-paper.md"
            );
        }
        let abs = root.join("doks/releases/v1.md");
        assert_eq!(
            parse(&root, abs.to_str().unwrap()).unwrap().label(),
            "doks/releases/v1.md"
        );
        for bad in ["schemas/yak.md", "yaks-1a2b/shot.png", "x.md"] {
            assert!(parse(&root, bad).is_err(), "{bad}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The `.md` may be left off, with or without a trailing `/`, for every
    /// kind; messages keep naming the `.md` file (yaks-082a).
    #[test]
    fn a_path_without_md_names_the_file_beside_it() {
        let root = farm("nomd");
        let touch = |rel: &str, text: &str| {
            let f = root.join(rel);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, text).unwrap();
        };
        touch("doks/x.md", "---\ntitle: x\n---\n");
        touch("doks/x/shot.png", "png");
        touch("web/doks/y.md", "---\ntitle: y\n---\n");
        touch("sessions/2026/11/n.md", "---\ntitle: n\n---\n");
        touch("yaks/yaks/1a/yaks-1a2b.md", "---\nid: yaks-1a2b\n---\n");
        let label = |a: &str| parse(&root, a).unwrap().label().to_string();
        let kind = |a: &str| parse(&root, a).unwrap().kind().name;
        for (bare, md, k) in [
            ("doks/x", "doks/x.md", "dok"),
            ("doks/x/", "doks/x.md", "dok"),
            ("/doks/x", "doks/x.md", "dok"),
            ("web/doks/y", "web/doks/y.md", "dok"),
            ("doks/releases/v1", "doks/releases/v1.md", "release"),
            ("doks/releases/v1/", "doks/releases/v1.md", "release"),
            ("sessions/2026/11/n", "sessions/2026/11/n.md", "session"),
            ("sessions/2026/11/n/", "sessions/2026/11/n.md", "session"),
            (
                "sources/2026/11/2026-11-03-81364278/",
                "sources/2026/11/2026-11-03-81364278-a-paper.md",
                "source",
            ),
        ] {
            assert_eq!(label(bare), md, "{bare}");
            assert_eq!(label(md), md, "{md}");
            assert_eq!(kind(bare), k, "{bare}");
        }
        // A yak's own file, by its path without `.md`, is the yak.
        for yak in [
            "yaks/yaks/1a/yaks-1a2b",
            "yaks/yaks/1a/yaks-1a2b/",
            "/yaks/yaks/1a/yaks-1a2b",
        ] {
            assert_eq!(
                parse(&root, yak).unwrap(),
                Address::Yak("yaks-1a2b".into()),
                "{yak}"
            );
        }
        // An absolute path of the farm reads the same, existing directory or not.
        let abs = root.join("doks/x");
        assert_eq!(label(abs.to_str().unwrap()), "doks/x.md");
        let abs = root.join("sessions/2026/11/n");
        assert_eq!(label(abs.to_str().unwrap()), "sessions/2026/11/n.md");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// No `<path>.md` beside it: still refused, and the refusal names the
    /// extension-less form.
    #[test]
    fn a_path_with_no_md_beside_it_is_refused() {
        let root = farm("nomd-refused");
        std::fs::create_dir_all(root.join("doks/dir/sub")).unwrap();
        std::fs::create_dir_all(root.join("yaks/yaks/1a/yaks-1a2b")).unwrap();
        for bad in [
            "doks/none",
            "doks/none/",
            "doks/dir",
            "doks/dir/",
            "doks/dir/sub",
            "sessions/2026/11/none",
            "schemas/yak",
        ] {
            let err = parse(&root, bad).unwrap_err().to_string();
            assert!(
                err.contains("not a yak id or the farm path"),
                "{bad}: {err}"
            );
            assert!(err.contains("`.md` may be left off"), "{bad}: {err}");
        }
        // A yak's attachment directory is not the yak without its file.
        assert!(parse(&root, "yaks/yaks/1a/yaks-1a2b").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_source_has_no_attachment_directory() {
        let root = farm("dirs");
        let dir = |a: &str| parse(&root, a).unwrap().attachment_dir();
        assert_eq!(dir("yaks-1a2b").as_deref(), Some("yaks/yaks/1a/yaks-1a2b"));
        assert_eq!(dir("doks/a/b.md").as_deref(), Some("doks/a/b"));
        assert_eq!(
            dir("sessions/2026/11/n.md").as_deref(),
            Some("sessions/2026/11/n")
        );
        assert_eq!(dir("sources/2026/11/2026-11-03-81364278"), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
