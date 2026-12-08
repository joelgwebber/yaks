//! Writing farm commits (yaks-6a75; design:
//! `/doks/design/architecture-boundaries.md`, lesson (d)): the one place the
//! commit plumbing runs. A caller says what the new tree holds relative to a
//! parent ([`Stage`]) and gets a commit, then moves `HEAD` to it
//! ([`advance_head`]); it never names `read-tree`, `update-index`,
//! `write-tree` or `commit-tree`.
//!
//! Today the commit is built as it always was, in a temporary index over the
//! parent's whole tree (`write-tree` is O(farm): 170-270 ms on 1505 files,
//! yaks-1f9c). Building it by editing only the trees that changed, or with a
//! Rust git library, is a change to this module alone.

use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::{Output, Stdio};

/// One change to the parent's tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// `path` (from the repository top) holds the blob `blob`, a regular
    /// file (`100644`).
    Blob { path: String, blob: String },
    /// `path` is gone.
    Remove { path: String },
    /// Each of `paths` as it is in the work tree now (added, changed, or
    /// gone), in one step.
    FromWorktree { paths: Vec<String> },
}

impl Stage {
    fn update_index_args(&self) -> Vec<String> {
        match self {
            Stage::Blob { path, blob } => vec![
                "update-index".into(),
                "--add".into(),
                "--cacheinfo".into(),
                format!("100644,{blob},{path}"),
            ],
            Stage::Remove { path } => vec![
                "update-index".into(),
                "--force-remove".into(),
                "--".into(),
                path.clone(),
            ],
            Stage::FromWorktree { paths } => {
                let mut a: Vec<String> = vec![
                    "update-index".into(),
                    "--add".into(),
                    "--remove".into(),
                    "--".into(),
                ];
                a.extend(paths.iter().cloned());
                a
            }
        }
    }
}

fn git_in(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Result<Output> {
    let mut c = crate::git::farm_command(crate::git::Env::NoRepo);
    c.arg("-C").arg(dir).args(args).stdin(Stdio::null());
    for (k, v) in env {
        c.env(k, v);
    }
    c.output().context("running git")
}

fn ok(out: Output, what: &str) -> Result<String> {
    if !out.status.success() {
        bail!("{what}: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// One commit in the repository at `top`: `parent`'s tree (none: empty)
/// with `stage` applied, committed with `message` and the identity
/// environment `ident`. `HEAD` and the real index are not touched. `None`
/// when the tree came out the same as `parent`'s (nothing to commit).
/// `parent_tree` is `parent`'s tree when the caller already has it (one
/// `rev-parse` can name both), so it is not asked for again.
pub(crate) fn commit_tree(
    top: &Path,
    parent: Option<&str>,
    parent_tree: Option<&str>,
    stage: &[Stage],
    message: &str,
    ident: &[(String, String)],
) -> Result<Option<String>> {
    let tmp = std::env::temp_dir().join(format!(
        "yaks-index-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let idx = tmp.display().to_string();
    let mut env: Vec<(&str, &str)> = vec![("GIT_INDEX_FILE", idx.as_str())];
    env.extend(ident.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let result = (|| -> Result<Option<String>> {
        match parent {
            Some(p) => ok(git_in(top, &["read-tree", p], &env)?, "git read-tree")?,
            None => ok(
                git_in(top, &["read-tree", "--empty"], &env)?,
                "git read-tree",
            )?,
        };
        for s in stage {
            let args = s.update_index_args();
            let a: Vec<&str> = args.iter().map(String::as_str).collect();
            ok(git_in(top, &a, &env)?, "git update-index")?;
        }
        let tree = ok(git_in(top, &["write-tree"], &env)?, "git write-tree")?;
        if let Some(p) = parent {
            let ptree = match parent_tree {
                Some(t) => t.to_string(),
                None => ok(
                    git_in(top, &["rev-parse", &format!("{p}^{{tree}}")], &env)?,
                    "git rev-parse",
                )?,
            };
            if ptree == tree {
                return Ok(None);
            }
        }
        let mut args = vec!["commit-tree", tree.as_str(), "-m", message];
        if let Some(p) = parent {
            args.extend(["-p", p]);
        }
        Ok(Some(ok(git_in(top, &args, &env)?, "git commit-tree")?))
    })();
    let _ = std::fs::remove_file(&tmp);
    result
}

/// Move `HEAD` (the branch it names) to `new`, only if it is still `old`
/// when given (a compare-and-swap: a concurrent writer is not overwritten).
pub(crate) fn advance_head(top: &Path, new: &str, old: Option<&str>) -> Result<()> {
    let mut args = vec!["update-ref", "-m", "yaks: per-change commit", "HEAD", new];
    if let Some(o) = old {
        args.push(o);
    }
    ok(git_in(top, &args, &[])?, "git update-ref")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stage_is_the_update_index_call_it_always_was() {
        let blob = Stage::Blob {
            path: "h/yaks/12/h-1234.md".into(),
            blob: "abc".into(),
        };
        assert_eq!(
            blob.update_index_args(),
            [
                "update-index",
                "--add",
                "--cacheinfo",
                "100644,abc,h/yaks/12/h-1234.md"
            ]
        );
        let gone = Stage::Remove {
            path: "x.md".into(),
        };
        assert_eq!(
            gone.update_index_args(),
            ["update-index", "--force-remove", "--", "x.md"]
        );
        let wt = Stage::FromWorktree {
            paths: vec!["a".into(), "b".into()],
        };
        assert_eq!(
            wt.update_index_args(),
            ["update-index", "--add", "--remove", "--", "a", "b"]
        );
    }
}
