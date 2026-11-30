//! Where a farm's index lives: the per-user cache directory, never the farm.
//!
//! `<cache>/yaks/index/<name>-<8 hex>/`, where `<cache>` is `$XDG_CACHE_HOME`,
//! else `~/Library/Caches` on macOS, else `~/.cache`, else `%LOCALAPPDATA%`,
//! else the temp dir; `<name>` is the farm directory's name and the hex a
//! stable hash of its canonical path, so two farms with one name do not
//! collide and every checkout of one farm agrees. The directory is derived
//! data: safe to delete, rebuilt on the next refresh.

use std::path::{Path, PathBuf};

/// The index directory of the farm at `farm`.
pub fn dir(farm: &Path) -> PathBuf {
    dir_with(farm, |k| std::env::var(k).ok())
}

/// [`dir`] with the environment passed in, so a test need not touch the
/// process environment or the real cache.
pub fn dir_with(farm: &Path, env: impl Fn(&str) -> Option<String>) -> PathBuf {
    let set = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = set("XDG_CACHE_HOME")
        .or_else(|| {
            set("HOME").map(|h| {
                if cfg!(target_os = "macos") {
                    h.join("Library").join("Caches")
                } else {
                    h.join(".cache")
                }
            })
        })
        .or_else(|| set("LOCALAPPDATA"))
        .unwrap_or_else(std::env::temp_dir);
    let canonical = crate::gitrepo::canonical(farm);
    let name = canonical
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "farm".to_string());
    let h = crate::store::stable_hash(&canonical.to_string_lossy());
    base.join("yaks")
        .join("index")
        .join(format!("{name}-{}", &format!("{h:016x}")[..8]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_cache_home_wins_then_home_then_temp() {
        let farm = std::env::temp_dir();
        let xdg = dir_with(&farm, |k| (k == "XDG_CACHE_HOME").then(|| "/xdg".into()));
        assert_eq!(xdg.parent().unwrap(), Path::new("/xdg/yaks/index"));
        let home = dir_with(&farm, |k| (k == "HOME").then(|| "/h".into()));
        let want = if cfg!(target_os = "macos") {
            "/h/Library/Caches/yaks/index"
        } else {
            "/h/.cache/yaks/index"
        };
        assert_eq!(home.parent().unwrap(), Path::new(want));
        // An empty variable counts as unset.
        let empty = dir_with(&farm, |k| match k {
            "XDG_CACHE_HOME" => Some(String::new()),
            "HOME" => Some("/h".into()),
            _ => None,
        });
        assert_eq!(empty, home);
        assert!(dir_with(&farm, |_| None).starts_with(std::env::temp_dir()));
    }

    #[test]
    fn two_farms_with_one_name_get_two_dirs() {
        let a = dir_with(Path::new("/tmp/a/farm"), |_| None);
        let b = dir_with(Path::new("/tmp/b/farm"), |_| None);
        assert_ne!(a, b);
        assert!(
            a.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("farm-")
        );
    }
}
