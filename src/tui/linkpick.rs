//! The rows of the link completions that are neither a yak nor a document
//! (yaks-c636): a file of the code checkout (`code:`), a recent commit
//! (`commit:`), an attachment (`<id>/`), a heading or a note (`#`). They are
//! gathered once, when the picker opens (one `git ls-files`, one `git log`, one
//! directory read), and a keystroke only ranks them ([`LinkRows::ranked`]).

use std::cell::RefCell;

use super::App;
use super::editor::{AnchorOf, CompleteKind};

/// One row of such a picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkRow {
    /// The row's key column, and the text of the whole link
    /// (`[name](dest)`): a path, a short sha, a file name, an anchor.
    pub(crate) name: String,
    /// The dimmed rest of the row: a commit's date and subject, a heading's
    /// text, a note's author and first line.
    pub(crate) detail: String,
    /// What is inserted after the typed token, or inside `](…)`: the whole
    /// destination (`code:src/a.rs`), or for an anchor the anchor alone.
    pub(crate) dest: String,
    /// `name` and `detail` lowercased, what a query is matched against.
    hay: String,
    /// An anchor is inserted bare: it completes a link that is already
    /// there.
    bare: bool,
}

impl LinkRow {
    fn new(name: String, detail: String, dest: String) -> Self {
        let hay = format!("{} {}", name.to_lowercase(), detail.to_lowercase());
        LinkRow {
            name,
            detail,
            dest,
            hay,
            bare: false,
        }
    }

    fn anchor(name: String, detail: String) -> Self {
        LinkRow {
            bare: true,
            ..LinkRow::new(name.clone(), detail, name)
        }
    }

    /// The text a pick inserts: the markdown link, or only its destination
    /// when the token sat right after `](`; an anchor is always bare.
    pub(crate) fn insertion(&self, dest_only: bool) -> String {
        if dest_only || self.bare {
            return self.dest.clone();
        }
        let text = self.name.replace('[', "\\[").replace(']', "\\]");
        format!("[{text}]({})", self.dest)
    }
}

/// The rows of one picker, and the ranking of the latest query.
#[derive(Debug, Default)]
pub(crate) struct LinkRows {
    rows: Vec<LinkRow>,
    ranked: RefCell<Option<(String, Vec<usize>)>>,
}

/// How many rows a picker lists.
const SHOWN: usize = 20;

impl LinkRows {
    pub(crate) fn new(rows: Vec<LinkRow>) -> Self {
        LinkRows {
            rows,
            ranked: RefCell::new(None),
        }
    }

    /// The rows matching `query`: every word a substring of the row, a row
    /// that starts with the query first, then one with a word starting its
    /// name, then the rest; the opener's order within each. Ranked once per
    /// query.
    pub(crate) fn ranked(&self, query: &str) -> Vec<&LinkRow> {
        let mut kept = self.ranked.borrow_mut();
        let at = match &*kept {
            Some((q, at)) if q == query => at.clone(),
            _ => {
                let at = self.rank(query);
                *kept = Some((query.to_string(), at.clone()));
                at
            }
        };
        at.into_iter().map(|i| &self.rows[i]).collect()
    }

    fn rank(&self, query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut scored: Vec<(u8, usize)> = Vec::new();
        for (i, r) in self.rows.iter().enumerate() {
            if !words.iter().all(|w| r.hay.contains(w)) {
                continue;
            }
            let name = r.name.to_lowercase();
            let score = if q.is_empty() || name.starts_with(&q) {
                0
            } else if words
                .first()
                .is_some_and(|w| name.contains(&format!("/{w}")) || name.contains(&format!("-{w}")))
            {
                1
            } else {
                2
            };
            scored.push((score, i));
            // The opener's order is the order of interest: with no query
            // the first rows are the answer, so stop early.
            if q.is_empty() && scored.len() == SHOWN {
                break;
            }
        }
        scored.sort_by_key(|(s, _)| *s);
        scored.into_iter().take(SHOWN).map(|(_, i)| i).collect()
    }
}

/// The tracked files of the checkout at `base` and the directories holding
/// them, shallowest first (so an empty query lists the top of the tree).
fn code_rows(base: &std::path::Path) -> Result<Vec<LinkRow>, String> {
    let out = crate::git::command(crate::git::Env::NoRepo)
        .arg("-C")
        .arg(base)
        .args(["ls-files", "-z", "--full-name"])
        .output()
        .map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        return Err(format!("{}: not a git checkout", base.display()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut paths: std::collections::BTreeSet<String> = Default::default();
    for file in text.split('\0').filter(|f| !f.is_empty()) {
        paths.insert(file.to_string());
        let mut dir = file;
        while let Some((parent, _)) = dir.rsplit_once('/') {
            if !paths.insert(format!("{parent}/")) {
                break;
            }
            dir = parent;
        }
    }
    let mut paths: Vec<String> = paths.into_iter().collect();
    paths.sort_by_key(|p| p.trim_end_matches('/').matches('/').count());
    Ok(paths
        .into_iter()
        .map(|p| {
            let dest = format!("code:{}", crate::links::percent_encode_path(&p));
            let detail = if p.ends_with('/') { "dir" } else { "" };
            LinkRow::new(p, detail.to_string(), dest)
        })
        .collect())
}

/// The commits of the checkout at `base`: the ones `recorded` (shas as a yak's
/// notes wrote them) first, then the latest on `HEAD`.
fn commit_rows(base: &std::path::Path, recorded: &[String]) -> Result<Vec<LinkRow>, String> {
    const FORMAT: &str = "--format=%H%x1f%cs%x1f%s";
    let log = |args: &[&str]| -> Option<String> {
        let out = crate::git::command(crate::git::Env::NoRepo)
            .arg("-C")
            .arg(base)
            .arg("log")
            .args(args)
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let mut rows: Vec<LinkRow> = Vec::new();
    let mut push = |text: &str, recorded: bool| {
        for line in text.lines() {
            let mut f = line.splitn(3, '\u{1f}');
            let (Some(sha), Some(date), Some(subject)) = (f.next(), f.next(), f.next()) else {
                continue;
            };
            if rows.iter().any(|r| r.dest == format!("commit:{sha}")) {
                continue;
            }
            let mark = if recorded { "recorded · " } else { "" };
            rows.push(LinkRow::new(
                sha[..sha.len().min(7)].to_string(),
                format!("{mark}{date}  {subject}"),
                format!("commit:{sha}"),
            ));
        }
    };
    for sha in recorded.iter().take(SHOWN) {
        if let Some(t) = log(&["-n", "1", FORMAT, sha, "--"]) {
            push(&t, true);
        }
    }
    let recent = log(&["-n", "300", FORMAT]).ok_or("no commits to list in the code checkout")?;
    push(&recent, false);
    Ok(rows)
}

impl App {
    /// The herds whose `<herd>-` Tab completes: every herd of the farm's
    /// config, and the default one.
    pub(crate) fn link_herds(&self) -> Vec<String> {
        let mut herds = self.config_herds.clone();
        if !herds.contains(&self.ref_prefix) {
            herds.push(self.ref_prefix.clone());
        }
        herds
    }

    /// The yak a completion in the open editor is about: the one a comment
    /// or block is being written on.
    fn completing_yak(&self) -> Option<&str> {
        use super::Overlay;
        use super::editor::EditAction;
        match &self.overlay {
            Overlay::Edit(ed) => match &ed.action {
                EditAction::Comment(id) | EditAction::Block { id, .. } => Some(id),
                _ => None,
            },
            Overlay::BlockEdit(be) => Some(be.id()),
            _ => None,
        }
    }

    /// The rows for the completion `kind`: `None` for the kinds the ordinary
    /// picker lists (yaks and documents), `Some(Err(why))` when there is
    /// nothing to list (no code checkout, a yak without attachments).
    pub(crate) fn link_rows(&self, kind: &CompleteKind) -> Option<Result<Vec<LinkRow>, String>> {
        let root = self.farm.as_ref().map(|f| f.root().to_path_buf());
        let base = || {
            let root = root
                .as_deref()
                .ok_or("no farm to find the code checkout from")?;
            super::source::source_base(root, self.sheds.cwd.as_deref())
                .ok_or_else(|| "no code checkout to list".to_string())
        };
        Some(match kind {
            CompleteKind::Link | CompleteKind::Tag => return None,
            CompleteKind::Code => base().and_then(|b| code_rows(&b)),
            CompleteKind::Commit => base().and_then(|b| {
                let recorded: Vec<String> = self
                    .completing_yak()
                    .and_then(|id| self.task(id))
                    .map(|t| {
                        crate::yakcommits::collect(&crate::store::parse_notes(&t.body), &|l| l)
                            .into_iter()
                            .map(|r| r.commit)
                            .collect()
                    })
                    .unwrap_or_default();
                commit_rows(&b, &recorded)
            }),
            CompleteKind::Attachment(id) => {
                let root = root.as_deref().ok_or("no farm to list attachments of");
                root.map(|root| {
                    let title = self.task(id).map_or("", |t| t.title.as_str());
                    crate::attachments::list_attachments(root, id)
                        .into_iter()
                        .map(|f| {
                            let dest =
                                format!("{id}/{}", crate::links::percent_encode_path(&f.name));
                            LinkRow::new(f.name, title.to_string(), dest)
                        })
                        .collect()
                })
                .map_err(String::from)
            }
            CompleteKind::Anchor(AnchorOf::Yak(id)) => Ok(self.note_rows(id)),
            CompleteKind::Anchor(AnchorOf::Doc(path)) => self.heading_rows(path),
        })
    }

    /// A yak's notes, newest first, each by the anchor a link to it takes
    /// ([`crate::links::note_anchor`], what `yaks update --note` prints).
    fn note_rows(&self, id: &str) -> Vec<LinkRow> {
        let Some(t) = self.task(id) else {
            return Vec::new();
        };
        let notes = crate::store::parse_notes(&t.body);
        let shape = crate::store::body_shape(&t.body).unwrap_or_default();
        (0..notes.len())
            .rev()
            .map(|i| {
                let n = &notes[i];
                let first = n.text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
                let who = n
                    .actor
                    .as_deref()
                    .map(|a| format!("{a}: "))
                    .unwrap_or_default();
                LinkRow::anchor(
                    crate::links::note_anchor(shape, &notes, i),
                    format!("{who}{first}"),
                )
            })
            .collect()
    }

    /// A farm document's headings, in order, each by its slug.
    fn heading_rows(&self, path: &str) -> Result<Vec<LinkRow>, String> {
        let farm = self
            .farm
            .as_ref()
            .ok_or("no farm to read the document from")?;
        let (dok, _) = farm
            .document_hashed(path)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("{path}: no such document"))?;
        let body = &dok.body;
        Ok(crate::links::sections(body)
            .into_iter()
            .map(|(level, slug, range)| {
                let line = body[range.start..].lines().next().unwrap_or("");
                let text = line.trim_start_matches('#').trim();
                LinkRow::anchor(slug, format!("{} {text}", "#".repeat(level as usize)))
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Status;
    use crate::tui::editor::{
        AnchorOf, CompleteKind, Completion, EditAction, Editor, LINK_FORMS, completion_context,
    };
    use crate::tui::keymap::Family;
    use crate::tui::test_support::*;
    use crate::tui::{Overlay, handle_key};
    use edtui::{EditorState, Index2, Lines};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn herds(h: &[&str]) -> Vec<String> {
        h.iter().map(|s| s.to_string()).collect()
    }

    /// The completion with the cursor at the end of `text`.
    fn at_end(text: &str, h: &[&str]) -> Option<Completion> {
        let mut st = EditorState::new(Lines::from(text));
        st.cursor = Index2::new(0, text.chars().count());
        completion_context(&std::cell::RefCell::new(st), &herds(h))
    }

    fn kind(text: &str, h: &[&str]) -> Option<(CompleteKind, String, usize, bool)> {
        at_end(text, h).map(|c| (c.kind, c.seed, c.len, c.in_dest))
    }

    #[test]
    fn every_herd_of_the_farm_is_a_prefix_not_only_the_default() {
        let h = ["joel", "fullstory"];
        assert_eq!(
            kind("see fullstory-", &h),
            Some((CompleteKind::Link, "".into(), 10, false))
        );
        assert_eq!(
            kind("[x](joel-1a", &h),
            Some((CompleteKind::Link, "1a".into(), 7, true))
        );
        // Not a herd of this farm, or no dash.
        assert_eq!(kind("see other-1a", &h), None);
        assert_eq!(kind("see fullstory", &h), None);
        assert_eq!(kind("see xfullstory-", &h), None);
    }

    #[test]
    fn code_and_commit_complete_after_the_colon_only() {
        let h = ["yak"];
        assert_eq!(
            kind("see code:", &h),
            Some((CompleteKind::Code, "".into(), 5, false))
        );
        // Right after `](` only the destination is inserted.
        assert_eq!(
            kind("[x](code:src/ma", &h),
            Some((CompleteKind::Code, "src/ma".into(), 11, true))
        );
        assert_eq!(
            kind("commit:3f2", &h),
            Some((CompleteKind::Commit, "3f2".into(), 10, false))
        );
        // The colon is the trigger; a `<herd>-…` inside a code path is a path.
        assert_eq!(kind("see code", &h), None);
        assert_eq!(kind("see commit", &h), None);
        assert_eq!(kind("barcode:", &h), None);
        assert_eq!(
            kind("[x](code:src/yak-", &h).map(|k| k.0),
            Some(CompleteKind::Code)
        );
    }

    #[test]
    fn a_yak_id_and_a_slash_complete_its_attachments() {
        let h = ["yak", "joel"];
        assert_eq!(
            kind("yak-1a2b/lo", &h),
            Some((
                CompleteKind::Attachment("yak-1a2b".into()),
                "lo".into(),
                11,
                false
            ))
        );
        assert_eq!(
            kind("[x](joel-9f00/", &h),
            Some((
                CompleteKind::Attachment("joel-9f00".into()),
                "".into(),
                10,
                true
            ))
        );
        // Not a yak id: a relative path.
        assert_eq!(kind("doks/x/", &h), None);
        assert_eq!(kind("yak/x", &h), None);
    }

    #[test]
    fn a_hash_right_after_a_destination_completes_its_anchors() {
        let h = ["yak"];
        let doc = |d: &str| CompleteKind::Anchor(AnchorOf::Doc(d.into()));
        let yak = |d: &str| CompleteKind::Anchor(AnchorOf::Yak(d.into()));
        assert_eq!(
            kind("[x](/doks/x.md#se", &h),
            Some((doc("doks/x.md"), "se".into(), 2, false))
        );
        assert_eq!(
            kind("[x](yak-1a2b#", &h),
            Some((yak("yak-1a2b"), "".into(), 0, false))
        );
        assert_eq!(
            kind("[x](/yak/yaks/1a/yak-1a2b.md#2026-1", &h),
            Some((yak("yak-1a2b"), "2026-1".into(), 6, false))
        );
        // A `#` in prose, a heading, a hash outside a destination, a code
        // file, a relative path or a URL is no anchor.
        for text in [
            "issue #12",
            "title #",
            "# ",
            "see /doks/x.md#se",
            "[x](code:src/a.rs#L",
            "[x](x.md#se",
            "[x](https://e.org/a#b",
            "[x](#top",
        ] {
            assert_eq!(kind(text, &h), None, "{text:?}");
        }
    }

    #[test]
    fn a_slash_is_a_path_only_as_a_destination_or_a_dok_path() {
        let h = ["yak"];
        assert_eq!(
            kind("[x](/", &h),
            Some((CompleteKind::Link, "".into(), 1, true))
        );
        assert_eq!(
            kind("[x](/doks/de", &h),
            Some((CompleteKind::Link, "doks/de".into(), 8, true))
        );
        assert_eq!(kind("and/or", &h), None);
        assert_eq!(kind("a /", &h), None);
    }

    #[test]
    fn the_f1_rows_and_the_docs_list_every_link_form() {
        let docs = include_str!("../../docs/tui.md");
        let at = docs
            .find("**Completing a link**")
            .expect("the docs section");
        let section = &docs[at..at + docs[at..].find("**Completing a tag**").unwrap()];
        for family in [Family::Vim, Family::Standard] {
            let groups = crate::tui::keymap::editor_groups(
                family,
                crate::tui::keymap::EditorAt {
                    mode: edtui::EditorMode::Insert,
                    single_line: false,
                },
            );
            let rows: Vec<&(String, &str)> = groups.iter().flat_map(|(_, r)| r).collect();
            for f in LINK_FORMS {
                assert!(
                    rows.iter()
                        .any(|(k, what)| k == f.prefix && *what == f.offers),
                    "F1 lacks {}",
                    f.prefix
                );
            }
        }
        for f in LINK_FORMS {
            assert!(
                section.contains(&format!("`{}`", f.prefix)),
                "docs lack {}",
                f.prefix
            );
        }
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=Ada", "-c", "user.email=ada@example.com"])
            .args(args)
            .env("GIT_AUTHOR_DATE", "2026-09-09T10:00:00+00:00")
            .env("GIT_COMMITTER_DATE", "2026-09-09T10:00:00+00:00")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// A farm in a code checkout (two commits, `src/` and `README.md`), a yak
    /// `yak-1a2b` with a recorded commit, a note and an attachment, a dok,
    /// and a comment editor open on the yak. Returns the checkout, the two
    /// commits' shas (first, second) and the app.
    fn fixture() -> (PathBuf, String, String, App) {
        let (proj, farm) = temp_farm(&[]);
        std::fs::create_dir_all(proj.join("src/tui")).unwrap();
        git(&proj, &["init", "-q", "-b", "main"]);
        std::fs::write(proj.join("src/main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(proj.join("src/tui/mod.rs"), "\n").unwrap();
        git(&proj, &["add", "src"]);
        git(&proj, &["commit", "-q", "-m", "Add main"]);
        let first = git(&proj, &["rev-parse", "HEAD"]);
        std::fs::write(proj.join("README.md"), "# hi\n").unwrap();
        git(&proj, &["add", "README.md"]);
        git(&proj, &["commit", "-q", "-m", "Add a readme"]);
        let second = git(&proj, &["rev-parse", "HEAD"]);
        let body = crate::store::append_note_meta(
            "Body.",
            "2026-09-10T11:00:00Z",
            Some("joel"),
            &[("kind", "checkpoint"), ("commit", &first)],
            "Did the first part.",
        );
        let mut t = task("yak-1a2b", "A yak", Status::Hairy, 3, None);
        t.body = body;
        crate::store::write::save(farm.root(), &t).unwrap();
        let dir = crate::layout::artifact_dir(farm.root(), "yak-1a2b");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a log.txt"), "x").unwrap();
        std::fs::write(dir.join("shot.png"), "x").unwrap();
        std::fs::create_dir_all(farm.root().join("doks")).unwrap();
        std::fs::write(
            farm.root().join("doks/x.md"),
            "---\ntitle: X\ntype: note\n---\n\n# Setup\n\ntext\n\n## Usage notes\n",
        )
        .unwrap();
        let mut app = App::with_farm(farm).unwrap();
        app.overlay = Overlay::Edit(Editor::new(
            app.editor_vim(),
            false,
            "Comment".into(),
            "",
            EditAction::Comment("yak-1a2b".into()),
        ));
        (proj, first, second, app)
    }

    fn typ(app: &mut App, s: &str) {
        for c in s.chars() {
            handle_key(app, key(c));
        }
    }

    /// Tab, then the picker's query, then Enter: the editor's text after.
    fn complete(app: &mut App, typed: &str, query: &str) -> String {
        typ(app, typed);
        tab_key(app);
        assert!(
            matches!(app.overlay, Overlay::Fuzzy(_)),
            "no picker after {typed:?}"
        );
        typ(app, query);
        enter_key(app);
        match &app.overlay {
            Overlay::Edit(ed) => ed.text(),
            _ => panic!("expected to return to the editor"),
        }
    }

    #[test]
    fn code_completes_a_file_and_a_directory_from_git_ls_files() {
        let (_proj, _, _, mut app) = fixture();
        assert_eq!(
            complete(&mut app, "see code:", "main"),
            "see [src/main.rs](code:src/main.rs)"
        );
        let (_proj, _, _, mut app) = fixture();
        assert_eq!(
            complete(&mut app, "[x](code:src/t", ""),
            "[x](code:src/tui/"
        );
        // A directory as a link of its own.
        let (_proj, _, _, mut app) = fixture();
        assert_eq!(
            complete(&mut app, "code:", "src/tui/"),
            "[src/tui/](code:src/tui/)"
        );
    }

    #[test]
    fn code_rows_list_the_top_of_the_tree_first_and_are_gathered_once() {
        let (proj, _, _, app) = fixture();
        let rows = app.link_rows(&CompleteKind::Code).unwrap().unwrap();
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "README.md",
                "src/",
                "src/main.rs",
                "src/tui/",
                "src/tui/mod.rs"
            ]
        );
        // The rows are the checkout's tracked files: a new file is not one.
        std::fs::write(proj.join("untracked.rs"), "").unwrap();
        let rows = app.link_rows(&CompleteKind::Code).unwrap().unwrap();
        assert!(rows.iter().all(|r| r.name != "untracked.rs"));
    }

    #[test]
    fn commit_completes_with_the_yaks_recorded_commit_first() {
        let (_proj, first, second, mut app) = fixture();
        let rows = app.link_rows(&CompleteKind::Commit).unwrap().unwrap();
        assert_eq!(rows[0].dest, format!("commit:{first}"));
        assert!(
            rows[0]
                .detail
                .starts_with("recorded · 2026-09-09  Add main"),
            "{:?}",
            rows[0]
        );
        assert_eq!(rows[1].dest, format!("commit:{second}"));
        assert_eq!(rows.len(), 2, "a commit is listed once");
        assert_eq!(
            complete(&mut app, "commit:", "readme"),
            format!("[{}](commit:{second})", &second[..7])
        );
    }

    #[test]
    fn an_attachment_completes_as_a_link_with_an_encoded_destination() {
        let (_proj, _, _, mut app) = fixture();
        assert_eq!(
            complete(&mut app, "yak-1a2b/", "log"),
            "[a log.txt](yak-1a2b/a%20log.txt)"
        );
        let (_proj, _, _, mut app) = fixture();
        assert_eq!(
            complete(&mut app, "[x](yak-1a2b/sh", ""),
            "[x](yak-1a2b/shot.png"
        );
    }

    #[test]
    fn a_hash_completes_a_documents_headings_and_a_yaks_notes() {
        let (_proj, _, _, mut app) = fixture();
        assert_eq!(
            complete(&mut app, "[x](/doks/x.md#", "usage"),
            "[x](/doks/x.md#usage-notes"
        );
        // The anchor `yaks update --note` links (this fixture farm writes the
        // old note shape, so the timestamp itself).
        let (_proj, _, _, mut app) = fixture();
        assert_eq!(
            complete(&mut app, "[x](yak-1a2b#2026", ""),
            "[x](yak-1a2b#2026-09-10T11:00:00Z"
        );
    }

    #[test]
    fn nothing_to_offer_keeps_the_editor_and_says_why() {
        // A yak without attachments, and a farm that is no checkout.
        let mut app2 = fixture().3;
        typ(&mut app2, "yak-ffff/");
        tab_key(&mut app2);
        assert!(matches!(app2.overlay, Overlay::Edit(_)));
        assert_eq!(
            app2.notification.as_deref(),
            Some("nothing to complete after <id>/")
        );
        let (_p, farm) = temp_farm(&[]);
        let mut bare = App::with_farm(farm).unwrap();
        bare.overlay = Overlay::Edit(Editor::new(
            bare.editor_vim(),
            false,
            "Comment".into(),
            "",
            EditAction::Comment("yak-1a2b".into()),
        ));
        typ(&mut bare, "code:");
        tab_key(&mut bare);
        assert!(matches!(bare.overlay, Overlay::Edit(_)));
        assert!(bare.notification.is_some());
    }

    #[test]
    fn a_non_trigger_opens_no_picker() {
        for text in ["code", "commit", "see #1", "a/b", "yak-1a2b"] {
            let (_proj, _, _, mut app) = fixture();
            typ(&mut app, text);
            tab_key(&mut app);
            if text == "yak-1a2b" {
                continue; // a herd prefix: the yak picker, as before
            }
            assert!(matches!(app.overlay, Overlay::Edit(_)), "{text:?}");
        }
    }
}
