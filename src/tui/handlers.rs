//! `App`'s key handling, form commits, and overlay dispatch: `handle_create_key`,
//! `handle_drawer_key`, `handle_help_key`, `handle_cmdline_key`, the big
//! `handle_overlay_key` router, the `:`-command runners, `field_cancel`/
//! double-Esc, and the commit/resolve paths (`commit_*`, `apply_edit`,
//! `resolve_*`) — plus the top-level free `handle_key` dispatcher. Split out of
//! `tui.rs` (yaks-b1cc / b1cc/7). `use super::*` inherits `tui.rs`'s scope.

use super::keymap::Ctx;
use super::linenav::{LineNav, Viewport};
use super::*;
use crate::changeline::ChangeNote;

#[cfg(test)]
thread_local! {
    /// What `App::os_open` was handed on this thread (tests only): the opener
    /// itself is never launched under `cargo test`.
    pub(crate) static OS_OPENED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Largest attachment the in-TUI viewer shows; a bigger file opens externally.
const VIEW_MAX_BYTES: u64 = 1 << 20;

/// A text attachment open in the viewer (`DocView::Text`, yaks-699b): read once on open, a `.md`/`.markdown` file rendered by the
/// detail pane's markdown renderer and anything else shown verbatim, wrapped
/// to the pane. It navigates like the detail pane, by the same code
/// ([`LineNav`], yaks-84e0): line cursor, visual selection and yank, find,
/// Tab among links and Enter to follow one. `E` edits it in place (yaks-56c1:
/// [`App::open_attachment_edit`], saved by [`App::commit_attachment_edit`]);
/// `O` hands it to the OS opener.
///
/// The Doks tab (yaks-ebb2) opens farm doks and sources in the same viewer
/// ([`DocKind`]): a dok's frontmatter shows as field rows above its rendered
/// body, and a source likewise (its provenance, then its text).
pub(crate) struct AttachView {
    /// The link target as written (`<id>/<file>`), or a dok's farm-relative
    /// path, shown as the header.
    pub(crate) target: String,
    pub(crate) path: PathBuf,
    /// The file's whole text as read (a dok's frontmatter included).
    pub(crate) text: String,
    pub(crate) markdown: bool,
    /// What the file is: an attachment, a dok or a saved source.
    pub(crate) doc: DocKind,
    /// A farm file shown as it was at this farm commit (a pinned link,
    /// yaks-7395): read-only, so `E` refuses.
    pub(crate) rev: Option<String>,
    /// The line cursor, scroll, selection and find state.
    pub(crate) nav: LineNav,
    /// Content width at the last render, so key handling clamps the scroll
    /// to the rows actually on screen.
    pub(crate) width: Cell<u16>,
    /// The rows last built, reused until the width, the farm or the text
    /// changes ([`App::viewer_rows`], yaks-760a).
    pub(super) rows_cache: RefCell<Option<memo::ViewerRows>>,
    /// The directory of files that goes with a dok (its sibling directory) or
    /// a source (`files/`), when it has any: its label (`Attachments:`,
    /// `Files:`), its farm-relative path and its file count. The viewer shows
    /// it as a row that opens the directory view (yaks-3329).
    pub(crate) files: Option<(&'static str, String, usize)>,
    /// The line range a link named (`#L10-L14`, yaks-15dc), 1-based and
    /// inclusive of the whole file's lines (a dok's frontmatter counted), and
    /// whether the view shows only it (`w` toggles). `None` for a whole file.
    pub(crate) range: Option<((u32, u32), bool)>,
    /// The link into another farm this shows (yaks-38ed): read-only, and the
    /// one name history and the header keep. `None` for this farm's own.
    pub(crate) foreign: Option<crate::neighbors::Foreign>,
}

/// Add `how` to the tag of row `key` in a find-references list: a row that
/// refers twice is one row, its tags joined (`child, depends`).
fn push_backref_tag(
    only: &mut std::collections::BTreeMap<String, String>,
    key: String,
    how: String,
) {
    let tag = only.entry(key).or_default();
    if !tag.is_empty() {
        tag.push_str(", ");
    }
    tag.push_str(&how);
}

impl AttachView {
    /// Show only lines `a..=b` of the file (a range link, yaks-15dc); `w`
    /// widens to the whole file and back ([`AttachView::toggle_range`]).
    pub(crate) fn narrow(&mut self, a: u32, b: u32) {
        self.range = Some(((a, b), true));
        *self.rows_cache.borrow_mut() = None;
    }

    /// `w`: the whole file, or back to the range the link named. Returns
    /// whether there was a range to toggle.
    pub(crate) fn toggle_range(&mut self) -> bool {
        let Some((r, on)) = self.range else {
            return false;
        };
        self.range = Some((r, !on));
        *self.rows_cache.borrow_mut() = None;
        true
    }

    /// The range shown, when the view is narrowed.
    pub(crate) fn narrowed(&self) -> Option<(u32, u32)> {
        self.range.and_then(|(r, on)| on.then_some(r))
    }

    /// [`AttachView::row_line`] of each row.
    pub(crate) fn line_of_rows(&self, rows: &[detail::DLine]) -> Vec<Option<u32>> {
        rows.iter().map(|r| self.row_line(r)).collect()
    }

    /// The 1-based file line row `r` starts on: its source line (block 0),
    /// shifted past a dok's frontmatter. Code, plain text and markdown rows
    /// all record one; a dok's field rows do not.
    fn row_line(&self, r: &detail::DLine) -> Option<u32> {
        let (a, _) = r.src.filter(|s| s.block == 0)?.lines?;
        let body = self.blocks()[0];
        let front = self.text[..self.text.len() - body.len()].lines().count();
        Some((a + front + 1) as u32)
    }

    /// `rows` cut to the narrowed range: from the first row whose line is in
    /// it to the last, keeping wrapped continuations and blank rows between.
    fn cut_to_range(&self, rows: Vec<detail::DLine>) -> Vec<detail::DLine> {
        let Some((a, b)) = self.narrowed() else {
            return rows;
        };
        let lines = self.line_of_rows(&rows);
        // A markdown row's source span may start before `a` and cover it.
        let covers = |i: usize| {
            let start = lines[i];
            let end = rows[i]
                .src
                .filter(|s| s.block == 0)
                .and_then(|s| s.lines)
                .map(|(x, y)| start.unwrap_or(0) + (y - x) as u32);
            match (start, end) {
                (Some(s), Some(e)) => s <= b && e >= a,
                (Some(s), None) => (a..=b).contains(&s),
                _ => false,
            }
        };
        let first = (0..rows.len()).find(|&i| covers(i));
        let last = (0..rows.len()).rev().find(|&i| covers(i));
        let (Some(first), Some(mut last)) = (first, last) else {
            return rows;
        };
        // A row's wrapped continuations belong to it.
        while last + 1 < rows.len() && rows[last + 1].cont {
            last += 1;
        }
        rows.into_iter()
            .skip(first)
            .take(last + 1 - first)
            .collect()
    }

    /// Replace the file's text (a saved edit, or what changed on disk),
    /// dropping the rows built from the old one.
    pub(crate) fn set_text(&mut self, text: String) {
        self.text = text;
        *self.rows_cache.borrow_mut() = None;
    }

    /// The viewer for `found`, or `None` when it should open externally: an
    /// image, a file over [`VIEW_MAX_BYTES`], or one that is not UTF-8 text
    /// (invalid UTF-8, or a NUL byte).
    pub(crate) fn open(target: &str, found: &crate::attachments::FoundAttachment) -> Option<Self> {
        if crate::store::is_image_name(&found.name) {
            return None;
        }
        if std::fs::metadata(&found.path).ok()?.len() > VIEW_MAX_BYTES {
            return None;
        }
        let bytes = std::fs::read(&found.path).ok()?;
        Self::from_bytes(
            target,
            found.path.clone(),
            &found.name,
            bytes,
            DocKind::Attachment,
        )
    }

    /// The read-only viewer for member `name` of an archive (yaks-93ee),
    /// holding `bytes`: the same text rules as [`AttachView::open`]. `target`
    /// is the farm path through the archive (`<id>/code.zip/src/main.rs`),
    /// which is also what history and the take-out menu name it by; `path` is
    /// where the farm would have it, never read or written.
    pub(crate) fn member(target: &str, path: PathBuf, name: &str, bytes: Vec<u8>) -> Option<Self> {
        Self::from_bytes(target, path, name, bytes, DocKind::Member)
    }

    /// The viewer for file `name` whose content is `bytes`, or `None` when it
    /// should open externally: an image, or not UTF-8 text (invalid UTF-8, or
    /// a NUL byte). The caller has applied the size cap.
    fn from_bytes(
        target: &str,
        path: PathBuf,
        name: &str,
        bytes: Vec<u8>,
        doc: DocKind,
    ) -> Option<Self> {
        if crate::store::is_image_name(name) {
            return None;
        }
        let text = String::from_utf8(bytes).ok()?;
        if text.contains('\0') {
            return None;
        }
        let markdown = crate::links::is_markdown_name(name);
        Some(AttachView {
            target: target.to_string(),
            path,
            text,
            markdown,
            doc,
            rev: None,
            nav: LineNav::default(),
            width: Cell::new(0),
            rows_cache: RefCell::new(None),
            files: None,
            range: None,
            foreign: None,
        })
    }

    /// The viewer for farm file `rel` holding `text` (read from `path`, or
    /// from farm commit `rev`): a dok (`doks/...md`), a source's
    /// file (`sources/YYYY/MM/<name>.md`, yaks-e83f), or any other farm file,
    /// rendered when it is markdown.
    pub(crate) fn farm_doc(rel: &str, path: PathBuf, text: String, rev: Option<String>) -> Self {
        // The registry's kind by its path (a dok of `type: release` is a
        // release), the rule every other reader of the farm uses.
        let dok = crate::doks::is_dok_path(rel).then(|| crate::doks::Dok::parse(rel, &text));
        // Another farm's yak is opened as its file (yaks-38ed): a yak by its
        // path, with its note log.
        let yak = matches!(crate::layout::yak_path_parts(rel), Some((_, None)))
            .then_some(&crate::kinds::YAK);
        let doc = DocKind::Farm(crate::kinds::of_path(rel, dok.as_ref()).or(yak));
        let markdown = crate::links::is_markdown_name(rel);
        AttachView {
            target: rel.to_string(),
            path,
            text,
            markdown,
            doc,
            rev,
            nav: LineNav::default(),
            width: Cell::new(0),
            rows_cache: RefCell::new(None),
            files: None,
            range: None,
            foreign: None,
        }
    }

    /// The viewer for code file `rel` of the checkout (at commit `rev` when
    /// pinned), read from `path`. `text` is the file's text, or `Err` the
    /// one line to show in its place ([`DocKind::Code`]). `marked` is the
    /// line range the link named. The target is `code:<rel>`, which is how
    /// the history and the take-out menu tell it from a farm file.
    pub(crate) fn code(
        rel: &str,
        path: PathBuf,
        text: Result<String, String>,
        rev: Option<String>,
        marked: Option<(u32, u32)>,
    ) -> Self {
        let (text, error) = match text {
            Ok(t) => (t, None),
            Err(e) => (String::new(), Some(e)),
        };
        // A markdown file of the checkout reads rendered, as a dok or a
        // markdown attachment does (yaks-9f55); it stays read-only.
        let markdown = crate::links::is_markdown_name(rel);
        AttachView {
            target: format!("code:{rel}"),
            path,
            text,
            markdown,
            doc: DocKind::Code {
                lang: super::syntax::Lang::from_path(rel),
                marked,
                error,
            },
            rev,
            nav: LineNav::default(),
            width: Cell::new(0),
            rows_cache: RefCell::new(None),
            files: None,
            range: None,
            foreign: None,
        }
    }

    /// The repository path of a code file's viewer (`None` for any other).
    pub(crate) fn code_rel(&self) -> Option<&str> {
        match self.doc {
            DocKind::Code { .. } => self.target.strip_prefix("code:"),
            _ => None,
        }
    }

    /// The 1-based line of the file the cursor is on, for `e` in the take-out
    /// menu to open the editor at: a code or plain text file's line, a
    /// markdown file's line of the row's source (a dok's frontmatter counted).
    /// `None` when the cursor is on nothing with a line of its own.
    pub(crate) fn source_line(&self, rows: &[detail::DLine]) -> Option<u32> {
        if matches!(self.doc, DocKind::Code { error: Some(_), .. }) {
            return None;
        }
        self.row_line(rows.get(self.nav.line)?)
    }

    /// The document links in it are written from: an attachment of its yak
    /// (`target` is `<id>/<file>`), or the farm file at its path, so a
    /// relative link means what [`crate::links::parse`] says it means there.
    pub(crate) fn from(&self) -> crate::links::From<'_> {
        match self.doc {
            DocKind::Attachment => match self
                .target
                .strip_prefix(".yaks/")
                .unwrap_or(&self.target)
                .split_once('/')
            {
                Some((id, _)) => crate::links::From::Attachment(id),
                None => crate::links::From::Yak,
            },
            _ => crate::links::From::Dok(&self.target),
        }
    }

    /// What `y` copies with no selection (yaks-a036), as the yak pane copies
    /// its yak's id: the attachment's `<id>/<file>` link, or the farm path the
    /// Doks list copies for the same row (a source by its directory).
    pub(crate) fn copy_path(&self) -> &str {
        match self.doc {
            DocKind::Attachment => self.target.strip_prefix(".yaks/").unwrap_or(&self.target),
            DocKind::Farm(_) | DocKind::Member => &self.target,
            DocKind::Code { .. } => self.code_rel().unwrap_or(&self.target),
        }
    }

    /// The header's kind label: `markdown`/`text` for an attachment, the
    /// dok's kind (`topic`, ...), or `source`.
    pub(crate) fn kind_label(&self) -> String {
        match &self.doc {
            DocKind::Attachment | DocKind::Farm(None) | DocKind::Member if self.markdown => {
                "markdown".into()
            }
            DocKind::Attachment | DocKind::Farm(None) | DocKind::Member => "text".into(),
            DocKind::Farm(Some(k)) if *k == &crate::kinds::SOURCE => "source".into(),
            DocKind::Farm(Some(k)) if *k == &crate::kinds::YAK => "yak".into(),
            DocKind::Farm(Some(_)) => crate::doks::Dok::parse(&self.target, &self.text).kind(),
            DocKind::Code { .. } if self.markdown => "markdown".into(),
            DocKind::Code { .. } => "code".into(),
        }
    }

    /// The markdown each rendered block comes from, indexed like
    /// [`detail::Src::block`]: the file (an attachment), or the body below
    /// the frontmatter (a dok, a source).
    pub(crate) fn blocks(&self) -> Vec<&str> {
        match &self.doc {
            DocKind::Attachment | DocKind::Farm(None) | DocKind::Member | DocKind::Code { .. } => {
                vec![self.text.as_str()]
            }
            DocKind::Farm(Some(_)) => vec![self.body()],
        }
    }

    /// Whether the document's kind has a note log ([`crate::kinds::Cap::Notes`]):
    /// its body is a description followed by notes, shown and added to as a
    /// yak's are.
    pub(crate) fn has_notes(&self) -> bool {
        self.doc
            .kind()
            .is_some_and(|k| k.has(crate::kinds::Cap::Notes))
    }

    /// The text of each content block, indexed like [`detail::Src::block`]:
    /// [`AttachView::blocks`] for a document with no notes, else the
    /// description and then each note's text ([`content::parse`]). What a
    /// yank copies from.
    pub(crate) fn block_texts(&self) -> Vec<String> {
        if self.has_notes() {
            content::parse(self.body())
                .into_iter()
                .map(|b| b.text)
                .collect()
        } else {
            self.blocks().into_iter().map(String::from).collect()
        }
    }

    /// The text below the frontmatter (all of it when there is none).
    pub(crate) fn body(&self) -> &str {
        crate::store::split_frontmatter(&self.text).map_or(self.text.as_str(), |(_, b)| b)
    }

    /// The content laid out to `width` as detail rows: markdown through
    /// [`detail::md_rows`] (so it looks as it would in a yak's body, inline
    /// images included, yaks-91d9), plain
    /// text one row per line, soft-wrapped by [`detail::wrap`]. A markdown
    /// row records its source lines (as block 0), so yank copies the source,
    /// a footnote reference finds its definition, and a code block or table
    /// scrolls sideways, as in the detail pane.
    ///
    /// A dok or source starts with its frontmatter as `key  value` field
    /// rows and a blank row, then its body.
    pub(crate) fn rows(
        &self,
        width: u16,
        known: &HashSet<&str>,
        images: Option<&detail::ImageEnv>,
        clock: &super::when::Clock,
        farm: Option<&crate::farm::Farm>,
    ) -> Vec<detail::DLine> {
        let all = self.all_rows(width, known, images, clock, farm);
        self.cut_to_range(all)
    }

    /// [`AttachView::rows`] before a range cut: the whole file.
    fn all_rows(
        &self,
        width: u16,
        known: &HashSet<&str>,
        images: Option<&detail::ImageEnv>,
        clock: &super::when::Clock,
        farm: Option<&crate::farm::Farm>,
    ) -> Vec<detail::DLine> {
        let width = width.max(1) as usize;
        let row = |text: String, md, links, nowrap, src| detail::DLine {
            text,
            kind: detail::Kind::Body,
            links,
            md,
            cont: false,
            src,
            nowrap,
            image: None,
        };
        // A pinned (`@<sha>`) document is not today's file: its images are
        // drawn as they were at its commit, not as the disk has them. A code
        // file's rev is a commit of the code repository, not of the farm
        // its links read, so it draws none.
        let images = match (&self.doc, &self.rev) {
            (DocKind::Code { .. }, Some(_)) => None,
            (_, rev) => images.map(|e| detail::ImageEnv {
                rev: rev.as_deref(),
                ..*e
            }),
        };
        let images = images.as_ref();
        let md_rows = |text: &str, block: usize| -> Vec<detail::DLine> {
            detail::md_rows(text, width, known, self.from(), block, images)
        };
        if let DocKind::Code {
            lang,
            marked,
            error,
        } = &self.doc
        {
            if !self.markdown || error.is_some() {
                return code_rows(&self.text, *lang, *marked, error.as_deref(), width);
            }
        }
        if self.doc.kind().is_some() {
            let blocks = self.blocks();
            let mut out = crate::store::split_frontmatter(&self.text)
                .map(|(front, _)| {
                    let fields = crate::fields::Fields::parse(front);
                    // The link-typed fields (`sources:`, `part_of:`, ...) draw as
                    // the titles of what they name, the stored paths unchanged.
                    let kind = fields
                        .get("type")
                        .and_then(|v| v.as_str().map(String::from))
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "note".to_string());
                    let keys = farm.map(|f| f.link_keys(&kind)).unwrap_or_default();
                    let title = |l: &crate::links::Link| {
                        farm.map_or(crate::links::Titled::Plain, |f| f.link_title(l))
                    };
                    detail::field_rows(
                        &fields,
                        Some(&detail::FieldLinks {
                            keys: &keys,
                            known,
                            title: &title,
                        }),
                    )
                })
                .unwrap_or_default();
            if let Some((label, rel, n)) = &self.files {
                let target = detail::Target::Farm {
                    path: format!("{rel}/"),
                    rev: None,
                    anchor: None,
                };
                out.push(super::dirview::files_row(label, target, *n));
            }
            if !out.is_empty() {
                out.push(plain_row(String::new(), detail::Kind::Empty));
            }
            out = detail::wrap(out, width);
            if self.has_notes() {
                // The kind has a note log (a dok): the text before the notes,
                // then each note under a header row, as a yak's pane shows its
                // own (`detail::note_rows`).
                out.extend(detail::note_rows(blocks[0], clock, width, |text, block| {
                    md_rows(text, block)
                }));
            } else {
                out.extend(md_rows(blocks[0], 0));
            }
            out
        } else if self.markdown {
            md_rows(&self.text, 0)
        } else {
            // Each row records its file line (block 0), as a code row does,
            // so a line anchor, a range cut and `e` at the line read one rule
            // (`AttachView::row_lines`).
            let lines = self
                .text
                .lines()
                .enumerate()
                .map(|(i, l)| {
                    let src = detail::Src {
                        block: 0,
                        lines: Some((i, i)),
                    };
                    row(l.replace('\t', "    "), vec![], vec![], None, Some(src))
                })
                .collect();
            detail::wrap(lines, width)
        }
    }
}

/// What a viewer shows: a yak attachment, a farm file, or a file of the code
/// checkout.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DocKind {
    Attachment,
    /// A file of the farm by its path, with the registry's kind of it
    /// ([`crate::kinds::of_path`]): a dok, a session note, a release or a
    /// saved source (its file, provenance above its text) show their
    /// frontmatter as field rows above the body; `None` is any other farm
    /// file (a file beside a source, an image's sibling note, ...).
    Farm(Option<&'static crate::kinds::Kind>),
    /// A file inside an archive attachment (yaks-93ee), read-only: `E`
    /// refuses, as for a pinned dok. Its `target` is the farm path through
    /// the archive.
    Member,
    /// A `code:` file of the code checkout (yaks-c3d0), read-only: shown with
    /// line numbers, coloured by its extension (`lang`), the lines the link
    /// named (`marked`) in the gutter's accent. `error` is why there is no
    /// text (a commit this checkout lacks, a missing file): the viewer then
    /// shows that one line instead of the file.
    Code {
        lang: Option<super::syntax::Lang>,
        marked: Option<(u32, u32)>,
        error: Option<String>,
    },
}

impl DocKind {
    /// The registry's kind of a farm document; `None` for anything else.
    pub(crate) fn kind(&self) -> Option<&'static crate::kinds::Kind> {
        match self {
            DocKind::Farm(k) => *k,
            _ => None,
        }
    }
}

/// A code file as rows: a line-number gutter that stays put when a long line
/// scrolls sideways (a no-wrap block, so `h`/`l` work as in a code fence),
/// the text coloured by `lang` ([`super::syntax`], the highlighter the
/// markdown code blocks use; none: uncoloured), and the gutter of the lines
/// `marked` in an accent. Every row records its source line (block 0), so a
/// yank copies the file's own text and `#L12` lands on row 11. `error` is the
/// one row shown instead of a file that could not be read.
fn code_rows(
    text: &str,
    lang: Option<super::syntax::Lang>,
    marked: Option<(u32, u32)>,
    error: Option<&str>,
    width: usize,
) -> Vec<detail::DLine> {
    use super::markdown::MdSpan;
    let mut out = Vec::new();
    let mut row = |text: String, md: Vec<MdSpan>, i: usize, gutter: Option<usize>| {
        out.push(detail::DLine {
            text,
            kind: detail::Kind::Body,
            links: vec![],
            md,
            cont: false,
            src: gutter.map(|_| detail::Src {
                block: 0,
                lines: Some((i, i)),
            }),
            nowrap: gutter.map(|gutter| super::mdrender::NoWrap { id: 0, gutter }),
            image: None,
        });
    };
    if let Some(e) = error {
        let msg = detail::DLine {
            text: e.to_string(),
            kind: detail::Kind::Body,
            links: vec![],
            md: vec![MdSpan {
                start: 0,
                len: e.chars().count(),
                style: ratatui::style::Style::new().fg(ratatui::style::Color::Yellow),
            }],
            cont: false,
            src: None,
            nowrap: None,
            image: None,
        };
        return detail::wrap(vec![msg], width);
    }
    if text.is_empty() {
        row("(empty file)".into(), vec![], 0, None);
        return out;
    }
    let count = text.lines().count();
    let digits = count.to_string().len();
    let gutter = digits + 3;
    let mut state = super::syntax::State::default();
    for (i, l) in text.lines().enumerate() {
        let n = i as u32 + 1;
        let shown = l.replace('\t', "    ");
        let chars: Vec<char> = shown.chars().collect();
        let on = marked.is_some_and(|(a, b)| a <= n && n <= b);
        let mut md = vec![MdSpan {
            start: 0,
            len: gutter,
            style: if on {
                super::palette::line_mark()
            } else {
                super::palette::line_number()
            },
        }];
        if let Some(lang) = lang {
            let base = ratatui::style::Style::new();
            for run in super::syntax::highlight(lang, &mut state, &chars, base) {
                if run.style != base {
                    md.push(MdSpan {
                        start: gutter + run.start,
                        len: run.len,
                        style: run.style,
                    });
                }
            }
        }
        row(
            format!("{n:>digits$} \u{2502} {shown}"),
            md,
            i,
            Some(gutter),
        );
    }
    out
}

fn plain_row(text: String, kind: detail::Kind) -> detail::DLine {
    detail::DLine {
        text,
        kind,
        links: vec![],
        md: vec![],
        cont: false,
        src: None,
        nowrap: None,
        image: None,
    }
}

/// Whether cancelling editor `ed` would lose work: an attachment edit when its
/// text differs from the file as opened; otherwise a non-empty multi-line
/// editor (single-line fields never ask).
fn edit_is_dirty(ed: &Editor) -> bool {
    match &ed.action {
        EditAction::EditAttachment(v, _) => ed.text() != v.text,
        _ => !ed.single_line && !ed.text().trim().is_empty(),
    }
}

/// What one key did to an embedded multi-line or single-line editor overlay
/// (`Overlay::Edit`, `Overlay::BlockEdit`): the shared key routing, decided in
/// one place so the two editors cannot drift.
pub(crate) enum EditKey {
    Commit,
    Cancel,
    /// Open the completer (a yak id or a dok link) for this context.
    Complete(Completion),
    /// Vim `:` in Normal mode.
    Cmdline,
    /// Handed to edtui (or nothing to do).
    Handled,
}

/// Route key `k` for editor `ed`: Ctrl-S (or Enter in a single-line field)
/// commits, Ctrl-C / a double-Esc (or Esc in a single-line emacs field)
/// cancels, Tab after a link form's prefix ([`LINK_FORMS`]) completes, `:` in vim Normal opens
/// the command line, and everything else flows to edtui.
pub(crate) fn editor_key(
    ed: &mut Editor,
    k: KeyEvent,
    double_esc: bool,
    scope: &LinkScope,
) -> EditKey {
    let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
    let commit =
        (ctrl && k.code == KeyCode::Char('s')) || (ed.single_line && k.code == KeyCode::Enter);
    // `:` in a multiline editor's Normal mode opens the command line.
    let open_cmd = !ed.single_line
        && ed.vim
        && k.code == KeyCode::Char(':')
        && ed.state.borrow().mode == EditorMode::Normal;
    // A single-line field is fully modal in vim: a lone Esc only drops to
    // Normal (handed to edtui) and never cancels, so the whole normal-mode
    // keymap (b/w/0/$/dd/x/yy/p/...) is reachable. Cancel is Ctrl-C or a rapid
    // double-Esc; emacs keeps plain single-Esc-cancels. In a multiline editor
    // a lone Esc always just drops to Normal, so double-Esc is the only Esc-way
    // out.
    let esc_cancels = ed.single_line && k.code == KeyCode::Esc && !ed.vim;
    let cancel = (ctrl && k.code == KeyCode::Char('c')) || esc_cancels || double_esc;
    // Tab opens the completer when the cursor is after a link form's prefix (a
    // partial tag in the `T` field); otherwise it falls through as a normal
    // editor key.
    let complete = if k.code == KeyCode::Tab {
        if matches!(ed.action, EditAction::Labels(_)) {
            // The `T` field holds tags, not markdown: a tag completes, and a
            // `<prefix>-…` tag is a tag, not a yak ref.
            tag_completion(&ed.state)
        } else {
            completion_context(&ed.state, scope)
        }
    } else {
        None
    };
    if commit {
        EditKey::Commit
    } else if let Some(c) = complete {
        EditKey::Complete(c)
    } else if open_cmd {
        EditKey::Cmdline
    } else if cancel {
        EditKey::Cancel
    } else {
        ed.handler.on_key_event(k, &mut ed.state.borrow_mut());
        EditKey::Handled
    }
}

/// The form's schedule edits as farm field edits: a set value, or a clear.
fn schedule_fields(
    edits: Vec<(&'static str, Option<String>)>,
) -> Vec<(String, crate::fields::Value)> {
    edits
        .into_iter()
        .map(|(k, v)| {
            let v = match v {
                Some(text) => crate::fields::Value::Plain(text),
                None => crate::fields::Value::Null,
            };
            (k.to_string(), v)
        })
        .collect()
}

impl App {
    pub(crate) fn handle_create_key(&mut self, k: KeyEvent, double_esc: bool) {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let vim = self.editor_vim();
        let (is_content, is_line_text) = match &self.overlay {
            Overlay::Create(f) => (f.is_content_row(), f.is_line_text_row()),
            _ => return,
        };
        // Ctrl-R on a form restored from a draft: back to the yak as it is.
        if self.is_draft_revert(&k) {
            self.revert_form_draft();
            return;
        }
        // Commit (Ctrl-S) / cancel (Ctrl-C, or Esc outside a content block —
        // inside one Esc belongs to the editor, e.g. vim normal mode).
        if ctrl && k.code == KeyCode::Char('s') {
            let has_title =
                matches!(&self.overlay, Overlay::Create(f) if !f.title_text().is_empty());
            // A schedule field that does not read keeps the form open and says
            // why, rather than losing what was typed.
            let problem = match &self.overlay {
                Overlay::Create(f) => f.problem(self.clock.today()),
                _ => None,
            };
            if let Some(why) = problem {
                self.notification = Some(why);
                return;
            }
            if has_title {
                self.commit_form();
            }
            return;
        }
        // In vim every field is modal: a lone Esc drops the focused field to
        // Normal (or is a no-op on chip rows) and never cancels the form — use
        // Ctrl-C or a rapid double-Esc. Emacs keeps single-Esc-cancels on the
        // non-content rows.
        let esc_cancels = k.code == KeyCode::Esc && !vim && !is_content;
        if (ctrl && k.code == KeyCode::Char('c')) || double_esc || esc_cancels {
            let (editing, dirty) = match &self.overlay {
                Overlay::Create(f) => (f.is_editing(), self.form_is_dirty(f)),
                _ => (false, false),
            };
            let msg = if editing {
                "edit cancelled"
            } else {
                "create cancelled"
            };
            self.request_cancel(dirty, msg);
            return;
        }
        // Row navigation: Tab / Shift-Tab / Ctrl-N / Ctrl-P always move rows.
        // On chip rows j/k also navigate; on single-line text rows Up/Down do;
        // content blocks keep Up/Down for their own cursor.
        let is_chip = !is_content && !is_line_text;
        // In Normal mode a single-line field's j/k are free (no vertical motion
        // within one line), so they move between rows like Tab does on chips.
        let line_normal = is_line_text
            && matches!(&self.overlay, Overlay::Create(f)
                if f.line_editor().is_some_and(|e| e.borrow().mode == EditorMode::Normal));
        // Tab on a partial tag in the tags field opens the tag picker; with
        // nothing typed since the last comma or space it moves on as usual.
        if k.code == KeyCode::Tab {
            let complete = match &self.overlay {
                Overlay::Create(f) if f.is_tags_row() => tag_completion(&f.tags),
                _ => None,
            };
            if let Some(c) = complete {
                self.open_ref_picker(&c);
                return;
            }
        }
        // Tab/BackTab move fields on chip + single-line rows, but inside a
        // content block they're normal editor keys (Ctrl-N/P still navigate).
        let nav_down = (matches!(k.code, KeyCode::Tab) && !is_content)
            || (ctrl && k.code == KeyCode::Char('n'))
            || (is_line_text && k.code == KeyCode::Down)
            || (line_normal && k.code == KeyCode::Char('j'))
            || (is_chip && (k.code == KeyCode::Down || (vim && k.code == KeyCode::Char('j'))));
        // BackTab (shift-tab) focuses the previous field on *every* row —
        // including content blocks, where forwarding it to edtui would panic
        // (`KeyCode::from` is `unimplemented!` for BackTab). It mirrors Tab's
        // focus-next, so it's field navigation even inside a content block.
        let nav_up = matches!(k.code, KeyCode::BackTab)
            || (ctrl && k.code == KeyCode::Char('p'))
            || (is_line_text && k.code == KeyCode::Up)
            || (line_normal && k.code == KeyCode::Char('k'))
            || (is_chip && (k.code == KeyCode::Up || (vim && k.code == KeyCode::Char('k'))));
        if nav_down || nav_up {
            // Carry Normal across a j/k field-nav so it keeps moving instead of
            // dropping back to Insert (typing) on the next single-line row.
            let carry = line_normal && matches!(k.code, KeyCode::Char('j') | KeyCode::Char('k'));
            if let Overlay::Create(f) = &mut self.overlay {
                let n = f.row_count();
                f.row = if nav_down {
                    (f.row + 1) % n
                } else {
                    (f.row + n - 1) % n
                };
                if carry {
                    if let Some(e) = f.line_editor() {
                        e.borrow_mut().mode = EditorMode::Normal;
                    }
                }
            }
            return;
        }
        // Enter on a single-line/chip row advances to the next row; in a content
        // block it inserts a newline (handled by the editor below).
        if k.code == KeyCode::Enter && !is_content {
            if let Overlay::Create(f) = &mut self.overlay {
                let n = f.row_count();
                f.row = (f.row + 1) % n;
            }
            return;
        }
        if is_content {
            // `:` in a content block's Normal mode opens the command line.
            let open_cmd = vim
                && k.code == KeyCode::Char(':')
                && matches!(&self.overlay, Overlay::Create(f)
                    if f.description_editor()
                        .is_some_and(|e| e.borrow().mode == EditorMode::Normal));
            if open_cmd {
                self.cmdline = Some(String::new());
                return;
            }
            // Tab opens the ref completer when the cursor is after a link prefix
            // context; otherwise Tab is a normal editor key here.
            let complete = if k.code == KeyCode::Tab {
                match &self.overlay {
                    Overlay::Create(f) => f
                        .description_editor()
                        .and_then(|e| completion_context(e, &self.link_scope())),
                    _ => None,
                }
            } else {
                None
            };
            if let Some(c) = complete {
                self.open_ref_picker(&c);
                return;
            }
            // Never hand edtui a key it can't convert (it would panic).
            if edtui_can_handle(k.code) {
                if let Overlay::Create(f) = &mut self.overlay {
                    f.handler.on_key_event(k, &mut f.description.borrow_mut());
                }
            }
            return;
        }
        if is_line_text {
            // Same guard: drop keys edtui can't handle rather than panic.
            if edtui_can_handle(k.code) {
                if let Overlay::Create(f) = &mut self.overlay {
                    match f.row {
                        0 => f.handler.on_key_event(k, &mut f.title.borrow_mut()),
                        3 => f.handler.on_key_event(k, &mut f.tags.borrow_mut()),
                        4 => f.handler.on_key_event(k, &mut f.source.borrow_mut()),
                        5 => f.handler.on_key_event(k, &mut f.due.borrow_mut()),
                        6 => f.handler.on_key_event(k, &mut f.every.borrow_mut()),
                        _ => {}
                    }
                }
            }
            return;
        }
        // Chip rows: left/right (h/l) move the single-select cursor = value.
        if let Overlay::Create(f) = &mut self.overlay {
            match k.code {
                KeyCode::Left => f.move_chip(-1),
                KeyCode::Right => f.move_chip(1),
                KeyCode::Char('h') if vim => f.move_chip(-1),
                KeyCode::Char('l') if vim => f.move_chip(1),
                _ => {}
            }
        }
    }

    pub(crate) fn commit_form(&mut self) {
        let editing = matches!(&self.overlay, Overlay::Create(f) if f.is_editing());
        let backup = self.draft_of(&self.overlay);
        let saved = if editing {
            self.commit_edit_form()
        } else {
            self.commit_create()
        };
        // A saved form's draft is spent; a save that was refused closed the
        // form all the same, so what was typed becomes the draft (yaks-683f).
        let Some(d) = backup else { return };
        if saved {
            self.delete_draft(&d.key);
        } else if !matches!(self.overlay, Overlay::Create(_)) {
            self.save_draft(&d);
        }
    }

    /// Create the yak from the form; whether it was created.
    pub(crate) fn commit_create(&mut self) -> bool {
        let new = match std::mem::replace(&mut self.overlay, Overlay::None) {
            Overlay::Create(f) => NewTask {
                title: f.title_text(),
                prefix: f.target_herd(),
                kind: Some(TYPE_CHOICES[f.kind_idx].to_string()),
                priority: Some(PRI_CHOICES[f.pri_idx]),
                parent: f.parent.clone(),
                tags: f.tags_vec(),
                depends_on: vec![],
                source: Some(f.source_text()).filter(|s| !s.is_empty()),
                key: None,
                prs: vec![],
                description: f.body_opt(),
                verify: None,
                fields: schedule_fields(f.schedule_edits(None, self.clock.today())),
            },
            other => {
                self.overlay = other;
                return false;
            }
        };
        let Some(h) = &self.farm else { return false };
        match h.create(new) {
            Ok(CreateOutcome::Created(t)) => {
                let id = t.id.clone();
                self.apply_yaks([id.as_str()], crate::tui::refresh::Keep::Clamp);
                self.select_id(&id);
                self.notification = Some(format!("created {id}"));
                return true;
            }
            // Only `NewTask::key` finds an existing yak, and the form sets none.
            Ok(CreateOutcome::Exists(t)) => {
                self.notification = Some(format!("{} already exists", t.id))
            }
            Ok(CreateOutcome::ParentNotFound(p)) => {
                self.notification = Some(format!("parent {p} not found"))
            }
            Ok(CreateOutcome::ParentFinished(msg)) => {
                self.notification = Some(format!("error: {msg}"))
            }
            // The create form has no prefix field yet, so this is unreachable in
            // practice; surface it as a notification rather than panicking.
            Ok(CreateOutcome::InvalidPrefix(p)) => {
                self.notification = Some(format!("invalid prefix {p:?}"))
            }
            Err(e) => self.notification = Some(format!("error: {e}")),
        }
        false
    }

    /// Commit an edit: diff the form against the current task so unchanged
    /// fields don't rewrite the file or bump `updated`. Whether the yak was
    /// saved (no change to save counts).
    pub(crate) fn commit_edit_form(&mut self) -> bool {
        let Overlay::Create(f) = std::mem::replace(&mut self.overlay, Overlay::None) else {
            return false;
        };
        let Some(id) = f.edit_id.clone() else {
            return false;
        };
        let Some(cur) = self.task(&id).cloned() else {
            self.notification = Some(format!("{id} not found"));
            return false;
        };
        let title = f.title_text();
        let kind = TYPE_CHOICES[f.kind_idx].to_string();
        let priority = PRI_CHOICES[f.pri_idx];
        let new_tags = f.tags_vec();
        let mut edit = TaskEdit::default();
        if title != cur.title {
            edit.title = Some(title);
        }
        if kind != cur.kind {
            edit.kind = Some(kind);
        }
        if priority != cur.priority {
            edit.priority = Some(priority);
        }
        // Source: empty clears it (farm `update` treats "" as clear).
        let source = f.source_text();
        if source != cur.source.clone().unwrap_or_default() {
            edit.source = Some(source);
        }
        if let Some((add, remove)) = crate::model::tag_edit(&cur.tags, &new_tags) {
            edit.add_tags = add;
            edit.remove_tags = remove;
        }
        edit.fields = schedule_fields(f.schedule_edits(Some(&cur), self.clock.today()));
        // A changed description goes in the same `update` as the header
        // fields (one farm lock), written against the body the form was
        // opened on: the farm keeps comments appended since and refuses
        // anything else, so it never overwrites a description it has not shown.
        if let Some(body) = f.changed_body() {
            edit.description = Some(body);
            edit.base = Some(f.seed_body.clone());
        }
        // A herd change from the edit form's chip row is an id-prefix rename
        // (tail preserved), folded into this same commit (yaks-71d1). Detect it
        // against the yak's current prefix.
        let new_id = f.target_herd().and_then(|nh| {
            id.split_once('-')
                .and_then(|(cur, tail)| (cur != nh).then(|| format!("{nh}-{tail}")))
        });
        let typed = f.description_text();
        let Some(new_id) = new_id else {
            let outcome = self.apply_edit(&id, edit, format!("{id} updated"));
            if outcome == Some(UpdateOutcome::Conflict) {
                self.keep_unsaved_description(&id, &typed);
            }
            return matches!(
                outcome,
                Some(UpdateOutcome::Updated | UpdateOutcome::NoChanges)
            );
        };
        // Field edits land on the current id first, then the prefix rename moves
        // the (now-updated) file. Two farm calls, each in its own borrow scope.
        match &self.farm {
            Some(h) => match h.update(&id, edit) {
                Ok(UpdateOutcome::Conflict) => {
                    self.apply_write(crate::tui::refresh::Keep::Selection);
                    self.keep_unsaved_description(&id, &typed);
                    return false;
                }
                Ok(_) => {}
                Err(e) => {
                    self.notification = Some(format!("error: {e}"));
                    return false;
                }
            },
            None => return false,
        }
        let outcome = match &self.farm {
            Some(h) => h.rename(&id, &new_id, false),
            None => return false,
        };
        match outcome {
            Ok(RenameOutcome::Done(_)) => {
                self.apply_write(crate::tui::refresh::Keep::Clamp);
                self.select_id(&new_id);
                let herd = new_id.split_once('-').map(|(p, _)| p).unwrap_or(&new_id);
                self.notification = Some(format!("{id} updated, moved to {herd}"));
                return true;
            }
            Ok(RenameOutcome::Collision(t)) => {
                self.apply_write(crate::tui::refresh::Keep::Selection);
                self.notification = Some(format!("{t} already exists"));
            }
            Ok(RenameOutcome::NotFound(t)) => {
                self.apply_write(crate::tui::refresh::Keep::Selection);
                self.notification = Some(format!("{t} not found"));
            }
            Ok(RenameOutcome::Invalid(t)) => {
                self.apply_write(crate::tui::refresh::Keep::Selection);
                self.notification = Some(format!("invalid id {t}"));
            }
            Ok(RenameOutcome::NothingToRename) => {
                self.apply_write(crate::tui::refresh::Keep::Selection);
                self.notification = Some(format!("{id} updated"));
                return true;
            }
            Err(e) => self.notification = Some(format!("error: {e}")),
        }
        false
    }

    /// A form save whose description conflicted wrote nothing (the form is
    /// closed, as after any save): put the typed text on the clipboard so it
    /// is not lost, and say so.
    fn keep_unsaved_description(&mut self, id: &str, typed: &str) {
        let copied = !typed.trim().is_empty() && crate::clipboard::copy_text(typed);
        self.notification = Some(format!(
            "{id} changed on disk; not saved{}",
            if copied {
                ", your description is on the clipboard"
            } else {
                ""
            }
        ));
    }

    pub(crate) fn open_dep_picker(&mut self) {
        let Some(id) = self.selected_id() else { return };
        let mut exclude: HashSet<String> = HashSet::new();
        exclude.insert(id.clone());
        if let Some(t) = self.task(&id) {
            for d in &t.depends_on {
                exclude.insert(d.clone());
            }
        }
        // Exclude any task that already reaches `id`, which would form a cycle.
        for t in &self.all {
            if t.id != id && filter::depends_on_transitively(&self.all, &t.id, &id) {
                exclude.insert(t.id.clone());
            }
        }
        self.overlay = Overlay::Fuzzy(FuzzyPick::new(
            self.editor_vim(),
            format!("Add dependency to {id}"),
            exclude,
            false,
            FuzzyAction::AddDep(id),
        ));
    }

    /// `#` — go to anything by id, path, name or title: the one picker over
    /// yaks, doks, sources, session notes, their attachments and directories,
    /// and sheds; Enter opens the pick in the pane through the link opener
    /// (a shed as the Sheds tab does), with o/i history (yaks-63f3, yaks-958d,
    /// yaks-1b9e).
    pub(crate) fn open_goto_picker(&mut self) {
        self.ensure_doks_loaded();
        let mut fp = FuzzyPick::new(
            self.editor_vim(),
            "Go to".into(),
            HashSet::new(),
            false,
            FuzzyAction::Goto,
        );
        fp.files = goto_files(self);
        self.overlay = Overlay::Fuzzy(fp);
    }

    /// Show shed `name` in the pane as its row on the Sheds tab does: a jump
    /// (`o` comes back).
    fn goto_shed(&mut self, name: &str) {
        let Some(view) = self.views.iter().position(|v| v.key == view::SHEDS_KEY) else {
            self.notification = Some(format!("{name}: no Sheds view"));
            return;
        };
        let mut found = false;
        self.jump(|app| {
            app.set_view(view);
            let at = app
                .rows()
                .iter()
                .position(|r| matches!(r.item, tree::Item::Shed(s) if s.name == name));
            if let Some(at) = at {
                app.cursor = at;
                app.focus = Focus::Detail;
                app.pane_yak = None;
                app.detail.to_top();
                found = true;
            }
        });
        self.notification = Some(if found {
            format!("\u{2192} {name}")
        } else {
            format!("{name}: not in the Sheds view (a search hides it?)")
        });
    }

    /// The picker's documents: read the farm's doks, sources and sessions if
    /// the Doks tab has not yet.
    fn ensure_doks_loaded(&mut self) {
        if self.doks.entries.is_none() {
            self.reload_doks();
        }
    }

    /// `B` — find references, the one affordance for every farm document
    /// (`yaks refs <id|path> --incoming`): the fuzzy picker over what points
    /// AT the subject, each row tagged with how; Enter goes to it like `#`
    /// does (a yak in its pane, a document in the viewer).
    ///
    /// The subject is the yak under the cursor or in the pane (answered by
    /// [`crate::farm::Farm::backrefs`]: the yaks, doks and session notes that
    /// refer to it), else the document row under the cursor, else the farm
    /// file in the text viewer (answered by [`crate::farm::Farm::links_to`]:
    /// the yaks and documents that link it).
    pub(crate) fn open_backrefs_picker(&mut self, ctx: Ctx) {
        let (subject, only) = match ctx {
            Ctx::Viewer => {
                let Some(path) = self
                    .attach()
                    .filter(|v| matches!(v.doc, DocKind::Farm(_)))
                    .map(|v| v.target.clone())
                else {
                    self.notification = Some("B: not a farm document".into());
                    return;
                };
                (path.clone(), self.doc_backref_tags(&path))
            }
            _ => match (
                self.selected_id(),
                self.selected_doc().map(|e| e.path.clone()),
            ) {
                (Some(id), _) => (id.clone(), Ok(self.yak_backref_tags(&id))),
                (None, Some(path)) => (path.clone(), self.doc_backref_tags(&path)),
                (None, None) => {
                    self.notification = Some("B: select a yak or a document".into());
                    return;
                }
            },
        };
        let only = match only {
            Ok(o) => o,
            Err(e) => {
                self.notification = Some(e);
                return;
            }
        };
        if only.is_empty() {
            self.notification = Some(format!("nothing refers to {subject}"));
            return;
        }
        // The document rows are the Doks tab's entries.
        self.ensure_doks_loaded();
        let mut fp = FuzzyPick::new(
            self.editor_vim(),
            format!("References to {subject}"),
            HashSet::new(),
            false,
            FuzzyAction::Goto,
        );
        fp.only = Some(only);
        self.overlay = Overlay::Fuzzy(fp);
    }

    /// What refers to yak `id`, by the id or path of the row that does, each
    /// with how: the yaks (`child`, `depends`, `body:L3`, ...) and the doks
    /// and session notes (`L16`, or `note:<ts>` when the link names one of
    /// its notes) of [`crate::farm::Farm::backrefs`]. A scan, not the index's
    /// narrowing: it measured no faster than the scan on the real farm, and
    /// opening the index here would contend with the one the TUI refreshes.
    /// Without a farm (or for a yak not on disk) it is the yaks of `all`.
    fn yak_backref_tags(&self, id: &str) -> std::collections::BTreeMap<String, String> {
        let found = self
            .farm
            .as_ref()
            .and_then(|f| f.backrefs(id, None).ok().flatten());
        let (yaks, docs) = match found {
            Some(r) => (r.entries, r.docs),
            None => (crate::farm::backrefs_in(&self.all, id), Vec::new()),
        };
        let mut only = std::collections::BTreeMap::new();
        for r in yaks {
            push_backref_tag(&mut only, r.id, r.via.label());
        }
        for d in docs {
            let tag = match d.note {
                Some(ts) => format!("note:{ts}"),
                None => format!("L{}", d.line),
            };
            push_backref_tag(&mut only, d.path, tag);
        }
        only
    }

    /// What links the farm document at `path` ([`crate::farm::Farm::links_to`]),
    /// by the id or path of the row that does, tagged with the line (`L16`).
    /// A link from a yak's attachment is the yak's row, tagged with the file
    /// too (`notes.md:L3`).
    fn doc_backref_tags(
        &self,
        path: &str,
    ) -> Result<std::collections::BTreeMap<String, String>, String> {
        let mut only = std::collections::BTreeMap::new();
        let Some(farm) = &self.farm else {
            return Ok(only);
        };
        let edges = farm
            .links_to(path, None)
            .map_err(|e| format!("references: {e}"))?;
        for e in edges.into_iter().filter(|e| e.from != path) {
            let line = format!("L{}", e.line);
            let is_doc = crate::doks::is_dok_path(&e.from)
                || e.from.starts_with(&format!("{}/", crate::sessions::DIR));
            match e.from.split_once('/') {
                Some((id, file)) if !is_doc => {
                    push_backref_tag(&mut only, id.to_string(), format!("{file}:{line}"))
                }
                _ => push_backref_tag(&mut only, e.from, line),
            }
        }
        Ok(only)
    }

    pub(crate) fn open_reparent_picker(&mut self) {
        let Some(id) = self.selected_id() else { return };
        let mut exclude = filter::descendant_ids(&self.all, &id, true);
        exclude.insert(id.clone());
        let has_parent = self.task(&id).map(|t| t.parent.is_some()).unwrap_or(false);
        if let Some(cur) = self.task(&id).and_then(|t| t.parent.clone()) {
            exclude.insert(cur);
        }
        self.overlay = Overlay::Fuzzy(FuzzyPick::new(
            self.editor_vim(),
            format!("Reparent {id}"),
            exclude,
            has_parent,
            FuzzyAction::Reparent(id),
        ));
    }

    /// Open the yak-ref picker over the active editor so the chosen id is
    /// inserted at the editor's cursor (ref autocomplete, yaks-5656). The editor
    /// is stashed in the picker's `return_to`, so both commit and cancel come
    /// back to it with its content intact.
    /// Open the yak-ref picker over whatever editor overlay is active (the
    /// comment `Overlay::Edit` or the create/edit form `Overlay::Create`),
    /// stashing it so commit/cancel return to it. `c.len` is the typed token
    /// (`<herd>-…`, `/doks/…`, `code:…`) to drop before inserting the chosen id or
    /// dok path; a dok completion lists the farm's doks instead of the yaks.
    pub(crate) fn open_ref_picker(&mut self, c: &Completion) {
        let tag_items = match c.kind {
            CompleteKind::Tag => Some(self.tag_choices()),
            _ => None,
        };
        // The kinds with rows of their own (`code:`, `commit:`, `<id>/`, `#`)
        // gather them now; with none to offer the editor stays as it is.
        let rows = match self.link_rows(&c.kind) {
            Some(Ok(rows)) if rows.is_empty() => {
                self.notification = Some(format!("nothing to complete after {}", c.kind.what()));
                return;
            }
            Some(Ok(rows)) => Some(super::linkpick::LinkRows::new(rows)),
            Some(Err(why)) => {
                self.notification = Some(why);
                return;
            }
            None => None,
        };
        if c.kind == CompleteKind::Link {
            self.ensure_doks_loaded();
        }
        let back = std::mem::replace(&mut self.overlay, Overlay::None);
        let label = match &c.kind {
            CompleteKind::Tag => "Insert tag".to_string(),
            CompleteKind::Neighbor { name, .. } => format!("Insert link into {name}"),
            _ => "Insert link".to_string(),
        };
        let mut fp = FuzzyPick::new(
            self.editor_vim(),
            label,
            HashSet::new(),
            false,
            FuzzyAction::InsertRef,
        );
        fp.return_to = Some(Box::new(back));
        fp.replace_len = c.len;
        fp.dest_only = c.in_dest;
        fp.tags = tag_items;
        fp.rows = rows;
        // Pre-filter by whatever tail was already typed after the trigger.
        if !c.seed.is_empty() {
            insert_into(&mut fp.handler, &fp.query, &c.seed);
        }
        self.overlay = Overlay::Fuzzy(fp);
    }

    /// The rows of the tag picker, best first: the farm's known tags
    /// (`schemas/tags.md`, row text their description), then every other
    /// tag in use, most used first (row text the yak count).
    fn tag_choices(&self) -> Vec<(String, String)> {
        let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
        for t in &self.all {
            for tag in &t.tags {
                *counts.entry(tag).or_default() += 1;
            }
        }
        let known = self
            .farm
            .as_ref()
            .map(|f| crate::schemas::vocabulary(f.root()))
            .unwrap_or_default();
        let mut out: Vec<(String, String)> = known.clone();
        let mut used: Vec<(&str, usize)> = counts
            .into_iter()
            .filter(|(tag, _)| !known.iter().any(|(k, _)| k == tag))
            .collect();
        used.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        out.extend(used.into_iter().map(|(tag, n)| {
            let yaks = if n == 1 { "yak" } else { "yaks" };
            (tag.to_string(), format!("{n} {yaks}"))
        }));
        out
    }

    /// n / N on a list: with a query, the next (previous) matching row
    /// ([`App::list_step`]); with none, the search register becomes the
    /// query.
    pub(crate) fn list_find(&mut self, delta: i32) {
        if self.query.is_some() {
            return self.list_step(delta);
        }
        match self.register.clone() {
            Some(q) => {
                self.query = Some(q);
                self.query_changed();
            }
            None => self.notification = Some("nothing to find: / sets the search".into()),
        }
    }

    pub(crate) fn open_search(&mut self) {
        let cur = self.query.clone();
        self.overlay = Overlay::Search(SearchBox::new(self.editor_vim(), cur));
    }

    /// `s` with no query: the search box, whose `Enter` widens what it kept
    /// ([`App::widen`]).
    pub(crate) fn open_search_widening(&mut self) {
        self.open_search();
        if let Overlay::Search(sb) = &mut self.overlay {
            sb.widen = true;
        }
    }

    pub(crate) fn open_drawer(&mut self) {
        let choices = self.herd_choices();
        self.overlay = Overlay::Drawer(Drawer::from_filter(
            self.editor_vim(),
            &self.filter,
            choices,
        ));
    }

    /// `?` or `F1`: the current context's keys in a popup, over the list or
    /// pane, or over the editor that has the focus (its own keys).
    pub(crate) fn open_keys_popup(&mut self) {
        self.keys_popup = true;
    }

    /// What the popup would list while an overlay is up: the editor that has
    /// the focus, the rows of a form or the drawer (no text under the
    /// cursor), or nothing for a prompt or picker that is no editor (it names
    /// its keys on the bottom line).
    pub(crate) fn popup_subject(&self) -> Option<PopupSubject> {
        let (state, single_line) = match &self.overlay {
            Overlay::Edit(ed) => (&ed.state, ed.single_line),
            Overlay::BlockEdit(be) => (&be.editor.state, false),
            Overlay::Create(f) => {
                if f.is_content_row() {
                    (f.description_editor()?, false)
                } else if f.is_line_text_row() {
                    (f.line_editor()?, true)
                } else {
                    return Some(PopupSubject::Rows);
                }
            }
            Overlay::Drawer(d) => match d.text_editor() {
                Some(e) => (e, true),
                None => return Some(PopupSubject::Rows),
            },
            Overlay::Search(sb) | Overlay::Find(sb) => (&sb.query, true),
            Overlay::Fuzzy(fp) => (&fp.query, true),
            _ => return None,
        };
        let mode = state.borrow().mode;
        Some(PopupSubject::Editor(keymap::EditorAt { mode, single_line }))
    }

    /// Whether `k` opens the popup over the overlay that is up: `F1` over any
    /// editor, form or drawer, and `?` in a vim editor's Normal mode (edtui
    /// has no binding for it).
    fn opens_keys_popup(&self, k: &KeyEvent) -> bool {
        match self.popup_subject() {
            None => false,
            Some(_) if k.code == KeyCode::F(1) => true,
            Some(PopupSubject::Editor(at)) => {
                self.editor_vim()
                    && at.mode == EditorMode::Normal
                    && k.code == KeyCode::Char('?')
                    && !k.modifiers.contains(KeyModifiers::CONTROL)
            }
            Some(PopupSubject::Rows) => false,
        }
    }

    /// The full help reference, from the popup's second `?`.
    pub(crate) fn open_help(&mut self) {
        self.overlay = Overlay::Help(0);
    }

    /// A key in the popup closes it. Over the list or pane, a key listed in
    /// it runs (`Esc` only closes), and the help key again opens the full
    /// reference; any other key is not run. Over an editor, a key the popup
    /// lists goes on to the editor, as if the popup had not been there (`F1`
    /// again only closes: the reference replaces the overlay, and the editor
    /// would go with it).
    pub(crate) fn handle_keys_popup_key(&mut self, k: KeyEvent) {
        self.keys_popup = false;
        let family = self.keymap.family;
        match self.popup_subject() {
            None => {
                let ctx = self.surface_ctx();
                match self.keymap.lookup(ctx, self.surface_kind(), &k) {
                    Some(Cmd::AppHelp) => self.open_help(),
                    Some(_) if k.code == KeyCode::Esc => {}
                    Some(cmd) => self.run_cmd(ctx, cmd),
                    None => {}
                }
            }
            Some(PopupSubject::Editor(at)) => {
                if k.code != KeyCode::F(1) && keymap::editor_lists(family, at, &k) {
                    self.handle_overlay_key(k);
                }
            }
            Some(PopupSubject::Rows) => {}
        }
    }

    /// `Enter` on a yak or shed row: show it in the pane, from its top. A jump, like
    /// opening a dok from a Doks row: `o` from the pane (or from anywhere a
    /// link out of it led) comes back to this list with the cursor on the row,
    /// not to the view before it (yaks-aec7).
    pub(crate) fn open_detail_pane(&mut self) {
        if matches!(
            self.selected_row(),
            Some(tree::Item::Yak(_) | tree::Item::Shed(_))
        ) {
            self.jump(|app| {
                app.focus = Focus::Detail;
                app.pane_yak = None;
                app.detail.to_top();
            });
        }
    }

    /// Esc on the list: clear the query first, then drop the edits to the
    /// active view's facets.
    pub(crate) fn revert_list_view(&mut self) {
        if self.query.take().is_some() {
            // The next `/` starts in the view's own mode again.
            self.keeping_cursor(|app| {
                app.narrowed = viewmodel::starts_narrowed(app.active_view());
            });
            self.notification = Some("search cleared".into());
        } else if self.is_view_modified() {
            self.revert_filter_to_view();
            self.notification = Some("reverted to view".into());
        }
    }

    /// A — attach an artifact (a file path, or the clipboard PNG when blank).
    pub(crate) fn open_attach(&mut self) {
        if let Some(id) = self.selected_id() {
            self.overlay = Overlay::Edit(Editor::new(
                self.editor_vim(),
                true,
                "Attach path (empty = clipboard PNG): ".into(),
                "",
                EditAction::Attach(id),
            ));
        }
    }

    pub(crate) fn commit_attach(&mut self, id: String, path_input: String) {
        let path_input = path_input.trim();
        if path_input.is_empty() {
            match crate::clipboard::read_png() {
                Some(bytes) => self.open_paste_name(id, bytes),
                None => self.notification = Some("no PNG image on clipboard".into()),
            }
            return;
        }
        let p = std::path::Path::new(path_input);
        let Ok(bytes) = std::fs::read(p) else {
            self.notification = Some(format!("not a file: {path_input}"));
            return;
        };
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("attachment")
            .to_string();
        self.attach_bytes(&id, &name, &bytes);
    }

    /// Second step of a clipboard-PNG attach: prompt for a filename (empty
    /// keeps the timestamped `paste-….png` default) so the pasted image doesn't
    /// land with an ugly name (yaks-fe19).
    pub(crate) fn open_paste_name(&mut self, id: String, data: Vec<u8>) {
        let default = format!("paste-{}.png", chrono::Utc::now().format("%Y%m%d-%H%M%S"));
        self.overlay = Overlay::Edit(Editor::new(
            self.editor_vim(),
            true,
            format!("Name pasted PNG (empty = {default}): "),
            "",
            EditAction::AttachPaste { id, default, data },
        ));
    }

    fn attach_bytes(&mut self, id: &str, name: &str, data: &[u8]) {
        let Some(h) = &self.farm else { return };
        match h.attach(id, name, data) {
            Ok(AttachOutcome::Attached(n)) => {
                self.apply_write(crate::tui::refresh::Keep::Clamp);
                self.notification = Some(format!("attached {n}"));
            }
            Ok(AttachOutcome::NotFound) => self.notification = Some(format!("{id} not found")),
            Err(e) => self.notification = Some(format!("attach failed: {e}")),
        }
    }

    /// r (detail pane) — rename the attachment whose image link the detail
    /// cursor sits on (Tab/[ ] cycle to one). Opens a one-line prompt; the
    /// rename moves the file and rewrites its links farm-wide (yaks-a09b).
    pub(crate) fn open_rename_attachment(&mut self) {
        let target = self.detail_link().and_then(|j| match j.target {
            detail::Target::Artifact(p) => Some(p),
            _ => None,
        });
        let parsed = target.as_deref().and_then(|p| {
            // `<id>/<file>`, relative to the farm root (the yak's own directory).
            let rest = p.strip_prefix(".yaks/").unwrap_or(p);
            let (id, name) = rest.split_once('/')?;
            let name = crate::links::percent_decode(name);
            // Not a directory (`<id>/` or `<id>/dir/`): those are not renamed.
            (!name.is_empty() && !name.contains('/')).then(|| (id.to_string(), name))
        });
        let Some((id, old)) = parsed else {
            self.notification = Some("no attachment on this line (Tab to an image link)".into());
            return;
        };
        self.overlay = Overlay::Edit(Editor::new(
            self.editor_vim(),
            true,
            format!("Rename {old} to (ext kept if omitted): "),
            "",
            EditAction::RenameAttachment { id, old },
        ));
    }

    pub(crate) fn commit_rename_attachment(&mut self, id: String, old: String, new: String) {
        use crate::farm::RenameAttachmentOutcome as R;
        if new.trim().is_empty() {
            self.notification = Some("rename cancelled".into());
            return;
        }
        let Some(h) = &self.farm else { return };
        self.notification = Some(match h.rename_attachment(&id, &old, &new) {
            Ok(R::Renamed { name, .. }) => {
                self.apply_write(crate::tui::refresh::Keep::Clamp);
                format!("renamed {old} → {name}")
            }
            Ok(R::Unchanged) => format!("{old}: name unchanged"),
            Ok(R::Collision(n)) => format!("{id} already has {n}"),
            Ok(R::Invalid(n)) => format!("invalid name: {n}"),
            Ok(R::NoSuchAttachment(n)) => format!("no attachment {n} on {id}"),
            Ok(R::TaskNotFound) => format!("{id} not found"),
            Err(e) => format!("rename failed: {e}"),
        });
    }

    /// After cancelling editor `ov`: an attachment edit puts its viewer back
    /// in the pane (the file unchanged); anything else just closes.
    pub(crate) fn drop_editor(&mut self, ov: Overlay) {
        self.overlay = Overlay::None;
        if let Overlay::Edit(Editor {
            action: EditAction::EditAttachment(v, from) | EditAction::NoteOnDok(v, from),
            ..
        }) = ov
        {
            self.doc = Some(DocPane {
                view: DocView::Text(v),
                from,
            });
        }
    }

    /// Hand `arg` (a URL or file path) to the OS opener, reporting it as
    /// `target`. Under `cargo test` nothing is launched (a test must never
    /// pop up an image viewer); the notification is the same.
    ///
    /// An archive (`.tgz .zip ...`) is never handed over: the system's archive
    /// utility would unpack it into the farm (yaks-3329). It says how to get
    /// its path instead. A URL is the browser's, whatever it ends in.
    pub(super) fn os_open(&mut self, target: &str, arg: &str) {
        if !arg.contains("://") && super::dirview::is_archive_name(arg) {
            self.notification = Some(super::dirview::archive_note(arg));
            return;
        }
        // Embedded in another program's UI: that program owns the screen and the machine the
        // person is at, so it is asked, not this process's machine (a remote one, perhaps).
        if self.embedded {
            self.host_events.push(toque::HostEvent::new("open", arg));
            self.notification = Some(format!("asked the host to open {target}"));
            return;
        }
        #[cfg(test)]
        OS_OPENED.with(|o| o.borrow_mut().push(arg.to_string()));
        #[cfg(not(test))]
        let opened = super::source::os_open(arg).map(drop);
        #[cfg(test)]
        let opened: std::io::Result<()> = {
            let _ = arg;
            Ok(())
        };
        self.notification = Some(match opened {
            Ok(()) => format!("opened {target}"),
            Err(e) => format!("open failed: {e}"),
        });
    }

    /// The open viewer's rows at the width last rendered, and its viewport
    /// (the pane less the header row).
    pub(crate) fn attachment_rows(&self) -> Option<(Rc<Vec<detail::DLine>>, Viewport)> {
        let v = self.attach()?;
        let rows = self.viewer_rows(v, v.width.get());
        // The header row, and the peek pane when it is shown (yaks-7395).
        let peek = if self.viewer_has_peek(&rows) {
            super::follow::PEEK_ROWS
        } else {
            0
        };
        let vp = Viewport {
            page: self
                .detail_page
                .saturating_sub(PANE_HEADER_ROWS + peek)
                .max(1) as usize,
        };
        Some((rows, vp))
    }

    /// `w` in a view a range link opened (yaks-15dc): the whole file, or
    /// back to the range, the cursor staying on the same file line.
    fn toggle_range(&mut self) {
        let line = self
            .attachment_rows()
            .and_then(|(rows, _)| self.attach()?.source_line(&rows));
        let Some(v) = self.attach_mut() else { return };
        if !v.toggle_range() {
            self.notification = Some("w widens a view a line-range link opened".into());
            return;
        }
        let what = match v.narrowed() {
            Some((a, b)) => format!("lines {a}\u{2013}{b}"),
            None => "the whole file".into(),
        };
        // Back on the same line of the file, which may now be outside the
        // range: the nearest row it has.
        let at = line.or(v.range.map(|((a, _), _)| a));
        self.scroll_to_anchor(at.map(|n| crate::links::Anchor::Lines(n, n)).as_ref());
        self.notification = Some(format!("showing {what} (w toggles)"));
    }

    /// Keys in the pane's find box, which edits the search register for the
    /// subject the pane shows: the open dok, else the yak's detail, by the
    /// same [`LineNav`] (yaks-84e0). Other keys in the viewer are the
    /// [`keymap::Ctx::Viewer`] commands, dispatched like the list's.
    fn handle_find_key(&mut self, k: KeyEvent, double_esc: bool) {
        let cancel = self.field_cancel(k, double_esc);
        let Overlay::Find(mut sb) = std::mem::replace(&mut self.overlay, Overlay::None) else {
            return;
        };
        let mut register = self.register.take();
        let closed = match self.attachment_rows() {
            Some((lines, vp)) => match self.attach_mut() {
                Some(v) => v
                    .nav
                    .find_key(&mut sb, k, cancel, &lines, vp, &mut register),
                None => true,
            },
            None => {
                let lines = self.detail_dlines();
                let vp = self.detail_viewport();
                self.detail
                    .find_key(&mut sb, k, cancel, &lines, vp, &mut register)
            }
        };
        self.register = register;
        if !closed {
            self.overlay = Overlay::Find(sb);
        }
    }

    /// Run a viewer command: `j`/`k`/`d`/`u`/`g`/`G` (and the arrows,
    /// `PgUp`/`PgDn`, `Home`/`End`) move the line cursor,
    /// `Tab`/`[`/`]` cycle links, `Enter` follows one (or yanks a selection),
    /// `v`/Shift-↑↓ select, `y` yanks, `/` `n` `N` find, `o`/`i` go back /
    /// forward in the history, `h`/`l` scroll a code block or table
    /// sideways (they never close it). `E` edits the file, `O` hands it to the
    /// OS opener; `Esc` peels back selection, then find, then closes; `q`
    /// quits, as everywhere.
    pub(super) fn run_viewer_cmd(&mut self, cmd: Cmd) {
        let Some((lines, vp)) = self.attachment_rows() else {
            return;
        };
        // The search register is the app's, not the dok's: these commands
        // read or write it, so they run before the dok's state is borrowed.
        match cmd {
            Cmd::FindOpen => return self.open_find(),
            Cmd::PeekToggle => return self.toggle_peek(),
            Cmd::YakStar => return self.toggle_star(),
            Cmd::DocWiden => return self.toggle_range(),
            Cmd::FindNext | Cmd::FindPrev => {
                let delta = if cmd == Cmd::FindNext { 1 } else { -1 };
                let register = self.register.clone();
                let found = self.attach_mut().is_some_and(|v| {
                    v.nav
                        .find_step(&lines, vp, register.as_deref(), delta, true)
                });
                if !found {
                    self.notification = Some(match register {
                        Some(q) => format!("no match for \"{q}\""),
                        None => "nothing to find: / sets the search".into(),
                    });
                }
                return;
            }
            // Esc peels a selection first, then the register, then closes.
            Cmd::PanePeel
                if self.register.is_some()
                    && self.attach().is_some_and(|v| v.nav.anchor.is_none()) =>
            {
                self.register = None;
                if let Some(v) = self.attach_mut() {
                    v.nav.matched = None;
                }
                return;
            }
            Cmd::ItemNext | Cmd::ItemPrev => {
                return self.detail_next_task(if cmd == Cmd::ItemNext { 1 } else { -1 });
            }
            _ => {}
        }
        let Some(v) = self.attach_mut() else {
            return;
        };
        let width = v.width.get() as usize;
        let nav = &mut v.nav;
        let half = (vp.page / 2).max(1) as i32;
        match cmd {
            Cmd::SelectExtendDown | Cmd::SelectExtendUp => {
                nav.extend_selection(
                    &lines,
                    vp,
                    if cmd == Cmd::SelectExtendDown { 1 } else { -1 },
                );
                return;
            }
            Cmd::PanePeel => {
                if nav.anchor.is_some() {
                    nav.anchor = None;
                } else {
                    self.close_doc_by_key();
                }
            }
            Cmd::PaneClose => self.close_doc_by_key(),
            Cmd::PaneScrollLeft => {
                nav.scroll_block(&lines, width, -1);
            }
            Cmd::PaneScrollRight => {
                nav.scroll_block(&lines, width, 1);
            }
            Cmd::MoveDown => nav.step(&lines, vp, 1),
            Cmd::MoveUp => nav.step(&lines, vp, -1),
            Cmd::MoveHalfDown => nav.step(&lines, vp, half),
            Cmd::MoveHalfUp => nav.step(&lines, vp, -half),
            Cmd::MovePageDown => nav.step(&lines, vp, vp.page as i32),
            Cmd::MovePageUp => nav.step(&lines, vp, -(vp.page as i32)),
            Cmd::MoveTop => nav.to_end(&lines, vp, false),
            Cmd::MoveBottom => nav.to_end(&lines, vp, true),
            Cmd::LinkNext => nav.jump_link(&lines, vp, width, 1),
            Cmd::LinkPrev => nav.jump_link(&lines, vp, width, -1),
            Cmd::SelectVisual => nav.toggle_visual(),
            Cmd::NavBack => return self.history_back(),
            Cmd::NavForward => return self.history_forward(),
            Cmd::SelectYank => self.yank_attachment(&lines),
            Cmd::PaneEnter => {
                if nav.anchor.is_some() {
                    self.yank_attachment(&lines);
                } else {
                    self.follow_attachment_link(&lines, vp);
                }
            }
            Cmd::DocEdit => self.open_attachment_edit(),
            Cmd::YakComment => self.open_dok_note(),
            _ => {}
        }
        // A no-wrap block's sideways scroll lives only while the cursor is on it.
        if let Some(v) = self.attach_mut() {
            v.nav.drop_stale_hscroll(&lines);
        }
    }

    /// y / Enter with a selection (viewer) — copy the selected rows (source
    /// markdown for a `.md` file) and clear the selection.
    fn yank_attachment(&mut self, lines: &[detail::DLine]) {
        let Some(v) = self.attach_mut() else {
            return;
        };
        // No selection: the document itself, by its path (yaks-a036).
        let Some((lo, hi)) = v.nav.selection() else {
            let path = v.copy_path().to_string();
            self.notification = Some(if crate::clipboard::copy_text(&path) {
                format!("copied {path}")
            } else {
                "clipboard unavailable".into()
            });
            return;
        };
        v.nav.anchor = None;
        let texts = v.block_texts();
        let blocks: Vec<&str> = texts.iter().map(String::as_str).collect();
        let Some(text) = super::linenav::yank_text(lines, lo, hi, &blocks) else {
            return;
        };
        let n = hi.min(lines.len().saturating_sub(1)) + 1 - lo;
        self.notification = Some(if crate::clipboard::copy_text(&text) {
            format!("copied {n} line(s)")
        } else {
            "clipboard unavailable".into()
        });
    }

    /// Enter (viewer) — follow the link on the cursor's row with the detail
    /// pane's rules: a footnote or `#heading` moves within the file (`o`
    /// returns); a yak replaces the viewer in the detail pane; a
    /// farm document opens in the viewer at its anchor (yaks-7395, `o` comes
    /// back); an attachment, URL or source file opens as from the detail pane.
    pub(super) fn follow_attachment_link(&mut self, lines: &[detail::DLine], vp: Viewport) {
        let Some(v) = self.attach() else {
            return;
        };
        let Some(j) = v.nav.link_at(lines) else {
            return;
        };
        match j.target {
            detail::Target::Footnote(n) => match detail::footnote_line(lines, v.nav.line, &n) {
                Some(to) => {
                    self.jump_in_dok(lines, vp, to);
                    self.notification = Some(format!("→ [{n}] (o to go back)"));
                }
                None => self.notification = Some(format!("no definition for [{n}]")),
            },
            // Closes the viewer (the yak replaces it) and opens the yak: of
            // this farm; a neighbour's own are its yaks, opened as its
            // documents (the one opener below).
            detail::Target::Task(id) if v.foreign.is_none() => self.goto_task(&id),
            detail::Target::Note { id, anchor } if v.foreign.is_none() => {
                self.goto_note(&id, &anchor)
            }
            detail::Target::Local(a) => self.follow_local_anchor(lines, vp, &a),
            // Everything else names a place: the one opener (yaks-84fe).
            t => self.open_target(&t),
        }
    }

    /// E (attachment viewer) — edit the viewed text file in the multi-line
    /// editor (yaks-56c1).
    pub(crate) fn open_attachment_edit(&mut self) {
        let Some(v) = self.attach() else {
            return;
        };
        if let Some(f) = &v.foreign {
            self.notification = Some(format!("{}: another farm's, read-only here", f.label()));
            return;
        }
        if let Some(rev) = &v.rev {
            self.notification = Some(format!(
                "{}@{}: a past version is read-only",
                v.target,
                &rev[..rev.len().min(7)]
            ));
            return;
        }
        // A code file is the checkout's, not the farm's (yaks-c3d0).
        if v.code_rel().is_some() {
            self.notification = Some(format!(
                "{}: a code file is read-only here; O then e opens your editor",
                v.target
            ));
            return;
        }
        // A member of an archive is read in place, never written (yaks-93ee).
        if matches!(v.doc, DocKind::Member) {
            self.notification = Some(format!(
                "{}: inside an archive, read-only; O then e opens a copy in your editor",
                v.target
            ));
            return;
        }
        // A source is a snapshot, written once (yaks-1532).
        if v.doc.kind() == Some(&crate::kinds::SOURCE) {
            self.notification = Some(format!(
                "{}: a source is a snapshot, written once; cite it from a dok",
                v.target
            ));
            return;
        }
        let Some(DocPane {
            view: DocView::Text(v),
            from,
        }) = self.doc.take()
        else {
            unreachable!()
        };
        let label = format!("Edit {} (Ctrl-S save · Ctrl-C cancel)", v.target);
        let text = v.text.clone();
        self.overlay = Overlay::Edit(Editor::new(
            self.editor_vim(),
            false,
            label,
            &text,
            EditAction::EditAttachment(v, from),
        ));
    }

    /// `M` in the viewer: a new note on the dok open in it, when its kind has
    /// a note log. The same editor as a yak's new comment; Ctrl-S appends it
    /// (`Farm::dok_set`, as `update <dok> --note` does).
    pub(crate) fn open_dok_note(&mut self) {
        let Some(v) = self.attach() else { return };
        if let Some(f) = &v.foreign {
            self.notification = Some(format!("{}: another farm's, read-only here", f.label()));
            return;
        }
        if !v.has_notes() || v.rev.is_some() {
            let why = if v.rev.is_some() {
                "a past version is read-only"
            } else {
                "has no note log (only a yak, dok or release dok has)"
            };
            self.notification = Some(format!("{}: {why}", v.target));
            return;
        }
        let label = format!(
            "Note on {} · {} (Ctrl-S save · Ctrl-C cancel)",
            v.target,
            self.note_author()
        );
        let Some(DocPane {
            view: DocView::Text(v),
            from,
        }) = self.doc.take()
        else {
            unreachable!()
        };
        self.overlay = Overlay::Edit(Editor::new(
            self.editor_vim(),
            false,
            label,
            "",
            EditAction::NoteOnDok(v, from),
        ));
    }

    /// Append `text` as a note to the dok in `v` and put the viewer back,
    /// re-read from disk. An empty note writes nothing.
    pub(crate) fn commit_dok_note(&mut self, mut v: AttachView, from: Focus, text: &str) {
        let back = |v| {
            Some(DocPane {
                view: DocView::Text(v),
                from,
            })
        };
        if text.trim().is_empty() {
            self.notification = Some(format!("{}: no note written", v.target));
            self.doc = back(v);
            return;
        }
        let note = crate::farm::DokNote {
            text: text.trim_end().to_string(),
            meta: Vec::new(),
            actor: crate::actor::resolve(None),
        };
        let done = self
            .farm
            .as_ref()
            .map(|h| h.dok_set(&v.target, &[], None, None, Some(&note), None));
        match done {
            Some(Ok(Some(_))) => {
                if let Ok(written) = std::fs::read_to_string(&v.path) {
                    v.set_text(written);
                }
                self.notification = Some(format!("noted {}", v.target));
                self.doc = back(v);
                self.reload_doks();
                self.refresh_farm_sync();
                // The new note is the last block: land on its header.
                if let Some((lines, vp)) = self.attachment_rows() {
                    let last = lines
                        .iter()
                        .rposition(|l| l.src.is_some_and(|s| s.lines.is_none()));
                    if let (Some(to), Some(v)) = (last, self.attach_mut()) {
                        v.nav.goto(&lines, vp, to);
                    }
                }
            }
            other => {
                let why = match other {
                    Some(Ok(None)) => "no such dok".to_string(),
                    Some(Err(e)) => e.to_string(),
                    _ => "no farm".to_string(),
                };
                self.notification = Some(format!("not noted: {why}"));
                // Keep the typed text.
                let label = format!("Note on {} (Ctrl-S save · Ctrl-C cancel)", v.target);
                self.overlay = Overlay::Edit(Editor::new(
                    self.editor_vim(),
                    false,
                    label,
                    text,
                    EditAction::NoteOnDok(v, from),
                ));
            }
        }
    }

    /// Save an attachment or dok edit: write `text` to the viewed file under
    /// the farm lock (so a farm-branch farm commits it as one change,
    /// yaks-a838), then reopen the viewer on it (markdown re-rendered). A dok
    /// (yaks-1532) is parsed and written by `doks::save`, frontmatter and
    /// body, and must keep its `---` frontmatter block. If the file changed on
    /// disk since the edit began, nothing is written and the editor stays open
    /// with the typed text; a second Ctrl-S overwrites.
    pub(crate) fn commit_attachment_edit(&mut self, mut v: AttachView, from: Focus, text: String) {
        let back = |v| {
            Some(DocPane {
                view: DocView::Text(v),
                from,
            })
        };
        if text == v.text {
            self.notification = Some(format!("{}: unchanged", v.target));
            self.doc = back(v);
            return;
        }
        let Some(root) = self.farm.as_ref().map(|h| h.root().to_path_buf()) else {
            return;
        };
        let dok = v.doc.kind().is_some_and(|k| k != &crate::kinds::SOURCE);
        if dok && crate::store::split_frontmatter(&text).is_none() {
            self.notification = Some(format!(
                "{}: not saved: a dok starts with a --- frontmatter block closed by ---",
                v.target
            ));
            self.reopen_attachment_edit(v, from, &text);
            return;
        }
        // A markdown file is stored with its links in the form a markdown
        // host can follow, as every other farm writer stores them (yaks-ca59;
        // idempotent, so an unchanged link stays as it was). Other files (a
        // log, a code attachment) are written byte for byte.
        let text = if dok || v.markdown {
            let from = v.from();
            let own = match from {
                crate::links::From::Attachment(id) => Some(id),
                _ => None,
            };
            crate::locate::stored_text(&root, &text, from, own)
        } else {
            text
        };
        // What is on disk after (a dok is written in its normal form).
        let saved = match &self.farm {
            Some(farm) => farm.write_file_if_unchanged(
                &v.path,
                &v.text,
                &text,
                dok.then_some(v.target.as_str()),
            ),
            None => Err(anyhow::anyhow!("no farm")),
        };
        match saved {
            Ok(Ok(written)) => {
                self.notification = Some(format!("saved {}", v.target));
                v.set_text(written);
                self.doc = back(v);
                if dok {
                    // Its title, kind or tags may have changed (the Doks tab).
                    self.reload_doks();
                    self.refresh_farm_sync();
                }
                // The file may have shrunk: keep the cursor on it.
                if let Some((lines, vp)) = self.attachment_rows() {
                    if let Some(v) = self.attach_mut() {
                        v.nav.clamp(lines.len(), vp);
                    }
                }
            }
            Ok(Err(on_disk)) => {
                self.notification = Some(format!(
                    "{} changed on disk: not saved (Ctrl-S again overwrites)",
                    v.target
                ));
                v.set_text(on_disk);
                self.reopen_attachment_edit(v, from, &text);
            }
            Err(e) => {
                self.notification = Some(format!("save failed: {e}"));
                self.reopen_attachment_edit(v, from, &text);
            }
        }
    }

    /// Put the attachment editor back with the typed `text` after a save that
    /// did not write, so no edit is lost.
    fn reopen_attachment_edit(&mut self, v: AttachView, from: Focus, text: &str) {
        let label = format!("Edit {} (Ctrl-S save · Ctrl-C cancel)", v.target);
        self.overlay = Overlay::Edit(Editor::new(
            self.editor_vim(),
            false,
            label,
            text,
            EditAction::EditAttachment(v, from),
        ));
    }

    /// M — append a timestamped comment/note to the selected task (multi-line).
    pub(crate) fn open_comment(&mut self) {
        self.open_block_edit(None);
    }

    /// `a`, the human's hand-off key: answer the selected yak if it is awaiting
    /// a human, otherwise request work on it from an agent. Either way it ends
    /// `needs: agent`. One key, two verbs — the editor's header states which.
    /// Both open the multi-line comment editor (`M`'s), whose save goes
    /// through `needs_edit`. Asking is `Q` ([`Self::open_ask`]).
    pub(crate) fn open_answer_or_request(&mut self) {
        let blocked = self.selected().is_some_and(|t| t.awaiting_human());
        self.open_needs_edit(if blocked {
            NeedsVerb::Answer
        } else {
            NeedsVerb::Request
        });
    }

    /// `Q` — ask: Ctrl-S sets `needs: human`, recording the typed question (on
    /// a `needs: agent` yak that flips it back to a human).
    pub(crate) fn open_ask(&mut self) {
        self.open_needs_edit(NeedsVerb::Ask);
    }

    /// Ask, answer or request via the farm, appending the typed text as an
    /// attributed note when non-empty. Backs the `Ask`/`Answer`/`Request` edit
    /// actions.
    pub(crate) fn needs_edit(&mut self, id: &str, verb: NeedsVerb, note: Option<&str>) {
        let actor = crate::actor::resolve(None);
        let Some(h) = &self.farm else { return };
        let res = match verb {
            NeedsVerb::Answer => h
                .answer(id, actor.as_deref(), note, false)
                .map(|c| c.is_some()),
            NeedsVerb::Ask => h
                .ask(id, "human", actor.as_deref(), note)
                .map(|c| c.is_some()),
            NeedsVerb::Request => match h.request(id, actor.as_deref(), note) {
                Ok(crate::farm::Request::NotFound) => Ok(false),
                Ok(crate::farm::Request::AwaitingHuman(_)) => {
                    self.notification =
                        Some(format!("{id} is awaiting a human: answer it instead (a)"));
                    return;
                }
                Ok(crate::farm::Request::Requested(_)) => Ok(true),
                Err(e) => Err(e),
            },
        };
        match res {
            Ok(true) => {
                self.apply_yaks([id], crate::tui::refresh::Keep::Clamp);
                self.notification = Some(match verb {
                    NeedsVerb::Answer => format!("answered {id}: needs agent (awaiting pickup)"),
                    NeedsVerb::Request => format!("requested {id}: needs agent (awaiting pickup)"),
                    NeedsVerb::Ask => {
                        format!("asked {id}: needs human (out of next until answered)")
                    }
                });
            }
            Ok(false) => self.notification = Some(format!("{id} not found")),
            Err(e) => self.notification = Some(format!("error: {e}")),
        }
    }

    pub(crate) fn handle_help_key(&mut self, k: KeyEvent) {
        // Any of Esc/q/? (or the help key in effect) dismisses the reference.
        let help_key = self
            .keymap
            .lookup(self.surface_ctx(), self.surface_kind(), &k)
            == Some(Cmd::AppHelp);
        if help_key
            || matches!(
                k.code,
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?')
            )
        {
            self.overlay = Overlay::None;
            return;
        }
        let vh = self.detail_page.max(1);
        let max_scroll = (help_content(&self.keymap).len() as u16).saturating_sub(vh);
        let half = (vh / 2).max(1);
        let vim = self.editor_vim();
        if let Overlay::Help(scroll) = &mut self.overlay {
            match k.code {
                KeyCode::Down => *scroll = (*scroll + 1).min(max_scroll),
                KeyCode::Up => *scroll = scroll.saturating_sub(1),
                KeyCode::PageDown => *scroll = (*scroll + half).min(max_scroll),
                KeyCode::PageUp => *scroll = scroll.saturating_sub(half),
                KeyCode::Home => *scroll = 0,
                KeyCode::End => *scroll = max_scroll,
                KeyCode::Char('j') if vim => *scroll = (*scroll + 1).min(max_scroll),
                KeyCode::Char('k') if vim => *scroll = scroll.saturating_sub(1),
                KeyCode::Char('d') if vim => *scroll = (*scroll + half).min(max_scroll),
                KeyCode::Char('u') if vim => *scroll = scroll.saturating_sub(half),
                KeyCode::Char('g') if vim => *scroll = 0,
                KeyCode::Char('G') if vim => *scroll = max_scroll,
                _ => {}
            }
        }
    }

    pub(crate) fn open_save_view(&mut self) {
        self.overlay = Overlay::Edit(Editor::new(
            self.editor_vim(),
            true,
            "Save view as: ".into(),
            "",
            EditAction::SaveView,
        ));
    }

    pub(crate) fn drawer_live_preview(&mut self) {
        let spec = match &self.overlay {
            Overlay::Drawer(d) => Some(d.build_spec()),
            _ => None,
        };
        if let Some(s) = spec {
            self.filter = s;
            self.clamp_cursor();
        }
    }

    pub(crate) fn close_drawer(&mut self, commit: bool) {
        if let Overlay::Drawer(d) = std::mem::replace(&mut self.overlay, Overlay::None) {
            self.filter = if commit { d.build_spec() } else { d.saved };
            self.clamp_cursor();
            self.notification = Some(if commit {
                "filter applied".into()
            } else {
                "filter unchanged".into()
            });
        }
    }

    pub(crate) fn handle_drawer_key(&mut self, k: KeyEvent, double_esc: bool) {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let vim = self.editor_vim();
        let (row, is_text) = match &self.overlay {
            Overlay::Drawer(d) => (d.row, d.is_text_row()),
            _ => return,
        };
        // Global apply / cancel / clear. Esc closes the drawer, except on a text
        // row in vim, where a lone Esc drops the field to Normal (motions); a
        // Ctrl-C or a rapid double-Esc always closes.
        let close = (ctrl && k.code == KeyCode::Char('c'))
            || double_esc
            || (k.code == KeyCode::Esc && !(self.editor_vim() && is_text));
        if k.code == KeyCode::Enter {
            return self.close_drawer(true);
        }
        if close {
            return self.close_drawer(false);
        }
        if k.code == KeyCode::Char('C') {
            if let Overlay::Drawer(d) = &mut self.overlay {
                d.clear();
            }
            return self.drawer_live_preview();
        }
        // Row navigation. On text rows only Tab/arrows/Ctrl move rows (so j/k
        // remain typeable); on chip rows j/k also navigate.
        // On a text row in Normal mode, j/k are free, so they move rows too.
        let text_normal = is_text
            && matches!(&self.overlay, Overlay::Drawer(d)
                if d.text_editor().is_some_and(|e| e.borrow().mode == EditorMode::Normal));
        let nav_down = matches!(k.code, KeyCode::Down | KeyCode::Tab)
            || (ctrl && k.code == KeyCode::Char('n'))
            || (!is_text && vim && k.code == KeyCode::Char('j'))
            || (text_normal && k.code == KeyCode::Char('j'));
        let nav_up = matches!(k.code, KeyCode::Up | KeyCode::BackTab)
            || (ctrl && k.code == KeyCode::Char('p'))
            || (!is_text && vim && k.code == KeyCode::Char('k'))
            || (text_normal && k.code == KeyCode::Char('k'));
        // Tab on a partial tag in the tags row opens the tag picker; with
        // nothing typed since the last comma or space it moves on as usual.
        if k.code == KeyCode::Tab && row == 3 {
            let complete = match &self.overlay {
                Overlay::Drawer(d) => tag_completion(&d.tags),
                _ => None,
            };
            if let Some(c) = complete {
                self.open_ref_picker(&c);
                return;
            }
        }
        if nav_down || nav_up {
            let carry = text_normal && matches!(k.code, KeyCode::Char('j') | KeyCode::Char('k'));
            if let Overlay::Drawer(d) = &mut self.overlay {
                let n = d.row_count();
                d.row = if nav_down {
                    (d.row + 1) % n
                } else {
                    (d.row + n - 1) % n
                };
                d.chip_idx = 0;
                if carry {
                    if let Some(e) = d.text_editor() {
                        e.borrow_mut().mode = EditorMode::Normal;
                    }
                }
            }
            return;
        }
        if is_text {
            if let Overlay::Drawer(d) = &mut self.overlay {
                match row {
                    3 => d.handler.on_key_event(k, &mut d.tags.borrow_mut()),
                    4 => d.handler.on_key_event(k, &mut d.search.borrow_mut()),
                    5 => d.handler.on_key_event(k, &mut d.parent.borrow_mut()),
                    _ => {}
                }
            }
            return self.drawer_live_preview();
        }
        // Chip rows: left/right move the cursor, Space toggles.
        let mut changed = false;
        if let Overlay::Drawer(d) = &mut self.overlay {
            let n = d.chip_count();
            match k.code {
                KeyCode::Left if n > 0 => d.chip_idx = (d.chip_idx + n - 1) % n,
                KeyCode::Char('h') if vim && n > 0 => d.chip_idx = (d.chip_idx + n - 1) % n,
                KeyCode::Right if n > 0 => d.chip_idx = (d.chip_idx + 1) % n,
                KeyCode::Char('l') if vim && n > 0 => d.chip_idx = (d.chip_idx + 1) % n,
                KeyCode::Char(' ') => {
                    d.toggle_chip();
                    changed = true;
                }
                _ => {}
            }
        }
        if changed {
            self.drawer_live_preview();
        }
    }

    /// Record an `Esc` in an editor overlay and report whether it's a *rapid*
    /// second `Esc` (within [`DOUBLE_ESC_MS`] of the previous one) — the
    /// Ctrl-C-equivalent cancel gesture. A lone `Esc` keeps its usual meaning
    /// (leave Insert for Normal); only the fast second press cancels.
    pub(crate) fn register_double_esc(&mut self) -> bool {
        let now = std::time::Instant::now();
        let double = self.last_esc.is_some_and(|t| {
            now.duration_since(t) <= std::time::Duration::from_millis(DOUBLE_ESC_MS)
        });
        // Clear after a double so a third quick Esc doesn't also fire.
        self.last_esc = if double { None } else { Some(now) };
        double
    }

    /// Cancel the current edit overlay. When `dirty`, stash it behind a "discard
    /// changes?" confirmation (restored if declined) instead of dropping the work;
    /// otherwise cancel immediately with `msg`.
    pub(crate) fn request_cancel(&mut self, dirty: bool, msg: &str) {
        if dirty {
            let stashed = std::mem::replace(&mut self.overlay, Overlay::None);
            // A form or a new comment can be kept as a draft (yaks-683f); the
            // other editors keep the plain y/N.
            self.overlay = if self.keeps_drafts(&stashed) {
                Overlay::Confirm {
                    prompt: drafts::KEEP_PROMPT.into(),
                    action: ConfirmAction::KeepDraft,
                }
            } else {
                Overlay::Confirm {
                    prompt: "Discard changes? (y/N): ".into(),
                    action: ConfirmAction::DiscardEdit,
                }
            };
            self.dirty_cancel = Some(stashed);
        } else {
            let ov = std::mem::replace(&mut self.overlay, Overlay::None);
            // Nothing typed (or all of it deleted): a draft saved earlier is
            // not wanted any more.
            self.delete_draft_of(&ov);
            self.drop_editor(ov);
            self.notification = Some(msg.to_string());
        }
    }

    /// Whether the create/edit form differs from its starting point (the seeded
    /// task when editing, or the empty defaults when creating).
    pub(crate) fn form_is_dirty(&self, f: &CreateForm) -> bool {
        match &f.edit_id {
            Some(id) => match self.task(id) {
                Some(cur) => {
                    let mut a = f.tags_vec();
                    let mut b = crate::model::normalize_tags(&cur.tags);
                    a.sort();
                    b.sort();
                    f.title_text() != cur.title
                        || TYPE_CHOICES[f.kind_idx] != cur.kind
                        || PRI_CHOICES[f.pri_idx] != cur.priority
                        || a != b
                        || !f.schedule_edits(Some(cur), self.clock.today()).is_empty()
                        || f.changed_body().is_some()
                }
                None => true,
            },
            None => {
                !f.title_text().is_empty()
                    || !f.description_text().trim().is_empty()
                    || !f.tags_vec().is_empty()
                    || f.kind_idx != 0
                    || f.pri_idx != pri_index(3)
                    || !f.schedule_edits(None, self.clock.today()).is_empty()
            }
        }
    }

    /// Edit the active `:` command line. Enter runs it, Esc dismisses it,
    /// Backspace deletes, and printable chars are appended.
    pub(crate) fn handle_cmdline_key(&mut self, k: KeyEvent) {
        match k.code {
            KeyCode::Esc => self.cmdline = None,
            KeyCode::Enter => {
                let cmd = self.cmdline.take().unwrap_or_default();
                self.run_command(&cmd);
            }
            KeyCode::Backspace => {
                if let Some(s) = &mut self.cmdline {
                    s.pop();
                }
            }
            KeyCode::Char(c) => {
                if let Some(s) = &mut self.cmdline {
                    s.push(c);
                }
            }
            _ => {}
        }
    }

    /// Run a `:` command against the active editor overlay. The verb set is
    /// deliberately small (`w`/`q`/`wq`/`x`/`q!`); the match's catch-all is the
    /// extension point for any future `:` commands.
    pub(crate) fn run_command(&mut self, cmd: &str) {
        match cmd.trim() {
            "" => {}
            "w" | "wq" | "x" => self.cmd_write(),
            "q" => self.cmd_quit(false),
            "q!" => self.cmd_quit(true),
            other => self.notification = Some(format!("unknown command: :{other}")),
        }
    }

    /// `:w` / `:wq` / `:x` — commit the active overlay (a modal editor saves and
    /// closes, so all three behave alike).
    pub(crate) fn cmd_write(&mut self) {
        match &self.overlay {
            Overlay::Create(f) => {
                if f.title_text().is_empty() {
                    self.notification = Some("need a title".into());
                } else {
                    self.commit_form();
                }
            }
            Overlay::Edit(_) => {
                if let Overlay::Edit(ed) = std::mem::replace(&mut self.overlay, Overlay::None) {
                    self.commit_edit(ed);
                }
            }
            Overlay::BlockEdit(_) => {
                if let Overlay::BlockEdit(be) = std::mem::replace(&mut self.overlay, Overlay::None)
                {
                    self.commit_edit(be.editor);
                }
            }
            _ => {}
        }
    }

    /// `:q` — cancel the active overlay (respecting the dirty-discard confirm);
    /// `:q!` force-cancels, discarding unsaved work outright.
    pub(crate) fn cmd_quit(&mut self, force: bool) {
        if force {
            let ov = std::mem::replace(&mut self.overlay, Overlay::None);
            self.delete_draft_of(&ov);
            self.drop_editor(ov);
            self.notification = Some("cancelled".into());
            return;
        }
        let (dirty, msg) = match &self.overlay {
            Overlay::Create(f) => (
                self.form_is_dirty(f),
                if f.is_editing() {
                    "edit cancelled"
                } else {
                    "create cancelled"
                },
            ),
            Overlay::Edit(ed) => (edit_is_dirty(ed), "cancelled"),
            Overlay::BlockEdit(be) => (be.is_dirty(), "cancelled"),
            _ => (false, "cancelled"),
        };
        self.request_cancel(dirty, msg);
    }

    /// Whether a key should trigger a single-line field overlay's cancel/close
    /// path. In vim a lone Esc instead drops the field to Normal (so the
    /// normal-mode motions are reachable) and only Ctrl-C or a rapid double-Esc
    /// cancels; emacs keeps the familiar single-Esc-cancels.
    pub(crate) fn field_cancel(&self, k: KeyEvent, double_esc: bool) -> bool {
        (k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c'))
            || double_esc
            || (k.code == KeyCode::Esc && !self.editor_vim())
    }

    pub(crate) fn handle_overlay_key(&mut self, k: KeyEvent) {
        // An active `:` command line intercepts everything until it resolves.
        if self.cmdline.is_some() {
            self.handle_cmdline_key(k);
            return;
        }
        if self.opens_keys_popup(&k) {
            self.keys_popup = true;
            return;
        }
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        // A rapid double-Esc acts as Ctrl-C (cancel) in editor overlays, so Esc
        // can otherwise mean "leave Insert for Normal" without trapping the user.
        let double_esc = k.code == KeyCode::Esc && self.register_double_esc();
        if matches!(self.overlay, Overlay::Drawer(_)) {
            self.handle_drawer_key(k, double_esc);
            return;
        }
        if matches!(self.overlay, Overlay::Create(_)) {
            self.handle_create_key(k, double_esc);
            return;
        }
        if matches!(self.overlay, Overlay::Help(_)) {
            self.handle_help_key(k);
            return;
        }
        if matches!(self.overlay, Overlay::ViewPicker(_)) {
            self.handle_view_picker_key(k);
            return;
        }
        // The fuzzy picker: nav/commit/cancel are intercepted; everything else
        // edits the query (and resets the selection to the top match).
        if matches!(self.overlay, Overlay::Fuzzy(_)) {
            // In Normal mode j/k move the result selection (the query's own j/k
            // have no single-line meaning).
            let q_normal = matches!(&self.overlay, Overlay::Fuzzy(fp)
                if fp.query.borrow().mode == EditorMode::Normal);
            let up = k.code == KeyCode::Up
                || (ctrl && k.code == KeyCode::Char('p'))
                || (q_normal && k.code == KeyCode::Char('k'));
            let down = matches!(k.code, KeyCode::Down | KeyCode::Tab)
                || (ctrl && k.code == KeyCode::Char('n'))
                || (q_normal && k.code == KeyCode::Char('j'));
            // Once the query is in Normal mode (after the first Esc dropped it
            // there), a single further Esc closes the picker — no rapid
            // double-Esc needed. Ctrl-C still cancels from anywhere.
            let esc_from_normal = q_normal && k.code == KeyCode::Esc;
            if self.field_cancel(k, double_esc) || esc_from_normal {
                // A picker opened over an editor (ref autocomplete) returns there;
                // a top-level picker just closes.
                let back = if let Overlay::Fuzzy(fp) = &mut self.overlay {
                    fp.return_to.take()
                } else {
                    None
                };
                match back {
                    Some(b) => self.overlay = *b,
                    None => {
                        self.overlay = Overlay::None;
                        self.notification = Some("cancelled".into());
                    }
                }
            } else if k.code == KeyCode::Enter {
                if let Overlay::Fuzzy(fp) = std::mem::replace(&mut self.overlay, Overlay::None) {
                    self.commit_fuzzy(fp);
                }
            } else if up {
                if let Overlay::Fuzzy(fp) = &mut self.overlay {
                    fp.sel = fp.sel.saturating_sub(1);
                }
            } else if down {
                let total = match &self.overlay {
                    Overlay::Fuzzy(fp) => fuzzy_total(self, fp),
                    _ => 0,
                };
                if let Overlay::Fuzzy(fp) = &mut self.overlay {
                    if total > 0 {
                        fp.sel = (fp.sel + 1).min(total - 1);
                    }
                }
            } else if let Overlay::Fuzzy(fp) = &mut self.overlay {
                fp.handler.on_key_event(k, &mut fp.query.borrow_mut());
                fp.sel = 0;
            }
            return;
        }
        // Inline search: every keystroke edits the global query for instant
        // preview; Enter keeps it, Esc restores the pre-search query.
        if matches!(self.overlay, Overlay::Search(_)) {
            if self.field_cancel(k, double_esc) {
                let saved = match &self.overlay {
                    Overlay::Search(sb) => sb.saved.clone(),
                    _ => None,
                };
                self.query = saved;
                self.overlay = Overlay::None;
                self.clamp_cursor();
                self.notification = Some("search cleared".into());
            } else if k.code == KeyCode::Enter {
                let (q, widen) = match &self.overlay {
                    Overlay::Search(sb) => (sb.query_text(), sb.widen),
                    _ => (String::new(), false),
                };
                self.overlay = Overlay::None;
                // A kept query is already visible as its chip; only the
                // empty commit (which clears it) says anything.
                if q.is_empty() {
                    self.notification = Some("search cleared".into());
                } else if widen {
                    self.widen();
                }
            } else {
                if let Overlay::Search(sb) = &mut self.overlay {
                    sb.handler.on_key_event(k, &mut sb.query.borrow_mut());
                }
                let q = match &self.overlay {
                    Overlay::Search(sb) => sb.query_text(),
                    _ => String::new(),
                };
                self.query = if q.is_empty() { None } else { Some(q) };
                self.query_changed();
            }
            return;
        }
        // The pane's find edits the search register: live-highlight matches;
        // Enter keeps, Esc restores (yaks-84e0, yaks-c215).
        if matches!(self.overlay, Overlay::Find(_)) {
            self.handle_find_key(k, double_esc);
            return;
        }
        // Editors are handled in place (most keys flow to edtui); only the
        // Pick/Confirm variants move their action out on resolution.
        if matches!(self.overlay, Overlay::BlockEdit(_)) && self.is_draft_revert(&k) {
            self.revert_comment_draft();
            return;
        }
        if matches!(self.overlay, Overlay::Edit(_) | Overlay::BlockEdit(_)) {
            let scope = self.link_scope();
            let (key, dirty) = match &mut self.overlay {
                Overlay::Edit(ed) => {
                    let key = editor_key(ed, k, double_esc, &scope);
                    (key, edit_is_dirty(ed))
                }
                Overlay::BlockEdit(be) => {
                    let key = editor_key(&mut be.editor, k, double_esc, &scope);
                    (key, be.is_dirty())
                }
                _ => unreachable!(),
            };
            match key {
                EditKey::Commit => match std::mem::replace(&mut self.overlay, Overlay::None) {
                    Overlay::Edit(ed) => self.commit_edit(ed),
                    Overlay::BlockEdit(be) => self.commit_edit(be.editor),
                    _ => {}
                },
                EditKey::Complete(c) => self.open_ref_picker(&c),
                EditKey::Cmdline => self.cmdline = Some(String::new()),
                EditKey::Cancel => self.request_cancel(dirty, "cancelled"),
                EditKey::Handled => {}
            }
            // The editor may have grown or shrunk: keep all of it on screen.
            self.show_block_editor();
            return;
        }
        match std::mem::replace(&mut self.overlay, Overlay::None) {
            Overlay::None
            | Overlay::Edit(_)
            | Overlay::BlockEdit(_)
            | Overlay::Fuzzy(_)
            | Overlay::Search(_)
            | Overlay::Drawer(_)
            | Overlay::Create(_)
            | Overlay::Find(_)
            | Overlay::ViewPicker(_)
            | Overlay::Help(_) => {}
            Overlay::TakeOut(t) => self.take_out_key(t, k),
            Overlay::Pick {
                prompt,
                keys,
                action,
            } => match k.code {
                KeyCode::Esc => self.notification = Some("cancelled".into()),
                KeyCode::Char(c) if keys.contains(c) => self.resolve_pick(action, c),
                _ => {
                    self.overlay = Overlay::Pick {
                        prompt,
                        keys,
                        action,
                    }
                }
            },
            Overlay::Confirm {
                prompt,
                action: ConfirmAction::KeepDraft,
            } => self.keep_draft_key(prompt, k.code),
            Overlay::Confirm { prompt, action } => match k.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => self.resolve_confirm(action),
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc | KeyCode::Enter => {
                    // Declining a discard-confirm returns to the stashed editor.
                    if matches!(action, ConfirmAction::DiscardEdit) {
                        if let Some(ov) = self.dirty_cancel.take() {
                            self.overlay = ov;
                        }
                    } else {
                        self.notification = Some("cancelled".into());
                    }
                }
                _ => self.overlay = Overlay::Confirm { prompt, action },
            },
        }
    }

    pub(crate) fn commit_edit(&mut self, ed: Editor) {
        let text = ed.text();
        let cursor_row = ed.state.borrow().cursor.row;
        match ed.action {
            EditAction::Labels(id) => {
                let new = crate::model::normalize_tags([&text]);
                let cur = self.task(&id).map(|t| t.tags.clone()).unwrap_or_default();
                let Some((add, remove)) = crate::model::tag_edit(&cur, &new) else {
                    self.notification = Some(format!("{id} tags unchanged"));
                    return;
                };
                let shown = if new.is_empty() {
                    "(none)".to_string()
                } else {
                    new.join(", ")
                };
                self.apply_edit(
                    &id,
                    TaskEdit {
                        add_tags: add,
                        remove_tags: remove,
                        ..Default::default()
                    },
                    format!("{id} tags: {shown}"),
                );
            }
            EditAction::Comment(id) => {
                let sent = self.commit_comment(&id, text.clone());
                if sent {
                    self.delete_draft(&DraftKey::Comment(id));
                } else if !text.trim().is_empty() {
                    self.save_comment_draft(&id, &text);
                }
            }
            EditAction::Block { id, block } => self.commit_block(&id, block, text, cursor_row),
            EditAction::Attach(id) => self.commit_attach(id, text),
            EditAction::AttachPaste { id, default, data } => {
                let name = if text.trim().is_empty() {
                    Some(default)
                } else {
                    crate::farm::attachment_name(&text, "paste.png")
                };
                let taken = |n: &str| {
                    self.farm
                        .as_ref()
                        .is_some_and(|h| crate::store::artifact_dir(h.root(), &id).join(n).exists())
                };
                match name {
                    Some(n) if taken(&n) => {
                        self.notification = Some(format!("{id} already has {n}"))
                    }
                    Some(n) => self.attach_bytes(&id, &n, &data),
                    None => self.notification = Some(format!("invalid name: {}", text.trim())),
                }
            }
            EditAction::RenameAttachment { id, old } => {
                self.commit_rename_attachment(id, old, text)
            }
            EditAction::EditAttachment(v, from) => self.commit_attachment_edit(v, from, text),
            EditAction::NoteOnDok(v, from) => self.commit_dok_note(v, from, &text),
            EditAction::NewDok => self.commit_new_dok(&text),
            EditAction::Ask(id) => self.commit_needs(&id, NeedsVerb::Ask, &text),
            EditAction::Answer(id) => self.commit_needs(&id, NeedsVerb::Answer, &text),
            EditAction::Request(id) => self.commit_needs(&id, NeedsVerb::Request, &text),
            EditAction::Shear(target) => self.commit_shear(target, &text),
            EditAction::Snooze(ids) => self.commit_snooze(ids, &text),
            EditAction::SaveView => self.save_current_view(text),
            EditAction::RenameView { index } => {
                let name = text.trim().to_string();
                if !name.is_empty() && index < self.views.len() {
                    self.views[index].name = name;
                    self.persist_views();
                }
                // Return to the picker on the renamed row.
                self.overlay = Overlay::ViewPicker(index.min(self.views.len().saturating_sub(1)));
            }
        }
    }

    /// Save the ask, answer or request editor: `needs_edit` with the trimmed
    /// text as the note (none when empty), then, as after `M`, the line cursor
    /// goes to the new note.
    fn commit_needs(&mut self, id: &str, verb: NeedsVerb, text: &str) {
        let note = text.trim();
        self.needs_edit(id, verb, (!note.is_empty()).then_some(note));
        self.focus_new_comment();
    }

    /// Append `text` to `id` as a new comment (an empty one is a no-op);
    /// whether it was written.
    pub(crate) fn commit_comment(&mut self, id: &str, text: String) -> bool {
        if text.trim().is_empty() {
            self.notification = Some("comment cancelled".into());
            return true;
        }
        // Attribute TUI comments like CLI ones: $YAKS_ACTOR, else git
        // user (no --as in the TUI). Resolved lazily here so the
        // read-only/snapshot constructor stays pure (no git subprocess).
        let outcome = self.apply_edit(
            id,
            TaskEdit {
                note: Some(text),
                actor: crate::actor::resolve(None),
                ..Default::default()
            },
            format!("comment added to {id}"),
        );
        self.focus_new_comment();
        outcome == Some(UpdateOutcome::Updated)
    }

    /// End a ref/dok completion: replace the typed token in the editor the
    /// picker was opened over with `picked` (if any), and always return to
    /// that editor — even on an empty pick, so it is never lost.
    fn finish_insert(&mut self, mut fp: FuzzyPick, picked: Option<String>) {
        let Some(back) = fp.return_to.take() else {
            return;
        };
        let mut ov = *back;
        let mut redo_preview = false;
        if let Some(id) = &picked {
            // Replace the typed token with the chosen id or path, in
            // whichever editor the picker was opened over.
            match &mut ov {
                Overlay::Edit(ed) if fp.tags.is_some() => {
                    insert_tag(&mut ed.handler, &ed.state, id, fp.replace_len);
                }
                Overlay::Edit(ed) => {
                    delete_into(&mut ed.handler, &ed.state, fp.replace_len);
                    insert_into(&mut ed.handler, &ed.state, id);
                }
                Overlay::Drawer(d) => {
                    insert_tag(&mut d.handler, &d.tags, id, fp.replace_len);
                    redo_preview = true;
                }
                Overlay::BlockEdit(be) => {
                    let ed = &mut be.editor;
                    delete_into(&mut ed.handler, &ed.state, fp.replace_len);
                    insert_into(&mut ed.handler, &ed.state, id);
                }
                Overlay::Create(f) if fp.tags.is_some() => {
                    insert_tag(&mut f.handler, &f.tags, id, fp.replace_len);
                }
                Overlay::Create(f) => {
                    delete_into(&mut f.handler, &f.description, fp.replace_len);
                    insert_into(&mut f.handler, &f.description, id);
                }
                _ => {}
            }
        }
        self.overlay = ov;
        // The filter drawer applies as you type: a picked tag re-runs it.
        if redo_preview {
            self.drawer_live_preview();
        }
    }

    pub(crate) fn commit_fuzzy(&mut self, fp: FuzzyPick) {
        // A tag pick: the chosen tag replaces the partial one in the form.
        if fp.tags.is_some() {
            let picked = tag_candidates(&fp).get(fp.sel).map(|(t, _)| t.clone());
            self.finish_insert(fp, picked);
            return;
        }
        // A `code:`, `commit:`, `<id>/` or `#` pick.
        if let Some(rows) = &fp.rows {
            let link = rows
                .ranked(&fp.query_text())
                .get(fp.sel)
                .map(|r| r.insertion(fp.dest_only));
            self.finish_insert(fp, link);
            return;
        }
        let cands = candidates(self, &fp);
        // Link completion: insert the picked link (if any) and always return
        // to the stashed editor, even on an empty pick, so it is never lost.
        if let FuzzyAction::InsertRef = fp.action {
            let link = cands
                .get(fp.sel)
                .map(|c| if fp.dest_only { c.dest() } else { c.link() });
            self.finish_insert(fp, link);
            return;
        }
        // The selection: `None` = the clear-parent row, `Some` = a row. Bail
        // if it points at nothing.
        let picked = if fp.allow_none && fp.sel == 0 {
            Some(None)
        } else {
            let at = fp.sel - (fp.allow_none as usize);
            cands.get(at).map(|c| Some((c.kind, c.open.to_string())))
        };
        let Some(picked) = picked else {
            self.notification = Some("nothing selected".into());
            return;
        };
        match fp.action {
            // Add-dependency and reparent offer only yaks (`offers_docs`).
            FuzzyAction::AddDep(id) => {
                let Some((_, dep)) = picked else { return };
                let Some(h) = &self.farm else { return };
                match h.dep_add(&id, &dep) {
                    Ok(DepOutcome::Added) => {
                        self.apply_yaks([id.as_str()], crate::tui::refresh::Keep::Clamp);
                        self.notification = Some(format!("{id} depends on {dep}"));
                    }
                    Ok(DepOutcome::AlreadyDep) => {
                        self.notification = Some(format!("{id} already depends on {dep}"))
                    }
                    Ok(_) => self.notification = Some("dependency not added".into()),
                    Err(e) => self.notification = Some(format!("error: {e}")),
                }
            }
            FuzzyAction::Reparent(id) => {
                let Some(h) = &self.farm else { return };
                match h.reparent(&id, picked.map(|(_, key)| key)) {
                    Ok(Reparent::Done { new_parent }) => {
                        self.apply_yaks([id.as_str()], crate::tui::refresh::Keep::Clamp);
                        self.notification = Some(match new_parent {
                            Some(p) => format!("{id} reparented under {p}"),
                            None => format!("{id} moved to top level"),
                        });
                    }
                    Ok(Reparent::Error(m)) => self.notification = Some(m),
                    Err(e) => self.notification = Some(format!("error: {e}")),
                }
            }
            // The one opener: a yak's detail, a document in the viewer, an
            // attachment or directory as the link to it, a shed's pane.
            FuzzyAction::Goto => match picked {
                Some((PickKind::Yak, id)) => self.goto_task(&id),
                Some((PickKind::Shed, name)) => self.goto_shed(&name),
                Some((PickKind::Attachment | PickKind::Directory, dest)) => {
                    let place = self.place_of_dest(&dest);
                    self.open_place(&place);
                }
                Some((_, path)) => self.open_farm_doc(&path, None, None),
                None => {}
            },
            FuzzyAction::InsertRef => unreachable!("InsertRef is handled before this match"),
        }
    }

    pub(crate) fn resolve_pick(&mut self, action: PickAction, c: char) {
        match action {
            PickAction::BulkState(ids) => {
                let dest = match c {
                    'h' => Status::Hairy,
                    's' => Status::Shaving,
                    'n' => Status::Shorn,
                    'x' => Status::Dead,
                    _ => return,
                };
                if dest == Status::Shorn {
                    self.open_shear_comment(ShearTarget::Bulk(ids));
                } else {
                    self.bulk_transition(&ids, dest, None);
                }
            }
            PickAction::State(id) => {
                let dest = match c {
                    'h' => Status::Hairy,
                    's' => Status::Shaving,
                    'n' => Status::Shorn,
                    'x' => Status::Dead,
                    _ => return,
                };
                if self.task(&id).map(|t| t.status) == Some(dest) {
                    self.notification = Some(format!("{id} already {}", status_word(dest)));
                    return;
                }
                if dest == Status::Shorn {
                    self.open_shear_comment(ShearTarget::One(id));
                } else {
                    self.transition_one(&id, dest, None);
                }
            }
            PickAction::Priority(id) => {
                let Some(p) = c.to_digit(10).map(|d| d as u8) else {
                    return;
                };
                if self.task(&id).map(|t| t.priority) == Some(p) {
                    self.notification = Some(format!("{id} already p{p}"));
                    return;
                }
                self.apply_edit(
                    &id,
                    TaskEdit {
                        priority: Some(p),
                        ..Default::default()
                    },
                    format!("{id} → p{p}"),
                );
            }
            PickAction::Type(id) => {
                let kind = match c {
                    't' => "task",
                    'b' => "bug",
                    'f' => "feature",
                    'i' => "idea",
                    _ => return,
                };
                if self.task(&id).map(|t| t.kind.as_str()) == Some(kind) {
                    self.notification = Some(format!("{id} already {kind}"));
                    return;
                }
                self.apply_edit(
                    &id,
                    TaskEdit {
                        kind: Some(kind.to_string()),
                        ..Default::default()
                    },
                    format!("{id} → {kind}"),
                );
            }
            PickAction::Herd(id, herds) => {
                // The digit key is 1-based into the candidate herds.
                let Some(idx) = c.to_digit(10).map(|d| d as usize) else {
                    return;
                };
                let Some(dest) = idx.checked_sub(1).and_then(|i| herds.get(i)) else {
                    return;
                };
                // Moving herd = renaming the id's prefix, keeping the tail.
                let Some((_, tail)) = id.split_once('-') else {
                    self.notification = Some(format!("{id} has no herd"));
                    return;
                };
                let new_id = format!("{dest}-{tail}");
                let Some(h) = &self.farm else { return };
                match h.rename(&id, &new_id, false) {
                    Ok(RenameOutcome::Done(_)) => {
                        self.apply_write(crate::tui::refresh::Keep::Clamp);
                        self.select_id(&new_id);
                        self.notification = Some(format!("moved to {dest}"));
                    }
                    Ok(RenameOutcome::Collision(t)) => {
                        self.notification = Some(format!("{t} already exists in {dest}"));
                    }
                    Ok(RenameOutcome::NotFound(t)) => {
                        self.notification = Some(format!("{t} not found"));
                    }
                    Ok(RenameOutcome::Invalid(t)) => {
                        self.notification = Some(format!("invalid id {t}"));
                    }
                    Ok(RenameOutcome::NothingToRename) => {
                        self.notification = Some(format!("{id} unchanged"));
                    }
                    Err(e) => self.notification = Some(format!("error: {e}")),
                }
            }
        }
    }

    /// `Z` — snooze the selected yak: a one-line prompt for the new due date.
    pub(crate) fn open_snooze(&mut self) {
        if let Some(id) = self.selected_id() {
            self.open_snooze_prompt(vec![id]);
        }
    }

    /// `Z` with rows marked: snooze them all.
    pub(crate) fn open_snooze_marked(&mut self) {
        let ids: Vec<String> = self.selected.iter().cloned().collect();
        if !ids.is_empty() {
            self.open_snooze_prompt(ids);
        }
    }

    fn open_snooze_prompt(&mut self, ids: Vec<String>) {
        self.open_snooze_prompt_with(ids, "");
    }

    fn open_snooze_prompt_with(&mut self, ids: Vec<String>, seed: &str) {
        let what = match ids.as_slice() {
            [one] => one.clone(),
            many => format!("{} marked", many.len()),
        };
        self.overlay = Overlay::Edit(Editor::new(
            self.editor_vim(),
            true,
            format!("Snooze {what} until (Enter = +1d · +1w · 2026-11-15 · Ctrl-C cancel): "),
            seed,
            EditAction::Snooze(ids),
        ));
    }

    /// Commit a snooze prompt: resolve the typed date like `--due` (so `+2d`
    /// works), then `Farm::snooze` each yak. A date that does not read puts the
    /// prompt back with what was typed and says why; finished yaks are skipped
    /// and counted, as a bulk state move does.
    pub(crate) fn commit_snooze(&mut self, ids: Vec<String>, text: &str) {
        let typed = text.trim();
        let due = match crate::recur::resolve_due_short(
            if typed.is_empty() { "+1d" } else { typed },
            self.clock.today(),
        ) {
            Ok(d) => d,
            Err(why) => {
                self.open_snooze_prompt_with(ids, typed);
                self.notification = Some(why);
                return;
            }
        };
        let actor = crate::actor::resolve(None);
        let Some(h) = &self.farm else { return };
        let (mut moved, mut finished, mut failed) = (0usize, 0usize, 0usize);
        for id in &ids {
            match h.snooze(id, &due, actor.as_deref()) {
                Ok(crate::farm::SnoozeOutcome::Snoozed) => moved += 1,
                Ok(crate::farm::SnoozeOutcome::Finished(_)) => finished += 1,
                Ok(crate::farm::SnoozeOutcome::NotFound) | Err(_) => failed += 1,
            }
        }
        self.selected.clear();
        self.apply_yaks(
            ids.iter().map(String::as_str),
            crate::tui::refresh::Keep::Selection,
        );
        let mut msg = match ids.as_slice() {
            [one] if moved == 1 => format!("{one} snoozed until {due}"),
            _ => format!("{moved}/{} snoozed until {due}", ids.len()),
        };
        if finished > 0 {
            msg.push_str(&format!(" · {finished} skipped: already finished"));
        }
        if failed > 0 {
            msg.push_str(&format!(" · {failed} failed"));
        }
        self.notification = Some(msg);
    }

    /// Shearing from a state picker first asks for the change line
    /// (yaks-bcb8): a single yak's prompt starts with its title, for the
    /// human to edit, and Enter writes the text as the yak's `kind: change`
    /// note with the shear. A line describes one yak, so a marked set's
    /// prompt stays an optional comment, recorded as a plain note on each
    /// (the evidence note `doctor --strict` looks for, yaks-27c6). Enter on
    /// an empty line shears with no note; cancel (Ctrl-C, or Esc in emacs)
    /// leaves the yak(s) as they were.
    pub(crate) fn open_shear_comment(&mut self, target: ShearTarget) {
        let (label, initial) = match &target {
            ShearTarget::One(id) => (
                format!(
                    "Shear {id} — change line (edit; empty for none · Enter shears · Ctrl-C cancel): "
                ),
                self.task(id).map(|t| t.title.clone()).unwrap_or_default(),
            ),
            ShearTarget::Bulk(ids) => (
                format!(
                    "Shear {} marked — optional comment (Enter shears · Ctrl-C cancel): ",
                    ids.len()
                ),
                String::new(),
            ),
        };
        let editor = Editor::new(
            self.editor_vim(),
            true,
            label,
            &initial,
            EditAction::Shear(target),
        );
        // The title is a start to edit: type after it, not before it.
        editor.state.borrow_mut().cursor = edtui::Index2::new(0, initial.chars().count());
        self.overlay = Overlay::Edit(editor);
    }

    /// Commit a shear prompt: one yak's text is its change line, written with
    /// the move; a marked set's non-empty text is a note on each yak before
    /// its move, then the yak(s) move to shorn.
    pub(crate) fn commit_shear(&mut self, target: ShearTarget, text: &str) {
        let text = text.trim();
        match target {
            ShearTarget::One(id) => {
                let change = (!text.is_empty()).then(|| ChangeNote::line(text, None));
                self.transition_one(&id, Status::Shorn, change.as_ref())
            }
            ShearTarget::Bulk(ids) => {
                self.bulk_transition(&ids, Status::Shorn, (!text.is_empty()).then_some(text))
            }
        }
    }

    /// Append `note` (attributed like other TUI notes) to `id` ahead of a
    /// transition, so the note is in place when the yak lands in `dest`.
    fn note_before_move(&self, id: &str, note: Option<&str>, actor: Option<&str>) -> Result<()> {
        let (Some(h), Some(note)) = (&self.farm, note) else {
            return Ok(());
        };
        h.update(
            id,
            TaskEdit {
                note: Some(note.to_string()),
                actor: actor.map(str::to_string),
                ..Default::default()
            },
        )
        .map(|_| ())
    }

    /// Move one yak to `dest`, writing `change` with the move when given.
    pub(crate) fn transition_one(&mut self, id: &str, dest: Status, change: Option<&ChangeNote>) {
        let actor = crate::actor::resolve(None);
        let Some(h) = &self.farm else { return };
        // `transition_noting` refuses under the lock before it writes anything,
        // and writes the change line only for a move that happens, so a refused
        // move leaves no note behind (yaks-35a4) without a check out here.
        match h.transition_noting(id, dest, actor.as_deref(), change) {
            Ok((MoveOutcome::Moved, lifted)) => {
                let touched = std::iter::once(id).chain(lifted.iter().map(String::as_str));
                self.apply_yaks(touched, crate::tui::refresh::Keep::Clamp);
                let mut msg = format!("{id} → {}", status_word(dest));
                if !lifted.is_empty() {
                    // Shaving took hairy ancestors along (yaks-cfa6).
                    msg.push_str(&format!(" (with {})", lifted.join(", ")));
                }
                self.notification = Some(msg);
            }
            Ok((MoveOutcome::AlreadyThere, _)) => {
                self.notification = Some(format!("{id} already {}", status_word(dest)))
            }
            Ok((MoveOutcome::NotFound, _)) => self.notification = Some(format!("{id} not found")),
            Err(e) => self.notification = Some(format!("error: {e}")),
        }
    }

    /// Move every marked id to `dest` (recording `note` on each first when
    /// given), then clear the marks and report the count.
    pub(crate) fn bulk_transition(&mut self, ids: &[String], dest: Status, note: Option<&str>) {
        // The family invariant (yaks-9b41) is the farm's to enforce: a
        // finishing move refuses a yak with open children, an opening one a yak
        // under a finished parent. Walk the marks in the farm's batch order, so
        // a marked family moves whole, and report what was refused as skipped
        // rather than failed (the single slaughter path, open_slaughter_confirm,
        // offers to take the family instead; yaks-5c51).
        let Some(h) = &self.farm else { return };
        let ordered = h.batch_order(ids, dest).unwrap_or_else(|_| ids.to_vec());
        let (mut skipped_kids, mut skipped_parent) = (0usize, 0usize);
        let actor = crate::actor::resolve(None);
        let (mut moved, mut failed) = (0usize, 0usize);
        let mut written: Vec<String> = Vec::new();
        for id in &ordered {
            // Never note a yak that is already there: the move would be a no-op.
            if self.task(id).map(|t| t.status) == Some(dest) {
                continue;
            }
            let Some(h) = &self.farm else { return };
            // Check first, so a refused move leaves no note behind.
            if let Err(e) = h.check_transition(id, dest) {
                if e.downcast_ref::<crate::farm::UnfinishedChildren>()
                    .is_some()
                {
                    skipped_kids += 1;
                } else if e.downcast_ref::<crate::farm::FinishedParent>().is_some() {
                    skipped_parent += 1;
                } else {
                    failed += 1;
                }
                continue;
            }
            if self.note_before_move(id, note, actor.as_deref()).is_err() {
                failed += 1;
                continue;
            }
            let Some(h) = &self.farm else { return };
            // A shave also lifts hairy ancestors; they are written too.
            match h.transition_lifting(id, dest, actor.as_deref()) {
                Ok((MoveOutcome::Moved, lifted)) => {
                    moved += 1;
                    written.extend(lifted);
                }
                Ok(_) => {}
                Err(_) => failed += 1,
            }
        }
        let total = ids.len();
        self.selected.clear();
        // Every id asked about (a note may have landed before a refusal), and
        // what a shave lifted.
        let touched = ordered.iter().chain(&written).map(String::as_str);
        self.apply_yaks(touched, crate::tui::refresh::Keep::Clamp);
        let mut msg = if failed > 0 {
            format!("{moved}/{total} → {} ({failed} failed)", status_word(dest))
        } else {
            format!("{moved}/{total} → {}", status_word(dest))
        };
        if skipped_kids > 0 {
            msg.push_str(&format!(" · {skipped_kids} skipped: unfinished children"));
        }
        if skipped_parent > 0 {
            msg.push_str(&format!(" · {skipped_parent} skipped: parent is finished"));
        }
        self.notification = Some(msg);
    }

    /// Apply `edit` to `id` and report the result as a notification; returns
    /// the outcome (`None` without a farm or on an error) so a caller can act
    /// on a [`UpdateOutcome::Conflict`].
    pub(crate) fn apply_edit(
        &mut self,
        id: &str,
        edit: TaskEdit,
        ok_msg: String,
    ) -> Option<UpdateOutcome> {
        let h = self.farm.as_ref()?;
        let outcome = h.update(id, edit);
        match outcome {
            Ok(UpdateOutcome::Updated) => {
                // Follow the edited yak to its new sorted slot. The cursor is
                // index-based, so an edit that changes the sort key (e.g.
                // priority) would otherwise leave it pointing at whatever yak
                // now sits in that slot (yaks-f207). Capture the id first so we
                // can tell whether the edit filtered it out of view.
                let edited = self.selected_id();
                self.apply_yaks([id], crate::tui::refresh::Keep::Selection);
                // If the edit pushed the yak out of the current filtered/sorted
                // list entirely, close the detail pane -- what you were looking
                // at is no longer here (human-confirmed drop-out behavior).
                // (A yak the pane shows from outside the list was never in it.)
                if self.focus == Focus::Detail
                    && self.pane_yak_id().is_none()
                    && edited.is_some_and(|id| {
                        !self
                            .rows()
                            .iter()
                            .any(|r| r.yak().is_some_and(|t| t.id == id))
                    })
                {
                    self.back_to_list();
                }
                self.notification = Some(ok_msg);
            }
            Ok(UpdateOutcome::NoChanges) => self.notification = Some(format!("{id} unchanged")),
            Ok(UpdateOutcome::NotFound) => self.notification = Some(format!("{id} not found")),
            // Nothing was written; show what is on disk now (the caller keeps
            // the user's text, yaks-9f5c).
            Ok(UpdateOutcome::Conflict) => {
                self.apply_yaks([id], crate::tui::refresh::Keep::Selection);
                self.notification = Some(format!("{id} changed on disk; not saved"));
            }
            Err(ref e) => self.notification = Some(format!("error: {e}")),
        }
        outcome.ok()
    }

    pub(crate) fn resolve_confirm(&mut self, action: ConfirmAction) {
        match action {
            // Resolved by `keep_draft_key`, never by a y/N.
            ConfirmAction::KeepDraft => {}
            ConfirmAction::DiscardEdit => {
                // Drop the stashed editor (an attachment edit returns to its viewer).
                if let Some(ov) = self.dirty_cancel.take() {
                    self.drop_editor(ov);
                }
                self.notification = Some("changes discarded".into());
            }
            ConfirmAction::Slaughter(id) => {
                let Some(h) = &self.farm else { return };
                let actor = crate::actor::resolve(None);
                match h.transition(&id, Status::Dead, actor.as_deref()) {
                    Ok(MoveOutcome::Moved) => {
                        self.apply_yaks([id.as_str()], crate::tui::refresh::Keep::Clamp);
                        self.notification = Some(format!("slaughtered {id}"));
                    }
                    Ok(_) => self.notification = Some(format!("{id} not slaughtered")),
                    Err(e) => self.notification = Some(format!("error: {e}")),
                }
            }
            ConfirmAction::SlaughterFamily(id) => {
                let Some(h) = &self.farm else { return };
                let actor = crate::actor::resolve(None);
                match h.slaughter(&id, true, actor.as_deref()) {
                    Ok(crate::farm::SlaughterOutcome::Slaughtered(moved)) => {
                        let touched = moved.iter().map(String::as_str);
                        self.apply_yaks(touched, crate::tui::refresh::Keep::Clamp);
                        let n = moved.len();
                        self.notification = Some(format!("slaughtered {id} + family ({n} yaks)"));
                    }
                    Ok(_) => self.notification = Some(format!("{id} not slaughtered")),
                    Err(e) => self.notification = Some(format!("error: {e}")),
                }
            }
        }
    }
}

/// Route one terminal event: key presses to [`handle_key`], a bracketed paste
/// to [`handle_paste`], mouse to `handle_mouse`. Everything else (resize, focus, releases) is a no-op
/// here — the next frame picks up a resize on its own.
pub(crate) fn handle_event(app: &mut App, ev: Event) {
    match ev {
        Event::Key(k) if k.kind == KeyEventKind::Press => handle_key(app, k),
        Event::Paste(text) => handle_paste(app, &text),
        Event::Mouse(m) => app.handle_mouse(m),
        _ => {}
    }
}

/// Handle `first`, then keep draining already-queued events (`next` returns
/// `None` when the queue is empty) until the queue empties, the app quits, or
/// `budget` elapses — so a burst (a terminal that sends a paste as a keystroke
/// stream) costs one redraw, not one per char (yaks-f2aa), while a flood still
/// can't starve the screen. Returns how many events were handled.
pub(crate) fn pump_events(
    app: &mut App,
    first: Event,
    budget: Duration,
    mut next: impl FnMut() -> io::Result<Option<Event>>,
) -> io::Result<usize> {
    let start = std::time::Instant::now();
    handle_event(app, first);
    let mut n = 1;
    while !app.quit && start.elapsed() < budget {
        let Some(ev) = next()? else { break };
        handle_event(app, ev);
        n += 1;
    }
    Ok(n)
}

/// A bracketed paste (yaks-f2aa): insert the whole text into the focused text
/// field in one go. Content editors (the comment/body `Edit` overlay, the
/// create/edit form's rows) bulk-insert it literally; the live-filter fields
/// (search, detail find, fuzzy query, drawer text rows) replay it as typed chars
/// in Insert so their per-key preview sync runs, newlines flattened. Anywhere
/// else — the list, pickers, confirms — a paste is dropped: pasted text is
/// never a command stream.
pub(crate) fn handle_paste(app: &mut App, text: &str) {
    if let Some(cmd) = &mut app.cmdline {
        cmd.extend(text.chars().map(|c| if c.is_control() { ' ' } else { c }));
        return;
    }
    let field = match &app.overlay {
        Overlay::Edit(ed) => {
            paste_into(&ed.state, text);
            return;
        }
        Overlay::BlockEdit(be) => {
            paste_into(&be.editor.state, text);
            app.show_block_editor();
            return;
        }
        Overlay::Create(f) => {
            if let Some(e) = f.description_editor() {
                paste_into(e, text);
            } else if let Some(e) = f.line_editor() {
                paste_into(e, text);
            }
            return;
        }
        Overlay::Search(sb) | Overlay::Find(sb) => &sb.query,
        Overlay::Fuzzy(fp) => &fp.query,
        Overlay::Drawer(d) => match d.text_editor() {
            Some(e) => e,
            None => return,
        },
        _ => return,
    };
    field.borrow_mut().mode = EditorMode::Insert;
    for c in text.chars() {
        let c = if matches!(c, '\n' | '\r' | '\t') {
            ' '
        } else {
            c
        };
        if !c.is_control() {
            handle_key_inner(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
        }
    }
}

pub(crate) fn handle_key(app: &mut App, k: KeyEvent) {
    // A notification lasts until the next key (or mouse event).
    app.notification = None;
    let was_editing = app.block_edit().is_some();
    handle_key_inner(app, k);
    // The in-place editor closed (saved or cancelled): its rows give way to the
    // block's again, so pull the scroll back into range.
    if was_editing && app.block_edit().is_none() {
        app.settle_detail_scroll();
    }
    // Still editing in place: whatever the key did (a link pick or its cancel
    // hands the editor back after its rows were gone from the pane, yaks-6f42),
    // all of the editor is on screen.
    if app.block_edit().is_some() {
        app.show_block_editor();
    }
    // A no-wrap block's sideways scroll lives only while the cursor is on it.
    app.drop_stale_hscroll();
}

fn handle_key_inner(app: &mut App, k: KeyEvent) {
    // The `?` popup takes the next key, over whatever is under it.
    if app.keys_popup {
        app.handle_keys_popup_key(k);
        return;
    }
    // A modal prompt swallows all other input until resolved (including Ctrl-C,
    // which an editor treats as cancel rather than quitting the app).
    if !matches!(app.overlay, Overlay::None) {
        app.handle_overlay_key(k);
        return;
    }
    // Every other surface is "which one, which command, run it": the list,
    // the detail pane or the open document, by the kind of row under the
    // cursor.
    let ctx = app.surface_ctx();
    if let Some(cmd) = app.keymap.lookup(ctx, app.surface_kind(), &k) {
        app.run_cmd(ctx, cmd);
    }
}

#[cfg(test)]
mod copy_path_tests {
    use super::*;

    fn farm(rel: &str) -> AttachView {
        AttachView::farm_doc(rel, PathBuf::from(rel), "# x\n".into(), None)
    }

    // yaks-a036: `y` with nothing selected copies what the Doks list's `y`
    // copies for the same document, as a yak's pane copies its id.
    #[test]
    fn y_without_a_selection_copies_the_documents_path() {
        assert_eq!(
            farm("doks/design/keys.md").copy_path(),
            "doks/design/keys.md"
        );
        // A source is its one file, `sources/YYYY/MM/<name>.md`, as the list's row.
        assert_eq!(farm("sources/s-1a2b.md").copy_path(), "sources/s-1a2b.md");
        assert_eq!(
            farm("sessions/2026/11/n.md").copy_path(),
            "sessions/2026/11/n.md"
        );
        let mut v = farm("x");
        v.doc = DocKind::Attachment;
        v.target = ".yaks/yaks-0af1/shot.md".into();
        assert_eq!(v.copy_path(), "yaks-0af1/shot.md");
        v.target = "yaks-0af1/shot.md".into();
        assert_eq!(v.copy_path(), "yaks-0af1/shot.md");
    }
}
