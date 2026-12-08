//! A yak's or document's attachments: where one lives, and listing them.
//! Moved out of `farm` (yaks-a19a) so the layers below the handle
//! (`links`, `locate`, `archive`, `relocate`, the migrations) can use them.

use crate::address::Address;
use std::path::{Path, PathBuf};

/// One attachment file of a yak: see [`list_attachments`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundAttachment {
    /// The attachment's file name (`<herd>/yaks/<id>/<name>`).
    pub name: String,
    /// Absolute path of the file.
    pub path: PathBuf,
}

/// Where yak `id`'s attachment `name` lives in the farm at `root`, when it
/// is a file there. The one resolution rule behind the TUI's open and `yaks
/// attachment`. A name that could leave the yak's directory is refused.
pub fn locate_attachment(root: &Path, id: &str, name: &str) -> Option<FoundAttachment> {
    let path = attachment_path(root, id, name)?;
    path.is_file().then(|| FoundAttachment {
        name: name.to_string(),
        path,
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

/// Every attachment of yak `id` in the farm at `root`, sorted by name.
/// Only the files directly in its directory: an attached directory is one
/// link, and its files are reached through it.
pub fn list_attachments(root: &Path, id: &str) -> Vec<FoundAttachment> {
    list_attachments_in(&crate::layout::artifact_dir(root, id), false)
}

/// [`list_attachments`] in a farm being migrated, whose attachment
/// directories may still be at their pre-schema-11 place
/// ([`crate::layout::artifact_dir_any`]).
pub(crate) fn list_attachments_any(root: &Path, id: &str) -> Vec<FoundAttachment> {
    list_attachments_in(&crate::layout::artifact_dir_any(root, id), false)
}

/// The files directly in the attachment directory `dir`, sorted by name;
/// with `docs_own`, not the `.md` files (beside a dok or session note those
/// are documents of their own, never its attachments).
fn list_attachments_in(dir: &Path, docs_own: bool) -> Vec<FoundAttachment> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<FoundAttachment> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let keep = !name.starts_with('.')
                && e.path().is_file()
                && !(docs_own && name.ends_with(".md"));
            keep.then(|| FoundAttachment {
                name,
                path: e.path(),
            })
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Every attachment of the yak or document `owner` (see
/// [`list_attachments`]); empty for a kind without attachments.
pub fn attachments_of(root: &Path, owner: &Address) -> Vec<FoundAttachment> {
    match (owner, owner.attachment_dir()) {
        (Address::Yak(id), _) => list_attachments(root, id),
        (_, Some(dir)) => list_attachments_in(&root.join(dir), true),
        (_, None) => Vec::new(),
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
            })
        }
        _ => None,
    }
}
