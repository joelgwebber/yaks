//! The note format (both shapes), its parsing, and the note texts commands
//! write (transitions, asks, requests, pickups). Split out of `store`
//! (yaks-f734). It still reads the farm's `schema` (the note shape) and
//! formats attachment links through `links`, so it sits with the farm-read
//! layer, not the vocabulary.

use crate::model::Status;
use crate::model::Task;
use std::fs;
use std::path::Path;

/// The text of a transition entry: `moved: <from> -> <to>`, one line that
/// tells a status move from a free-form note in `yaks log` and the detail view.
pub fn transition_text(from: Status, to: Status) -> String {
    format!("moved: {} -> {}", from.as_str(), to.as_str())
}

/// True iff `text` is exactly a transition entry (`moved: <status> -> <status>`),
/// as written by [`transition_text`]. Strict doctor uses it so that the move
/// into `shorn` does not count as the evidence note that shearing requires.
pub fn is_transition_text(text: &str) -> bool {
    let Some((from, to)) = text
        .strip_prefix("moved: ")
        .and_then(|r| r.split_once(" -> "))
    else {
        return false;
    };
    let status = |s: &str| matches!(s, "hairy" | "shaving" | "shorn" | "dead");
    status(from) && status(to)
}

/// The `needs` metadata value of an `answer` note that leaves the yak with no
/// `needs` (`answer --done`, or a yak that had none).
pub const NEEDS_NONE: &str = "none";

/// Prefix of the first line of an `ask` note: `asked: needs <who>`. It marks
/// which note raised the question, so the reply detection can tell the asker's
/// own note from a later one by someone else. The question (if any) follows
/// after a blank line.
const ASK_PREFIX: &str = "asked: needs ";

/// The text `ask` records: the marker line, then the question if there is one.
pub fn ask_text(needs: &str, question: Option<&str>) -> String {
    match question {
        Some(q) => format!("{ASK_PREFIX}{needs}\n\n{q}"),
        None => format!("{ASK_PREFIX}{needs}"),
    }
}

/// True iff `text` is an `ask` note written by [`ask_text`].
pub fn is_ask_text(text: &str) -> bool {
    text.lines()
        .next()
        .is_some_and(|l| l.starts_with(ASK_PREFIX))
}

/// Prefix of the first line of a `request` note: `requested: needs agent`. It
/// marks a hand-off to an agent that no question preceded, so the inbox can
/// tell a request from an answer. The request text (if any) follows after a
/// blank line.
const REQUEST_LINE: &str = "requested: needs agent";

/// The text `request` records: the marker line, then the request if there is one.
pub fn request_text(request: Option<&str>) -> String {
    match request {
        Some(r) => format!("{REQUEST_LINE}\n\n{r}"),
        None => REQUEST_LINE.to_string(),
    }
}

/// A canned request (`request --kind`, `bulk --request`): a chore whose whole
/// instruction is written into the request note, so the agent reading the
/// inbox needs no skill to know what to do. The texts live only here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum RequestKind {
    /// Reshape the body so it renders as CommonMark and scans easily,
    /// keeping what it says.
    Tidy,
    /// Append one summary note.
    Summarize,
}

impl RequestKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RequestKind::Tidy => "tidy",
            RequestKind::Summarize => "summarize",
        }
    }

    /// The instruction recorded for yak `id`. Its first line names the kind,
    /// so a human scanning the yak or the inbox sees which chore it is.
    pub fn instruction(self, id: &str) -> String {
        match self {
            RequestKind::Tidy => format!(
                "Tidy request: reshape this yak's description and every note so each renders as intended under CommonMark and scans easily, keeping what it says.\n\n\
                 Put a blank line between blocks and make run-on facts a list. \
                 Add missing code formatting: fence commands, code and pasted output as a block with a language (```` ```sh ````), and put inline commands, paths, flags and symbols in backticks. \
                 Link what is written bare, as the lint finds it (`yaks list --lint` lists the yaks with findings; every write prints each one with its fix): a yak id as `[id](id)`, a commit as `[sha](commit:sha)`, a path of the code repo as `[path](code:path)`, a farm path as a link to it, a `--flag` or `~/` path in backticks. \
                 Where a paragraph enumerates inline (`(1) ... (2) ...`, or `X, or Y, or Z` strung across clauses) or packs several separate points, split it into a lead-in and a list. \
                 Change only the connecting words that needs (a colon, a dropped `and`/`or`, a capital): never a fact, a name, a note header (`#### <ts>` and the italic line under it, or `▸ <ts> [actor]` in an older farm) or the frontmatter. \
                 Edit the file at `yaks path {id}` directly: `update --description` replaces the whole body, notes included. \
                 Then `yaks pickup {id} --drop-request`, which removes this request note, so no new note is left behind."
            ),
            RequestKind::Summarize => format!(
                "Summarize request: append one note summarizing this yak: its current state, the decisions made, and what is left.\n\n\
                 Change nothing else. \
                 Add it with `yaks update {id} --note -`, then `yaks pickup {id} --drop-request`, which removes this request note."
            ),
        }
    }
}

/// The request a `request` records under its marker line: the kind's
/// instruction (if any), then the extra note (if any) after a blank line.
/// `None` when both are absent.
pub fn compose_request(id: &str, kind: Option<RequestKind>, extra: Option<&str>) -> Option<String> {
    match (kind.map(|k| k.instruction(id)), extra) {
        (Some(k), Some(e)) => Some(format!("{k}\n\n{e}")),
        (Some(k), None) => Some(k),
        (None, e) => e.map(str::to_string),
    }
}

/// True iff `text` is a `request` note written by [`request_text`].
pub fn is_request_text(text: &str) -> bool {
    text.lines().next() == Some(REQUEST_LINE)
}

/// Why a yak is awaiting an agent (`needs: agent`). Derived, never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentWhy {
    /// A human answered a question (`answer`).
    Answered,
    /// A human handed the yak over with no prior question (`request`).
    Requested,
}

impl AgentWhy {
    pub fn as_str(self) -> &'static str {
        match self {
            AgentWhy::Answered => "answered",
            AgentWhy::Requested => "requested",
        }
    }
}

/// Derived, never stored: why a `needs: agent` yak awaits an agent. The
/// latest `ask`/`request` marker note decides: a `request` marker means
/// `Requested`; anything else (an ask then an answer, or a hand-set value with
/// no marker) is `Answered`. `None` for a yak not awaiting an agent.
pub fn agent_why(task: &Task) -> Option<AgentWhy> {
    if !task.awaiting_agent() {
        return None;
    }
    let notes = parse_notes(&task.body);
    let latest = notes
        .iter()
        .rfind(|n| is_ask_text(&n.text) || is_request_text(&n.text));
    Some(match latest {
        Some(n) if is_request_text(&n.text) => AgentWhy::Requested,
        _ => AgentWhy::Answered,
    })
}

/// The first line of a `pickup` note.
const PICKUP_LINE: &str = "picked up";

/// The text `pickup` records: `picked up`, then the note if there is one.
pub fn pickup_text(note: Option<&str>) -> String {
    match note {
        Some(n) => format!("{PICKUP_LINE}\n\n{n}"),
        None => PICKUP_LINE.to_string(),
    }
}

fn is_pickup_text(text: &str) -> bool {
    text.lines().next() == Some(PICKUP_LINE)
}

/// `body` without its latest `request` note block (its header and text), the
/// rest unchanged; `None` if it has no request note. What
/// `pickup --drop-request` writes once the request is done (yaks-092f).
pub fn drop_latest_request(body: &str) -> Option<String> {
    let lines: Vec<&str> = body.lines().collect();
    let (shape, starts) = scan_notes(&lines);
    let shape = shape?;
    let end_of = |k: usize| starts.get(k + 1).copied().unwrap_or(lines.len());
    // The text starts after the header: the marker and its metadata block, or
    // the heading and its italic line.
    let text_from = |k: usize| parse_note_head(&lines, shape, starts[k], end_of(k)).after;
    let k = (0..starts.len()).rev().find(|&k| {
        is_request_text(
            lines[text_from(k).min(end_of(k))..end_of(k)]
                .join("\n")
                .trim(),
        )
    })?;
    let before = lines[..starts[k]].join("\n");
    let before = before.trim_end();
    let after = lines[end_of(k)..].join("\n");
    Some(match (before.is_empty(), after.is_empty()) {
        (_, true) => before.to_string(),
        (true, false) => after,
        (false, false) => format!("{before}\n\n{after}"),
    })
}

/// Derived, never stored: has someone other than the asker written a plain
/// note since the question was raised? True for a yak that is awaiting a human
/// whose latest note after its latest `ask` note is by a different actor than
/// the asker (a reply that did not use `answer`). Transition (`moved:`) and
/// `pickup` entries are not replies. A yak with no `ask` note (a hand-set or
/// pre-marker `needs:`) has no known asker and is never `replied`.
pub fn is_replied(task: &Task) -> bool {
    if !task.awaiting_human() {
        return false;
    }
    let notes = parse_notes(&task.body);
    let Some(ask_at) = notes.iter().rposition(|n| is_ask_text(&n.text)) else {
        return false;
    };
    let asker = &notes[ask_at].actor;
    notes[ask_at + 1..]
        .iter()
        .rfind(|n| !is_transition_text(&n.text) && !is_pickup_text(&n.text))
        .is_some_and(|n| &n.actor != asker)
}

/// The two on-disk shapes of a note.
///
/// - [`NoteShape::Old`] (schema 8 and earlier): `---`, `▸ <ts> [<actor>]`,
///   optional `key: value` lines closed by `---`, then the text.
/// - [`NoteShape::New`] (schema 9, [`NEW_NOTES_SCHEMA`]): a `#### <ts>` heading
///   (an anchor on GitHub: `2026-11-04t221303z`), an italic line
///   `*actor · key: value*` when the note has an actor or metadata, then the
///   text. See the design dok `/doks/design/note-format.md`.
///
/// Readers accept both, per body ([`scan_notes`]); writers write one, never
/// mixing: the shape of the notes the body already has, else the farm's
/// ([`NoteShape::of_farm`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoteShape {
    #[default]
    Old,
    New,
}

/// The first schema whose notes are written in [`NoteShape::New`]. A farm
/// below it must stay readable by the yaks that wrote it, so it keeps writing
/// [`NoteShape::Old`] until `yaks migrate` converts it.
pub const NEW_NOTES_SCHEMA: u32 = 9;

impl NoteShape {
    /// The shape a farm at schema `v` writes.
    pub fn of_schema(v: u32) -> NoteShape {
        if v >= NEW_NOTES_SCHEMA {
            NoteShape::New
        } else {
            NoteShape::Old
        }
    }

    /// The shape the farm at `root` writes, from its `schema` marker. A missing
    /// or unreadable marker is the old shape, as it is for [`schema_status`].
    pub fn of_farm(root: &Path) -> NoteShape {
        fs::read_to_string(root.join("schema"))
            .ok()
            .and_then(|raw| raw.trim().parse::<u32>().ok())
            .map_or(NoteShape::Old, NoteShape::of_schema)
    }
}

/// The shape of the notes in `body`, `None` for a body with none.
pub fn body_shape(body: &str) -> Option<NoteShape> {
    scan_notes(&body.lines().collect::<Vec<_>>()).0
}

/// Append a timestamped note block to a body in the old shape
/// (`<body>\n\n---\n\u{25b8} <ts>\n\n<note>`; no leading blank line when empty),
/// or in the shape of the notes the body already has. Production code that
/// knows its farm calls [`append_note_meta_in`] instead.
///
/// The blank line after the marker makes it a paragraph of its own in any
/// CommonMark viewer (schema 5; schema 4 wrote the note right under it, and
/// every reader still accepts that shape).
/// An optional actor is stamped onto the marker line as `\u{25b8} <ts> [<actor>]`;
/// an absent or empty actor writes the bare `\u{25b8} <ts>` form, so this is
/// byte-for-byte compatible with pre-actor notes and needs no migration.
#[cfg_attr(not(test), allow(dead_code))] // the commands all write metadata now
pub fn append_note(body: &str, ts: &str, actor: Option<&str>, note: &str) -> String {
    append_note_meta(body, ts, actor, &[], note)
}

/// [`append_note_meta_in`] for a farm that writes the old shape: what the
/// tests and fixtures use. A command that knows its farm calls the `_in` form.
#[cfg_attr(not(test), allow(dead_code))]
pub fn append_note_meta(
    body: &str,
    ts: &str,
    actor: Option<&str>,
    meta: &[(&str, &str)],
    note: &str,
) -> String {
    append_note_meta_in(NoteShape::Old, body, ts, actor, meta, note)
}

/// Append a note with note metadata (yaks-6a11). Written in the shape of the
/// notes `body` already has, else in `shape` (the farm's, from
/// [`NoteShape::of_farm`]), so a body never mixes shapes. Old shape:
///
/// ```text
/// ---
/// ▸ <ts> [<actor>]
/// kind: checkpoint
/// commit: 47076b0
/// ---
///
/// <note>
/// ```
///
/// New shape:
///
/// ```text
/// #### <ts>
///
/// *<actor> · kind: checkpoint · commit: 47076b0*
///
/// <note>
/// ```
///
/// Empty `meta` and no actor writes exactly what [`append_note`] always wrote
/// (old) or just the heading (new). Values are single-line scalars, quoted like
/// frontmatter values when YAML would misread them; a line break in a value
/// becomes a space.
pub fn append_note_meta_in(
    shape: NoteShape,
    body: &str,
    ts: &str,
    actor: Option<&str>,
    meta: &[(&str, &str)],
    note: &str,
) -> String {
    let shape = body_shape(body).unwrap_or(shape);
    let desc = body.trim_end();
    let sep = if desc.is_empty() { "" } else { "\n\n" };
    format!("{desc}{sep}{}", format_note(shape, ts, actor, meta, note))
}

/// One note block in `shape`, with no separator before it. The single source
/// of both shapes, shared with the TUI's comment assembly and the converter.
pub fn format_note(
    shape: NoteShape,
    ts: &str,
    actor: Option<&str>,
    meta: &[(&str, &str)],
    note: &str,
) -> String {
    match shape {
        NoteShape::Old => format!(
            "---\n\u{25b8} {}\n{}\n{note}",
            note_head(ts, actor),
            meta_block(meta)
        ),
        NoteShape::New => {
            // The heading and the italic line end the header; the text starts
            // at its first non-blank line.
            let note = note.trim_start_matches(['\n', '\r']).trim_end();
            let line = match italic_line(actor, meta) {
                Some(l) => format!("{l}\n\n"),
                // No actor and no metadata means no line, unless the text's own
                // first line would read as one (`*emphasis*`): then `*-*` says
                // the line is there and empty.
                None if note
                    .lines()
                    .next()
                    .is_some_and(|l| parse_italic_line(l).is_some()) =>
                {
                    "*-*\n\n".to_string()
                }
                None => String::new(),
            };
            format!("#### {ts}\n\n{line}{note}")
        }
    }
}

/// The new shape's second line, `*actor · key: value*`; `None` for a note with
/// neither actor nor metadata.
fn italic_line(actor: Option<&str>, meta: &[(&str, &str)]) -> Option<String> {
    let actor = actor.map(str::trim).filter(|a| !a.is_empty());
    if actor.is_none() && meta.is_empty() {
        return None;
    }
    let mut items: Vec<String> = Vec::new();
    if let Some(a) = actor {
        let q = item_scalar(a);
        // `foo:` would read as a key with an empty value, `-` as no actor.
        let q = if !q.starts_with('\'') && (meta_line(&q).is_some() || q == "-") {
            format!("'{}'", q.replace('\'', "''"))
        } else {
            q
        };
        items.push(q);
    }
    for (k, v) in meta {
        let v = v.replace(['\r', '\n'], " ");
        items.push(format!("{k}: {}", item_scalar(&v)));
    }
    Some(format!("*{}*", items.join(ITEM_SEP)))
}

/// Separates the actor and the metadata items on the italic line.
const ITEM_SEP: &str = " \u{b7} ";

/// [`crate::fields::quote_str`], and always quoted when the item holds the separator or
/// touches a `·` at an end (`k: · x` would split after the colon).
fn item_scalar(s: &str) -> String {
    let q = crate::fields::quote_str(s);
    let edge = q.starts_with('\u{b7}') || q.ends_with('\u{b7}');
    if q.starts_with('\'') || !(edge || q.contains(ITEM_SEP)) {
        q
    } else {
        format!("'{}'", q.replace('\'', "''"))
    }
}

/// Append a parsed note back onto a body, metadata included: the inverse of
/// one [`parse_notes`] entry. Old shape for a body with no notes yet.
#[allow(dead_code)] // the tests; the merge driver calls `append_entry_in`
pub fn append_entry(body: &str, n: &NoteEntry) -> String {
    append_entry_in(NoteShape::Old, body, n)
}

/// [`append_entry`] in `shape` for a body with no notes yet (the merge driver
/// rebuilds bodies with it).
pub fn append_entry_in(shape: NoteShape, body: &str, n: &NoteEntry) -> String {
    let meta: Vec<(&str, &str)> = n
        .meta
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    append_note_meta_in(shape, body, &n.ts, n.actor.as_deref(), &meta, &n.text)
}

/// The old shape's metadata lines plus their closing `---`, or `""` for no
/// metadata. The old shape's source, shared with [`format_note`].
pub fn meta_block(meta: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (k, v) in meta {
        let v = v.replace(['\r', '\n'], " ");
        out.push_str(&format!("{k}: {}\n", crate::fields::quote_str(&v)));
    }
    if !out.is_empty() {
        out.push_str("---\n");
    }
    out
}

/// Whether `key` may name a metadata field: `[A-Za-z_][A-Za-z0-9_-]*`.
pub fn is_meta_key(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// One metadata line, `key: value` (or `key:` with an empty value).
fn meta_line(line: &str) -> Option<(String, String)> {
    let (k, v) = match line.split_once(": ") {
        Some((k, v)) => (k, v),
        None => (line.strip_suffix(':')?, ""),
    };
    is_meta_key(k).then(|| (k.to_string(), crate::fields::scalar_text(v)))
}

/// The metadata under a note's marker line, which is `lines[marker]`: a run of
/// `key: value` lines closed by a `---` line, with no blank line between.
/// Returns the pairs and the index of the first line after the closing `---`;
/// `None` (a plain note) when the lines there are anything else.
pub fn parse_meta(lines: &[&str], marker: usize) -> Option<(Vec<(String, String)>, usize)> {
    let mut meta = Vec::new();
    let mut j = marker + 1;
    while let Some(line) = lines.get(j) {
        if line.trim_end() == "---" {
            return (!meta.is_empty()).then_some((meta, j + 1));
        }
        meta.push(meta_line(line.trim_end())?);
        j += 1;
    }
    None
}

/// File extensions (lowercase) that count as images: an attachment of one is
/// linked as `![stem](<id>/<file>)`, any other as `[stem](<id>/<file>)`.
const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "svg"];

/// Whether attachment `name` is an image (by extension, case-insensitive).
pub fn is_image_name(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTS.iter().any(|i| i.eq_ignore_ascii_case(e)))
}

/// The markdown link to a directory attached beside `link_dir` (the yak's id,
/// or a document's directory name): `[<dir>/](<link_dir>/<dir>/)`, one link for
/// the whole tree.
pub fn attachment_dir_link(link_dir: &str, dir: &str) -> String {
    format!(
        "[{}/]({link_dir}/{}/)",
        dir.replace(['[', ']'], ""),
        crate::links::percent_encode_path(dir)
    )
}

/// The markdown link to yak `id`'s attachment `name`, relative to the yak's own
/// file: `![stem](<id>/<name>)` for an image, `[stem](<id>/<name>)` otherwise
/// (what GitHub and every CommonMark viewer expect), the name percent-encoded
/// where a link cannot hold it bare (`my%20shot.png`, yaks-fd7a), with an
/// optional markdown title, `![stem](<id>/<name> "Caption")`:
/// what the TUI draws as the image's caption and other viewers show as a
/// tooltip (yaks-0370). Backslashes and quotes in the caption are escaped and
/// line breaks become spaces; an empty caption is none.
pub fn attachment_link_titled(id: &str, name: &str, caption: Option<&str>) -> String {
    let stem = Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name);
    let bang = if is_image_name(name) { "!" } else { "" };
    let stem = stem.replace(['[', ']'], "");
    let title = caption
        .map(|c| c.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|c| !c.is_empty())
        .map(|c| format!(" \"{}\"", c.replace('\\', "\\\\").replace('"', "\\\"")))
        .unwrap_or_default();
    format!(
        "{bang}[{stem}]({id}/{}{title})",
        crate::links::percent_encode_path(name)
    )
}

/// Format a note marker line's payload: `<ts>` or `<ts> [<actor>]`. The single
/// source of truth for the marker shape, shared by the log writer and the TUI's
/// comment (re)assembly so the two can't drift.
pub fn note_head(ts: &str, actor: Option<&str>) -> String {
    match actor {
        Some(a) if !a.trim().is_empty() => format!("{ts} [{}]", a.trim()),
        _ => ts.to_string(),
    }
}

/// A single timestamped note parsed back out of a task body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteEntry {
    pub ts: String,
    /// The actor that wrote the note, if the marker line carried a `[actor]`
    /// suffix. `None` for bare (pre-actor) notes.
    pub actor: Option<String>,
    /// The note's metadata (yaks-6a11), in file order; empty for a plain note.
    /// Unknown keys are kept, so a rewrite never drops them.
    pub meta: Vec<(String, String)>,
    pub text: String,
}

// Readers arrive with the metadata commands (yaks-6a11 surface, yaks-da23).
#[allow(dead_code)]
impl NoteEntry {
    /// The value of metadata `key`, if the note has it.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.meta
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The note's `kind:` metadata, if any.
    pub fn kind(&self) -> Option<&str> {
        self.get("kind")
    }
}

/// Split a note marker line's payload into its timestamp and optional trailing
/// `[actor]`. Timestamps never contain `" ["`, so a line ending in `]` with an
/// earlier `" ["` is unambiguously `<ts> [<actor>]`; anything else is a bare ts.
/// Public so the TUI's comment parser reuses the exact same split.
pub fn split_note_head(head: &str) -> (String, Option<String>) {
    if head.ends_with(']') {
        if let Some(idx) = head.rfind(" [") {
            let ts = head[..idx].trim().to_string();
            let actor = head[idx + 2..head.len() - 1].to_string();
            return (ts, Some(actor));
        }
    }
    (head.to_string(), None)
}

/// Parse the timestamped note blocks written by `append_note` out of a body,
/// in either [`NoteShape`]. A block begins at a note start ([`scan_notes`]) and
/// its text runs to the next one or the end. Plain description prose is
/// skipped, so this is safe to run over a whole body.
pub fn parse_notes(body: &str) -> Vec<NoteEntry> {
    let lines: Vec<&str> = body.lines().collect();
    let (shape, starts) = scan_notes(&lines);
    let Some(shape) = shape else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (n, &i) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(lines.len());
        let head = parse_note_head(&lines, shape, i, end);
        let text = lines[head.after.min(end)..end]
            .join("\n")
            .trim()
            .to_string();
        out.push(NoteEntry {
            ts: head.ts,
            actor: head.actor,
            meta: head.meta,
            text,
        });
    }
    out
}

const NOTE_MARK: &str = "\u{25b8} ";

/// A note's header, parsed: what comes before its text.
pub(crate) struct NoteHead {
    pub ts: String,
    pub actor: Option<String>,
    pub meta: Vec<(String, String)>,
    /// The index of the first line after the header (a blank line may follow).
    pub after: usize,
}

/// The header of the note that starts at `lines[i]` and ends before `lines[end]`.
pub(crate) fn parse_note_head(lines: &[&str], shape: NoteShape, i: usize, end: usize) -> NoteHead {
    match shape {
        NoteShape::Old => {
            let (ts, actor) = split_note_head(lines[i + 1][NOTE_MARK.len()..].trim());
            let (meta, after) = parse_meta(&lines[..end], i + 1).unwrap_or((Vec::new(), i + 2));
            NoteHead {
                ts,
                actor,
                meta,
                after,
            }
        }
        NoteShape::New => {
            let ts = heading_ts(lines[i]).unwrap_or_default().to_string();
            let next = (i + 1..end).find(|&j| !lines[j].trim().is_empty());
            match next.and_then(|j| Some((j, parse_italic_line(lines[j])?))) {
                Some((j, (actor, meta))) => NoteHead {
                    ts,
                    actor,
                    meta,
                    after: j + 1,
                },
                None => NoteHead {
                    ts,
                    actor: None,
                    meta: Vec::new(),
                    after: i + 1,
                },
            }
        }
    }
}

/// The timestamp of a new-shape note heading `#### <RFC 3339 timestamp>`; a
/// `####` line with any other text is an ordinary heading.
pub(crate) fn heading_ts(line: &str) -> Option<&str> {
    let ts = line.strip_prefix("#### ")?.trim_end();
    chrono::DateTime::parse_from_rfc3339(ts).ok()?;
    Some(ts)
}

/// Whether `text` (a note block as appended by [`append_note_meta_in`], any
/// shape) opens with a note header.
pub(crate) fn starts_with_note(text: &str) -> bool {
    text.starts_with("---\n\u{25b8} ")
        || text.lines().next().is_some_and(|l| heading_ts(l).is_some())
}

/// Split the italic line's inner text on ` · ` outside quotes. A quote opens
/// at the start of an item or after a `: `, and closes at its twin (`''` is an
/// escaped single quote).
fn split_items(s: &str) -> Vec<&str> {
    let mut items = Vec::new();
    let (mut start, mut i) = (0, 0);
    let mut quote: Option<char> = None;
    while i < s.len() {
        let c = s[i..].chars().next().unwrap_or(' ');
        match quote {
            Some(q) if c == q => {
                if q == '\'' && s[i + 1..].starts_with('\'') {
                    i += 1; // `''`
                } else {
                    quote = None;
                }
            }
            Some(_) => {}
            None if (c == '\'' || c == '"') && (i == start || s[..i].ends_with(": ")) => {
                quote = Some(c);
            }
            None if s[i..].starts_with(ITEM_SEP) => {
                items.push(&s[start..i]);
                i += ITEM_SEP.len();
                start = i;
                continue;
            }
            None => {}
        }
        i += c.len_utf8();
    }
    items.push(&s[start..]);
    items
}

/// A new-shape note's italic line, `*actor · key: value · ...*`, as actor and
/// metadata; `None` when `line` is not one (every item after the actor must be
/// `key: value`). A first item that is itself `key: value` is a note with no
/// actor; an unquoted `-` is the written form of "no actor" for a note whose
/// text starts with an italic line of its own.
pub(crate) fn parse_italic_line(line: &str) -> Option<(Option<String>, Vec<(String, String)>)> {
    let line = line.trim_end();
    if line.len() < 3 {
        return None;
    }
    let inner = line.strip_prefix('*')?.strip_suffix('*')?;
    let mut items = split_items(inner).into_iter().peekable();
    let first = *items.peek()?;
    let actor = if first == "-" {
        items.next();
        None
    } else if meta_line(first).is_some() {
        None
    } else {
        items.next();
        Some(crate::fields::scalar_text(first))
    };
    let meta = items.map(meta_line).collect::<Option<Vec<_>>>()?;
    Some((actor, meta))
}

/// Line `i` opens an old-shape note block: a `---` line followed by a marker
/// line. The raw shape only: it does not know about code fences, so callers
/// scanning a body use [`note_starts`].
pub(crate) fn is_note_delim(lines: &[&str], i: usize) -> bool {
    lines[i].trim_end() == "---" && lines.get(i + 1).is_some_and(|l| l.starts_with(NOTE_MARK))
}

/// The shape of a body and the indices of the lines that open its notes,
/// skipping any inside a fenced code block (yaks-4cd7), so a note can show an
/// example of the note format. A fence counts only once it closes: an unclosed
/// fence in one note must not swallow every note after it.
///
/// A body is read in one shape: the old one when it has any old-shape note (a
/// `#### <timestamp>` heading in one is then ordinary text), else the new one.
/// `(None, [])` for a body with no notes.
pub fn scan_notes(lines: &[&str]) -> (Option<NoteShape>, Vec<usize>) {
    let fenced = fenced_lines(lines);
    let old: Vec<usize> = (0..lines.len())
        .filter(|&i| !fenced[i] && is_note_delim(lines, i))
        .collect();
    if !old.is_empty() {
        return (Some(NoteShape::Old), old);
    }
    let new: Vec<usize> = (0..lines.len())
        .filter(|&i| !fenced[i] && heading_ts(lines[i]).is_some())
        .collect();
    if new.is_empty() {
        (None, new)
    } else {
        (Some(NoteShape::New), new)
    }
}

/// The indices of the lines that open a note block, in either shape
/// ([`scan_notes`]).
pub fn note_starts(lines: &[&str]) -> Vec<usize> {
    scan_notes(lines).1
}

/// Convert every note of an old-shape `body` to the new shape (the schema-9
/// migration). Returns the body and the number of notes converted. Pure and
/// idempotent: a body with no old-shape notes comes back unchanged with 0.
///
/// A body is also left alone (0) when converting would change what it parses
/// to: a `#### <timestamp>` line outside a code fence (it would become a note
/// of its own) or a note whose timestamp is not RFC 3339 (the new heading
/// could not carry it). The reader still reads such a body in the old shape.
/// Description and note texts are carried over byte for byte (a note's text
/// trimmed, as [`parse_notes`] reads it).
pub fn convert_notes(body: &str) -> (String, usize) {
    let lines: Vec<&str> = body.split('\n').collect();
    let (shape, starts) = scan_notes(&lines);
    if shape != Some(NoteShape::Old) {
        return (body.to_string(), 0);
    }
    let fenced = fenced_lines(&lines);
    if (0..lines.len()).any(|i| !fenced[i] && heading_ts(lines[i]).is_some()) {
        return (body.to_string(), 0);
    }
    let mut blocks = Vec::with_capacity(starts.len());
    for (n, &i) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(lines.len());
        let head = parse_note_head(&lines, NoteShape::Old, i, end);
        if chrono::DateTime::parse_from_rfc3339(&head.ts).is_err() {
            return (body.to_string(), 0);
        }
        let text = lines[head.after.min(end)..end].join("\n");
        let meta: Vec<(&str, &str)> = head
            .meta
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        blocks.push(format_note(
            NoteShape::New,
            &head.ts,
            head.actor.as_deref(),
            &meta,
            &text,
        ));
    }
    let desc = lines[..starts[0]].join("\n");
    let desc = desc.trim_end();
    let sep = if desc.is_empty() { "" } else { "\n\n" };
    (format!("{desc}{sep}{}", blocks.join("\n\n")), starts.len())
}

/// A CommonMark fence opener: up to three spaces, then three or more backticks
/// or tildes (a backtick fence's info string may not contain a backtick).
fn fence_open(line: &str) -> Option<(char, usize)> {
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() > 3 {
        return None;
    }
    let c = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = t.chars().take_while(|x| *x == c).count();
    if n < 3 || (c == '`' && t[n..].contains('`')) {
        return None;
    }
    Some((c, n))
}

/// Whether `line` closes a fence opened with `n` of `c`.
fn fence_closes(line: &str, c: char, n: usize) -> bool {
    let t = line.trim_start_matches(' ');
    line.len() - t.len() <= 3
        && t.chars().take_while(|x| *x == c).count() >= n
        && t.trim_start_matches(c).trim().is_empty()
}

/// For each line, whether it is part of a closed fenced code block.
pub(crate) fn fenced_lines(lines: &[&str]) -> Vec<bool> {
    let mut out = vec![false; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        if let Some((c, n)) = fence_open(lines[i])
            && let Some(end) = (i + 1..lines.len()).find(|&j| fence_closes(lines[j], c, n))
        {
            out[i..=end].iter_mut().for_each(|f| *f = true);
            i = end + 1;
            continue;
        }
        i += 1;
    }
    out
}

/// A body's description: the text before its first note block, trimmed (all of
/// it for a body with no notes). What [`parse_notes`] skips.
pub fn description(body: &str) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let end = note_starts(&lines).first().copied().unwrap_or(lines.len());
    lines[..end].join("\n").trim().to_string()
}

/// A text of a body: its description, or the note at this index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Description,
    Note(usize),
}

/// `body` with the text of each block rewritten by `f`, which is given the
/// block and its text (trimmed, as [`description`] and [`parse_notes`] read
/// it) and answers the text to put in its place, or `None` to keep it.
/// Everything else (every note's heading, actor and metadata, and the blank
/// lines around each text) comes back byte for byte, so a body no `f` changes
/// is returned unchanged.
pub fn map_texts(body: &str, mut f: impl FnMut(Block, &str) -> Option<String>) -> String {
    let lines: Vec<&str> = body.split('\n').collect();
    let (shape, starts) = scan_notes(&lines);
    let mut regions = vec![(
        Block::Description,
        0,
        starts.first().copied().unwrap_or(lines.len()),
    )];
    if let Some(shape) = shape {
        for (n, &i) in starts.iter().enumerate() {
            let end = starts.get(n + 1).copied().unwrap_or(lines.len());
            let after = parse_note_head(&lines, shape, i, end).after.min(end);
            regions.push((Block::Note(n), after, end));
        }
    }
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    for (block, from, to) in regions {
        out.extend(lines[at..from].iter().map(|l| l.to_string()));
        at = to;
        if from == to {
            continue;
        }
        let region = lines[from..to].join("\n");
        let text = region.trim();
        match f(block, text) {
            Some(new) if new != text => {
                let lead = region.len() - region.trim_start().len();
                let end = lead + text.len();
                out.push(format!("{}{new}{}", &region[..lead], &region[end..]));
            }
            _ => out.push(region),
        }
    }
    out.extend(lines[at..].iter().map(|l| l.to_string()));
    out.join("\n")
}

/// `body` with its description (the text before the first note block, see
/// [`description`]) replaced by `new`; the note blocks are carried over byte
/// for byte, set off by one blank line. The body to hand [`TaskEdit::description`]
/// to change a description and nothing else.
///
/// [`TaskEdit::description`]: crate::farm::TaskEdit::description
pub fn with_description(body: &str, new: &str) -> String {
    let lines: Vec<&str> = body.split('\n').collect();
    let new = new.trim_end();
    match note_starts(&lines).first() {
        None => new.to_string(),
        Some(&i) if new.is_empty() => lines[i..].join("\n"),
        Some(&i) => format!("{new}\n\n{}", lines[i..].join("\n")),
    }
}

/// Whether `new` is an edited version of `old`, the same yak: any frontmatter
/// field changed, or its description. The one definition of "edited", used by
/// `yaks status` (a file against its version at HEAD). Deliberately NOT edits:
/// `updated:` (every mutation re-stamps it), the status (a directory move is its
/// own change), `needs:` (reported as such) and the note entries (appended
/// notes are their own change).
pub fn edited(old: &Task, new: &Task) -> bool {
    old.title != new.title
        || old.kind != new.kind
        || old.priority != new.priority
        || old.created != new.created
        || old.parent != new.parent
        || old.tags != new.tags
        || old.depends_on != new.depends_on
        || old.source != new.source
        || old.prs != new.prs
        || old.verify != new.verify
        // A stamp of a file from before schema 11, which writers no longer
        // keep: moving it is not an edit.
        || old.extra().without(&["updated"]) != new.extra().without(&["updated"])
        || description(&old.body) != description(&new.body)
}

#[cfg(test)]
mod map_texts_tests {
    use super::{Block, NoteShape, append_note_meta_in, map_texts};

    fn body(shape: NoteShape) -> String {
        let b = append_note_meta_in(
            shape,
            "desc  x\n",
            "2026-01-01T00:00:00Z",
            Some("a"),
            &[("kind", "k")],
            "one\n\n  two  ",
        );
        append_note_meta_in(shape, &b, "2026-01-02T00:00:00Z", None, &[], "three")
    }

    #[test]
    fn rewrites_only_the_text_of_the_blocks_asked_for_in_either_shape() {
        for shape in [NoteShape::Old, NoteShape::New] {
            let b = body(shape);
            // Nothing asked: byte for byte.
            assert_eq!(map_texts(&b, |_, _| None), b);
            // Same text back: unchanged too.
            assert_eq!(map_texts(&b, |_, t| Some(t.to_string())), b);
            let mut seen = Vec::new();
            let out = map_texts(&b, |blk, t| {
                seen.push((blk, t.to_string()));
                (blk == Block::Note(0)).then(|| t.replace("two", "2"))
            });
            assert_eq!(
                seen,
                [
                    (Block::Description, "desc  x".to_string()),
                    (Block::Note(0), "one\n\n  two".to_string()),
                    (Block::Note(1), "three".to_string()),
                ],
                "{shape:?}"
            );
            assert_eq!(out, b.replace("two", "2"));
            // The headings, actors and metadata are all still there.
            assert_eq!(super::parse_notes(&out)[0].actor.as_deref(), Some("a"));
            assert_eq!(super::parse_notes(&out)[0].kind(), Some("k"));
            assert_eq!(super::parse_notes(&out)[0].text, "one\n\n  2");
        }
    }

    #[test]
    fn a_body_without_notes_is_one_description() {
        assert_eq!(
            map_texts("  just text \n", |b, t| {
                assert_eq!(b, Block::Description);
                Some(format!("<{t}>"))
            }),
            "  <just text> \n"
        );
    }
}

#[cfg(test)]
mod note_tests {
    use super::append_note;

    #[test]
    fn with_description_replaces_the_description_and_keeps_the_notes_verbatim() {
        let notes = "---\n\u{25b8} 2026-01-01T00:00:00Z [joel]\n\nfirst   \n\n\n---\n\u{25b8} 2026-01-02T00:00:00Z\n\nsecond";
        // Empty description gains one; the notes are untouched.
        assert_eq!(
            crate::store::with_description(notes, "new"),
            format!("new\n\n{notes}")
        );
        // A description is replaced, a bare `---` rule inside it is not a note.
        let body = format!("old\n\n---\nrule\n\n{notes}");
        assert_eq!(
            crate::store::with_description(&body, "new\n"),
            format!("new\n\n{notes}")
        );
        // Emptied: only the notes remain.
        assert_eq!(crate::store::with_description(&body, "  \n"), notes);
        // No notes: the new description is the whole body.
        assert_eq!(crate::store::with_description("old", "new  "), "new");
        assert_eq!(crate::store::with_description("", "new"), "new");
    }

    #[test]
    fn append_note_on_empty_body_has_no_leading_blank() {
        assert_eq!(
            append_note("", "2026-01-01T00:00:00Z", None, "hi"),
            "---\n\u{25b8} 2026-01-01T00:00:00Z\n\nhi"
        );
    }

    #[test]
    fn append_note_separates_from_existing_body() {
        let out = append_note("Existing.\n", "2026-01-01T00:00:00Z", None, "second");
        assert_eq!(
            out,
            "Existing.\n\n---\n\u{25b8} 2026-01-01T00:00:00Z\n\nsecond"
        );
    }
}

#[cfg(test)]
mod replied_tests {
    use super::*;
    use crate::model::{Status, Task};

    fn task_with(needs: Option<&str>, notes: &[(&str, Option<&str>, &str)]) -> Task {
        let mut body = String::new();
        for (ts, actor, text) in notes {
            body = append_note(&body, ts, *actor, text);
        }
        Task {
            id: "t-1".into(),
            title: "t".into(),
            kind: "task".into(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: needs.map(String::from),
            verify: None,
            doc: crate::document::Document::new("", Default::default(), body),
        }
    }

    fn ask(who: &str) -> String {
        ask_text("human", Some(who))
    }

    #[test]
    fn a_plain_note_by_someone_else_after_the_ask_is_a_reply() {
        let t = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
            ],
        );
        assert!(is_replied(&t));
    }

    #[test]
    fn the_askers_own_latest_note_is_not_a_reply() {
        // The asker adding to its own question, or a human ask the asker
        // follows with a note, is not a reply.
        let own = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("coord"), "more context"),
            ],
        );
        assert!(!is_replied(&own));
        let just_asked = task_with(
            Some("human"),
            &[("2026-01-01T00:00:00Z", Some("coord"), &ask("which?"))],
        );
        assert!(!is_replied(&just_asked));
        // Spec: the LATEST note decides, so a reply the asker then talks over
        // is no longer flagged.
        let talked_over = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
                ("2026-01-01T00:02:00Z", Some("coord"), "thanks"),
            ],
        );
        assert!(!is_replied(&talked_over));
    }

    #[test]
    fn moved_and_pickup_entries_are_not_replies() {
        let t = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                (
                    "2026-01-01T00:01:00Z",
                    Some("joel"),
                    &transition_text(Status::Shorn, Status::Hairy),
                ),
                ("2026-01-01T00:02:00Z", Some("joel"), &pickup_text(None)),
            ],
        );
        assert!(!is_replied(&t));
    }

    /// `agent_why` reads the latest ask/request marker: a request (alone or
    /// after an answered ask) is `Requested`; an answered ask or a hand-set
    /// `needs: agent` is `Answered`; a yak not awaiting an agent has none.
    #[test]
    fn agent_why_follows_the_latest_ask_or_request_marker() {
        let requested = task_with(
            Some("agent"),
            &[(
                "2026-01-01T00:00:00Z",
                Some("joel"),
                &request_text(Some("tidy")),
            )],
        );
        assert_eq!(agent_why(&requested), Some(AgentWhy::Requested));
        let answered = task_with(
            Some("agent"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
            ],
        );
        assert_eq!(agent_why(&answered), Some(AgentWhy::Answered));
        let request_after_answer = task_with(
            Some("agent"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("which?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
                ("2026-01-01T00:02:00Z", Some("joel"), &request_text(None)),
            ],
        );
        assert_eq!(agent_why(&request_after_answer), Some(AgentWhy::Requested));
        assert_eq!(
            agent_why(&task_with(Some("agent"), &[])),
            Some(AgentWhy::Answered)
        );
        assert_eq!(agent_why(&task_with(Some("human"), &[])), None);
        assert_eq!(agent_why(&task_with(None, &[])), None);
    }

    #[test]
    fn an_earlier_ask_is_superseded_by_the_latest_one() {
        // Reply to the first ask, then a second ask by someone else: the
        // reference point is the latest ask, so nothing has replied to it yet.
        let t = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), &ask("one?")),
                ("2026-01-01T00:01:00Z", Some("joel"), "A"),
                ("2026-01-01T00:02:00Z", Some("agt"), &ask("two?")),
            ],
        );
        assert!(!is_replied(&t));
    }

    #[test]
    fn only_a_yak_awaiting_a_human_with_a_known_asker_can_be_replied() {
        let notes = [
            ("2026-01-01T00:00:00Z", Some("coord"), ask("which?")),
            ("2026-01-01T00:01:00Z", Some("joel"), "B".to_string()),
        ];
        let notes: Vec<_> = notes.iter().map(|(a, b, c)| (*a, *b, c.as_str())).collect();
        assert!(!is_replied(&task_with(Some("agent"), &notes)));
        assert!(!is_replied(&task_with(None, &notes)));
        // A `needs:` with no `asked:` note (hand-set, or pre-marker) has no
        // known asker: never flagged.
        let legacy = task_with(
            Some("human"),
            &[
                ("2026-01-01T00:00:00Z", Some("coord"), "which?"),
                ("2026-01-01T00:01:00Z", Some("joel"), "B"),
            ],
        );
        assert!(!is_replied(&legacy));
    }
}

/// The new note shape (`#### <ts>` heading, italic `*actor · key: value*`
/// line, no `---`) beside the old one: the reader accepts both, the writer
/// follows the farm's schema, and `convert_notes` is pure and idempotent.
#[cfg(test)]
mod note_shape_tests {
    use super::*;
    use crate::model::{Status, Task};
    use crate::store::*;
    use std::fs;
    use std::path::PathBuf;

    fn n(ts: &str, actor: Option<&str>, meta: &[(&str, &str)], text: &str) -> NoteEntry {
        NoteEntry {
            ts: ts.into(),
            actor: actor.map(String::from),
            meta: meta
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            text: text.into(),
        }
    }

    /// `notes` appended to `desc` in `shape`.
    fn build(shape: NoteShape, desc: &str, notes: &[NoteEntry]) -> String {
        notes
            .iter()
            .fold(desc.to_string(), |b, e| append_entry_in(shape, &b, e))
    }

    #[test]
    fn the_new_shape_is_a_heading_an_italic_line_and_the_text() {
        let body = append_note_meta_in(
            NoteShape::New,
            "Desc.",
            "2026-11-04T22:13:03Z",
            Some("linkplan-lead"),
            &[("kind", "move"), ("from", "hairy"), ("to", "shaving")],
            "moved: hairy -> shaving",
        );
        assert_eq!(
            body,
            "Desc.\n\n#### 2026-11-04T22:13:03Z\n\n\
             *linkplan-lead · kind: move · from: hairy · to: shaving*\n\n\
             moved: hairy -> shaving"
        );
        assert!(!body.contains("---"), "no separator");
        // No actor, no metadata: no italic line at all.
        assert_eq!(
            append_note_meta_in(NoteShape::New, "", "2026-01-01T00:00:00Z", None, &[], "hi"),
            "#### 2026-01-01T00:00:00Z\n\nhi"
        );
        // An actor with no metadata.
        assert_eq!(
            append_note_meta_in(
                NoteShape::New,
                "D",
                "2026-01-01T00:00:00Z",
                Some("a"),
                &[],
                "hi"
            ),
            "D\n\n#### 2026-01-01T00:00:00Z\n\n*a*\n\nhi"
        );
    }

    #[test]
    fn both_shapes_parse_to_the_same_entries() {
        let notes = vec![
            n(
                "2026-11-04T22:13:03Z",
                Some("a"),
                &[("kind", "move")],
                "one",
            ),
            n("2026-11-04T22:13:03Z", None, &[], "two\n\nparagraphs"),
            n("2026-11-04T22:13:04Z", Some("opus@joel"), &[], "three"),
            n("2026-11-04T22:13:05Z", None, &[("kind", "snooze")], "four"),
        ];
        let old = build(NoteShape::Old, "Desc.", &notes);
        let new = build(NoteShape::New, "Desc.", &notes);
        assert_ne!(old, new);
        assert_eq!(parse_notes(&old), notes);
        assert_eq!(parse_notes(&new), notes);
        assert_eq!(body_shape(&old), Some(NoteShape::Old));
        assert_eq!(body_shape(&new), Some(NoteShape::New));
        assert_eq!(description(&new), "Desc.");
        assert_eq!(description(&old), "Desc.");
    }

    #[test]
    fn awkward_actors_and_values_round_trip() {
        let notes = vec![
            n(
                "2026-01-01T00:00:00Z",
                Some("a · b"),
                &[("k", "x · y")],
                "t",
            ),
            n(
                "2026-01-01T00:00:01Z",
                Some("'q"),
                &[("k", "'quoted'")],
                "t",
            ),
            n("2026-01-01T00:00:02Z", Some("\"dq"), &[("k", "\"dq")], "t"),
            n(
                "2026-01-01T00:00:03Z",
                Some("o'brien"),
                &[("k", "it's · fine")],
                "t",
            ),
            n("2026-01-01T00:00:04Z", Some("foo:"), &[("k", "")], "t"),
            n("2026-01-01T00:00:05Z", Some("-"), &[("k", "a: b")], "t"),
            n("2026-01-01T00:00:06Z", Some("star*"), &[("k", "v*")], "t"),
            n("2026-01-01T00:00:07Z", Some("*lead"), &[("k", "· x")], "t"),
            n(
                "2026-01-01T00:00:08Z",
                Some("delta:Fix (bug) in x"),
                &[],
                "t",
            ),
            n("2026-01-01T00:00:09Z", Some("kind: x"), &[], "t"),
        ];
        for shape in [NoteShape::Old, NoteShape::New] {
            let body = build(shape, "", &notes);
            assert_eq!(parse_notes(&body), notes, "{shape:?}\n{body}");
        }
        // The same entries, old in, converted, new out.
        let (new, count) = convert_notes(&build(NoteShape::Old, "D", &notes));
        assert_eq!(count, notes.len());
        assert_eq!(parse_notes(&new), notes, "{new}");
    }

    #[test]
    fn a_text_that_opens_with_an_italic_line_is_not_taken_for_one() {
        let notes = vec![
            n("2026-01-01T00:00:00Z", None, &[], "*note: done*\n\nbody"),
            n("2026-01-01T00:00:01Z", None, &[], "*emphasis*"),
            n("2026-01-01T00:00:02Z", Some("a"), &[], "*note: done*"),
        ];
        let body = build(NoteShape::New, "", &notes);
        assert_eq!(parse_notes(&body), notes, "{body}");
    }

    #[test]
    fn a_heading_inside_a_fence_or_with_other_text_is_not_a_note() {
        let text = "Like this:\n\n```text\n#### 2026-01-09T00:00:00Z\n\n*fake*\n\nhi\n```\n\n\
                    #### Not a timestamp\n\n#### 2026-13-45\n\nend";
        let body = build(
            NoteShape::New,
            "Desc.",
            &[
                n("2026-01-01T00:00:00Z", Some("a"), &[], text),
                n("2026-01-02T00:00:00Z", Some("a"), &[], "next"),
            ],
        );
        let notes = parse_notes(&body);
        assert_eq!(notes.len(), 2, "{body}");
        assert_eq!(notes[0].text, text);
        assert_eq!(note_starts(&body.lines().collect::<Vec<_>>()).len(), 2);
        // Unclosed fence in one note does not swallow the next.
        let body = build(
            NoteShape::New,
            "",
            &[
                n("2026-01-01T00:00:00Z", None, &[], "```\nopen"),
                n("2026-01-02T00:00:00Z", None, &[], "next"),
            ],
        );
        assert_eq!(parse_notes(&body).len(), 2);
    }

    #[test]
    fn a_note_whose_text_has_headings_parses_by_the_timestamp_heading_only() {
        let text = "## Findings\n\n### Detail\n\n#### Sub\n\nbody";
        let notes = vec![
            n("2026-01-01T00:00:00Z", Some("a"), &[], text),
            n("2026-01-02T00:00:00Z", Some("a"), &[], "after"),
        ];
        let body = build(NoteShape::New, "", &notes);
        assert_eq!(parse_notes(&body), notes);
    }

    #[test]
    fn convert_notes_converts_old_to_new_and_is_idempotent() {
        let old = "Desc.\n\n---\n\n## kept rule above\n\n---\n\u{25b8} 2026-11-04T22:13:03Z [a]\nkind: move\nfrom: hairy\nto: shaving\n---\n\nmoved: hairy -> shaving\n\n---\n\u{25b8} 2026-11-04T22:13:03Z\nschema-4 text right under\n\n---\n\u{25b8} 2026-11-04T22:14:00Z [b]\n\n```text\n---\n\u{25b8} 2026-01-01T00:00:00Z [fake]\n```";
        let (new, count) = convert_notes(old);
        assert_eq!(count, 3);
        assert_eq!(
            new,
            "Desc.\n\n---\n\n## kept rule above\n\n\
             #### 2026-11-04T22:13:03Z\n\n*a · kind: move · from: hairy · to: shaving*\n\nmoved: hairy -> shaving\n\n\
             #### 2026-11-04T22:13:03Z\n\nschema-4 text right under\n\n\
             #### 2026-11-04T22:14:00Z\n\n*b*\n\n```text\n---\n\u{25b8} 2026-01-01T00:00:00Z [fake]\n```"
        );
        assert_eq!(parse_notes(&new), parse_notes(old));
        assert_eq!(description(&new), description(old));
        // Idempotent: a converted body, or one with no notes, is returned as is.
        assert_eq!(convert_notes(&new), (new.clone(), 0));
        assert_eq!(
            convert_notes("just a description"),
            ("just a description".into(), 0)
        );
        assert_eq!(convert_notes(""), (String::new(), 0));
    }

    #[test]
    fn convert_notes_leaves_a_body_it_cannot_carry_alone() {
        // A `#### <timestamp>` outside a fence would become a note of its own.
        let old = "Desc\n\n#### 2026-01-01T00:00:00Z\n\n---\n\u{25b8} 2026-01-02T00:00:00Z\n\nx";
        assert_eq!(convert_notes(old), (old.to_string(), 0));
        // A timestamp the heading cannot carry.
        let old = "---\n\u{25b8} t1 [a]\n\nx";
        assert_eq!(convert_notes(old), (old.to_string(), 0));
    }

    #[test]
    fn a_body_never_mixes_shapes_when_appended_to() {
        let new = append_note_meta_in(NoteShape::New, "D", "2026-01-01T00:00:00Z", None, &[], "a");
        // An old-shape farm shape asked for, a new-shape body: stays new.
        let more =
            append_note_meta_in(NoteShape::Old, &new, "2026-01-02T00:00:00Z", None, &[], "b");
        assert_eq!(body_shape(&more), Some(NoteShape::New));
        assert!(!more.contains('\u{25b8}'), "{more}");
        let old = append_note("D", "2026-01-01T00:00:00Z", None, "a");
        let more =
            append_note_meta_in(NoteShape::New, &old, "2026-01-02T00:00:00Z", None, &[], "b");
        assert_eq!(body_shape(&more), Some(NoteShape::Old));
        assert!(!more.contains("####"), "{more}");
        assert_eq!(parse_notes(&more).len(), 2);
    }

    #[test]
    fn drop_latest_request_works_in_the_new_shape() {
        let req = |t| request_text(Some(t));
        let a = append_note_meta_in(
            NoteShape::New,
            "Desc.",
            "2026-01-01T00:00:00Z",
            Some("x"),
            &[],
            &req("old"),
        );
        let b = append_note_meta_in(
            NoteShape::New,
            &a,
            "2026-01-02T00:00:00Z",
            Some("x"),
            &[],
            "middle",
        );
        let c = append_note_meta_in(
            NoteShape::New,
            &b,
            "2026-01-03T00:00:00Z",
            Some("j"),
            &[("kind", "request")],
            &req("new"),
        );
        assert_eq!(drop_latest_request(&c).as_deref(), Some(b.as_str()));
        let d = append_note_meta_in(
            NoteShape::New,
            &c,
            "2026-01-04T00:00:00Z",
            Some("x"),
            &[],
            "after",
        );
        let out = drop_latest_request(&d).unwrap();
        assert_eq!(
            parse_notes(&out)
                .iter()
                .map(|e| e.ts.as_str())
                .collect::<Vec<_>>(),
            [
                "2026-01-01T00:00:00Z",
                "2026-01-02T00:00:00Z",
                "2026-01-04T00:00:00Z"
            ]
        );
    }

    #[test]
    fn a_farm_writes_the_shape_its_schema_says() {
        let dir = std::env::temp_dir().join(format!("yaks-noteshape-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (schema, shape) in [
            (None, NoteShape::Old),
            (Some("8"), NoteShape::Old),
            (Some("9"), NoteShape::New),
            (Some("10"), NoteShape::New),
        ] {
            let root = dir.join(format!("{}", schema.unwrap_or("none")));
            fs::create_dir_all(root.join("h/yaks")).unwrap();
            if let Some(v) = schema {
                fs::write(root.join("schema"), format!("{v}\n")).unwrap();
            }
            assert_eq!(NoteShape::of_farm(&root), shape, "schema {schema:?}");
            let t = Task {
                id: "h-0001".into(),
                title: "T".into(),
                kind: "task".into(),
                priority: 3,
                status: Status::Hairy,
                created: None,
                parent: None,
                tags: Vec::new(),
                depends_on: Vec::new(),
                source: None,
                prs: Vec::new(),
                needs: None,
                verify: None,
                doc: crate::document::Document::new("", Default::default(), "Desc."),
            };
            write::save(&root, &t).unwrap();
            // `move_task` writes its entry through the farm's shape.
            move_task(&root, "h-0001", Status::Shaving, Some("w")).unwrap();
            let text = fs::read_to_string(task_path(&root, "h-0001")).unwrap();
            let loaded = Task::parse(&text).unwrap();
            assert_eq!(body_shape(&loaded.body), Some(shape), "{text}");
            let notes = parse_notes(&loaded.body);
            assert_eq!(notes.len(), 1);
            assert_eq!(notes[0].actor.as_deref(), Some("w"));
            assert_eq!(notes[0].get("to"), Some("shaving"));
            match shape {
                NoteShape::Old => assert!(text.contains("\n---\n\u{25b8} "), "{text}"),
                NoteShape::New => {
                    assert!(text.contains("\n#### "), "{text}");
                    assert!(!text.contains('\u{25b8}'), "{text}");
                }
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// Yak files to round-trip: a directory named by `YAKS_NOTES_SAMPLE`, else
    /// the farm this checkout belongs to, else none (the test then only runs
    /// the generated cases above). `YAKS_NOTES_LIMIT` raises the 200 files.
    fn real_yak_files(limit: usize) -> Vec<PathBuf> {
        let root = std::env::var_os("YAKS_NOTES_SAMPLE")
            .map(PathBuf::from)
            .or_else(|| {
                let cwd = std::env::current_dir().ok()?;
                discover(&cwd).ok().map(|d| d.root)
            });
        let Some(root) = root else { return Vec::new() };
        let mut files: Vec<PathBuf> = Vec::new();
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            let Ok(rd) = fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "md")
                    && path_owner(&rel_path(&root, &p)).is_some()
                    && attachment_owner(&rel_path(&root, &p)).is_none()
                {
                    files.push(p);
                }
            }
        }
        files.sort();
        files.truncate(limit);
        files
    }

    /// Old shape in, converted, parsed: the same `NoteEntry` list (meta, actor,
    /// text, order) over the real bodies of a farm, and the anchors of every
    /// note resolve in both. Reads files only; writes nothing into the farm.
    #[test]
    fn real_yak_bodies_convert_to_the_same_notes() {
        let limit = std::env::var("YAKS_NOTES_LIMIT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(200);
        let files = real_yak_files(limit);
        let (mut notes_seen, mut converted, mut left_alone) = (0, 0, 0);
        for f in &files {
            let text = fs::read_to_string(f).unwrap();
            let Some((_, body)) = split_frontmatter(&text) else {
                continue;
            };
            let old = parse_notes(body);
            let (new, count) = convert_notes(body);
            let after = parse_notes(&new);
            assert_eq!(old, after, "{}", f.display());
            assert_eq!(description(body), description(&new), "{}", f.display());
            // Idempotent.
            assert_eq!(convert_notes(&new), (new.clone(), 0), "{}", f.display());
            if count > 0 {
                assert_eq!(count, old.len(), "{}", f.display());
                assert_eq!(body_shape(&new), Some(NoteShape::New), "{}", f.display());
                converted += 1;
            }
            // A body with a note header that is not an RFC 3339 timestamp (a
            // hand-written `▸ 2026-08-12 E2E VERIFIED ...`) is never converted,
            // since the new heading cannot carry it; it has no anchor either.
            if old
                .iter()
                .any(|n| chrono::DateTime::parse_from_rfc3339(&n.ts).is_err())
            {
                assert_eq!(count, 0, "{}", f.display());
                assert_eq!(new, body, "{}", f.display());
                left_alone += 1;
                notes_seen += old.len();
                continue;
            }
            // Anchors: both forms name each note, in either body.
            for i in 0..old.len() {
                for (shape, b) in [(NoteShape::Old, body), (NoteShape::New, new.as_str())] {
                    let notes = parse_notes(b);
                    let a = crate::links::note_anchor(shape, &notes, i);
                    assert!(crate::links::is_note_anchor(&a), "{a}");
                    assert_eq!(crate::links::find_note(&notes, &a), Some(i), "{a}");
                    let other = crate::links::note_anchor(
                        if shape == NoteShape::Old {
                            NoteShape::New
                        } else {
                            NoteShape::Old
                        },
                        &notes,
                        i,
                    );
                    assert_eq!(crate::links::find_note(&notes, &other), Some(i), "{other}");
                }
            }
            notes_seen += old.len();
        }
        eprintln!(
            "round trip: {} yaks, {converted} converted, {left_alone} left alone (a note header that is not a timestamp), {notes_seen} notes",
            files.len()
        );
    }

    /// Not a check: writes the converted body of one yak to a file, to render
    /// it on a markdown host (`gh api markdown`). `YAKS_CONVERT_FROM` is a yak
    /// file, `YAKS_CONVERT_TO` the output. `cargo test -p yaks convert_one_yak
    /// -- --ignored`.
    #[test]
    #[ignore]
    fn convert_one_yak_to_a_file() {
        let (Some(from), Some(to)) = (
            std::env::var_os("YAKS_CONVERT_FROM"),
            std::env::var_os("YAKS_CONVERT_TO"),
        ) else {
            return;
        };
        let text = fs::read_to_string(from).unwrap();
        let (_, body) = split_frontmatter(&text).unwrap();
        let (new, count) = convert_notes(body);
        eprintln!("converted {count} notes");
        fs::write(to, format!("{new}\n")).unwrap();
    }
}
