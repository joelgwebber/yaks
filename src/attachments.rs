//! A yak's or document's attachments: where one lives, and listing them.
//! Moved out of `farm` (yaks-a19a) so the layers below the handle
//! (`links`, `locate`, `archive`, `relocate`, the migrations) can use them.

use crate::address::Address;
use crate::entries::{self, Container};
use std::path::{Path, PathBuf};

/// One attachment of a yak, a file or a directory: see [`list_attachments`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundAttachment {
    /// The attachment's file name (`<herd>/yaks/<id>/<name>`).
    pub name: String,
    /// Absolute path of the file or directory.
    pub path: PathBuf,
    /// An attached directory (one link, its files below it), not a file.
    pub is_dir: bool,
}

/// Where yak `id`'s attachment `name` lives in the farm at `root`, when it
/// is a file there. The one resolution rule behind the TUI's open and `yaks
/// attachment`. A name that could leave the yak's directory is refused.
pub fn locate_attachment(root: &Path, id: &str, name: &str) -> Option<FoundAttachment> {
    let path = attachment_path(root, id, name)?;
    path.is_file().then(|| FoundAttachment {
        name: name.to_string(),
        path,
        is_dir: false,
    })
}

/// Where attachment `name` of yak `id` lives, file or directory, whether or
/// not it exists: `<herd>/yaks/<id>/<name>`. `name` may go down into an
/// attached directory (`proj/src/main.rs`, yaks-a57c), never up. The
/// attachment itself is never hidden (`.lock` and the like live beside the
/// yak); inside an attached directory, dot files are kept as a directory
/// source keeps them (`proj/.github/ci.yml`). `None` for a name that is not
/// a safe path.
pub fn attachment_path(root: &Path, id: &str, name: &str) -> Option<PathBuf> {
    attachment_path_in(&crate::layout::artifact_dir(root, id), name)
}

/// [`attachment_path`] in the attachment directory `dir`, of any owner.
fn attachment_path_in(dir: &Path, name: &str) -> Option<PathBuf> {
    let name = name.strip_suffix('/').unwrap_or(name);
    if name.is_empty()
        || name.contains('\\')
        || name.starts_with('.')
        || name.split('/').any(|s| matches!(s, "" | "." | ".."))
    {
        return None;
    }
    Some(dir.join(name))
}

/// Every attachment of yak `id` in the farm at `root` that is a file, in the
/// listing's order ([`crate::entries::list`]): the files directly in its
/// directory, for the callers that read or rewrite them (an attached
/// directory is one link, reached through [`attachments_of`]).
pub fn list_attachments(root: &Path, id: &str) -> Vec<FoundAttachment> {
    files_only(attachment_entries(
        &crate::layout::artifact_dir(root, id),
        false,
    ))
}

/// [`list_attachments`] in a farm being migrated, whose attachment
/// directories may still be at their pre-schema-11 place
/// ([`crate::layout::artifact_dir_any`]).
pub(crate) fn list_attachments_any(root: &Path, id: &str) -> Vec<FoundAttachment> {
    files_only(attachment_entries(
        &crate::layout::artifact_dir_any(root, id),
        false,
    ))
}

fn files_only(v: Vec<FoundAttachment>) -> Vec<FoundAttachment> {
    v.into_iter().filter(|a| !a.is_dir).collect()
}

/// What `dir`, an attachment directory, holds at its top, by the farm's one
/// lister ([`crate::entries`], so the TUI's directory view and `Attachments:
/// N files` agree): files and directories, directories first. Left out: a
/// dot name (an attachment is never hidden, nor addressable that way), a
/// directory with no file below it (nothing to attach), and, with `docs_own`,
/// the `.md` files (beside a dok or session note those are documents of
/// their own) and so a directory of only such documents. An archive
/// (`.zip`, `.tar*`) is one file here; the TUI unfolds it.
fn attachment_entries(dir: &Path, docs_own: bool) -> Vec<FoundAttachment> {
    let c = Container::Dir(dir.to_path_buf());
    entries::list(&c, "")
        .into_iter()
        .filter(|e| !e.name.starts_with('.'))
        .filter_map(|e| {
            let is_dir = e.is_dir && !e.archive;
            let keep = if is_dir {
                !files_below(&c, &e.name, docs_own).is_empty()
            } else {
                !(docs_own && e.name.ends_with(".md"))
            };
            keep.then(|| FoundAttachment {
                path: dir.join(&e.name),
                name: e.name,
                is_dir,
            })
        })
        .collect()
}

/// The files below `inner` of `c` (a directory), all the way down, as names
/// relative to `c` (`inner/sub/x.pdf`), in the directory view's order. The
/// walk [`entries::count_files`] counts: an archive is one file and its
/// members are not listed. With `docs_own`, not the `.md` files.
fn files_below(c: &Container, inner: &str, docs_own: bool) -> Vec<String> {
    let mut out = Vec::new();
    for e in entries::list(c, inner) {
        let name = format!("{}/{}", inner.trim_end_matches('/'), e.name);
        if e.is_dir && !e.archive {
            out.extend(files_below(c, &name, docs_own));
        } else if !(docs_own && e.name.ends_with(".md")) {
            out.push(name);
        }
    }
    out
}

/// The attachment directory of `owner` and whether a `.md` in it is a
/// document of its own: `None` for a kind without attachments.
fn dir_of(root: &Path, owner: &Address) -> Option<(PathBuf, bool)> {
    match (owner, owner.attachment_dir()) {
        (Address::Yak(id), _) => Some((crate::layout::artifact_dir(root, id), false)),
        (_, Some(dir)) => Some((root.join(dir), true)),
        (_, None) => None,
    }
}

/// Every attachment of the yak or document `owner`, files and directories
/// (a directory is one entry, [`FoundAttachment::is_dir`]); empty for a kind
/// without attachments.
pub fn attachments_of(root: &Path, owner: &Address) -> Vec<FoundAttachment> {
    dir_of(root, owner)
        .map(|(dir, docs_own)| attachment_entries(&dir, docs_own))
        .unwrap_or_default()
}

/// The files of `owner`'s attachments, all the way down: each attached
/// directory unfolded, named from the attachment directory (`hoa/Board/x.pdf`).
/// With `under`, only those below that attached directory (`hoa/`); a file
/// named there is itself. The count is the TUI's `Attachments: N files`
/// ([`entries::count_files`]; for a document, less its own `.md` files).
pub fn attachment_files_of(
    root: &Path,
    owner: &Address,
    under: Option<&str>,
) -> Vec<FoundAttachment> {
    let Some((dir, docs_own)) = dir_of(root, owner) else {
        return Vec::new();
    };
    let c = Container::Dir(dir.clone());
    let names = match under {
        None => attachment_entries(&dir, docs_own)
            .into_iter()
            .flat_map(|a| {
                if a.is_dir {
                    files_below(&c, &a.name, docs_own)
                } else {
                    vec![a.name]
                }
            })
            .collect(),
        Some(name) => {
            let name = name.trim_end_matches('/');
            if attachment_path_in(&dir, name).is_none() || !entries::safe_rel(name) {
                return Vec::new();
            }
            match entries::stat(&c, name) {
                Some(entries::Node::Dir) => files_below(&c, name, docs_own),
                Some(entries::Node::File(_)) if !(docs_own && name.ends_with(".md")) => {
                    vec![name.to_string()]
                }
                _ => Vec::new(),
            }
        }
    };
    names
        .into_iter()
        .map(|name| FoundAttachment {
            path: dir.join(&name),
            name,
            is_dir: false,
        })
        .collect()
}

/// Attachment `name` of `owner`, a file or a directory (`hoa/`): what
/// `yaks attachment list <owner> <name>` names. A name that could leave the
/// attachment directory, or a document's `.md` neighbour, is not one.
pub fn find_attachment_of(root: &Path, owner: &Address, name: &str) -> Option<FoundAttachment> {
    let (dir, docs_own) = dir_of(root, owner)?;
    let name = name.strip_suffix('/').unwrap_or(name);
    if (docs_own && name.ends_with(".md")) || !entries::safe_rel(name) {
        return None;
    }
    let path = attachment_path_in(&dir, name)?;
    let is_dir = match entries::stat(&Container::Dir(dir), name)? {
        entries::Node::Dir => true,
        entries::Node::File(_) => false,
    };
    Some(FoundAttachment {
        name: name.to_string(),
        path,
        is_dir,
    })
}

/// The attachment name `arg` gives for `owner`: `arg` itself, or, for an
/// absolute path inside the owner's attachment directory (what `yaks
/// attachment list` prints), the name below that directory
/// (`/…/doks/x/hoa/a.pdf` -> `hoa/a.pdf`). A directory keeps its trailing `/`.
pub fn attachment_name_arg(root: &Path, owner: &Address, arg: &str) -> String {
    let p = Path::new(arg);
    let Some((dir, _)) = dir_of(root, owner).filter(|_| p.is_absolute()) else {
        return arg.to_string();
    };
    let canon = |q: &Path| std::fs::canonicalize(q).unwrap_or_else(|_| q.to_path_buf());
    match canon(p).strip_prefix(canon(&dir)) {
        Ok(rel) if !rel.as_os_str().is_empty() => {
            let rel = rel.to_string_lossy().replace('\\', "/");
            if arg.ends_with('/') {
                format!("{rel}/")
            } else {
                rel
            }
        }
        _ => arg.to_string(),
    }
}

/// Remove the directories `file` (just removed) leaves empty, from its own
/// directory up to and including the attachment directory `adir`. Stops at
/// the first one that is not empty; never goes above `adir`.
pub fn prune_emptied_dirs(file: &Path, adir: &Path) {
    let mut dir = file.parent();
    while let Some(d) = dir {
        if !d.starts_with(adir) || std::fs::remove_dir(d).is_err() || d == adir {
            break;
        }
        dir = d.parent();
    }
}

/// [`locate_attachment`] for any owner: its attachment `name`, when it is a
/// file there (a document's `.md` neighbour is a document, never this).
pub fn locate_attachment_of(root: &Path, owner: &Address, name: &str) -> Option<FoundAttachment> {
    match (owner, owner.attachment_dir()) {
        (Address::Yak(id), _) => locate_attachment(root, id, name),
        (_, Some(dir)) if !name.ends_with(".md") => {
            let path = attachment_path_in(&root.join(dir), name)?;
            path.is_file().then(|| FoundAttachment {
                name: name.to_string(),
                path,
                is_dir: false,
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A yak whose only attachment is a nested directory is listed as that
    /// directory, `attachment_files_of` unfolds it, and its count is the
    /// TUI's `Attachments: N files` for the same directory
    /// (`dirview::count_files` is this call with its cap).
    #[test]
    fn a_nested_directory_is_one_entry_and_its_files_match_the_tuis_count() {
        let root = std::env::temp_dir().join(format!("yaks-attlist-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = crate::layout::artifact_dir(&root, "y-1");
        std::fs::create_dir_all(dir.join("hoa/Board")).unwrap();
        std::fs::create_dir_all(dir.join("hoa/Empty")).unwrap();
        std::fs::write(dir.join("hoa/a.pdf"), "a").unwrap();
        std::fs::write(dir.join("hoa/.dot"), "d").unwrap();
        std::fs::write(dir.join("hoa/Board/b.pdf"), "b").unwrap();
        std::fs::write(dir.join("hoa/Board/c.md"), "c").unwrap();
        let owner = Address::Yak("y-1".into());

        let top = attachments_of(&root, &owner);
        assert_eq!(top.len(), 1);
        assert_eq!((top[0].name.as_str(), top[0].is_dir), ("hoa", true));
        // The scanners that read files see none: the directory is a link.
        assert!(list_attachments(&root, "y-1").is_empty());

        let all = attachment_files_of(&root, &owner, None);
        let names: Vec<&str> = all.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(
            names,
            ["hoa/Board/b.pdf", "hoa/Board/c.md", "hoa/.dot", "hoa/a.pdf"]
        );
        assert_eq!(
            all.len(),
            entries::count_files(&Container::Dir(dir.clone()), "", 999)
        );
        let under = attachment_files_of(&root, &owner, Some("hoa/Board/"));
        assert_eq!(under.len(), 2);
        assert!(find_attachment_of(&root, &owner, "hoa/").is_some_and(|a| a.is_dir));
        assert!(find_attachment_of(&root, &owner, "hoa/a.pdf").is_some_and(|a| !a.is_dir));
        assert!(find_attachment_of(&root, &owner, "../x").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }
}
