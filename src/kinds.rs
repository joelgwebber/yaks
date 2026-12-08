//! The kind registry (yaks-362d, design `/doks/design/one-document-model.md`
//! section 2): every farm document is one of five kinds, registered here in
//! Rust with its path rule, identity, capabilities and the fields it owns.
//! Schemas add *fields* only; a farm cannot give a typed dok a lifecycle
//! through config.
//!
//! A capability is either on or refused. A field that has behaviour only on
//! kinds with a capability (`due:` needs recurrence, `parent:` needs deps) and
//! sits on a kind without it does nothing there, so `doctor` says so
//! ([`Kind::inert_fields`]) instead of letting it sit silently inert.
//!
//! Rust stays the source of truth: a schema file may document the built-in
//! fields, but which fields have behaviour, and where, is the table below.

use crate::doks::Dok;
use crate::fields::Fields;
use crate::{doks, sessions, sources};
use anyhow::Result;
use std::path::Path;

/// What a kind can do. Each is on for a kind or refused by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cap {
    /// A status that moves (hairy, shaving, shorn, dead), with the fields of
    /// work in flight (`verify`, `prs`).
    Lifecycle,
    /// The timestamped note log in the body (`#### <timestamp>` headings and
    /// an italic metadata line, one parser and writer in [`crate::store`]):
    /// the text before the first note is the document's description. A yak
    /// has it, and so does a dok. A session note and a source are written by
    /// yaks, so their body is not a log.
    Notes,
    /// `parent` and `depends_on`.
    Deps,
    /// `due`, `every`, `wake`, `regrown` and `needs`.
    Recurrence,
    /// `stale_after` and `verified`: when the document needs a second look.
    Freshness,
    /// The first markdown table of the body as keyed rows.
    Rows,
    /// Where the document came from: `sources`, `generated`, who and where.
    Provenance,
    /// Files of its own in a sibling directory (`<herd>/yaks/<id>/`,
    /// `doks/x/` beside `doks/x.md`): `attach` and `attachment
    /// list|rename|promote`. A source has none: its sibling directory holds
    /// its original, which `source add --refresh` replaces.
    Attachments,
}

impl Cap {
    /// The word a warning uses.
    pub fn word(self) -> &'static str {
        match self {
            Cap::Lifecycle => "a lifecycle",
            Cap::Notes => "notes",
            Cap::Deps => "dependencies",
            Cap::Recurrence => "recurrence and needs",
            Cap::Freshness => "freshness",
            Cap::Rows => "table rows",
            Cap::Provenance => "provenance",
            Cap::Attachments => "attachments",
        }
    }
}

/// One kind of farm document.
#[derive(Debug, PartialEq, Eq)]
pub struct Kind {
    pub name: &'static str,
    /// Where its files live.
    pub path_rule: &'static str,
    /// What names one of them.
    pub identity: &'static str,
    pub caps: &'static [Cap],
    /// The frontmatter keys the kind owns: a schema never has to list them.
    pub own_fields: &'static [&'static str],
}

/// Keys any dok may carry without its schema listing them (OKF's and
/// Hearth's bookkeeping, and the `created:` stamp of `yaks dok new`).
const DOK_FIELDS: &[&str] = &[
    "type",
    "title",
    "created",
    "description",
    "tags",
    "status",
    "stale_after",
    "sources",
    "generated",
    "verified",
    "history",
    "provenance",
    "superseded_by",
    "id",
];

/// A yak: `<herd>/yaks/<s1>/<id>.md`, a stable flat id, the work in flight.
pub static YAK: Kind = Kind {
    name: "yak",
    path_rule: "<herd>/yaks/<s1>/<id>.md (never moves)",
    identity: "its id, a short stable alias",
    caps: &[
        Cap::Lifecycle,
        Cap::Notes,
        Cap::Deps,
        Cap::Recurrence,
        Cap::Attachments,
    ],
    own_fields: &[
        "id",
        "title",
        "status",
        "type",
        "priority",
        "created",
        "updated",
        "parent",
        "depends_on",
        "tags",
        "labels",
        "source",
        "prs",
        "needs",
        "verify",
        "due",
        "every",
        "regrown",
        "wake",
    ],
};

/// A dok: knowledge to keep, `doks/**.md` or `<herd>/doks/**.md`.
pub static DOK: Kind = Kind {
    name: "dok",
    path_rule: "doks/<kebab-path>.md or <herd>/doks/<kebab-path>.md",
    identity: "its farm path",
    caps: &[
        Cap::Notes,
        Cap::Freshness,
        Cap::Rows,
        Cap::Provenance,
        Cap::Attachments,
    ],
    own_fields: DOK_FIELDS,
};

/// A session note: `sessions/YYYY/MM/<actor>-<day>-<hhmm>-<slug>.md`.
pub static SESSION: Kind = Kind {
    name: "session",
    path_rule: "sessions/YYYY/MM/<actor>-<day>-<hhmm>-<slug>.md",
    identity: "its farm path",
    caps: &[Cap::Provenance, Cap::Attachments],
    own_fields: &[
        "type",
        "title",
        "description",
        "tags",
        "source",
        "actor",
        "person",
        "host",
        "harness",
        "thread",
        "day",
        "written",
        "reviewed",
        "promoted",
        "good",
        "partial",
        "failed",
        "unclear",
    ],
};

/// A source: `sources/YYYY/MM/<id>-<slug>.md`, material from outside the farm.
pub static SOURCE: Kind = Kind {
    name: "source",
    path_rule: "sources/YYYY/MM/<date>-<sha8>-<slug>.md",
    identity: "<date>-<sha8>, the content's hash",
    caps: &[Cap::Provenance],
    own_fields: &[
        "type",
        "title",
        "description",
        "tags",
        "media_type",
        "size",
        "sha256",
        "previous_sha256",
        "file",
        "file_count",
        "part_of",
        "skipped",
        "sources",
        "generated",
        "created",
        "uncited",
        "superseded_by",
    ],
};

/// The kind name of a release dok (`release::DOK_KIND`).
pub const RELEASE_KIND: &str = "release";

/// A release dok: a dok of `type: release`, `doks/releases/<version>.md`.
pub static RELEASE: Kind = Kind {
    name: RELEASE_KIND,
    path_rule: "doks/releases/<version>.md",
    identity: "its version",
    caps: &[
        Cap::Notes,
        Cap::Freshness,
        Cap::Provenance,
        Cap::Attachments,
    ],
    // Its own fields (`version`, `tag`, `date`, `range`, `yanked`) are
    // `schemas/release.md`'s, written with the first release dok.
    own_fields: DOK_FIELDS,
};

/// Every kind, in the order they are listed.
pub static ALL: [&Kind; 5] = [&YAK, &DOK, &SESSION, &SOURCE, &RELEASE];

/// The fields with behaviour, and the capability that gives each meaning.
/// Generic names (`status`, `priority`, `source`) are not here: any kind may
/// use them as plain data.
const BEHAVIOUR: &[(&str, Cap)] = &[
    ("parent", Cap::Deps),
    ("depends_on", Cap::Deps),
    ("due", Cap::Recurrence),
    ("every", Cap::Recurrence),
    ("wake", Cap::Recurrence),
    ("regrown", Cap::Recurrence),
    ("needs", Cap::Recurrence),
    ("verify", Cap::Lifecycle),
    ("prs", Cap::Lifecycle),
    ("stale_after", Cap::Freshness),
    ("verified", Cap::Freshness),
];

impl Kind {
    pub fn has(&self, cap: Cap) -> bool {
        self.caps.contains(&cap)
    }

    /// A warning for each field of `fields` that has behaviour only on kinds
    /// with a capability this kind lacks. Advice, never a refusal.
    pub fn inert_fields(&self, fields: &Fields) -> Vec<String> {
        BEHAVIOUR
            .iter()
            .filter(|(f, cap)| fields.contains(f) && !self.has(*cap))
            .map(|(f, cap)| {
                let owners: Vec<&str> =
                    ALL.iter().filter(|k| k.has(*cap)).map(|k| k.name).collect();
                format!(
                    "`{f}:` has behaviour only on kinds with {} ({}); a {} has none, so it does \
                     nothing here (drop it, or rename it if it is plain data)",
                    cap.word(),
                    owners.join(", "),
                    self.name
                )
            })
            .collect()
    }
}

/// The kind of the farm file at `rel`, from its path alone (and, for a dok,
/// its `type:`: a dok of type `release` is a release). `None` for a path no
/// kind owns, and for a yak: a yak's path is `<herd>/yaks/<id>.md`, which
/// [`crate::store::yak_files`] walks, so a yak is [`YAK`] by construction.
pub fn of_path(rel: &str, dok: Option<&Dok>) -> Option<&'static Kind> {
    if sessions::is_session_path(rel) {
        Some(&SESSION)
    } else if sources::is_source_path(rel) {
        Some(&SOURCE)
    } else if doks::is_dok_path(rel) {
        let release = dok.is_some_and(|d| d.kind() == RELEASE_KIND);
        Some(if release { &RELEASE } else { &DOK })
    } else {
        None
    }
}

/// Every dok, session note and source of the farm at `root`, each with its
/// kind: the one walk behind every per-document check.
pub fn documents(root: &Path) -> Result<Vec<(&'static Kind, Dok)>> {
    let mut out = Vec::new();
    for d in doks::load_all(root)? {
        let kind = of_path(&d.path, Some(&d)).unwrap_or(&DOK);
        out.push((kind, d));
    }
    for d in sessions::load_all(root)? {
        out.push((&SESSION, d));
    }
    for s in sources::list(root) {
        let path = sources::source_file(&s.dir);
        out.push((&SOURCE, Dok::new(path, s.fields, "")));
    }
    Ok(out)
}

/// The keys a schema never has to list for a document of the farm file `rel`.
pub fn own_fields(rel: &str, dok: &Dok) -> &'static [&'static str] {
    of_path(rel, Some(dok)).map_or(DOK_FIELDS, |k| k.own_fields)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::Fields;

    fn fields(text: &str) -> Fields {
        Fields::parse(text)
    }

    #[test]
    fn a_dok_with_yak_fields_is_told_they_do_nothing() {
        let f =
            fields("type: note\ndue: 2026-12-01\nneeds: human\nparent: yaks-1\ndepends_on: [a]\n");
        let w = DOK.inert_fields(&f);
        assert_eq!(w.len(), 4, "{w:?}");
        assert!(w[0].starts_with("`parent:` has behaviour only on kinds with dependencies (yak)"));
        assert!(
            w.iter()
                .any(|m| m.contains("`due:`") && m.contains("recurrence and needs (yak)"))
        );
        assert!(w.iter().all(|m| m.contains("a dok has none")));
    }

    #[test]
    fn a_yak_with_dok_freshness_is_told_so() {
        let w = YAK.inert_fields(&fields(
            "stale_after: P6M\nverified: 2026-11-01\ndue: 2026-12-01\n",
        ));
        assert_eq!(w.len(), 2, "{w:?}");
        assert!(w[0].contains("`stale_after:`") && w[0].contains("freshness (dok, release)"));
    }

    #[test]
    fn generic_names_are_plain_data_on_every_kind() {
        let f = fields("status: draft\npriority: 2\nsource: x\n");
        for k in ALL {
            assert!(k.inert_fields(&f).is_empty(), "{}", k.name);
        }
    }

    #[test]
    fn every_recurrence_key_is_in_the_behaviour_table() {
        for k in crate::recur::KEYS {
            assert!(
                BEHAVIOUR
                    .iter()
                    .any(|(f, c)| *f == k && *c == Cap::Recurrence),
                "{k}"
            );
        }
    }

    #[test]
    fn the_yak_owns_every_built_in_key() {
        for k in crate::model::BUILT_IN_KEYS
            .iter()
            .chain(crate::recur::KEYS.iter())
        {
            assert!(YAK.own_fields.contains(k), "{k}");
        }
    }

    #[test]
    fn paths_name_their_kind() {
        assert_eq!(of_path("doks/a.md", None), Some(&DOK));
        assert_eq!(of_path("sessions/2026/11/x.md", None), Some(&SESSION));
        assert_eq!(
            of_path("sources/2026/11/2026-11-03-81364278.md", None),
            Some(&SOURCE)
        );
        // The flat path before schema 12, or a month that is not the
        // name's, is no source.
        assert_eq!(of_path("sources/2026-11-03-81364278.md", None), None);
        assert_eq!(
            of_path("sources/2026/10/2026-11-03-81364278.md", None),
            None
        );
        let rel = Dok::parse("doks/releases/v1.md", "---\ntype: release\n---\n");
        assert_eq!(of_path(&rel.path, Some(&rel)), Some(&RELEASE));
        assert_eq!(of_path("schemas/yak.md", None), None);
    }
}
