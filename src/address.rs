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

/// Read `arg` as an [`Address`] in the farm at `root`. Refuses an argument that
/// is neither a yak id nor a farm document's path, naming the forms it takes.
pub fn parse(root: &Path, arg: &str) -> Result<Address> {
    let raw = arg.trim();
    let p = Path::new(raw);
    // A path on this machine inside the farm: its farm path.
    let farm_rel = (p.is_absolute() && p.exists())
        .then(|| {
            let abs = crate::gitrepo::canonical(p);
            abs.strip_prefix(crate::gitrepo::canonical(root))
                .ok()
                .map(|r| r.to_string_lossy().replace('\\', "/"))
        })
        .flatten();
    let rel = farm_rel.unwrap_or_else(|| doks::normalize(raw));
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
             a session note `sessions/YYYY/MM/x.md`, a source `sources/YYYY/MM/<id>`)"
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
