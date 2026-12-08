//! The farm's schema number and the refusals and notices that follow from it
//! (an old layout, a pending migration, a newer farm). Split out of `store`
//! (yaks-f734).
//!
//! The old layout (schema 3) kept each file in a `hairy/ shaving/ shorn/
//! dead/` subdirectory and implied the status from it. This yaks does not read
//! it: [`old_layout`] recognises such a farm so it can be refused (see
//! [`OLD_LAYOUT_FIX`]); yaks 0.0.16 is the last release that migrates one.
//! Schema 4 (flat, but the older comment-header and attachment-link shapes)
//! is migrated by this yaks: `yaks migrate` (see `crate::migrate`).

use crate::discovery::{farm_git, git_line};
use crate::farmconfig::read_config;
use std::fs;
use std::path::Path;

/// On-disk schema version this build writes: one file per yak with a
/// `status:` field at `<herd>/yaks/<id>.md`, attachments beside it in
/// `<herd>/yaks/<id>/`, a blank line after a comment's `\u{25b8}` header, and
/// non-image attachments linked as `[stem](<id>/<file>)`. Schema 5 (the same,
/// every yak at the farm root) and 4 (5 minus the last two) are read and
/// migrated by `yaks migrate` (see [`migration_refusal`]); 3, the old layout,
/// is refused outright (see [`old_layout`]). Schema 8 renames the wiki to doks
/// (`doks/`, `<herd>/doks/`, `/doks/...` links, `type: Dok Type`); schema 7 is
/// read and migrated like the older ones. Schema 9 makes the farm browsable on
/// a markdown host: a farm branch holds the farm at its root (no `.yaks/`),
/// links to a yak and its attachments are paths from that root, notes are
/// `#### <timestamp>` headings ([`NEW_NOTES_SCHEMA`]), and a source directory
/// carries a readable slug. Schema 8 is read and migrated like the older ones.
/// Schema 10 makes a source one file, `sources/<name>.md` (its provenance
/// and its text), with its original or its tree in the directory beside it
/// (yaks-e83f, [`crate::migrate10`]). Schema 11 (yaks-48b6,
/// [`crate::migrate11`]) shards the yak files by id
/// (`<herd>/yaks/<s1>/<id>.md`, [`yak_rel`]), stores every yak mention and
/// `sources:` entry as a link, retires the `updated:` field and writes every
/// frontmatter through the one writer once. Schema 12 (yaks-adb5,
/// [`crate::migrate12`]) files each source by the month of its id,
/// `sources/YYYY/MM/<id>-<slug>.md` ([`crate::sources::stem_for`]), and
/// writes every link to one at that path.
pub const SCHEMA: u32 = 12;

/// The first schema with the flat layout. Older farms are the old layout.
pub const FLAT_SCHEMA: u32 = 4;

/// What to do about an old-layout farm: the one remedy, shared by every
/// refusal that names it.
pub const OLD_LAYOUT_FIX: &str = "migrate it once with yaks 0.0.16 \
     (npx -y @j15r/yaks@0.0.16 migrate), commit, then use this yaks again";

/// The farm at `root` is on the old layout (schema 3): its `schema` marker
/// says so, or a yak file sits in a `hairy/ shaving/ shorn/ dead/` directory.
/// This yaks reads only the flat layout, so such a farm must never be read as
/// if it were an empty one.
pub fn old_layout(root: &Path) -> bool {
    matches!(schema_status(root), SchemaStatus::Older(v) if v < FLAT_SCHEMA)
        || ["hairy", "shaving", "shorn", "dead"].iter().any(|d| {
            fs::read_dir(root.join(d)).is_ok_and(|rd| {
                rd.flatten()
                    .any(|e| e.path().extension().and_then(|x| x.to_str()) == Some("md"))
            })
        })
}

/// The refusal for an old-layout farm at `root`, `None` for any other farm.
pub fn old_layout_refusal(root: &Path) -> Option<String> {
    old_layout(root).then(|| {
        format!(
            "{} uses the old yak layout (status directories, schema 3), which this yaks no \
             longer reads: {OLD_LAYOUT_FIX}",
            root.display()
        )
    })
}

/// The refusal for a flat farm at `root` that is behind [`SCHEMA`] (schema 4),
/// `None` for any other farm. Every command but `yaks migrate` stops here, so
/// a farm never ends up half old shape, half new.
///
/// A farm branch's worktree whose upstream (as last fetched) is already on a
/// newer schema is only behind: another machine migrated it. The refusal then
/// says to fast-forward, never to migrate a second time over stale history
/// (yaks-8a92). Otherwise it adds a reminder to fetch before migrating.
pub fn migration_refusal(root: &Path) -> Option<String> {
    let SchemaStatus::Older(v) = schema_status(root) else {
        return None;
    };
    if v < FLAT_SCHEMA || old_layout(root) {
        return None;
    }
    let migrate = format!(
        "{} is on schema {v}, this yaks writes schema {SCHEMA}: run `yaks migrate` \
         (`--dry-run` shows what changes), commit the result, then use this yaks again",
        root.display()
    );
    let Some(fg) = farm_git(root) else {
        return Some(migrate);
    };
    let top = fg.top.display();
    let upstream = format!("{}@{{upstream}}", fg.branch);
    let Some(name) = git_line(&fg.top, &["rev-parse", "--abbrev-ref", &upstream]) else {
        return Some(migrate);
    };
    // The upstream may be either layout: the marker is `schema` at its root,
    // else `.yaks/schema`.
    let theirs = ["schema", ".yaks/schema"].iter().find_map(|file| {
        git_line(&fg.top, &["show", &format!("{upstream}:{file}")])
            .and_then(|s| s.trim().parse::<u32>().ok())
    });
    Some(match theirs {
        Some(r) if r > v => format!(
            "{} is on schema {v}, but `{name}` is already on schema {r}: this checkout of the \
             farm is behind, not unmigrated, so don't migrate it. Run `yaks sync` to catch it \
             up (it fast-forwards; if this checkout has commits of its own on the old schema \
             it says so and touches nothing), then use this yaks again",
            root.display()
        ),
        _ => format!(
            "{migrate}. First run `yaks sync`: if another machine already migrated the farm, \
             it catches this checkout up instead (the upstream {top} last fetched is on the \
             same schema)"
        ),
    })
}

/// How to get the current yaks: named by every message that says to upgrade.
pub const UPGRADE_HINT: &str =
    "npm i -g @j15r/yaks@latest (or run it as npx -y @j15r/yaks@latest <cmd>)";

/// The refusal for a farm at `root` on a NEWER schema than this yaks writes,
/// `None` for any other farm. [`Farm::open`](crate::farm::Farm::open) stops
/// here, and so does every write ([`lock`]): a long-running `yaks tui` can pull
/// a farm another machine migrated, and must not keep writing the old shape
/// into it.
pub fn newer_schema_refusal(root: &Path) -> Option<String> {
    let SchemaStatus::Newer(v) = schema_status(root) else {
        return None;
    };
    Some(format!(
        "{} is on schema {v}, newer than this yaks ({}, schema {SCHEMA}) supports: \
         upgrade yaks with {UPGRADE_HINT}, then restart any running yaks tui",
        root.display(),
        crate::skills::version()
    ))
}

/// The warning for a farm whose `config.yaml` names a `min_version:` newer than
/// this yaks, `None` otherwise. Advice only: the command still runs.
pub fn min_version_notice(root: &Path) -> Option<String> {
    let min = read_config(root).min_version?;
    let have = crate::skills::version();
    crate::skills::version_gt(&min, have).then(|| {
        format!(
            "this farm asks for yaks {min} or newer (this is {have}): upgrade with {UPGRADE_HINT}"
        )
    })
}

/// The warning for a farm whose `config.yaml` names a `timezone:` the tz
/// database does not know, `None` otherwise. Advice only: the command still
/// runs, on the machine's zone.
pub fn timezone_notice(root: &Path) -> Option<String> {
    read_config(root).timezone_problem()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaStatus {
    Compatible,
    Older(u32),
    Newer(u32),
}

/// Compare the farm's `.yaks/schema` marker against `SCHEMA`. A missing or
/// unparseable marker is treated as compatible (don't block hand-made farms).
pub fn schema_status(root: &Path) -> SchemaStatus {
    let Ok(raw) = fs::read_to_string(root.join("schema")) else {
        return SchemaStatus::Compatible;
    };
    let Ok(v) = raw.trim().parse::<u32>() else {
        return SchemaStatus::Compatible;
    };
    if v > SCHEMA {
        SchemaStatus::Newer(v)
    } else if v < SCHEMA {
        SchemaStatus::Older(v)
    } else {
        SchemaStatus::Compatible
    }
}

#[cfg(test)]
mod schema_tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root(schema: Option<&str>) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "yaksrs-schema-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        if let Some(v) = schema {
            fs::write(p.join("schema"), v).unwrap();
        }
        p
    }

    #[test]
    fn schema_gate() {
        assert_eq!(
            schema_status(&temp_root(Some("12"))),
            SchemaStatus::Compatible
        );
        assert_eq!(
            schema_status(&temp_root(Some("11"))),
            SchemaStatus::Older(11)
        );
        assert_eq!(
            schema_status(&temp_root(Some("10"))),
            SchemaStatus::Older(10)
        );
        assert_eq!(schema_status(&temp_root(Some("9"))), SchemaStatus::Older(9));
        assert_eq!(schema_status(&temp_root(Some("8"))), SchemaStatus::Older(8));
        assert_eq!(
            schema_status(&temp_root(Some("13\n"))),
            SchemaStatus::Newer(13)
        );
        assert_eq!(schema_status(&temp_root(Some("7"))), SchemaStatus::Older(7));
        assert_eq!(schema_status(&temp_root(Some("6"))), SchemaStatus::Older(6));
        assert_eq!(schema_status(&temp_root(Some("5"))), SchemaStatus::Older(5));
        assert_eq!(schema_status(&temp_root(Some("4"))), SchemaStatus::Older(4));
        assert_eq!(schema_status(&temp_root(Some("3"))), SchemaStatus::Older(3));
        // Schema 3 is the old layout (refused outright); schema 4 is the flat
        // layout one `yaks migrate` behind (refused with that remedy).
        assert!(old_layout(&temp_root(Some("3"))));
        assert!(!old_layout(&temp_root(Some("4"))));
        assert!(migration_refusal(&temp_root(Some("3"))).is_none());
        assert!(
            migration_refusal(&temp_root(Some("4")))
                .unwrap()
                .contains("yaks migrate")
        );
        assert!(
            migration_refusal(&temp_root(Some("5")))
                .unwrap()
                .contains("yaks migrate")
        );
        assert!(
            migration_refusal(&temp_root(Some("6")))
                .unwrap()
                .contains("yaks migrate")
        );
        assert!(
            migration_refusal(&temp_root(Some("7")))
                .unwrap()
                .contains("yaks migrate")
        );
        // Schema 8 is one `yaks migrate` behind now; the current schema is not.
        assert!(
            migration_refusal(&temp_root(Some("8")))
                .unwrap()
                .contains("yaks migrate")
        );
        // Schema 9 is one `yaks migrate` behind now too (sources: one file each).
        assert!(
            migration_refusal(&temp_root(Some("9")))
                .unwrap()
                .contains("yaks migrate")
        );
        // And 10 (schema 11: shards, links, `updated:` retired).
        assert!(
            migration_refusal(&temp_root(Some("10")))
                .unwrap()
                .contains("yaks migrate")
        );
        // And 11 (schema 12: sources filed by month).
        assert!(
            migration_refusal(&temp_root(Some("11")))
                .unwrap()
                .contains("yaks migrate")
        );
        assert!(migration_refusal(&temp_root(Some("12"))).is_none());
        assert!(migration_refusal(&temp_root(None)).is_none());
        assert_eq!(schema_status(&temp_root(None)), SchemaStatus::Compatible);
        assert_eq!(
            schema_status(&temp_root(Some("garbage"))),
            SchemaStatus::Compatible
        );
    }
}
