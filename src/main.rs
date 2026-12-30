//! yaks — a filesystem-native task tracker.
//!
//! This binary is a thin CLI over `farm::Farm` (the print-free core ops
//! facade): every command is parse args -> call one Farm op -> render (text or
//! --json). Tasks live as markdown files in a farm on its own branch; status is a frontmatter field.

mod actor;
mod address;
mod archive;
mod attachments;
mod autocommit;
mod branchfarm;
mod branchlog;
mod brief;
mod changeline;
mod changes;
mod changeset;
mod check;
mod clipboard;
mod columns;
mod commit;
mod conflicts;
mod context;
mod discovery;
mod document;
mod doks;
mod entries;
mod farm;
mod farmconfig;
mod farmlock;
mod farmops;
mod farms;
mod farmschema;
mod fields;
mod filter;
mod find;
mod git;
mod gitrepo;
mod goto;
mod hosting;
mod index;
mod init;
mod json;
mod kinds;
mod land;
mod layout;
mod lens;
mod links;
mod lintfacts;
mod locate;
mod markdown_lint;
mod matcher;
mod mergedriver;
mod migrate;
mod migrate10;
mod migrate11;
mod migrate12;
mod model;
mod neighbors;
mod notes;
mod open;
mod preflight;
mod privatefarm;
mod query;
mod recur;
mod refs;
mod release;
mod relocate;
mod render;
mod rollup;
mod rows;
mod schemas;
mod sessions;
mod sheds;
mod skills;
mod sources;
mod status;
mod store;
mod sync;
mod tick;
mod times;
mod tui;
mod userconfig;
mod views;
mod wait;
mod weight;
mod yakcommits;
mod zone;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use std::env;

use address::Address;
use farm::{
    AttachOutcome, Commits, CreateOutcome, DepOutcome, Farm, Issue, IssueKind, LogEntry,
    MergeOutcome, MoveOutcome, NewTask, OpenError, Pickup, RefKind, RenameAttachmentOutcome,
    RenameOutcome, RenamePlan, Reparent, Show, SlaughterOutcome, SnoozeOutcome, Stats,
    TaskBackRefs, TaskEdit, TaskRefs, UpdateOutcome,
};
use filter::FilterSpec;
use model::{NEEDS_AGENT, Status, Task, normalize_tags};
use std::path::{Path, PathBuf};

mod help;

/// The help sections every command's `--help` shares (yaks-671c): its own
/// flags come first under `Options`, then these, in this order.
const FILTER: &str = "Filter";
const WRITE: &str = "Write";
const OUTPUT: &str = "Output";
const GLOBAL: &str = "Global options";

#[derive(Parser)]
#[command(
    name = "yaks",
    version,
    about = "Filesystem-native task tracker (Rust)"
)]
struct Cli {
    /// Run as if started in <PATH> (like `git -C`; repeatable, each relative
    /// to the previous).
    #[arg(short = 'C', value_name = "PATH", global = true, help_heading = GLOBAL)]
    chdir: Vec<PathBuf>,
    /// Attribute this command's writes to ACTOR (else `$YAKS_ACTOR`, `git
    /// config yaks.actor`, the harness, the git user: `yaks whoami`).
    #[arg(
        long = "as",
        id = "as_actor",
        value_name = "ACTOR",
        global = true,
        help_heading = GLOBAL
    )]
    as_actor: Option<String>,
    /// Machine output (JSON), where the command has a JSON form; refused
    /// where it has none. A document is one shape per kind (`kind`, `path`,
    /// `title`, `tags`, `fields`, then the kind's own keys); `yaks api` says
    /// the contract number.
    #[arg(long, global = true, help_heading = GLOBAL)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

/// `--path <PREFIX>`: keep documents whose farm path is PREFIX or lies under
/// it, by whole path segments (`doks` is `doks/...`, never `dokstuff/`; a
/// herd name keeps its yaks and doks). Shared by the filter flags, `find`
/// and `dok query`; `--scope` (`find`) and `--prefix` (`dok query`) are the
/// old names.
#[derive(Args, Default, Clone)]
struct PathFlags {
    /// Only documents at or under this farm path, by whole segments (`doks`,
    /// `doks/topics`, a herd); repeatable, ORs. `--scope`, `--prefix` are old names.
    #[arg(
        long = "path",
        value_name = "PREFIX",
        alias = "scope",
        alias = "prefix",
        help_heading = FILTER
    )]
    paths: Vec<String>,
}

/// The text before the notes: a yak's description, a dok's, session note's
/// or source's body. One flag pair everywhere a body is written (yaks-671c);
/// `--body` / `--body-file` are the old names.
#[derive(Args, Default)]
struct BodyFlags {
    /// The body: the text before the notes (markdown); `-` reads stdin.
    /// `--body` is the old name.
    #[arg(
        long,
        alias = "body",
        conflicts_with = "description_file",
        help_heading = WRITE
    )]
    description: Option<String>,
    /// Read the body from this file (`-` is stdin). `--body-file` is the old name.
    #[arg(
        long = "description-file",
        value_name = "PATH",
        alias = "body-file",
        help_heading = WRITE
    )]
    description_file: Option<String>,
}

/// An attributed, timestamped note, inline or from a file.
#[derive(Args, Default)]
struct NoteFlags {
    /// An attributed, timestamped note (markdown); `-` reads stdin.
    #[arg(long, conflicts_with = "note_file", help_heading = WRITE)]
    note: Option<String>,
    /// Read the note from this file (`-` is stdin).
    #[arg(long = "note-file", value_name = "PATH", help_heading = WRITE)]
    note_file: Option<String>,
}

/// `--fix-links`, on every command that stores prose (yaks-87b1). Every such
/// command prints what the markdown lint found in the text it wrote
/// ([`markdown_lint`]); this one applies the one-answer fixes first.
#[derive(Args, Default, Clone, Copy)]
struct LintFlags {
    /// Before writing, apply the fix yaks prints for each bare reference in
    /// the text: a yak id, commit, path or farm path becomes a link, and a
    /// `--flag` or machine path gets backticks. Inline enumerations and
    /// run-on lines are never rewritten: those are the writer's to fix. With
    /// nothing else to write, `update <id> --fix-links` fixes the text
    /// already stored instead.
    #[arg(long = "fix-links", help_heading = WRITE)]
    fix_links: bool,
}

/// How `list` and `search` lay their rows out (the lens's arrangement,
/// shared with the TUI's views: `lens::forest`, `lens::group`).
#[derive(Args, Default)]
struct ArrangeFlags {
    /// Arrange as a tree: a yak under its parent, a dok, source or session
    /// note under its directory (a row of its own), indented as in the TUI;
    /// non-matching ancestors and family rows are marked `(context)`.
    #[arg(long, help_heading = OUTPUT)]
    tree: bool,
    /// With `--tree`: how much of a match's family comes along below it:
    /// lone, remaining (open descendants; the default), all. On documents
    /// only, remaining is all (nothing there is finished).
    #[arg(long, value_enum, value_name = "SCOPE", help_heading = OUTPUT)]
    family: Option<lens::FamilyScope>,
    /// Group the rows by a field (`tags`, `type`, `status`, `herd`, `kind`,
    /// `priority`, any frontmatter key), `needs` or `actor` (the yak's note
    /// authors, headed by their shed summary): a header per value, a row
    /// under each value it has. With `--tree` each group is a tree.
    #[arg(long, value_name = "FIELD", help_heading = OUTPUT)]
    group: Option<String>,
}

impl ArrangeFlags {
    fn active(&self) -> bool {
        self.tree || self.group.is_some() || self.family.is_some()
    }

    /// The arrangement asked for; `--family` needs a tree.
    fn arrange(&self) -> Result<lens::Arrange> {
        use lens::{Arrange, GroupBy, Inner};
        if self.family.is_some() && !self.tree {
            anyhow::bail!("--family scopes a tree: add --tree");
        }
        let inner = if self.tree { Inner::Tree } else { Inner::Flat };
        Ok(match &self.group {
            Some(g) => Arrange::Group(
                GroupBy::parse(g).ok_or_else(|| anyhow::anyhow!("--group: name a field"))?,
                inner,
            ),
            None if self.tree => Arrange::Tree,
            None => Arrange::Flat,
        })
    }
}

/// What `list` and `view save` pick besides the filter: the kinds, the due
/// predicate and the order (a view stores them as its scope, filter and sort).
#[derive(Args, Default)]
struct ShapeFlags {
    /// The kinds to list: yak (the default), dok, session, source.
    /// Repeatable.
    #[arg(long, value_name = "KIND")]
    kind: Vec<String>,
    /// Only due yaks, soonest first: open yaks with a `due:`, and shorn
    /// recurring yaks (`every:`) at the date they regrow (marked `regrows
    /// DATE`; `--json` adds `regrows`).
    #[arg(long)]
    due: bool,
    /// Order the rows (each kind's group) by one key instead of by
    /// status and id; ties fall back to the id or path.
    #[arg(long, value_enum, conflicts_with = "due", help_heading = OUTPUT)]
    sort: Option<lens::SortKey>,
}

/// Shared narrowing flags (AND across fields; OR within a repeated field).
#[derive(Args, Default, Clone)]
struct FilterFlags {
    /// Keep only this status: hairy, shaving, shorn, dead. Repeatable; ORs.
    #[arg(long, help_heading = FILTER)]
    status: Vec<String>,
    /// Keep only this type (`type:` field). Repeatable; ORs.
    #[arg(long = "type", help_heading = FILTER)]
    types: Vec<String>,
    /// Keep only this priority (1-5). Repeatable; ORs.
    #[arg(long, help_heading = FILTER)]
    priority: Vec<u8>,
    /// Keep only yaks with any of these tags. Repeatable; ORs. Comma- or
    /// space-separated lists are split (`--tag ui,docs`). `--label` is the
    /// old spelling.
    #[arg(long, alias = "label", help_heading = FILTER)]
    tag: Vec<String>,
    /// Keep only yaks in these herds (id prefixes). Repeatable; ORs.
    #[arg(long, help_heading = FILTER)]
    herd: Vec<String>,
    #[command(flatten)]
    path: PathFlags,
    /// A text query: words (all must appear, whole words), `"a phrase"`
    /// (consecutive, across line breaks), `-word` (must not appear) and
    /// `field:value` scopes. Case and accents are ignored; frontmatter is
    /// searched too. `tag:` `type:` `status:` `kind:` `herd:` `priority:`
    /// test the field for equality, as `--where` does.
    #[arg(long, help_heading = FILTER)]
    search: Option<String>,
    /// A field predicate, `KEY=[OP]VALUE`, on any frontmatter key
    /// (repeatable, ANDed): `key=x` equals (ignoring case and accents; a list
    /// matches when any item does), `key=~x` contains, `key=<x` `<=` `>`
    /// `>=` compare (numbers numerically, otherwise as text, so YYYY-MM-DD
    /// dates order right), `key=!x` does not equal (a missing field
    /// matches), `key=` is missing or empty. A dotted key is an error:
    /// fields are flat.
    #[arg(long = "where", value_name = "KEY=[OP]VALUE", help_heading = FILTER)]
    where_: Vec<String>,
    /// Keep only yaks whose `source:` is exactly this URL (dead ones too with
    /// `--all`): find the yak for an external issue or pull request.
    #[arg(long, value_name = "URL", help_heading = FILTER)]
    source: Option<String>,
    /// Keep only hairy yaks whose dependencies are all resolved (as `next`);
    /// with `--status`, only if that names hairy.
    #[arg(long, help_heading = FILTER)]
    ready: bool,
    /// Keep only hairy yaks with an unresolved dependency (as `tangled`);
    /// with `--status`, only if that names hairy.
    #[arg(long, help_heading = FILTER)]
    tangled: bool,
    /// Keep only yaks with a `needs` field set: awaiting a human (`needs:
    /// human`) or awaiting an agent (`needs: agent`: answered or requested).
    #[arg(long, help_heading = FILTER)]
    needs: bool,
    /// Keep only yaks whose description or any note has run-on lines:
    /// adjacent lines that markdown joins into one paragraph (a soft line
    /// break). Candidates for a tidy.
    #[arg(long = "run-on", help_heading = FILTER)]
    run_on: bool,
    /// Keep only yaks whose description or any note has a markdown lint
    /// finding of this kind, or of any kind without one: the findings
    /// `create`, `update --note` and the other writers print. Kinds:
    /// `enumeration` (`(1) ... (2) ...` in one paragraph), `run-on` (what
    /// `--run-on` selects), `yak-id`, `commit`, `repo-path`, `farm-path` (a bare
    /// reference that has a link), `code-text` (a `--flag` or `~/` path outside
    /// backticks). Needs the code checkout for `commit` and `repo-path`.
    #[arg(
        long,
        value_name = "KIND",
        num_args = 0..=1,
        default_missing_value = "any",
        value_parser = clap::builder::PossibleValuesParser::new(
            std::iter::once("any").chain(markdown_lint::Kind::ALL.map(markdown_lint::Kind::name)),
        ),
        help_heading = FILTER
    )]
    lint: Option<String>,
    /// Keep only the descendants of this yak, at any depth.
    #[arg(long = "parent-of", value_name = "ID", help_heading = FILTER)]
    parent_of: Option<String>,
}

impl Command {
    /// `--fix-links` of the commands that store prose.
    fn fix_links(&self) -> bool {
        match self {
            Command::Create { lint, .. }
            | Command::Update { lint, .. }
            | Command::Ask { lint, .. }
            | Command::Answer { lint, .. }
            | Command::Pickup { lint, .. }
            | Command::Request { lint, .. }
            | Command::Shorn { lint, .. }
            | Command::Dok {
                action: DokAction::New { lint, .. } | DokAction::Set { lint, .. },
            }
            | Command::Session {
                action: SessionAction::Note { lint, .. },
            } => lint.fix_links,
            _ => false,
        }
    }
}

impl FilterFlags {
    /// True when at least one selector is set. Bulk mutation refuses an
    /// unfiltered run, so it uses this to guarantee the whole farm is never the
    /// implicit target.
    fn any_set(&self) -> bool {
        !self.status.is_empty()
            || !self.types.is_empty()
            || !self.priority.is_empty()
            || !self.tag.is_empty()
            || !self.herd.is_empty()
            || !self.path.paths.is_empty()
            || self.search.is_some()
            || !self.where_.is_empty()
            || self.source.is_some()
            || self.ready
            || self.tangled
            || self.needs
            || self.run_on
            || self.lint.is_some()
            || self.parent_of.is_some()
    }
}

#[derive(Args, Default)]
struct RollupArgs {
    #[command(flatten)]
    filter: FilterFlags,
    /// Print just the external keys (one per line) for pasting into a PR body.
    #[arg(long)]
    keys: bool,
    /// Machine output (JSON).
    #[arg(long, help_heading = OUTPUT)]
    json: bool,
}

#[derive(Subcommand)]
enum Command {
    /// List tasks (non-dead by default; --all also includes dead).
    ///
    /// Rows come by status (shaving, hairy, shorn, dead), then id. `--sort`
    /// orders them by one key instead (each kind's group on its own):
    /// `modified` and `created` newest first, `priority` p1 first, `due`
    /// soonest first, `title`, `key` (the id or path); ties fall back to the
    /// key. `--sort modified` puts the most recently changed first. A document's
    /// modified time is the time of the last git commit that changed it on
    /// purpose: a commit stamped `Mechanical:` (a rename's rewritten
    /// references, a migration) does not count, and a file with uncommitted
    /// changes counts as of its own file time. `--json` rows carry it as
    /// `modified`. It comes from the derived index (see `yaks index`).
    ///
    /// `--kind dok|session|source` (repeatable; `yak` is the default) lists
    /// documents of those kinds instead or as well, narrowed by the same
    /// flags: `--where`, `--search`, `--tag`, `--type` and `--status` read
    /// any document's fields; the yak relations (`--ready`, `--tangled`,
    /// `--parent-of`) hold only for yaks.
    ///
    /// `--tree` nests each row under its parent (a document under its
    /// directory), `--family lone|remaining|all` says how much family comes
    /// along, and `--group <field>` puts a header over each value of a field
    /// (`tags`, `type`, `needs`, `actor`, ...), as the TUI's views do.
    List {
        #[command(flatten)]
        filter: FilterFlags,
        #[command(flatten)]
        shape: ShapeFlags,
        /// Include dead yaks.
        #[arg(long, help_heading = FILTER)]
        all: bool,
        /// With `--due`: only yaks due (or regrowing) before this date or
        /// datetime.
        #[arg(long, value_name = "DATE", requires = "due")]
        before: Option<String>,
        /// Start from a saved view (`yaks view list`): its filter, kinds,
        /// arrangement, sort and family scope. Any flag given here replaces
        /// that part of the view.
        #[arg(long, value_name = "NAME", help_heading = FILTER)]
        view: Option<String>,
        #[command(flatten)]
        arrange: ArrangeFlags,
        /// Machine output: each row has a `modified` time (UTC, RFC 3339);
        /// with `--tree` a `depth` and the `parent` row's key, with
        /// `--group` the row's `group`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Show one yak by id, or any farm document by its path.
    ///
    /// A document (`doks/x.md`, `sessions/2026/11/n.md`, `sources/YYYY/MM/<id>`, a
    /// release dok) prints its file text, with its hash on stderr as
    /// `hash: <h>` (a `hash` field in `--json`, which parses its fields): pass
    /// it to `update <path> --if-hash`. The hash is the first 12 hex digits
    /// of the sha256 of the file's bytes. `dok show <path>` is the old
    /// spelling.
    Show {
        /// A yak id, or a document's farm path (a leading `/` is accepted;
        /// the `.md` may be left off: `doks/x`).
        id: String,
        /// Machine output: the document as every command prints it (a yak's
        /// `notes` and `children` too, a document's `hash` and `body`).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Print the on-disk file path of yaks, by id or by filter flags.
    ///
    /// One path per line: by id
    /// (`yaks path yaks-1a2b ...`) or by the shared filter flags
    /// (`yaks path --status shorn --tag cli`). Each yak's file is
    /// `<herd>/yaks/<s1>/<id>.md` (`<s1>`: the id's first two digits), the same
    /// path for its whole life (a status move edits it in place), handy for
    /// `git add`. Paths are absolute. An unknown
    /// id is reported on stderr and the exit status is non-zero (known ids are
    /// still printed). Give ids or filter flags, not both. With neither, print
    /// the farm root this command resolved (the farm branch's worktree when
    /// the farm is a branch): which farm am I on? A document's farm path
    /// (`doks/x.md`, `sources/YYYY/MM/<id>`) prints its file's absolute path.
    Path {
        /// Yak ids or document farm paths to resolve (`doks/x`, or `doks/x.md`).
        ids: Vec<String>,
        #[command(flatten)]
        filter: FilterFlags,
        /// Include dead yaks (as `list --all`); alone, every yak's path.
        #[arg(long)]
        all: bool,
    },
    /// List the yaks a task points at, or (--incoming) what points at it.
    ///
    /// Outgoing references are the parent, deps, and in its text every link
    /// to a yak (short id or `/<herd>/yaks/<s1>/<id>.md` path) and bare id mention;
    /// any formal reference that dangles is flagged. With --incoming, list the
    /// yaks that point at it instead, then the doks and session notes that
    /// link it (or one of its notes: `<id>#<ts>`), with path and line. Given
    /// a document's farm path (`doks/x.md`, a session note, `sources/YYYY/MM/<id>`)
    /// instead of an id, plain `refs` lists the links the document holds, and
    /// `--incoming` what came of it: each yak that links it once, with its
    /// status, its closing note (its last note that says something: the
    /// verdict of a shorn yak, the reason for a dead one) and the earliest
    /// release tag with a commit that names it (`unreleased` when none; left
    /// out outside a code checkout), then the doks and session notes that
    /// link it.
    Refs {
        /// A yak id, or a document's farm path (`.md` optional).
        id: String,
        /// Incoming references: every yak whose `parent:` or `depends_on:` names
        /// this one, or whose title, description or a note mentions its id (whole
        /// real ids only), each labelled with how it refers, then the doks and
        /// session notes that link it. Reads only the files the derived
        /// index (`yaks index`) says can refer to it, else scans the farm;
        /// the answer is the same.
        #[arg(long)]
        incoming: bool,
        /// Machine output (with --incoming).
        #[arg(long, requires = "incoming", help_heading = OUTPUT)]
        json: bool,
    },
    /// Show the git commits linked to a yak.
    ///
    /// Sections. "Recorded" lists the commits the yak's notes name: a
    /// `commit:` key (what `yaks land` and `update --commit` write) or a
    /// commit link in the text (`commit:<sha>`, the host's commit URL; kind
    /// `link`), once each: kind, short sha, branch, the subject from the
    /// code repository (or "(not in this repository)"), and the note's time and
    /// actor. "Commits naming" greps commit messages for the id in the code
    /// repository: the git top-level of the directory yaks was started from
    /// (respecting `-C`), across every branch but the farm's, newest first.
    /// Started outside any code checkout (not in git, or in the farm's own
    /// worktree) it says so and lists nothing. "Farm history" is the yak file's
    /// own edit history on the farm, followed across status moves.
    ///
    /// "Branch <remote>/<branch>" (yaks-4728) lists, for each branch the yak's notes record
    /// (`--meta branch=<b>`, as a checkpoint note does; optional `remote=`,
    /// default `origin`, and `base=`, default the remote's default branch, else
    /// `main`), the commits `git log <base>..<remote>/<branch>` shows, with the
    /// recorded checkpoint commit marked, or a line saying it is not on the
    /// branch (rewritten, or never pushed). It reads the remote-tracking ref
    /// already here and says it is as of the last fetch; `--fetch` first runs
    /// `git fetch <remote> +refs/heads/<branch>:refs/remotes/<remote>/<branch>` for each (the only thing here that uses the
    /// network). A fetch that fails prints one line for that branch and goes on;
    /// the exit status stays 0 when the yak exists.
    Commits {
        id: String,
        /// Fetch each recorded branch from its remote first.
        #[arg(long)]
        fetch: bool,
        /// Machine output: `recorded`, `branches`, `named` and `farm_history`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// What a release contains, computed from its commits (never stored).
    Release {
        #[command(subcommand)]
        action: ReleaseCmd,
    },
    /// Run a yak's `verify:` command and record PASS/FAIL as a note.
    ///
    /// Runs the yak's recorded `verify:` command and records the PASS/FAIL as an
    /// attributed evidence note. Explicit — yaks never auto-runs it. Exits
    /// non-zero if any verify fails (or a yak has no `verify:` command).
    Verify {
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
    },
    /// Attach a local file to a yak as evidence (or to a dok or session note).
    ///
    /// Copies the file under
    /// `<herd>/yaks/<s1>/<id>/` (beside the yak's file) and link it in the body as
    /// `![name](<id>/<file>)` for an image (png, jpg, jpeg, gif, webp, svg)
    /// or `[name](<id>/<file>)` for any other file. Use for artifact
    /// evidence a human or coordinator can look at (screenshots, TUI frames).
    ///
    /// `--caption` writes the image's markdown title
    /// (`![name](<id>/<file> "CAPTION")`), which `yaks tui` shows under the
    /// picture; prefer it to a lead-in line such as `Context: ![..](..)`.
    ///
    /// Several files attach in one write. For a markdown document and the
    /// images it embeds, attach them together with `--no-link` and link only
    /// the document from the yak: the document's own `![x](shot.png)` (the
    /// bare file name) resolves to its sibling attachments, in `yaks tui` and
    /// in any markdown viewer.
    ///
    /// Give a dok's or session note's farm path instead of a yak id
    /// (`doks/x.md`, `sessions/2026/11/n.md`) to attach to that document: the
    /// files go in its sibling directory (`doks/x/`) and the link appended to
    /// its body goes down into it (`![name](x/<file>)`). `--note` and `.md`
    /// files are refused there; `yaks mv` takes the directory with its dok.
    /// A source has no attachments (its sibling directory is its original):
    /// refused.
    ///
    /// A directory attaches with its layout, under its own name
    /// (`<id>/<dir>/...`), in one write, and one link names it
    /// (`[<dir>/](<id>/<dir>/)`). Attach a directory rather than an archive (an
    /// archive is readable in place, but its files are not greppable or
    /// diffable in the farm). It
    /// uses a directory source's walk, skip list (`.git`, `node_modules`,
    /// `target`, ...; dot files are kept) and limits (200 files, 5 MiB), and
    /// refuses over them, writing nothing. A symlink is never followed or
    /// copied. What the walk skipped is printed (`skipped 3: proj/.git/,
    /// proj/link, ...`). `--name` stores it under another directory name;
    /// `--caption` is for an image, not a directory.
    Attach {
        /// A yak id, or the farm path of a dok or session note (`.md`
        /// optional).
        id: String,
        /// Paths of the local files or directories to attach.
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Store the attachment under this filename instead of the source's
        /// (sanitized; the source's extension is kept if NAME omits one).
        /// Only with a single file or directory.
        #[arg(long)]
        name: Option<String>,
        /// Store the files without adding a link to the yak's body.
        #[arg(long)]
        no_link: bool,
        /// A caption for the image, written as the link's markdown title
        /// (`![name](<id>/<file> "CAPTION")`): `yaks tui` shows it under the
        /// picture. One file, and not with `--no-link`.
        #[arg(long)]
        caption: Option<String>,
        /// An optional attributed note to record alongside the attachment.
        #[arg(long)]
        note: Option<String>,
    },
    /// The old spelling of `attachment rename <owner> <old> <new>`.
    #[command(hide = true)]
    RenameAttachment {
        id: String,
        old: String,
        new: String,
    },
    /// List, rename or promote the attachments of a yak or document.
    ///
    /// The owner is a yak id or the farm path of a dok, session note or
    /// release dok (a source has no attachments). A yak's attachments are in
    /// `<herd>/yaks/<s1>/<id>/`, a document's in its sibling directory (`doks/x/`
    /// beside `doks/x.md`). `attachment <owner> [<file>]` is the old
    /// spelling of `attachment list`.
    #[command(args_conflicts_with_subcommands = true)]
    Attachment {
        #[command(subcommand)]
        action: Option<AttachmentAction>,
        /// (Old spelling) the owner: a yak id or a document's farm path
        /// (`.md` optional).
        id: Option<String>,
        /// (Old spelling) one attachment's file name.
        file: Option<String>,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Scan text for real yak ids (a leak check for private farms).
    ///
    /// Finds tokens that are real yak-ids in this farm — a leak check
    /// for private farms (pre-commit / PR hook). Reads a FILE and/or
    /// stdin, prints each found id as `line:col  id`, and EXITS NON-ZERO if
    /// any are found (clean text exits zero).
    #[command(hide = true)]
    ScanIds {
        /// File to scan. Omit (or combine with) piped stdin; both are scanned.
        #[arg(value_name = "FILE")]
        file: Option<String>,
        /// Emit machine-readable JSON instead of `line:col  id` lines.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// List hairy tasks whose dependencies are all resolved.
    ///
    /// Always hairy: `--status` narrows further (`--status shorn` lists
    /// nothing), it never replaces hairy.
    #[command(visible_alias = "ready")]
    Next {
        #[command(flatten)]
        filter: FilterFlags,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// List hairy tasks with at least one unresolved dependency.
    ///
    /// Always hairy: `--status` narrows further (`--status shaving` lists
    /// nothing), it never replaces hairy.
    #[command(visible_alias = "blocked")]
    Tangled {
        #[command(flatten)]
        filter: FilterFlags,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Activity log: timestamped notes and status moves, oldest first.
    ///
    /// Covers a filtered set of yaks.
    Log {
        #[command(flatten)]
        filter: FilterFlags,
        /// Only entries at or after this point: a duration (2h, 3d, 1w), a date
        /// (YYYY-MM-DD), or an RFC3339 timestamp. Omit for the full log.
        #[arg(long)]
        since: Option<String>,
        /// Only entries attributed to this actor (matches the `[actor]` stamp).
        #[arg(long)]
        by: Option<String>,
        /// Only notes of this kind (the note's `kind:` metadata: `move`,
        /// `change`, `landed`, `ask`, `answer`, `pickup`, ...); `plain` is a
        /// note with none. Repeatable; ORs.
        #[arg(long)]
        kind: Vec<String>,
        /// Only notes whose text contains this text, ignoring case and
        /// accents. Repeatable; ORs.
        #[arg(long)]
        grep: Vec<String>,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Search yaks (or other kinds) with a text query, best match first.
    ///
    /// The query is words (all must appear, as whole words; case and accents
    /// ignored), `"a phrase"` (consecutive words, across line breaks),
    /// `-word` (must not appear) and `field:value` scopes (`title:crash`,
    /// `source:123`, any frontmatter key; `tag:` `type:` `status:` `kind:`
    /// `herd:` `priority:` test the field for equality). The id, title,
    /// tags, every frontmatter field and the body (notes included) are
    /// searched. Dead yaks are included: a search is a lookup; narrow with
    /// `--status` or `-status:dead`. Ranked: an id prefix first, then
    /// matches in the title, tags, then elsewhere. `--kind` searches doks,
    /// session notes or sources too (`yaks find` reports matching lines).
    /// `--sort <key>` orders the matches by that key instead (`list --sort`'s
    /// keys, and `rank`, the default); `--tree`, `--family` and `--group`
    /// arrange them as `list` does. Which
    /// files are read comes from the derived index when there is one
    /// (`yaks index`); the answer is the same without it.
    Search {
        query: String,
        #[command(flatten)]
        filter: FilterFlags,
        /// The kinds to search: yak (the default), dok, session, source.
        /// Repeatable.
        #[arg(long, value_name = "KIND")]
        kind: Vec<String>,
        /// Order by one key (as `list --sort`) instead of best match first
        /// (`rank`).
        #[arg(long, value_enum)]
        sort: Option<lens::SortKey>,
        #[command(flatten)]
        arrange: ArrangeFlags,
        /// Machine output: each row has a `modified` time (UTC, RFC 3339);
        /// with `--tree` a `depth` and the `parent` row's key, with
        /// `--group` the row's `group`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Full-text search over the farm: yaks (notes included), doks, sources'
    /// text and sessions.
    ///
    /// Reads the files (only those the derived index says can match, when it
    /// has one: `yaks index`; the lines are the same without it) and prints
    /// one line per match, `path:line: text`, grouped by file under its title. The pattern is a
    /// text query, as `yaks search` takes: whole words, case and accents
    /// ignored (`cafe` finds `café`), `"a phrase"` (found across a line
    /// break, reported on the line it starts), `-word` (files without it)
    /// and `field:value` scopes on the file's frontmatter (`type:topic`,
    /// `tag:cli`). `--regex` and `--case-sensitive` search line by line
    /// instead (a regular expression; a literal substring, case exact).
    /// Searches yak files
    /// (title, description, notes), doks (frontmatter and body), a source's
    /// file (`sources/YYYY/MM/<id>.md`) and the text files beside it, and
    /// `sessions/**.md`. `--path` keeps paths under a prefix, by whole
    /// segments (`doks/topics`, `sources`, a herd such as `web`; repeatable;
    /// `--scope` is the old name), `--kind` keeps one of
    /// yaks, doks, sources or sessions (repeatable). `--json` prints
    /// `[{kind, path, title, line, text, found_in}]` (`kind` is the document's;
    /// `found_in` the old plural one). Exits 1 when nothing matches, like
    /// `grep`. `yaks search` is the quick yak-only lookup with the shared
    /// filters.
    Find {
        /// The text query (a regular expression with `--regex`).
        pattern: String,
        /// Treat the pattern as a regular expression: `. [a-z] \d \w \s \b ^ $
        /// ( ) | * + ? {n,m}`.
        #[arg(long)]
        regex: bool,
        #[command(flatten)]
        path: PathFlags,
        /// Only this kind of file (repeatable).
        #[arg(long, value_parser = ["yaks", "doks", "sources", "sessions"], help_heading = FILTER)]
        kind: Vec<String>,
        /// Match case exactly: a literal, line-based substring (the default
        /// is a text query that ignores case and accents).
        #[arg(long)]
        case_sensitive: bool,
        /// Ignore case. This is already the default; accepted like grep's `-i`.
        #[arg(short = 'i', long, conflicts_with = "case_sensitive")]
        ignore_case: bool,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Who is working on what: one row per actor, read from the farm alone.
    ///
    /// A shed is a worker in the farm: an actor, the `[actor]` stamp on its
    /// notes and moves. Nothing here looks at git checkouts, so the same
    /// (synced) farm reads the same on every machine. Per actor: `shaving`
    /// the yaks it is working on (`shaving` now, and it is the most recent
    /// write since the yak moved into shaving, or the `for:` of that move;
    /// `asking you` when one waits on a human), `asking` its other yaks with
    /// `needs: human`, and `recent` the other yaks it wrote, newest first
    /// with their status now (five, then `+N more`). The header is `active`
    /// (wrote within 2 hours), `stale` (holds a shaving yak but has not
    /// written for longer) or `idle`, and when it last wrote. Actors with an
    /// open ask come first, then active, stale, idle, then the most recent
    /// writer. Idle actors with no claim and no ask are only counted unless
    /// `--all`. An actor's latest `checkpoint` note naming a branch (on any
    /// yak) shows as `branch <b> @ <short sha> (<ago>)` under its header: where
    /// its code is, read from the note, never fetched (`yaks commits <id>
    /// --fetch` lists the branch). A first line says how far the farm branch is ahead of or
    /// behind its upstream as of the last fetch, when the upstream last changed
    /// (any machine's last sync) and when this farm last fetched (never
    /// fetches; omitted with no upstream). JSON: `farm`, and `sheds` (every actor, idle too) with
    /// `name`, `liveness`, `last_write`, `checkpoint` (`branch`, `commit`,
    /// `at`, or null), `working`, `asking`, `touched`.
    /// Read-only.
    Sheds {
        /// Emit the sheds as JSON (every actor, idle ones too).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
        /// List idle actors with no claim and no ask too, not just count them.
        #[arg(long)]
        all: bool,
    },
    /// Show (or set) the name this checkout's notes are stamped with.
    ///
    /// The actor is `--as`, else `$YAKS_ACTOR`, else this checkout's
    /// `git config yaks.actor` (what `--set` writes), else a name derived from
    /// the harness (a Delta thread title's leading `<name>:`, as `delta:<name>`,
    /// else the whole title, else the thread id; or a Pi agent session's id, as
    /// `pi:<its last 8 hex digits>`), else the git `user.name`.
    /// Prints the name and where it came from, and `thread: <id>` inside a
    /// harness thread (`$YAKS_THREAD`, else Delta's `$DELTA_CURRENT_THREAD_ID`).
    ///
    /// `--set <name>` stores the name in this checkout only (a linked `git
    /// worktree` gets its own worktree config), so every later command, in
    /// any fresh shell, uses it: the way for an agent to name itself once in a
    /// harness whose terminal calls don't share an environment. Pick a
    /// specific name nobody else in the farm uses (`door-2`, `herd-interact`,
    /// not `herd`); it warns when the farm already has notes under that name.
    Whoami {
        /// Store this name as the checkout's actor (`git config yaks.actor`).
        #[arg(long, value_name = "NAME")]
        set: Option<String>,
    },
    /// Print the yaks version and the `--json` contract number.
    ///
    /// The `--json` shapes of `docs/cli.md`'s "JSON contract" are only ever
    /// added to; the contract number goes up each time one gains a key or
    /// changes. A harness runs `yaks api --json` once at start and checks
    /// `contract` against the number it was written for. Needs no farm.
    Api {
        /// Machine output: `{"version": "...", "contract": N}`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Internal: git's merge driver for yak files.
    ///
    /// Git's merge driver for yak files (`git config merge.yaks.driver
    /// "yaks merge-driver %O %A %B %P"`, registered for the farm branch with
    /// `**/*.md merge=yaks`). Merges the three versions of one yak into
    /// `<ours>` as a valid yak, never conflict markers: notes unioned by
    /// timestamp, tags/deps merged, the later of a pre-schema-11 `updated:`, and a field both
    /// sides changed differently keeps this side and records the other in a
    /// `merge-driver` note. Exits 1, leaving `<ours>` alone, when an input is
    /// not a yak file. Needs no farm.
    #[command(hide = true)]
    MergeDriver {
        /// The common ancestor (`%O`).
        base: PathBuf,
        /// This side's version (`%A`); the merge result is written here.
        ours: PathBuf,
        /// The other side's version (`%B`).
        theirs: PathBuf,
        /// The path being merged in the repository (`%P`), for messages.
        path: String,
    },
    /// The farm's tag vocabulary: each known tag, what it means and how many
    /// documents carry it.
    ///
    /// One vocabulary for the whole farm (`schemas/tags.md`, or the `tags:`
    /// map of `schemas/yak.md` in a farm from before it), applied to every
    /// kind of document: yaks, doks, session notes and sources. Tags in use
    /// that the vocabulary does not list follow, marked as such. Pick from
    /// these before inventing one; `create`, `update` and `dok new` warn about
    /// a tag that is not here (the write still goes ahead).
    Tags {
        /// Emit `[{tag, description, yaks, doks, sessions, sources, known}]`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Show task statistics.
    Stats {
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Create a new task (in hairy).
    Create {
        /// Task title (positional). Wins over --title if both are given.
        title: Option<String>,
        /// Task title (flag form). Prefer the positional; kept for back-compat.
        #[arg(long = "title")]
        title_flag: Option<String>,
        /// The yak's type (`task`, `bug`, `feature`, ...; default from config).
        #[arg(long = "type")]
        kind: Option<String>,
        /// Priority, 1 (highest) to 5 (default from config).
        #[arg(long)]
        priority: Option<u8>,
        /// Create it as a child of this yak, which must be hairy or shaving: a
        /// shorn or dead yak holds no open children (reopen it first, or file
        /// the new yak under an open ancestor or at the top level).
        #[arg(long)]
        parent: Option<String>,
        /// Find or create by external key: if any yak (any state, dead
        /// included) already has this `source:` URL, print it and create
        /// nothing (exit 0; a dead or shorn yak is left as it is); otherwise
        /// create the yak with this as its `source:`. `--json` adds `created:
        /// true|false`. Not with `--source`.
        #[arg(long, value_name = "URL", conflicts_with = "source")]
        key: Option<String>,
        /// Which herd (id prefix) the new yak joins; defaults to this repo's
        /// `git config yaks.herd`, else the farm's configured `herd:`. Errors if
        /// neither is set (no silent `yak-` fallback). Lets one farm hold
        /// several herds.
        #[arg(long = "herd")]
        prefix: Option<String>,
        /// Tags for the new yak. Commas and spaces separate tags (a tag may
        /// contain neither): `--tags ui,docs`, `--tags 'ui docs'`, and
        /// `--tags ui docs` are equivalent. Duplicates are dropped. A tag the
        /// farm does not list in `schemas/tags.md` still works but
        /// prints a warning naming the nearest known tags. `--labels` is the
        /// old spelling.
        #[arg(long, alias = "labels", num_args = 1..)]
        tags: Vec<String>,
        /// Yaks this one depends on (it stays tangled until they are resolved).
        #[arg(long = "depends-on", num_args = 1..)]
        depends_on: Vec<String>,
        /// The external issue or URL this yak comes from (its `source:`).
        #[arg(long)]
        source: Option<String>,
        /// A pull-request URL for the yak's `prs:` list. Repeat the flag for
        /// several: `--pr URL1 --pr URL2`.
        #[arg(long = "pr", value_name = "URL")]
        prs: Vec<String>,
        #[command(flatten)]
        body: BodyFlags,
        /// A rerunnable verification command for this yak (see `yaks verify`).
        #[arg(long)]
        verify: Option<String>,
        /// When the yak should be done: a date (`2026-11-15`), an RFC 3339
        /// datetime (kept with the offset you give), or `+2d` / `+1w` from
        /// today (stored as that date). "Today" and a date's day are the
        /// farm's (`timezone:` in config.yaml, else this machine's zone).
        /// Sugar for `--set due=...`; a hairy or shaving yak past it is
        /// listed as overdue.
        #[arg(long, value_name = "WHEN")]
        due: Option<String>,
        /// Make the yak recur: an ISO 8601 duration (`P1D`, `P2W`, `P1M`,
        /// `P1Y`; a run of them in Y M W D order). Steps on the wall clock in
        /// the farm's zone: a 19:30 due stays 19:30 across a daylight-saving
        /// change. Sugar for `--set every=...`; `yaks regrow-due` reopens it
        /// once shorn and the next occurrence has arrived.
        #[arg(long, value_name = "DURATION")]
        every: Option<String>,
        /// Who a recurring yak goes to when it regrows: `agent` (`needs:
        /// agent`, in the agent inbox) or `human` (`needs: human`). Without
        /// it the yak only becomes hairy. Sugar for `--set wake=...`.
        #[arg(long, value_name = "WHO")]
        wake: Option<String>,
        /// Set any other frontmatter field, as `key=value` (repeatable), in
        /// the same commit as the create: `--set person=joel`,
        /// `--set 'commit=[3f2a9c1,e99754d]'` (a list), `--set 'owner={team:
        /// web}'` (a map). Built-in fields (title, tags, ...) have their own
        /// flags and are refused; an empty value sets nothing. With `--key`,
        /// a yak that already exists keeps its fields.
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        /// Print the created task's id, path, and basic fields as JSON.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
        #[command(flatten)]
        lint: LintFlags,
    },
    /// Update fields, tags, or append a timestamped note.
    ///
    /// Accepts multiple ids; the same edit is applied to each. `--description`
    /// replaces the text before the first note (the notes are kept byte for
    /// byte; `""` clears it). `--note` prints the note's link
    /// (`<id>#<timestamp>`), for citing it from elsewhere.
    ///
    /// Given a dok's farm path (`doks/x.md`, a release dok), it edits the dok
    /// as `dok set` did: `--set`/`--unset` any field, `--title`, `--type`,
    /// `--add-tag`/`--remove-tag`, `--description` (the text before the dok's
    /// notes, which are kept), or one exact piece of the body with
    /// `--old`/`--new`, and prints the file's new hash (`hash: <h>`) for
    /// `--if-hash`. A dok has a note log like a yak's: `--note` (with
    /// `--meta`, `--commit`) appends to it. The yak-only flags (`--priority`,
    /// `--due`, ...) are refused there. A session note or source is written by
    /// yaks: refused.
    ///
    /// `--fix-links` with nothing else to write fixes what was just stored: it
    /// applies the one-answer lint fixes in place to the yak's latest note
    /// (its description when it has no notes; a dok's body), in one write.
    /// `--all-notes` widens it to the description and every note. It prints
    /// what it fixed and what it left (an enumeration or a run-on lines is
    /// yours to restructure), or `nothing to fix` and writes nothing.
    Update {
        /// Yak ids, or a dok's farm path (`.md` optional).
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
        /// A new title.
        #[arg(long)]
        title: Option<String>,
        /// A new type.
        #[arg(long = "type")]
        kind: Option<String>,
        /// A new priority, 1 (highest) to 5.
        #[arg(long)]
        priority: Option<u8>,
        #[command(flatten)]
        body: BodyFlags,
        /// Tags to add. Commas and spaces separate tags (`ui,docs`). A tag the
        /// farm does not list in `schemas/tags.md` still works but
        /// prints a warning. `--add-label` is the old spelling.
        #[arg(long = "add-tag", alias = "add-label", num_args = 1..)]
        add_tag: Vec<String>,
        /// Tags to remove. Commas and spaces separate tags (`ui,docs`).
        /// `--remove-label` is the old spelling.
        #[arg(long = "remove-tag", alias = "remove-label", num_args = 1..)]
        remove_tag: Vec<String>,
        /// Set (or clear, with an empty string) this yak's `source:` URL.
        #[arg(long)]
        source: Option<String>,
        /// Add a pull-request URL to this yak's `prs:` list (repeatable; a URL
        /// already listed is a no-op).
        #[arg(long = "pr", value_name = "URL")]
        add_pr: Vec<String>,
        /// Remove a pull-request URL from this yak's `prs:` list (repeatable).
        #[arg(long = "remove-pr", value_name = "URL")]
        remove_pr: Vec<String>,
        /// Set (or clear, with an empty string) this yak's `verify:` command.
        #[arg(long)]
        verify: Option<String>,
        /// When the yak should be done: a date (`2026-11-15`), an RFC 3339
        /// datetime (kept with the offset you give), or `+2d` / `+1w` from
        /// today on the farm's calendar (`timezone:` in config.yaml); an empty
        /// string clears it. Sugar for `--set due=...`.
        #[arg(long, value_name = "WHEN")]
        due: Option<String>,
        /// Make the yak recur: an ISO 8601 duration (`P1D`, `P2W`, `P1M`,
        /// `P1Y`); an empty string clears it. Sugar for `--set every=...`.
        #[arg(long, value_name = "DURATION")]
        every: Option<String>,
        /// Who a recurring yak goes to when it regrows: `agent` or `human`;
        /// an empty string clears it. Sugar for `--set wake=...`.
        #[arg(long, value_name = "WHO")]
        wake: Option<String>,
        /// Set any other frontmatter field, as `key=value` (repeatable):
        /// `--set due=2026-11-05`, `--set commit=[3f2a9c1,e99754d]` (a list),
        /// `--set 'owner={team: web}'` (a map). An empty value removes the
        /// field. Built-in fields (title, tags, ...) have their own flags.
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        /// Remove a frontmatter field set with `--set` (repeatable).
        #[arg(long = "unset", value_name = "KEY")]
        unset: Vec<String>,
        #[command(flatten)]
        note: NoteFlags,
        /// Metadata for the note, as `key=value` (repeatable): `key: value`
        /// lines under its marker, like `kind=checkpoint`. Needs a note.
        #[arg(long, value_name = "KEY=VALUE")]
        meta: Vec<String>,
        /// Record a code commit on the note as `commit: <full sha>`, checking
        /// it exists and is pushed: `--commit` is `HEAD`, `--commit <rev>` any
        /// rev, in the code checkout (the cwd's, else the farm's host). Refuses
        /// a rev that does not resolve, and one the remote has not got as last
        /// fetched (it names the push command; a checkout with no remote only
        /// warns). Needs a note; not with `--meta commit=...`. Give the yak id
        /// before it (`update <id> --commit`), so the id is not read as a rev.
        #[arg(
            long,
            value_name = "REV",
            num_args = 0..=1,
            default_missing_value = "HEAD"
        )]
        commit: Option<String>,
        /// A dok: refuse (exit 1, nothing written) unless the file's hash is
        /// this one, as `show` or the last `update` reported it, so an edit
        /// built from a stale read is not written over a newer body.
        #[arg(long = "if-hash", value_name = "HASH")]
        if_hash: Option<String>,
        /// With `--fix-links` and nothing else to write: fix the description
        /// and every note of a yak (a dok's body and notes) instead of the
        /// latest note only.
        #[arg(long = "all-notes", requires = "fix_links", help_heading = WRITE)]
        all_notes: bool,
        /// A dok: replace this exact text of the body (with `--new`). It must
        /// match exactly once, else nothing is written. `-` reads stdin;
        /// trailing newlines are dropped.
        #[arg(long, conflicts_with_all = ["description", "description_file"])]
        old: Option<String>,
        /// Read the `--old` text from this file (`-` is stdin).
        #[arg(
            long = "old-file",
            value_name = "PATH",
            conflicts_with_all = ["old", "description", "description_file"]
        )]
        old_file: Option<String>,
        /// A dok: what replaces the `--old` text (`''` deletes it). `-` reads
        /// stdin.
        #[arg(long, conflicts_with_all = ["description", "description_file"])]
        new: Option<String>,
        /// Read the `--new` text from this file (`-` is stdin).
        #[arg(
            long = "new-file",
            value_name = "PATH",
            conflicts_with_all = ["new", "description", "description_file"]
        )]
        new_file: Option<String>,
        #[command(flatten)]
        lint: LintFlags,
    },
    /// Block a yak on a human decision and record the question.
    ///
    /// Sets the `needs`
    /// field so the yak drops out of `next`; `answer` hands it to an agent
    /// (`needs: agent`) and `pickup` clears that. Asking a yak that is already
    /// answered (`needs: agent`) flips it back to `human`.
    Ask {
        id: String,
        #[command(flatten)]
        note: NoteFlags,
        #[command(flatten)]
        lint: LintFlags,
        /// What the yak is waiting on. Defaults to `human`.
        #[arg(long, default_value = "human")]
        needs: String,
    },
    /// Answer a question: record the reply and hand the yak to an agent.
    ///
    /// Records the reply and sets `needs: agent`, so the yak
    /// shows in `inbox` (and, if hairy, `next`) as answered and awaiting an
    /// agent. The human-reserved counterpart to `ask`. `--done` clears `needs`
    /// instead, for an answer that needs no follow-up. A second answer keeps
    /// `needs: agent` and appends the note; on a yak with no `needs` it only
    /// records the note.
    Answer {
        id: String,
        #[command(flatten)]
        note: NoteFlags,
        #[command(flatten)]
        lint: LintFlags,
        /// Clear `needs` entirely instead of handing the yak to an agent.
        #[arg(long)]
        done: bool,
    },
    /// Pick up a yak awaiting an agent: clear `needs: agent` and note who took it.
    ///
    /// Clears `needs: agent` (answered or requested) and records who took the
    /// work on (a `picked up` note). `shave` and `shorn` clear it the same way;
    /// errors on a yak that is not `needs: agent`.
    Pickup {
        id: String,
        #[command(flatten)]
        note: NoteFlags,
        #[command(flatten)]
        lint: LintFlags,
        /// Finish a done request cleanly: remove its `requested` note instead
        /// of adding a `picked up` one, so the yak shows only the result (git
        /// keeps the record). Refuses a yak awaiting an agent because of an
        /// answer.
        #[arg(long = "drop-request", conflicts_with_all = ["note", "note_file"])]
        drop_request: bool,
    },
    /// Hand a yak to an agent: set `needs: agent` and record the request.
    ///
    /// For work a human wants done with no question before it (tidy this,
    /// summarize that). Records a `requested: needs agent` note with the
    /// request, so the yak shows in `inbox --for agent` marked `requested`
    /// until an agent runs `pickup`. On a yak already `needs: agent` it keeps
    /// the state and appends the request. Refuses a yak awaiting a human:
    /// `answer` that instead.
    ///
    /// `--kind tidy|summarize` records a canned chore: the note is the kind's
    /// full instruction (first line `Tidy request: ...` or `Summarize request:
    /// ...`), then `--note` (if any) after a blank line. Give `--kind`,
    /// `--note`, or both.
    #[command(group(clap::ArgGroup::new("what").required(true).multiple(true).args(["kind", "note", "note_file"])))]
    Request {
        id: String,
        /// A canned request whose instruction text is written into the note:
        /// `tidy` (reshape the body so it renders as CommonMark and scans
        /// easily, adding missing code formatting, keeping what it says) or `summarize` (append one summary
        /// note).
        #[arg(long, value_enum)]
        kind: Option<store::RequestKind>,
        #[command(flatten)]
        note: NoteFlags,
        #[command(flatten)]
        lint: LintFlags,
    },
    /// List yaks awaiting a human or awaiting an agent.
    ///
    /// Lists yaks with a `needs` value, across all statuses, in two sections:
    /// awaiting a human (`needs: human`; `replied` marks one whose latest note
    /// after the ask is by someone other than the asker) and awaiting an agent
    /// (`needs: agent`; each marked `answered` or `requested`, from the latest
    /// ask/request note). `--for human|agent` shows one section. `--status`
    /// narrows to yaks in that status (every status when it is not given).
    ///
    /// `--farm <dir>` (repeatable; each resolved as `yaks farms <dir>` does) or
    /// `--all-farms` (every farm of this machine) lists several farms at once,
    /// from anywhere, farm or not: a heading per farm names it and its code
    /// checkout (`yaks -C <checkout> tui --yak <id>` opens a row), the other
    /// flags apply in each farm, and a farm that cannot be read is a warning on
    /// stderr, not a failure. `--json` is then one array of yaks, each also with
    /// `farm` (name), `farm_path` and `checkout` (null when there is none).
    Inbox {
        #[command(flatten)]
        filter: FilterFlags,
        /// Show only one section.
        #[arg(long = "for", value_enum)]
        audience: Option<Audience>,
        /// List the farm of this directory instead of the current one.
        /// Repeatable.
        #[arg(long = "farm", value_name = "DIR", conflicts_with = "all_farms")]
        farms: Vec<PathBuf>,
        /// List every farm of this machine (as `yaks farms` does).
        #[arg(long)]
        all_farms: bool,
        /// JSON array of yaks, each with `needs`, `replied` and `why`
        /// (`answered`|`requested` when awaiting an agent, else null); with
        /// `--farm` or `--all-farms` also `farm`, `farm_path` and `checkout`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Block until the inbox has something, then print it like `inbox`.
    ///
    /// Polls the farm files (no lock, no daemon) every `--interval` until the
    /// inbox for `--for human|agent` (both sections when omitted), narrowed by
    /// the filter flags, is non-empty; then prints exactly what `yaks inbox`
    /// prints for the same flags and exits 0. On `--timeout` it prints nothing
    /// on stdout, a one-line message on stderr, and exits 2. Run it as a
    /// background task to be woken when a question is answered or a request
    /// arrives (`yaks wait --for agent --timeout 10m`).
    Wait {
        #[command(flatten)]
        filter: FilterFlags,
        /// Wait on one section only.
        #[arg(long = "for", value_enum)]
        audience: Option<Audience>,
        /// Give up after this long (`30s`, `10m`, `2h`; `0s` checks once).
        /// Omitted: wait forever.
        #[arg(long, value_name = "DUR")]
        timeout: Option<String>,
        /// Ignore yaks already in the inbox when the wait starts; a yak whose
        /// `needs` value changes (human to agent) counts as new.
        #[arg(long)]
        new: bool,
        /// How often to re-read the farm (a tuning knob; whole units, `1s` up).
        #[arg(long, value_name = "DUR", default_value = "2s")]
        interval: String,
        /// Print the hit as `inbox --json` does.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Start shaving one or more yaks (move to shaving).
    ///
    /// Also shaves each hairy ancestor (its parent if hairy, that one's parent
    /// if hairy, ...): starting part of the work starts the whole. Each prints
    /// as `Shaving <parent> (parent of <id>)`, and its move entry carries
    /// `child: <id>`.
    ///
    /// Refuses a yak whose parent is shorn or dead: reopen the parent first
    /// (`yaks regrow`/`revive`; one call with both takes parents first), or move
    /// the yak out of the family with `yaks reparent`.
    #[command(visible_alias = "work")]
    Shave {
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
    },
    /// Mark one or more yaks shorn (move to shorn).
    ///
    /// Refuses a yak with hairy or shaving children: a shorn yak's children
    /// are all shorn or dead. Shear them in the same call (children are taken
    /// before their parents, in any order given), or graduate them out of the
    /// family first with `yaks reparent <child> --parent <other>` or
    /// `--unparent`. A refused id exits non-zero after the rest of the batch.
    ///
    /// `--change "<line>"` writes the yak's change line with the shear: a
    /// note with `kind: change`, one line of markdown saying what changed for
    /// a reader of the changelog (it may link an image). It goes under the
    /// same lock as the move, and the latest change note wins, so a
    /// correction is a newer one (`yaks update <id> --note "<line>" --meta
    /// kind=change`). `--section` names the changelog section; without it the
    /// section comes from the yak's type (feature added, bug fixed, else
    /// changed). `--no-change` records that there is none to tell (a
    /// refactor, a test, farm upkeep): a change note with `section: none`.
    /// `--change` takes one id, since a line describes one yak;
    /// `--no-change` may name several.
    #[command(visible_alias = "close")]
    Shorn {
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
        /// The change line for the changelog (one yak only).
        #[arg(long, value_name = "LINE", conflicts_with = "no_change")]
        change: Option<String>,
        /// Which changelog section the line belongs to; default from the
        /// yak's type.
        #[arg(long, value_name = "SECTION", requires = "change", value_parser = changeline::SECTIONS)]
        section: Option<String>,
        /// There is no user-facing change: write a change note with
        /// `section: none`.
        #[arg(long)]
        no_change: bool,
        #[command(flatten)]
        lint: LintFlags,
    },
    /// Regrow one or more shorn yaks (move back to hairy).
    ///
    /// Refuses a yak whose parent is shorn or dead: regrow the parent too (a
    /// batch takes parents before children, in any order given), or move the
    /// yak out of the family with `yaks reparent`.
    #[command(visible_alias = "reopen")]
    Regrow {
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
    },
    /// Orient a session in the farm: one read-only digest.
    ///
    /// Prints the farm and where it stands against its upstream (as of the last
    /// fetch: it never fetches, syncs or writes), who you are and why, the yaks
    /// you hold, what waits on a human or an agent, what is ready (as `next`) and
    /// what is overdue, and what to read first. A screenful by default.
    /// `--limit` sets how many yaks each section lists (the counts are always
    /// the whole farm's), and `--json` is the stable shape for a harness
    /// (JSON contract 7). It replaces a session's opening round of `whoami`,
    /// `status`, `inbox` and `next`; syncing stays a command of its own.
    Context {
        /// How many yaks each section lists.
        #[arg(long, value_name = "N", default_value_t = context::DEFAULT_LIMIT)]
        limit: usize,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Open a yak, note, dok, commit or view where your setup says: a split beside you, or this terminal.
    ///
    /// The target is anything `yaks tui --open` takes (a yak id, `<id>#<note>`, `/doks/x.md#heading`,
    /// `commit:<sha>`, `code:path#L10-L14`) or a view by name (`inbox`, `shaving`, `overdue`, or one you
    /// saved); none opens the whole TUI. It is checked first: an unknown yak or path is an error on
    /// stderr (exit 1) before anything opens.
    ///
    /// Where: the first of `--in` or your `open: {in: [split, full]}` that applies. `split` is a
    /// split of the multiplexer you are in (your own `open.split.command`, else tmux, else Rex), as
    /// big as `open.split.size` percent, taking focus, and replacing the previous yaks pane (one per
    /// window); it runs this same `yaks`, in this directory. `--dir auto` (the default) goes right in
    /// a wide terminal and below in a tall one. `full` runs the TUI in this terminal. The settings are
    /// the `open:` section of `~/.config/yaks/config.yaml`; a flag overrides it.
    ///
    /// `--json` never takes the terminal: it reports what was done (`placement`, `via`, `opened`,
    /// `reused`, `pane`, `argv`) and, for `full`, leaves running `argv` to the caller (as Pi does
    /// with its own terminal). `--dry-run` decides and checks, and changes nothing.
    Open {
        /// A yak, note, dok, commit, code range or view; none: the whole TUI.
        target: Option<String>,
        /// Where: `split` (a multiplexer split) or `full` (this terminal). Default: your `open.in`.
        #[arg(long = "in", value_name = "PLACE")]
        place: Option<String>,
        /// Which way a split goes: auto, right, left, below, above. Default: your `open.split.direction`.
        #[arg(long, value_name = "DIR")]
        dir: Option<String>,
        /// How much of the space the split takes, in percent. Default: your `open.split.size` (40).
        #[arg(long, value_name = "PCT")]
        size: Option<u8>,
        /// Decide and check, and change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Find a yak, dok, source, session note or view by name: the TUI's `#`, as a command.
    ///
    /// What you type is read as `#` reads it: whole words, the last one a prefix, case and accents
    /// ignored, with `tag:x` and `status:y` scopes. It matches an id or path, a title and tags (not
    /// bodies: `yaks find` does that), and ranks as `#` does: an id or path prefix first, then a
    /// title, then yaks by priority before everything else, then the most recently changed. Views
    /// whose name starts with what you typed come first. Each answer carries a `link` that `yaks
    /// open` and `yaks tui --open` take. `--ids` answers for exactly those ids or paths, in that order
    /// (a caller that has them and wants titles); `--kind` narrows what is searched.
    Goto {
        /// What to find; several words are one query.
        query: Vec<String>,
        /// What to search: yak, dok, source, session, view (comma-separated). Default: all.
        #[arg(long, value_name = "KINDS", value_delimiter = ',')]
        kind: Vec<String>,
        /// The most answers.
        #[arg(long, value_name = "N", default_value_t = 14)]
        limit: usize,
        /// Answer for exactly these ids or farm paths, in this order, instead of searching.
        #[arg(long, value_name = "IDS", value_delimiter = ',')]
        ids: Vec<String>,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Kick off a scheduling round: reopen what is due, then say what needs you.
    ///
    /// Runs `regrow-due` (a recurring yak whose next occurrence has arrived
    /// goes back to hairy; one with `wake: agent|human` also lands in the
    /// inbox), then prints one report: what regrew or was held, what is
    /// overdue or due soon, what awaits a human or an agent, stale claims,
    /// how many findings `yaks check` has, how many session notes are
    /// unreviewed and which actors wrote yak notes with no session note.
    /// Idempotent: a second tick regrows nothing. It never syncs, runs no commands and posts no
    /// notifications; `--dry-run` writes nothing and `--json` is the stable
    /// shape for a harness. Exit 0 unless a write failed.
    Tick {
        /// Report what would regrow without changing anything.
        #[arg(long)]
        dry_run: bool,
        /// How far ahead "due soon" looks: a number and `m`/`h`/`d`/`w`.
        #[arg(long, value_name = "SPAN", default_value = tick::DEFAULT_WITHIN)]
        within: String,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Put off one or more open yaks: move `due:` and leave a note saying so.
    ///
    /// `--to` takes a date (`2026-11-15`), an RFC 3339 datetime, or `+2d` /
    /// `+1w` counted from today; without it, a day from today. A shorn or dead
    /// yak has nothing to put off and is refused. Every id is tried; the exit
    /// is non-zero if any was refused or missing.
    Snooze {
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
        /// The new deadline: a date, an RFC 3339 datetime, or `+Nd` / `+Nw`
        /// from today (default `+1d`).
        #[arg(long, value_name = "WHEN", default_value = "+1d")]
        to: String,
    },
    /// Reopen the recurring yaks whose next occurrence has arrived.
    ///
    /// A shorn yak with `every:` (an ISO 8601 duration) regrows once the
    /// latest of `start + k * every` (k >= 1) is not in the future, counting
    /// from its `regrown:` / `due:` / shear time: it goes back to hairy,
    /// `due:` becomes that occurrence plus one period, `regrown:` the time
    /// now, and a `kind: regrow` note says which occurrence and how many were
    /// skipped. Idempotent, so `yaks tick`, a harness or the TUI can call it as
    /// often as they like. Dead yaks never regrow; a yak under a shorn parent
    /// reopens the parent too. A yak with `wake: agent|human` also gets
    /// `needs:` set (and a request or ask note), so it lands in the inbox.
    /// One commit per yak.
    #[command(name = "regrow-due", hide = true)]
    RegrowDue {
        /// List what would regrow without changing anything.
        #[arg(long)]
        dry_run: bool,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Slaughter one or more yaks (move to dead).
    ///
    /// Refuses a yak that still has hairy or shaving descendants, since a dead
    /// yak never holds open work; pass --family to slaughter those along with
    /// it, or graduate them first (`yaks reparent`). Shorn descendants are
    /// finished work: they never block it and stay shorn.
    Slaughter {
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
        /// Also slaughter every hairy or shaving descendant (children,
        /// grandchildren, ...) of each id, instead of refusing. Shorn ones stay
        /// shorn.
        #[arg(long)]
        family: bool,
    },
    /// Revive one or more dead yaks (move back to hairy).
    ///
    /// Refuses a yak whose parent is shorn or dead, like `regrow`: reopen the
    /// parent too (parents go first), or move the yak with `yaks reparent`.
    Revive {
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
    },
    /// Add or remove a dependency.
    Dep {
        #[command(subcommand)]
        action: DepAction,
    },
    /// Rasterize an SVG to a PNG with the fonts built into yaks (no browser).
    ///
    /// The same rasterizer and fonts as the TUI's image viewer, so the PNG is
    /// what `yaks tui` shows, on any machine: use it to look at a docshot or an
    /// attached SVG with tools that only read image files. `<SVG>` is a file
    /// path, else a farm path (`/doks/x.svg`) or an attachment
    /// (`yaks-1a2b/frame.svg`). Prints the PNG's path. For a pixel-faithful
    /// look at what a browser shows (system fonts), see the Chrome recipe in
    /// docs/tui.md.
    #[command(hide = true)]
    Render {
        svg: String,
        /// Where to write the PNG (`-` for stdout). Default: `<stem>.png` in
        /// the current directory.
        #[arg(short, long)]
        output: Option<String>,
        /// Pixels per SVG pixel: 2 (the default) doubles both dimensions.
        #[arg(long, default_value_t = 2.0)]
        scale: f32,
    },
    /// Print only what a link names: a line range, a markdown section, or a
    /// document's frontmatter and first paragraph.
    ///
    /// The link is written as in a yak or dok: `/doks/x.md#setup` (a dok's
    /// section), `code:src/foo.rs#L12-L40` (lines of a code file, from the
    /// code checkout yaks was started in), `code:src/foo.rs@3f2a9c1#L12` (as
    /// at a commit), `yaks-1a2b/log.txt#L5` (an attachment),
    /// `code:docs/` (a repo directory: its top level, one entry a line;
    /// `code:docs/@3f2a9c1` at a commit),
    /// `yaks-1a2b/code.zip/src/main.rs#L5` (a file inside an attached
    /// `.zip`, `.tar`, `.tar.gz` or `.tgz`; `yaks-1a2b/code.zip/` lists its
    /// top level, one entry a line),
    /// `yaks-1a2b#2026-11-04T22:13:03Z` (one note of a yak, by its timestamp;
    /// `-1`, `-2` for later notes of the same second), `commit:3f2a9c1` (a code
    /// commit: author, date, message and changed files). A host URL of the
    /// code repository's own commit or pinned file reads as that commit or
    /// file. A link into a neighbour farm (`potemkin-30c8`, `potemkin:/doks/x.md`,
    /// `potemkin:code:src/a.rs`, `potemkin:commit:5b68be5`, or its stored host
    /// URL) is read from the neighbour's checkout when that repository is on
    /// this machine (found by its `origin` URL among `yaks farms`), as the same
    /// link in its own farm is; else it is named, with its URL and why it was
    /// not read. Cheaper context than reading the whole file.
    Peek {
        link: String,
        /// Widen a line range by this many lines either side.
        #[arg(long, default_value_t = 0)]
        context: u32,
    },
    /// Print the web URL of a link, a yak or a file, on the host of its
    /// repository (GitHub and GHES, GitLab, Gitea/Forgejo).
    ///
    /// `<target>` is a link as written in a yak or dok (`yaks-1a2b`,
    /// `yaks-1a2b/log.txt`, `/doks/x.md#setup`, `code:src/foo.rs@3f2a9c1#L12-L20`,
    /// `code:docs/` (a repo directory: the host's `tree/` page),
    /// `commit:3f2a9c1`: the host's commit page; `potemkin-30c8` or
    /// `potemkin:/doks/x.md`: a neighbour farm's page, from `neighbors:` in
    /// `config.yaml`) or a path to a file in the farm or the code checkout. A farm file is
    /// linked on the farm branch's remote, a `code:` file on the code
    /// repository's (they differ when `yaks.farm` shares another repo's
    /// farm). Without `--pin` a link names the branch; with it, the commit
    /// (a `code:` link pinned with `@<sha>` always names that commit). When
    /// the commit is not on the remote yet, the branch is linked and stderr
    /// says so. A custom domain declares its kind with `git config yaks.host
    /// github|gitlab|gitea`. Read-only.
    Url {
        target: String,
        /// Name the commit rather than the branch (a permalink).
        #[arg(long)]
        pin: bool,
    },
    /// What the farm costs to clone: its commits, history size, the bytes a
    /// clone of this repository fetches for it, the current tree by kind
    /// (yaks, attachments, doks, sources), and the largest blobs ever
    /// committed.
    ///
    /// Every branch comes with a plain `git clone`, so a code clone pays for
    /// the farm branch's whole history. Read-only.
    Weight {
        /// Machine output.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Named views: the saved lenses `list --view` and the TUI's tabs share.
    ///
    /// A view is a name for a filter, the kinds it lists, an arrangement
    /// (flat, `--tree`, `--group`), a sort and a family scope: the flags of
    /// `list`. The TUI's built-in tabs (Hairy, All, Inbox, ...) are views too,
    /// read-only here. `view save` writes the user's own to the file the TUI's
    /// view picker uses (per-user, outside the farm), so a view saved here is
    /// a tab there when `--pin`ned.
    View {
        #[command(subcommand)]
        action: ViewAction,
    },
    /// The derived search index: where it is, what it holds, rebuild or drop it.
    ///
    /// A per-user cache outside the farm (`$XDG_CACHE_HOME/yaks/index/`,
    /// `~/Library/Caches` on macOS) that makes `search`, `find`, `list
    /// --search`, `refs --incoming` and `--sort modified` fast. Never part of
    /// the farm, never needed: every command gives the same answer without
    /// it, and a farm it cannot be written for (a read-only home) or
    /// `YAKS_NO_INDEX=1` is simply scanned. It is created and kept fresh by
    /// the commands that use it, so there is nothing to set up; these are for
    /// looking at it and for starting it over.
    Index {
        #[command(subcommand)]
        action: IndexAction,
    },
    /// Store the farm's binary originals (images, PDFs, office files, audio,
    /// video, archives in the farm) in Git LFS from now on.
    ///
    /// Writes the rules into the farm branch's `.gitattributes`, commits only
    /// that file, and installs LFS's hooks for this repository (`git lfs
    /// install --local`), so a clone of the repository fetches small pointers
    /// and the bytes come down only where the farm is checked out. Binaries
    /// already in the tree are converted in the same commit; older history
    /// keeps their bytes. Needs `git-lfs` installed, and a remote that
    /// accepts LFS (GitHub does). Idempotent.
    Lfs,
    /// List farm documents holding a merge conflict to settle.
    ///
    /// The merge driver never fails a merge on prose: where both sides changed
    /// the same lines of a yak's description or a dok body, both versions stay
    /// in the text between `<<<<<<< here` and `>>>>>>> other side`. A dok
    /// field both sides set differently keeps this side's value and records
    /// the other under `merge_conflicts:` (a yak gets a `merge-driver` note
    /// instead). Edit the file to settle it; `doctor` reports the same list.
    /// Exits 1 when there is anything to settle.
    Conflicts {
        /// Machine output: `[{path, marker_lines, fields}]`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Revert farm commits: the given ones, or every commit `--by` an actor
    /// `--since` a time.
    ///
    /// Every write commits on the farm branch with a `Yaks-Actor` trailer,
    /// so a session's changes can be found and undone together. The revert
    /// is one new commit (nothing is rewritten), merged through the yak merge
    /// driver. Refuses while the farm has uncommitted changes, or when a later
    /// change touched the same lines. With no commits named, lists what it
    /// would undo; `--yes` does it.
    Undo {
        /// Farm commits to revert (as `git log` shows them in the farm).
        commits: Vec<String>,
        /// Every commit whose `Yaks-Actor` is this name.
        #[arg(long)]
        by: Option<String>,
        /// Only commits newer than this (`2h`, `1d`, an ISO date).
        #[arg(long)]
        since: Option<String>,
        /// With --by/--since: revert them (without it, only list).
        #[arg(long, help_heading = WRITE)]
        yes: bool,
    },
    /// Move a dok, or rename a yak's id, and rewrite every link to it.
    ///
    /// Every yak, markdown attachment, dok, session note and source is
    /// rewritten. Links are rewritten to the farm-root form (`/doks/new/path.md`),
    /// keeping their `#anchor` (a pinned `@rev` link keeps naming the old
    /// path at that commit), and so are link-typed frontmatter fields
    /// (`sources:`, `part_of:`, a schema's `link` fields). The dok's attachment directory
    /// (`doks/x/` beside `doks/x.md`) moves with it and links into it
    /// follow; refused if that directory also holds doks. `--dry-run` lists
    /// what would change.
    ///
    /// Given a yak id, `mv <id> <new-id>` renames the yak: its file, its id
    /// and every reference to it across the farm (parent and depends_on,
    /// every link to the yak, its notes and attachments in any form, in
    /// yaks, markdown attachments, doks, session notes and sources, and bare
    /// id mentions in prose). `rename` is the old spelling. A session note or
    /// source does not move: yaks names them.
    #[command(alias = "rename")]
    Mv {
        /// A yak id, or the farm path of a dok (`.md` optional).
        from: String,
        /// The yak's new id, or the dok's new farm path.
        to: String,
        /// List what would change; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Take doks and sources out of the farm's knowledge, keeping them by path.
    ///
    /// Each moves under `.archive/` at the farm root, at the same path
    /// (`.archive/doks/x.md`, `.archive/sources/YYYY/MM/<id>.md` with the directory
    /// beside it); a dok's attachment directory goes along. `find`, `dok
    /// list`, `source list` and `check` leave `.archive/` out; `peek` and
    /// `doctor` still read it, and it is committed like the rest.
    ///
    /// The batch is one commit. Links among the items archived together (or
    /// to items already archived) follow them; links from live yaks, doks,
    /// sources and session notes to an archived item are removed, keeping
    /// the link text, and so are frontmatter entries naming it (`sources:`,
    /// `part_of:`). A path still written in plain text is listed, not
    /// edited.
    Archive {
        /// Doks by path; sources by id (slug or not) or `sources/YYYY/MM/<id>.md`.
        #[arg(required = true)]
        paths: Vec<String>,
        /// List what would move and which links would change; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Move archived doks and sources back where they were.
    ///
    /// Give the live path (`doks/x.md`, a source id) or the `.archive/` path.
    /// Links among archived items follow; a restored document's links to
    /// items still archived are removed; links that `archive` removed are
    /// not restored.
    Unarchive {
        /// Live paths or `.archive/` paths of the items to restore.
        #[arg(required = true)]
        paths: Vec<String>,
        /// List what would move and which links would change; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Save outside material as a source, or list the farm's sources.
    ///
    /// A source is one file, `sources/YYYY/MM/<date>-<sha8>-<slug>.md` (the slug is
    /// from its title; the id is `<date>-<sha8>`, and any command that takes
    /// an id takes it with or without the slug): its frontmatter says what it
    /// is and where it came from, its body is the text. The original, when it
    /// is not that text (a PDF, an image), and a directory's tree sit beside
    /// it in `sources/YYYY/MM/<date>-<sha8>-<slug>/`. Cite `sources/YYYY/MM/<id>.md` from a
    /// dok's `sources:` or link it from a yak. yaks fetches nothing and
    /// converts nothing: save a downloaded copy with `--url` naming the dok,
    /// and your conversion of it with `--text`, as one source. Material that
    /// changes under a stable URL is updated in place with `add --refresh`.
    Source {
        #[command(subcommand)]
        action: SourceAction,
    },
    /// Session notes: a short account of a working session, under
    /// `sessions/`, for a later review and reflection to learn from.
    ///
    /// `note` saves one at the end of a session (the `yaks-session` skill says
    /// when and what goes in it); `touched` lists what you wrote in the farm
    /// during the session, as links to your yak notes and doks; `list
    /// --unreviewed` and `promote` are a review's two mechanical halves.
    Session {
        #[command(subcommand)]
        action: SessionAction,
    },
    /// The old spelling of `attachment promote`.
    #[command(hide = true)]
    Promote {
        /// The attachment, `<id>/<file>` (as the yak links it).
        attachment: String,
        /// Make it a dok at this path (`doks/topics/x.md`) instead of a source.
        #[arg(long)]
        dok: Option<String>,
    },
    /// Work with the farm's doks: markdown documents that are not yaks.
    ///
    /// A dok lives under `doks/` (farm-wide) or `<herd>/doks/` (one herd's),
    /// at any depth, and is named by its path from the farm root
    /// (`doks/topics/vector-search.md`; a leading `/` is accepted). Its
    /// frontmatter has `type:` (note, topic, howto, summary, or a typed kind),
    /// `title:`, and any other fields (`description`, `tags`, `sources`, ...).
    /// Doks are plain files: editing one by hand is fine, and `yaks doctor`
    /// checks them.
    Dok {
        #[command(subcommand)]
        action: DokAction,
    },
    /// Move tasks under a new parent (--parent) or to top-level (--unparent).
    ///
    /// Every id is reparented to the same destination. A hairy or shaving yak
    /// never goes under a shorn or dead one (a finished yak holds no open
    /// children); this is also how a parent that is done graduates its
    /// unfinished children before it is shorn.
    Reparent {
        #[arg(required = true, num_args = 1..)]
        ids: Vec<String>,
        /// The new parent yak.
        #[arg(long)]
        parent: Option<String>,
        /// Make the yaks top-level (no parent).
        #[arg(long)]
        unparent: bool,
    },
    /// Apply one field edit (and/or reparent) to every yak matching a filter.
    ///
    /// DRY-RUN BY DEFAULT: without --yes it only prints the matched
    /// set and the mutation, changing nothing. Requires at least one filter flag
    /// (never operates on the whole farm) and at least one mutation flag. Field
    /// edits, reparent, and `--request` only — no state transitions (see
    /// yaks-7cc8).
    ///
    /// `--request tidy|summarize` queues that canned request on every matched
    /// yak, exactly as `yaks request <id> --kind <kind>` would; it combines
    /// with the field edits or stands alone. A yak awaiting a human is skipped
    /// and reported (answer it instead); a skip is not a failure.
    Bulk {
        #[command(flatten)]
        filter: FilterFlags,
        /// Tags to add to every matched yak. Commas and spaces separate tags.
        /// A tag the farm does not list in `schemas/tags.md`
        /// still works but prints a warning. `--add-label` is the old spelling.
        #[arg(long = "add-tag", alias = "add-label", num_args = 1..)]
        add_tag: Vec<String>,
        /// Tags to remove from every matched yak. Commas and spaces separate
        /// tags. `--remove-label` is the old spelling.
        #[arg(long = "remove-tag", alias = "remove-label", num_args = 1..)]
        remove_tag: Vec<String>,
        /// Set the priority of every matched yak.
        #[arg(long = "set-priority")]
        set_priority: Option<u8>,
        /// Set the type of every matched yak.
        #[arg(long = "set-type")]
        set_type: Option<String>,
        /// Reparent every matched yak under this id.
        #[arg(long)]
        reparent: Option<String>,
        /// Reparent every matched yak to top-level.
        #[arg(long)]
        unparent: bool,
        /// Queue this canned request on every matched yak (as `request
        /// --kind`): `tidy` or `summarize`.
        #[arg(long, value_enum, value_name = "KIND")]
        request: Option<store::RequestKind>,
        /// Extra text recorded after the request's instruction (needs
        /// `--request`). `-` reads it from stdin.
        #[arg(long, requires = "request")]
        note: Option<String>,
        /// Set a frontmatter field on every match (`key=value`, repeatable;
        /// on a yak not a built-in key, as `update --set`).
        #[arg(long, value_name = "KEY=VALUE")]
        set: Vec<String>,
        /// Remove a frontmatter field from every match (repeatable).
        #[arg(long, value_name = "KEY")]
        unset: Vec<String>,
        /// Which kind to edit: `yak` (the default) or `dok`. On doks the
        /// filter flags read the dok's fields (`--where`, `--type`, `--tag`,
        /// `--search`) and the edits are `--add-tag`, `--remove-tag`,
        /// `--set-type`, `--set` and `--unset`. Session notes and sources are
        /// refused: yaks writes their frontmatter.
        #[arg(long, value_name = "KIND", default_value = "yak")]
        kind: String,
        /// Apply the mutation. Without it, this is a dry run. `--commit` is
        /// the old name (it clashed with `update --commit`, a code sha).
        #[arg(long, alias = "commit", help_heading = WRITE)]
        yes: bool,
    },
    /// Rename a whole herd: move every yak to a new id prefix.
    ///
    /// Migrates every yak from one id prefix to another
    /// (e.g. yaksrs -> yaks), rewriting all references (as `rename` does),
    /// moving the herd's doks (`<old>/doks/` -> `<new>/doks/`, links
    /// following) and updating the farm's configured herd. (`rename-prefix`
    /// still works as an alias.)
    #[command(name = "rename-herd", alias = "rename-prefix")]
    RenamePrefix {
        old: String,
        new: String,
        /// Preview the change without writing anything.
        #[arg(long)]
        dry_run: bool,
    },
    /// Bring an older-schema farm up to this yaks' schema, or move it to a branch.
    ///
    /// Brings a farm on an older schema up to this yaks' (schema 4 to 10 -> 11):
    /// moves every yak file and attachment dir from the farm root into its
    /// herd's directory (`<herd>/yaks/<id>.md`, `<herd>/yaks/<id>/`), renames
    /// `labels:` to `tags:`, puts the blank line after every comment's
    /// `▸ <ts> [actor]` header, fixes attachment links, and (schema 8) renames
    /// the wiki to doks: `wiki/` and `<herd>/wiki/` become `doks/` and
    /// `<herd>/doks/`, `/wiki/...` links become `/doks/...`, and a schema's
    /// `type: Page Type` becomes `Dok Type`. Schema 9 moves the farm from
    /// `.yaks/` to the root of its branch (so GitHub and similar hosts render
    /// it), rewrites links to paths a host follows (a yak as
    /// `/<herd>/yaks/<id>.md`), gives each source directory a slug
    /// (`<date>-<sha8>-<slug>`), puts notes in the `#### <timestamp>` shape,
    /// and leaves a stub `.yaks/schema` so an older yaks says "upgrade". On a
    /// farm branch it refuses first with uncommitted changes, a merge in
    /// progress or commits it has not pulled, then commits twice itself (the
    /// move, with no content change, then the rewrite). Works under the farm
    /// lock. Idempotent: a current farm reports "nothing to migrate". Every
    /// other command refuses an older farm and names this one. Before schema 9
    /// it never commits: it prints the commit to make. Schema 10 makes each
    /// source one file. Schema 11 shards the yak files by id
    /// (`<herd>/yaks/<s1>/<id>.md`), writes every yak link at its new path and
    /// turns every bare yak id in prose into a link, stores `sources:` entries
    /// as `/sources/<id>.md` links, retires `updated:` (the modified time is
    /// git's) and writes every frontmatter through the one writer: up to three
    /// commits on a farm branch (the move, the links, the fields), each marked
    /// `Mechanical:` so no file's modified time moves. Schema 12 files each
    /// source by the month of its id (`sources/YYYY/MM/<id>-<slug>.md`, its
    /// directory beside it) and rewrites every link and `sources:`/`part_of:`/
    /// `superseded_by:` entry to that path: a pure move, the links, the marker,
    /// again each its own `Mechanical:` commit.
    ///
    /// Once synced, every machine with an older yaks is refused the farm: a
    /// human decides when to migrate (agents ask). Upgrade every machine
    /// first (`min_version:` in config.yaml warns the stragglers), then
    /// migrate once, sync, and restart every running `yaks tui`.
    Migrate {
        /// Print what would change; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Mark this repository's farm private: it never leaves the machine.
    ///
    /// It never leaves the machine through
    /// yaks or a stray `git push`. Sets `git config yaks.private true` and
    /// installs a `pre-push` hook (in the hooks dir `git` uses, so
    /// `core.hooksPath` is honored and every worktree shares it) that refuses a
    /// push of the farm branch (`yaks`, or `git config yaks.branch`), including
    /// `git push --all`; `yaks sync` commits and pulls but never
    /// pushes it. Pushing
    /// any other branch is unaffected. An existing `pre-push` hook that is not
    /// yaks's is left untouched (the command says how to chain the check).
    ///
    /// `--off` unsets the flag and removes yaks's own hook only. Touches no farm
    /// and no remote.
    Private {
        /// Undo: unset `yaks.private` and remove yaks's `pre-push` hook.
        #[arg(long)]
        off: bool,
    },
    /// List this machine's farms, or those of the directories you name.
    ///
    /// One row per farm: its name, its herds, how many yaks wait on a human and
    /// on an agent (what `inbox` counts), the code checkout it serves (for
    /// `yaks -C <checkout> ...`) and the farm path. With no directory, every
    /// farm checked out under the farms base (`$XDG_DATA_HOME/yaks/farms`, else
    /// `~/.local/share/yaks/farms`): farm worktrees whose repository is gone are
    /// skipped. With directories, each is resolved the way `-C <dir> path` does
    /// (`$YAKS_DIR` does not apply) and a farm several directories share is
    /// listed once; a directory in no farm adds none. `--json` is an array of
    /// `{name, farm, checkout, origin, herds, inbox: {awaiting_human,
    /// awaiting_agent}, error}`, `null` for what a farm lacks (a farm that cannot
    /// be read keeps its row, with `inbox` null and `error` saying why).
    /// Read-only; needs no farm.
    Farms {
        /// Directories to resolve (default: every farm of this machine).
        dirs: Vec<PathBuf>,
        /// Machine output: an array of farms.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Merge another farm's yaks into this one (consolidation).
    ///
    /// Copies every yak
    /// (all statuses) and its artifacts, preserving ids and status, and declares
    /// any incoming herd in this farm's config; refuses on id collisions.
    /// Non-destructive — the source is left intact.
    Merge {
        /// Path to the source farm: a farm directory or a dir containing one.
        source: String,
        /// Preview the plan without copying anything.
        #[arg(long)]
        dry_run: bool,
    },
    /// Start a farm on its own branch, or join another repo's, and install the skills.
    ///
    /// Every farm is an orphan git branch (`yaks`, or --branch) whose root is
    /// the farm (schema 9; older farms keep it under `.yaks/`), checked out once per machine at
    /// `~/.local/share/yaks/farms/<repo>-<hash>` (named by the `origin` URL, so
    /// every copy of the repository shares it). A branch that already exists
    /// (locally or on origin) only gets its worktree. Nothing is committed or
    /// pushed; `yaks sync` publishes the farm, `yaks private` keeps it local.
    ///
    ///   yaks init                           # this repo's own farm + skills
    ///   yaks init --farm ../api --herd web  # use ../api's farm, herd `web`
    ///
    /// Idempotent: re-run it to add what is missing. A setting that differs
    /// from what is there is an error, never a silent change.
    #[command(verbatim_doc_comment)]
    Init {
        /// Default herd (id prefix) for new yaks (default: yak). With --farm,
        /// this repo's herd in the shared farm (`git config yaks.herd`).
        #[arg(long = "herd")]
        prefix: Option<String>,
        /// Default task type for new yaks (default: task).
        #[arg(long = "type")]
        kind: Option<String>,
        /// Default priority for new yaks (default: 3).
        #[arg(long)]
        priority: Option<u8>,
        /// The farm branch's name (default: `git config yaks.branch`, else
        /// `yaks`). A non-default name is recorded in `git config yaks.branch`.
        #[arg(long, value_name = "NAME")]
        branch: Option<String>,
        /// Use the farm of another repository (any checkout of it) instead of
        /// starting one: sets `git config yaks.farm`. That repo needs a farm.
        #[arg(long, value_name = "CHECKOUT")]
        farm: Option<String>,
        /// Do not install the skills. By default they go project-local in the
        /// git top-level, through the same install as `yaks skills install`.
        #[arg(long)]
        no_skills: bool,
    },
    /// Install or check the bundled agent skills.
    ///
    /// Installs the bundled agent skills (yaks, yaks-tracker, yaks-coordinating,
    /// yaks-working) into a skills directory. Works anywhere — no farm required.
    Skills {
        #[command(subcommand)]
        action: SkillsAction,
    },
    /// Group yaks by the external issue they roll up to.
    Rollup(RollupArgs),
    /// Read-only farm-integrity check; exits non-zero on any issue.
    ///
    /// Reports an invalid `status:` value, one
    /// id in two yak files, dangling parent/depends_on references, and a
    /// shorn or dead yak over hairy or shaving children, a link into a
    /// neighbour farm that its checkout on this machine lacks, among others
    /// (see docs/cli.md). Exits non-zero when any issue is found.
    Doctor {
        /// Emit the issues as JSON.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
        /// Also flag shorn yaks with no recorded note, and shorn yaks whose
        /// `verify:` command did not last PASS (evidence-before-shear). Dead
        /// (abandoned) yaks are exempt.
        #[arg(long)]
        strict: bool,
    },
    /// Read-only upkeep check on the farm's doks and sources.
    ///
    /// Reports what a person or agent should look at, and never edits: doks
    /// past their `stale_after` (the dok's own, else its type's schema; an
    /// ISO 8601 duration such as `P6M` counted from `verified:`, else the
    /// dok's last commit on the farm branch, or a date), sources that no dok
    /// or yak cites (a `sources/YYYY/MM/<id>/` link or mention; keep one on
    /// purpose with `yaks source mark`), dok kinds that
    /// differ only by plural or hyphens, doks with no `description:` (the
    /// index line `yaks dok list` shows), doks citing `code:` paths with
    /// commits since their `verified:` date (or gone from the code repo; a
    /// pinned `@<sha>` citation is a snapshot and is not checked; skipped
    /// with one note when no code checkout is reachable), and
    /// `doctor`'s `broken-link`, `schema-mismatch`, `merge-conflict` and
    /// `dok-problem`. Exits 1 when there is any finding.
    Check {
        /// Emit the findings as JSON: `[{kind, message, ids}]`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Read-only landing-readiness check.
    ///
    /// Checks that the verify command of each shorn yak in the change last
    /// PASSed, no yak file has an invalid `status:` or shares an id, and the
    /// farm has no unresolved merge conflict. Prints one line per failure and
    /// exits non-zero, else `preflight: ok`. Uncommitted farm changes are one
    /// warning (`run yaks commit`), not a failure. With `--push-main` also
    /// checks that the `local` remote is the human's checkout (not bare, has
    /// `main`, not dirty on `main`) before `git push local <branch>:main`;
    /// never pushes.
    Preflight {
        /// Shorn yaks to check (default: the shorn yaks with uncommitted farm
        /// changes, i.e. modified or new). Scopes the verify check
        /// only; the git and integrity checks are farm-wide.
        ids: Vec<String>,
        /// Check the verify command of EVERY shorn yak, not only those in the
        /// change (old shorn yaks that never ran `verify` will fail).
        #[arg(long)]
        all: bool,
        /// Also check that the `local` remote is the human's checkout, for the
        /// coordinator about to `git push local <branch>:main`: a path on this
        /// machine, a non-bare repo with `refs/heads/main`, and not checked out
        /// on `main` with uncommitted changes (git would refuse the push). Fails
        /// with the `pr/<name>` fallback to use instead. Off by default: it
        /// depends on another checkout's state, not on the change being landed.
        #[arg(long)]
        push_main: bool,
        /// Emit the result as JSON.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Sync the farm branch with its remote: commit, rebase, push.
    ///
    /// Commits what is dirty (`yaks
    /// commit`), fetch and rebase onto `<remote>/<branch>` (concurrent edits to
    /// one yak merge into a valid yak through yaks's merge driver, which this
    /// registers), then push, creating the remote branch with the same name on
    /// the first publish. The remote is `branch.<branch>.remote`, else `origin`.
    /// Only for a farm on its own branch; runs in the farm worktree whatever
    /// the cwd. A private farm (`yaks private`) is never pushed. A rebase that
    /// stops on a conflict the driver cannot settle (a non-yak file such as
    /// `config.yaml`) is aborted, leaving the branch as it was, and names the
    /// files. When both machines minted the same id for different yaks, the
    /// local yak is renamed to a fresh id (every reference follows) in its own
    /// commit before the remote comes in, and the report says so. On a farm
    /// behind this yaks' schema it only catches up: when another machine has
    /// already migrated the upstream, it fast-forwards to it and does nothing
    /// else (refused when the farm has changes of its own on the old schema).
    /// The CLI never syncs by itself; the TUI does, every `sync_interval`
    /// in `config.yaml` (default 5m, `off` disables).
    Sync {
        /// Do not commit first (a dirty farm then skips the pull too).
        #[arg(long)]
        no_commit: bool,
        /// Do not fetch or rebase (commit and push only).
        #[arg(long)]
        no_pull: bool,
        /// Do not push (commit and pull only).
        #[arg(long)]
        no_push: bool,
        /// Message for the commit (else generated, as `yaks commit`).
        #[arg(short, long)]
        message: Option<String>,
    },
    /// Commit the farm's own changes (only the farm's files) with a generated message.
    ///
    /// Commits the farm's own files (yak files, attachments, doks, sessions,
    /// sources, schemas, config) and nothing else; on a farm branch a new
    /// file anywhere else, such as a `.env` at the root, is left untracked
    /// and named in the output. The message is generated, such
    /// as `yaks: shorn yaks-abc1; updated yaks-def2`. Code
    /// staged or modified elsewhere is left alone (staged files stay staged). Runs a normal
    /// `git commit`, so the repo's hooks apply; never pushes. Fails in a private
    /// farm (nothing in the farm tracked by git) and while a merge or
    /// cherry-pick is in progress (git forbids a partial commit then; finish it
    /// with a plain `git commit`); a farm with no changes (or none left once
    /// a concurrent write has committed them) is a no-op that exits 0.
    ///
    /// When the farm is a branch (yaks-73f4) this commits in the farm's own
    /// worktree, on that branch, whatever the cwd: no code checkout is touched.
    Commit {
        /// Commit message (default: generated from the changed files).
        #[arg(short, long)]
        message: Option<String>,
        /// Print the files and message without staging or committing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Land a Delta worker's commit by SHA on the current branch.
    ///
    /// Lands it on the current branch of the code
    /// checkout you are in: one single-parent squash commit with the worker's
    /// message and author plus a `Squashed-from: <full sha>` trailer (never a
    /// merge commit), or a `git cherry-pick` when the worker's base is no longer
    /// an ancestor of HEAD or the merge would conflict. Delta's applied state
    /// (a pending merge, the worker's files in the working tree) is not trusted:
    /// it is reported, then cleared, and the result is checked against
    /// `git merge-tree --write-tree`. Refuses (exit 3) when the working tree holds
    /// changes the worker's commit does not explain, unless `--force-discard`;
    /// refuses (exit 6) a SHA that is already an ancestor of HEAD but whose
    /// change is missing from HEAD's tree (a merge that dropped it); refuses (exit
    /// 7) a commit that touches yak files when HEAD tracks none (a branch farm).
    /// After landing, a note `kind: landed` (`commit:` the landed sha, `source:`
    /// the worker's sha, `branch:`) is appended to every yak the landed
    /// commit's message names, and to each `--yak`; `yaks commits <id>` reads
    /// them. An unknown id is warned about, not fatal; `--dry-run` says what it
    /// would record and writes nothing. Never pushes. Needs git 2.38+ (2.40+ to
    /// check an already-landed SHA); needs no farm, and records nothing without
    /// one.
    ///
    /// When the cherry-pick stops on conflicts, resolve the files and `git add`
    /// them, then `yaks land --continue`: it runs `git cherry-pick --continue`
    /// (no editor) and records the landing on the same yaks the first run
    /// would have (the worker's sha and the `--yak` ids are kept in the
    /// checkout's git dir, never the farm). `yaks land --abort` gives the
    /// pick up. While a stopped landing waits, `yaks land <sha>` refuses
    /// (exit 8) rather than discard the resolution.
    Land {
        /// The worker's commit (a SHA or any rev that names a commit);
        /// omitted with `--continue` or `--abort`.
        #[arg(required_unless_present_any = ["continue_", "abort"])]
        sha: Option<String>,
        /// Finish a landing that stopped on conflicts: `git cherry-pick
        /// --continue`, then record the landing like a clean run.
        #[arg(long = "continue", conflicts_with_all = ["sha", "abort", "dry_run", "force_discard"])]
        continue_: bool,
        /// Give up a landing that stopped on conflicts: `git cherry-pick
        /// --abort`, and forget what `yaks land` saved.
        #[arg(long, conflicts_with_all = ["sha", "dry_run", "force_discard", "yaks"])]
        abort: bool,
        /// Report the pending state, the merged tree, what the working tree holds
        /// that the commit does not explain, and what would happen; change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Land even when the working tree holds changes the worker's commit does
        /// not explain (they are discarded).
        #[arg(long)]
        force_discard: bool,
        /// Also record the landing on this yak (repeatable): a private farm
        /// keeps ids out of commit messages, so name the yak here.
        #[arg(long = "yak", value_name = "ID")]
        yaks: Vec<String>,
    },
    /// Show what the farm has changed that git does not have yet.
    ///
    /// One line per
    /// yak in yak terms (`created`, `moved hairy -> shaving`, `notes +2`,
    /// `edited`, `removed`, `artifacts`; `config` for config.yaml), `*` marking
    /// what is staged, ordered by id, then what `yaks commit` would do (and its
    /// message). Uses the same classification as `yaks commit`. Read-only. Code
    /// changed elsewhere in the repo is only counted, never listed. A clean farm
    /// prints `farm clean: nothing to commit` and exits 0. While a merge or
    /// cherry-pick is in progress it says `yaks commit` will refuse. When the
    /// farm is a branch, a last line says whether that branch is published,
    /// ahead or behind its upstream, as of the last fetch (never fetches).
    Status {
        /// Exit 1 when the farm has uncommitted changes (for scripts and
        /// hooks); the output is the same. Without it the exit code is 0.
        #[arg(long)]
        check: bool,
        /// Emit JSON: `clean`, `untracked`, `merge_in_progress`, `yaks` (array of
        /// `{id, changes, staged}`), `other` (farm files that are not yaks, as
        /// `{path, staged}`), `outside_farm` (count), `message` and `sync`
        /// (`{branch, upstream, ahead, behind}` on a farm branch, else null).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Print the worker brief for one yak: what a cold worker needs to start.
    ///
    /// Derived from the yak, the config and the farm. Names the yak and that
    /// it is already `shaving`, the `YAKS_ACTOR=<name>` prefix for every
    /// command (plus `YAKS_DIR` with `--yaks-dir`, or for a farm that is not a
    /// farm branch), this binary's path, the yak's `verify:` gate (else the
    /// config default), the forbidden moves, how to finish (never stage
    /// the farm; after `yaks private`, no yak ids in commits), how to ask, the
    /// `Decision:` note rule and the final-message format. Read-only. Claim the
    /// yak first (`yaks shave`): an unclaimed yak still prints, with a warning
    /// on stderr. An unknown id fails with nothing on stdout. The coordinator
    /// adds what a yak cannot know (spawn title, landing, model).
    Brief {
        id: String,
        /// The worker's name, used as `YAKS_ACTOR` (e.g. `sheds-1`).
        #[arg(long = "as", value_name = "NAME")]
        as_actor: String,
        /// Print `YAKS_DIR=<PATH>` on every command, for a worker whose checkout
        /// cannot discover the farm. Default: nothing for a farm branch (every
        /// checkout finds it), the farm's path otherwise.
        #[arg(long, value_name = "PATH")]
        yaks_dir: Option<String>,
    },
    /// Open the interactive terminal UI.
    Tui {
        /// Drive the TUI headlessly: read actions on stdin, emit text snapshots
        /// on stdout (for agents / scripted tests). No real terminal is used.
        #[arg(long)]
        headless: bool,
        /// Terminal size for headless mode, e.g. "100x30" (default 80x24).
        #[arg(long)]
        size: Option<String>,
        /// Headless: after the first frame, emit only changed body lines.
        #[arg(long)]
        diff: bool,
        /// Drive the TUI for another program to paint (a Pi overlay, a Zellij plugin): the
        /// same actions on stdin, and on stdout one JSON object per line (`toque.embed.v1`):
        /// a `hello`, then a `frame` with styled rows after each action, and `event`s
        /// (`open` a link, `exit`). Implies --headless; no real terminal is used.
        #[arg(long)]
        embed: bool,
        /// Open on one thing, with no list and no tab row: a yak (`yaks-c701`), a note of one
        /// (`yaks-c701#<timestamp>`), a dok (`/doks/x.md#heading`), or anything else `yaks peek`
        /// reads. `Esc` or `q` quits; `e` brings the tabs and the list back around it. An unknown
        /// yak or path is an error before the terminal is taken. `--yak` is the same flag.
        #[arg(long, value_name = "LINK", visible_alias = "yak")]
        open: Option<String>,
        /// Start on this view instead of the first tab: a tab or view by name (`inbox`, `shaving`,
        /// `due`, `sheds`, `all`, or one you saved), as `yaks view` names them. An unknown name is
        /// an error before the terminal is taken. With `--open`, it is the list `e` expands into.
        #[arg(long, value_name = "NAME")]
        view: Option<String>,
    },
}

#[derive(Subcommand)]
enum ReleaseCmd {
    /// List the yaks a release's commit range names, and check their change lines.
    ///
    /// The range is `A..B`, or a single tag `T` (the release before `T`, up to
    /// `T`); by default the latest release tag reachable from HEAD, up to HEAD.
    /// Release tags match `v*` unless `git config yaks.releaseTags <glob>` says
    /// otherwise; the release before `T` is the nearest release tag reachable
    /// from `T`'s first parent (none: the start of history). It runs in the
    /// code repository (the git top-level of the directory yaks was started
    /// from, respecting `-C`), over the checked-out history.
    ///
    /// Membership is computed here, never stored. A yak is in the range when a
    /// non-merge commit there names it: the commit message holds the yak's
    /// full id (any herd prefix, a yak that exists in the farm), or one of the
    /// yak's notes records the commit in a `commit:` field (what `yaks land`
    /// and `update --commit` write; compared by sha prefix).
    ///
    /// The report groups what the range turns up: shorn yaks with a change
    /// line, by section in Keep a Changelog's order (a child with a line of
    /// its own is listed under its nearest ancestor that has one); shorn yaks
    /// recorded with `--no-change` (counted and listed by id); shorn yaks with
    /// no change note, the gaps (a child whose nearest ancestor in the range
    /// has a change line is listed as covered, not a gap); yaks still hairy or
    /// shaving, or dead, that commits name (listed with their status, not
    /// entries); and commits naming no yak, except version bumps (a subject
    /// starting `Bump version`).
    ///
    /// With `--check`, exit 1 after the report when there is a gap.
    Changes {
        /// `A..B` or a tag `T` (default: the latest release tag..HEAD).
        range: Option<String>,
        /// Machine output: the resolved `range`, every yak with its `group`,
        /// `change`, `section`, `covered_by` and `commits`, the `gaps`, and
        /// `commits_without_yak`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
        /// Exit 1 when a shorn yak in the range has no change line and no
        /// ancestor's line covers it.
        #[arg(long)]
        check: bool,
    },
    /// Write the release's dok, `doks/releases/<version>.md`, with a
    /// generated block of its changes.
    ///
    /// The dok is kind `release` (fields `version`, `tag`, `date`, `range`,
    /// `yanked`; `schemas/release.md` is written the first time). A new one
    /// holds a `# <title>` heading, a placeholder for the headlines (replace
    /// it: what matters, a screenshot, what an upgrade needs; pin images with
    /// `@<sha>`), then the block between `<!-- yaks:changes -->` and
    /// `<!-- /yaks:changes -->`.
    ///
    /// The block is `yaks release changes` written for readers: each change
    /// line under its section (Keep a Changelog's order, only the ones with
    /// entries) linking its yak's file, a covered yak nested under the entry
    /// that covers it, and shorn yaks with no change line under `## Not
    /// described`, marked `(no change line)`. Open and dead yaks, `--no-change`
    /// yaks and commits naming no yak are left out: `release changes` shows
    /// them. A rerun rewrites only the block and the derived fields `range`,
    /// `tag` and `date` (the tag's day once the version is tagged); prose and
    /// every other field stay as edited. A change line corrected later
    /// reaches the release by rerunning it, and `yaks check` lists a release
    /// dok whose block is out of date.
    ///
    /// The range is `<range>` (`A..B` or a tag) when given; else, when
    /// `<version>` is a release tag, the release before it up to it; else (a
    /// release about to be cut) the latest release tag up to HEAD. It runs in
    /// the code repository, as `release changes` does.
    Dok {
        /// The release's version, as it is or will be tagged: `v0.0.41`. Names
        /// the dok (`doks/releases/v0.0.41.md`).
        version: String,
        /// `A..B` or a tag `T`, overriding the version's own range.
        range: Option<String>,
        /// Print the dok that would be written; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Print a Keep a Changelog file for the checked-out branch, from the
    /// farm's release doks.
    ///
    /// It holds the releases whose tags HEAD reaches (the `v*` tags, or `git
    /// config yaks.releaseTags <glob>`), newest version first, under a short
    /// header; then an `## [Unreleased]` section for the last tag up to HEAD
    /// when it has commits. When the release dok of a version not tagged yet
    /// (`yaks release dok v0.0.42`) has a range ending at HEAD, that release
    /// leads instead, as `## [v0.0.42] - Unreleased`.
    ///
    /// A release with a dok (`doks/releases/<tag>.md`) is its dok: the
    /// headlines and the changes block, without the title, the markers or the
    /// placeholder, headings one level down (`## Added` becomes `### Added`);
    /// `yanked: true` marks it `[YANKED]`. A release with no dok gets the
    /// entries a dok would hold, computed now, or `No change lines recorded.`
    ///
    /// Links into the farm (yaks, doks, sources, attachments) become web URLs
    /// at the farm branch, as `yaks url` gives them; one that cannot (no
    /// remote, an unknown host, a private farm, a farm branch not pushed) is
    /// written as its text, and stderr says so once. An image pinned with
    /// `@<sha>` becomes the host's raw URL at that commit
    /// (`github.com/<o>/<r>/raw/<sha>/<path>`, which serves Git LFS content).
    ///
    /// Read-only on the farm; it runs in the code repository, as `release
    /// changes` does. Commit the file with the version bump.
    Changelog {
        /// Write the file here (relative to where yaks was started) instead
        /// of printing it: `CHANGELOG.md`.
        #[arg(short, long, value_name = "FILE")]
        output: Option<PathBuf>,
        /// Print only this release's section, with no header: the body of
        /// its GitHub Release (`v0.0.41`, or `Unreleased`).
        #[arg(long, value_name = "VERSION")]
        release: Option<String>,
    },
}

#[derive(Subcommand)]
enum ViewAction {
    /// List the views: the built-ins first as the TUI orders its tabs, then
    /// the saved ones.
    ///
    /// Each line is the name, `tab` for a pinned view (`built-in` for one
    /// the TUI ships) and the flags that make it.
    List {
        /// Machine output: an array of the views as `view show --json` has them.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Print a view as the flags that make it.
    ///
    /// The name, whether it is a built-in and on the tab bar, its lens (scope,
    /// arrangement, family, sort) and the `list` flags that rebuild it: paste
    /// them after `yaks list` or `yaks view save NAME`. What no flag can say
    /// (the Pinned view's working set, the status order) is a `note:`.
    Show {
        /// A view's name (ignoring case and a built-in's icon) or key.
        name: String,
        /// Machine output: `{name, key, builtin, pinned, scope, arrange,
        /// family, sort: {by, dir, status_first}, filter, flags, notes}`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Save a filter, arrangement and sort as the view NAME.
    ///
    /// Takes the flags `list` takes. The same name again replaces the view
    /// in place (its tab kept); a built-in's name is refused. A view stores
    /// yaks, every kind, or the documents (`--kind dok --kind session --kind
    /// source`) as its scope, so other `--kind` sets are refused. Without
    /// `--pin` it is in the TUI's view picker but not on the tab bar.
    Save {
        /// The view's name.
        name: String,
        #[command(flatten)]
        filter: FilterFlags,
        #[command(flatten)]
        shape: ShapeFlags,
        #[command(flatten)]
        arrange: ArrangeFlags,
        /// Keep dead yaks too: the view has every status (as `list --all`).
        #[arg(long, help_heading = FILTER)]
        all: bool,
        /// Give the view a tab in the TUI.
        #[arg(long)]
        pin: bool,
    },
    /// Delete a saved view. A built-in view is refused.
    Rm {
        /// The view's name or key.
        name: String,
    },
}

#[derive(Subcommand)]
enum IndexAction {
    /// Show where this farm's index is, how big it is, and how much it holds.
    ///
    /// Reads what is on disk and does not update it: `documents` is what the
    /// last command that used the index left (0 for no index yet), `commit`
    /// the farm commit its modified times are read up to.
    Status {
        /// Machine output: `{path, exists, enabled, documents, bytes,
        /// version, commit}`.
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Delete the index and build it again now.
    Rebuild,
    /// Delete the index; the next command that uses one builds it again.
    Clear,
}

#[derive(Subcommand)]
enum DepAction {
    /// Add DEP_ID as a dependency of ID.
    Add { id: String, dep_id: String },
    /// Remove DEP_ID as a dependency of ID.
    Remove { id: String, dep_id: String },
}

#[derive(Subcommand)]
enum SessionAction {
    /// Save a session note: `sessions/YYYY/MM/<actor>-<day>-<hhmm>-<slug>.md`.
    ///
    /// The body is markdown with `## Summary` (a short narrative tying the
    /// work together), `## Turns` (one `- <verdict>: <reason>` per request,
    /// verdict good, partial, failed or unclear), `## Lessons` (`- none` when
    /// none) and optionally `## Discussion` (exposition no yak holds) and
    /// `## Saved`. Without `## Saved`, yaks writes it from what you wrote in
    /// the farm since `--since` (see `touched`). The frontmatter (actor,
    /// person, host, harness, thread, day, `written`, verdict counts) is
    /// yaks'; the path's date and time, `day` and `written` are all UTC.
    Note {
        /// A few words naming the session.
        #[arg(long)]
        title: String,
        #[command(flatten)]
        body: BodyFlags,
        /// Start of the session, for a generated `## Saved` (`2h`, a date or
        /// an RFC 3339 time). Default: your latest session note, at most 12
        /// hours back.
        #[arg(long)]
        since: Option<String>,
        /// The agent app (`delta`, `claude-code`, `pi`, ...). Default: the one
        /// the environment names, if any.
        #[arg(long)]
        harness: Option<String>,
        #[command(flatten)]
        lint: LintFlags,
    },
    /// What you wrote in the farm since `--since`: each yak with links to
    /// your notes on it, then the doks, sources and schemas you changed.
    /// Markdown for a note's `## Saved`; `--json` for a harness.
    Touched {
        /// Default: your latest session note, at most 12 hours back.
        #[arg(long)]
        since: Option<String>,
        /// Whose writes (default: you).
        #[arg(long)]
        by: Option<String>,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// List session notes, oldest first: path, day, actor, verdicts, title.
    ///
    /// `--since` and `--where` narrow it through the shared query
    /// (`--since 2026-11-01` is `--where day=>=2026-11-01`), reviewed or not
    /// unless `--unreviewed`.
    List {
        /// Only agents' own notes nobody has reviewed yet (no `promoted:`).
        #[arg(long)]
        unreviewed: bool,
        /// Only notes whose `day` is on or after this date (YYYY-MM-DD, or a
        /// duration back from today: 7d, 2w).
        #[arg(long, value_name = "DATE")]
        since: Option<String>,
        /// A field predicate on the note's frontmatter, as the shared
        /// `--where` (repeatable, ANDed): `actor=qtree-1`, `failed=>0`.
        #[arg(long = "where", value_name = "KEY=[OP]VALUE")]
        where_: Vec<String>,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Mark session notes reviewed: stamp `promoted: <today>` once their
    /// facts worth keeping are in doks. One commit for all of them.
    Promote {
        #[arg(required = true, num_args = 1..)]
        paths: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SourceAction {
    /// Save a file (at most 20 MiB) or a small directory (at most 200 files,
    /// 5 MiB in all) as a
    /// source. A directory keeps its dot files and leaves out `.git`,
    /// `.DS_Store`, `node_modules`, `target` and similar build directories,
    /// and says what it left out. Saving the same content again reports the existing source,
    /// whatever `--title` says (it never renames or adds a second one, and
    /// says when it kept a different title: `source set` changes it);
    /// `--refresh` updates one in place and keeps its name, slug
    /// included; `--text-only` keeps only the text of a JSON or code file.
    Add {
        path: PathBuf,
        /// A title naming the thing, not the file (default: the file name).
        /// Its slug ends the new directory's name (`sources/YYYY/MM/<id>-<slug>/`).
        #[arg(long)]
        title: Option<String>,
        /// The web page this file is a saved copy of: where it came from, in
        /// place of the file's name (a local file is recorded by its name
        /// alone, never its path or this machine's host name).
        #[arg(long)]
        url: Option<String>,
        /// Your conversion of the file to text (a dok's HTML to markdown, a
        /// PDF to text): it becomes the source's body, so one source holds the
        /// original and the text you read. For a directory, the body (a
        /// summary of the tree), instead of a link to it.
        #[arg(long)]
        text: Option<PathBuf>,
        /// `sources/YYYY/MM/<id>.md` of the source this is a part of.
        #[arg(long = "part-of")]
        part_of: Option<String>,
        /// Update in place: when a source already names `--url` as its
        /// resource, replace that source's content (same directory and id,
        /// old hash kept as `previous_sha256`) instead of saving a second
        /// one. Saves a new source when none has the URL. Needs `--url`.
        #[arg(long)]
        refresh: bool,
        /// Keep only the text, as the source's body, with no copy of the
        /// original beside it. A markdown or plain-text file is already kept
        /// that way; this is for a text file of another kind (JSON, CSV,
        /// code) whose text is all you want. Not for a directory, a non-text
        /// file, or together with `--text`.
        #[arg(long = "text-only")]
        text_only: bool,
    },
    /// List sources: directory, media type, title and where each came from.
    ///
    /// A part (saved with `--part-of`) is indented under its source. A marker
    /// follows a source `yaks check` would flag: `[uncited]` (nothing cites
    /// it or its parts), or what `source mark` set: `[kept uncited: why]`,
    /// `[superseded by <id>]`. `--json` is unchanged.
    List {
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Correct a source in place, as one commit: its title, its text, or
    /// both. The file keeps its name (the slug is from the title it was saved
    /// with: a rename would break every link), and `source add` of the same
    /// bytes changes nothing, so this is the way to fix either.
    /// `--description-file` (or `--description`) replaces the body (a scan OCR'd later, a better conversion) and stamps
    /// `text_updated: {by, at}`; the provenance and `sha256` stay as saved.
    Set {
        /// The source: its id (`<date>-<sha8>`, slug or not), `sources/YYYY/MM/<id>`,
        /// or `sources/YYYY/MM/<id>.md`.
        source: String,
        /// The new title: what the thing is, not the file.
        #[arg(long)]
        title: Option<String>,
        /// The source's new text, its body (markdown).
        #[arg(long, conflicts_with = "description_file", help_heading = WRITE)]
        description: Option<String>,
        /// A file holding the source's text, which becomes its body (`-`
        /// reads stdin). `--text` is the old name.
        #[arg(
            long = "description-file",
            value_name = "FILE",
            alias = "text",
            help_heading = WRITE
        )]
        description_file: Option<String>,
    },
    /// Mark a source on purpose for `yaks check`: kept without a citation
    /// (`--uncited WHY`), replaced by a newer source (`--superseded-by`), or
    /// `--clear` the mark. Sets the field `uncited:` / `superseded_by:` in
    /// its file (one mark at a time) as one commit.
    Mark {
        /// The source: its id (`<date>-<sha8>`, slug or not), `sources/YYYY/MM/<id>`,
        /// or `sources/YYYY/MM/<id>.md`.
        source: String,
        /// Keep it without a citation, and say why.
        #[arg(long, value_name = "WHY", group = "how")]
        uncited: Option<String>,
        /// Replaced by this source (its id or `sources/YYYY/MM/<id>.md`);
        /// it must exist.
        #[arg(long = "superseded-by", value_name = "SOURCE", group = "how")]
        superseded_by: Option<String>,
        /// Remove the mark, so `yaks check` lists the source again when
        /// nothing cites it.
        #[arg(long, group = "how")]
        clear: bool,
    },
}

/// `yaks attachment`: one group for every owner kind with attachments.
#[derive(Subcommand)]
enum AttachmentAction {
    /// The absolute path of each attachment (or of the one FILE names: exit
    /// 1 when there is no such attachment). An attached directory is one
    /// entry, with a trailing `/`; `--recursive` lists the files below it
    /// instead, as the TUI's `Attachments: N files` counts them. Beside a dok
    /// or session note, its own `.md` files are documents, not attachments.
    /// Read-only.
    List {
        /// A yak id, or a dok's, session note's or release dok's farm path.
        owner: String,
        /// One attachment's name (as in its link): a file, or a directory
        /// (`hoa/`; with `--recursive`, the files below it).
        file: Option<String>,
        /// List every file below the attached directories (named from the
        /// attachment directory, `hoa/Board/x.pdf`), not the directories.
        #[arg(short, long)]
        recursive: bool,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Rename an attachment and rewrite every link to it across the farm
    /// (the link text follows the new stem, and the `!` of an image link
    /// follows the new extension). NEW is sanitized and keeps OLD's
    /// extension if it omits one; refuses to overwrite an existing
    /// attachment, and a `.md` name beside a document (it would read as
    /// another document). `rename-attachment` is the old spelling.
    Rename {
        /// A yak id, or a dok's, session note's or release dok's farm path
        /// (`.md` optional).
        owner: String,
        /// The current file name.
        old: String,
        /// The new file name (e.g. `login-page`, becomes `login-page.png`).
        new: String,
    },
    /// Move an attachment into the farm's knowledge: a source, or (a yak's
    /// markdown attachment, with `--dok <path>`) a dok. Every link to the
    /// attachment is rewritten to the new place. `promote <id>/<file>` is
    /// the old spelling (`session promote` is another command).
    Promote {
        /// A yak id, or a dok's, session note's or release dok's farm path
        /// (`.md` optional).
        owner: String,
        /// One file: its name, a path inside an attached directory
        /// (`hoa/Board/x.pdf`), or the absolute path `attachment list`
        /// prints. Directories it leaves empty are removed.
        file: String,
        /// Make it a dok at this path (`doks/topics/x.md`) instead of a source.
        #[arg(long)]
        dok: Option<String>,
    },
}

#[derive(Subcommand)]
enum DokAction {
    /// List doks: path, type and title, sorted by path, each followed by its
    /// `description:` (the index line: when to read it) on the next line when
    /// it has one.
    List {
        /// Only doks under this path (`doks/topics`, `yaks/doks`).
        prefix: Option<String>,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// The old spelling of `yaks show <path>` (doks only): the file text, or
    /// `--json` with fields parsed, its hash on stderr as `hash: <h>`.
    #[command(hide = true)]
    Show {
        path: String,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
    /// Create a dok. Refuses a path that exists or is not
    /// `doks/<kebab-parts>.md` / `<herd>/doks/<kebab-parts>.md`. Stamps
    /// `created:` now (UTC) unless `--set created=...` gives one.
    New {
        path: String,
        /// The dok's kind (default `note`).
        #[arg(long = "type")]
        kind: Option<String>,
        /// Its title (default: from the file name).
        #[arg(long)]
        title: Option<String>,
        /// Any other field, `key=value` (repeatable): `--set 'tags=[a, b]'`.
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        #[command(flatten)]
        body: BodyFlags,
        #[command(flatten)]
        lint: LintFlags,
    },
    /// The old spelling of `yaks update <path>`, with `--body` for
    /// `--description`: set or remove a dok's fields, replace its body, or
    /// one exact piece of it (`--old`/`--new`); prints the new hash.
    #[command(hide = true)]
    Set {
        path: String,
        /// `key=value` (repeatable); an empty value removes the field.
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        /// Remove a field (repeatable).
        #[arg(long = "unset", value_name = "KEY")]
        unset: Vec<String>,
        #[command(flatten)]
        body: BodyFlags,
        /// Refuse (exit 1, nothing written) unless the file's hash is this
        /// one, as `show` or the last `update` reported it: an edit
        /// built from a stale read is not written over a newer body.
        #[arg(long = "if-hash", value_name = "HASH")]
        if_hash: Option<String>,
        /// Replace this exact text of the body (with `--new`). It must
        /// match exactly once, else nothing is written. `-` reads stdin;
        /// trailing newlines are dropped.
        #[arg(long, conflicts_with_all = ["description", "description_file"])]
        old: Option<String>,
        /// Read the `--old` text from this file (`-` is stdin).
        #[arg(
            long = "old-file",
            value_name = "PATH",
            conflicts_with_all = ["old", "description", "description_file"]
        )]
        old_file: Option<String>,
        /// What replaces the `--old` text (`''` deletes it). `-` reads stdin.
        #[arg(long, conflicts_with_all = ["description", "description_file"])]
        new: Option<String>,
        /// Read the `--new` text from this file (`-` is stdin).
        #[arg(
            long = "new-file",
            value_name = "PATH",
            conflicts_with_all = ["new", "description", "description_file"]
        )]
        new_file: Option<String>,
        #[command(flatten)]
        lint: LintFlags,
    },
    /// Write one row of a table dok, addressed as `<dok>#<key>`.
    Row {
        #[command(subcommand)]
        action: RowAction,
    },
    /// The kinds of dok: the untyped ones and every typed kind with a
    /// schema (`schemas/<type>.md`), with its fields.
    Types,
    /// Write or extend a typed kind's schema, `schemas/<kind>.md`, in the
    /// shape `dok types` reads: `--field name=type` (repeatable; `name=type!`
    /// is required; types text, number, bool, date, datetime, money, link,
    /// list). An existing schema keeps every field, key and its prose: new
    /// fields are added, and a field whose type or required flag differs is
    /// refused unless `--replace`. One commit.
    Define {
        /// The kind's name: lowercase letters, digits and `-`.
        kind: String,
        /// A field, `name=type` or `name=type!` for a required one
        /// (repeatable).
        #[arg(long = "field", value_name = "NAME=TYPE[!]")]
        field: Vec<String>,
        /// The kind's title (a new schema defaults to the kind's name).
        #[arg(long)]
        title: Option<String>,
        /// What the kind is for.
        #[arg(long)]
        description: Option<String>,
        /// How long a dok of this kind stays current: `P6M`, `P1Y`, `P2W` or
        /// a date. `yaks check` reports doks past it.
        #[arg(long = "stale-after", value_name = "WHEN")]
        stale_after: Option<String>,
        /// Allow changing the type or required flag of a field the schema
        /// already has (its default and description stay).
        #[arg(long)]
        replace: bool,
    },
    /// List doks whose fields match: `--type T`, `--where key=value`
    /// (repeatable, ANDed).
    ///
    /// A plain value matches equal text, ignoring case and accents; a list
    /// field matches when any item does. Operators in front of the value:
    /// `key=~text` contains (ignoring case and accents), `key=<x` `key=<=x`
    /// `key=>x` `key=>=x` compare (numbers numerically, otherwise as text, so
    /// YYYY-MM-DD dates order right), `key=!x` does not equal x (a missing
    /// field matches), `key=` is missing or empty. Fields are flat: a dotted
    /// key (`a.b=x`) is an error. The same tests as the shared `--where`
    /// (`yaks list --kind dok --where ...`).
    ///
    /// `--rows` lists the rows of matching table doks instead (the first
    /// markdown table in each, one row per line), filtered by the same
    /// `--where` tests on the row's columns.
    Query {
        /// List table rows instead of doks.
        #[arg(long)]
        rows: bool,
        /// Only doks of this type.
        #[arg(long = "type")]
        kind: Option<String>,
        /// A field predicate, `KEY=[OP]VALUE` (repeatable, ANDed; see above).
        #[arg(long = "where", value_name = "KEY=[OP]VALUE")]
        where_: Vec<String>,
        #[command(flatten)]
        path: PathFlags,
        /// Machine output (JSON).
        #[arg(long, help_heading = OUTPUT)]
        json: bool,
    },
}

/// `yaks dok row`: writes to the first markdown table in a dok. Its first
/// column is the row's key; read the rows with `dok query --rows`.
#[derive(Subcommand)]
enum RowAction {
    /// Create or update a row: `yaks dok row set doks/topics/reading.md#dune
    /// --set author=Herbert`.
    ///
    /// The row is the one whose first column is the key; a new row goes at
    /// the end, or in place when the rows are already sorted by key. A column
    /// the table lacks is added to it (every row gets an empty cell). A `|` in
    /// a value is escaped. Only the table's lines change; the rest of the dok
    /// is kept byte for byte. Refused when the dok has no table, or two rows
    /// share the key.
    Set {
        /// `<dok>#<key>`.
        address: String,
        /// `column=value` (repeatable); an empty value clears the cell.
        #[arg(long = "set", value_name = "COLUMN=VALUE")]
        set: Vec<String>,
    },
    /// Remove the row whose first column is the key: `yaks dok row delete
    /// doks/topics/reading.md#dune`.
    Delete {
        /// `<dok>#<key>`.
        address: String,
    },
}

#[derive(Subcommand)]
enum SkillsAction {
    /// Write the bundled agent skills into a skills directory.
    ///
    /// Always the whole set (`yaks skills status` lists it): yaks,
    /// yaks-tracker, yaks-coordinating, yaks-working, yaks-research,
    /// yaks-scheduling, yaks-upkeep, yaks-tick, yaks-session and yaks-reference. By default
    /// they go to ./.agents/skills in the git top-level of the current directory, so the skills travel with the
    /// project; outside a git repo, to ~/.agents/skills. Prints the destination
    /// it chose. Works without a farm.
    Install {
        /// Target skills directory (e.g. ~/.claude/skills). Wins over --user
        /// and the git-repo default.
        #[arg(long, conflicts_with = "user")]
        dir: Option<String>,
        /// Install into the user directory, ~/.agents/skills, even inside a git repo.
        #[arg(long)]
        user: bool,
        /// Overwrite skills that were edited after they were installed. (Never
        /// permits writing into yaks' own .agents/skills/ source.)
        #[arg(long)]
        force: bool,
    },
    /// Report whether each installed skill is current, stale, or edited.
    ///
    /// Compares each skill's provenance stamp against this binary. Looks in the
    /// same default directory as `install`.
    Status {
        /// Skills directory to inspect. Defaults like `install`: the git
        /// top-level's .agents/skills, else ~/.agents/skills.
        #[arg(long, conflicts_with = "user")]
        dir: Option<String>,
        /// Inspect the user directory, ~/.agents/skills.
        #[arg(long)]
        user: bool,
    },
}

/// Parse the command line with the grouped root help, and refuse a global
/// `--json` on a command that has no JSON form (rather than ignore it).
fn parse_cli() -> Cli {
    use clap::{CommandFactory, FromArgMatches};
    let mut cmd = help::grouped(Cli::command());
    let matches = cmd.get_matches_mut();
    if matches.get_flag("json") {
        if let Some(path) = without_json(&mut cmd, &matches) {
            cmd.error(
                clap::error::ErrorKind::ArgumentConflict,
                format!("`yaks {path}` has no JSON form yet; drop --json"),
            )
            .exit();
        }
    }
    Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit())
}

/// The command path (`dok new`) when the leaf command that ran has no `--json`
/// of its own: it only received the global one.
fn without_json(cmd: &mut clap::Command, matches: &clap::ArgMatches) -> Option<String> {
    cmd.build();
    let mut cmd: &clap::Command = cmd;
    let mut m = matches;
    let mut path = Vec::new();
    while let Some((name, sub)) = m.subcommand() {
        cmd = cmd.find_subcommand(name)?;
        path.push(name.to_string());
        m = sub;
    }
    let own = cmd
        .get_arguments()
        .any(|a| a.get_id() == "json" && !a.is_global_set());
    (!own).then(|| path.join(" "))
}

fn main() -> Result<()> {
    let cli = parse_cli();
    // `--as` is global (yaks-b2e9): every write in this process resolves its
    // actor through it. `brief --as` names the worker being briefed instead.
    if let (Some(name), false) = (&cli.as_actor, matches!(cli.command, Command::Brief { .. })) {
        actor::set_explicit(name);
    }

    // Git's merge driver runs inside a merge, on temp files: no `-C`, no farm,
    // no skill top-up. Handled before anything else touches the checkout.
    if let Command::MergeDriver {
        base,
        ours,
        theirs,
        path,
    } = &cli.command
    {
        match mergedriver::run(base, ours, theirs, path) {
            Ok(0) => return Ok(()),
            Ok(code) => std::process::exit(code),
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::exit(2);
            }
        }
    }

    // `-C`: change directory once, before anything reads the cwd, so every
    // `env::current_dir()` below (discovery, init, skills) agrees.
    // Each step is relative to the previous one, as in git.
    for dir in &cli.chdir {
        env::set_current_dir(dir)
            .with_context(|| format!("cannot change to directory '{}'", dir.display()))?;
    }

    // `init` creates a farm where none exists, and `skills` installs the skill
    // that teaches an agent how to use yaks (likely before any farm exists) —
    // both must run without opening a farm, so handle them first.
    if let Command::Init {
        prefix,
        kind,
        priority,
        branch,
        farm,
        no_skills,
    } = &cli.command
    {
        return init::run(init::Args {
            herd: prefix.clone(),
            kind: kind.clone(),
            priority: *priority,
            branch: branch.clone(),
            farm: farm.clone(),
            no_skills: *no_skills,
        });
    }
    if let Command::Skills { action } = &cli.command {
        return run_skills(action);
    }
    // `whoami` needs no farm (it only uses one, if found, to warn on reuse).
    if let Command::Whoami { set } = &cli.command {
        return run_whoami(set.as_deref());
    }
    // `api` reports this binary: no farm, no actor.
    if let Command::Api { json } = &cli.command {
        if *json {
            json::print(&json::api_value())?;
        } else {
            println!(
                "yaks {} (JSON contract {})",
                skills::version(),
                json::CONTRACT
            );
        }
        return Ok(());
    }
    // The CLI (never the TUI) says once when a write's actor was derived.
    if !matches!(cli.command, Command::Tui { .. }) {
        actor::warn_on_derived();
    }
    // `private` marks the repository, not a farm: it needs none.
    if let Command::Private { off } = &cli.command {
        match privatefarm::run(&env::current_dir()?, *off) {
            Ok(report) => print!("{report}"),
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    // `farms` reads every farm of the machine, or those of the named
    // directories: none is "the" farm, so none is opened here.
    if let Command::Farms { dirs, json } = &cli.command {
        return run_farms(dirs, *json);
    }
    // `inbox --farm/--all-farms` reads several farms, none of them "the" one.
    if let Command::Inbox {
        filter,
        audience,
        farms: dirs,
        all_farms,
        json,
    } = &cli.command
    {
        if *all_farms || !dirs.is_empty() {
            return run_inbox_farms(dirs, *all_farms, filter, *audience, *json);
        }
    }
    // `land` runs in the code checkout and needs no farm.
    if let Command::Land {
        sha,
        continue_,
        abort,
        dry_run,
        force_discard,
        yaks,
    } = &cli.command
    {
        let action = match (sha, *continue_, *abort) {
            (_, true, _) => land::Action::Continue { yaks: yaks.clone() },
            (_, _, true) => land::Action::Abort,
            (sha, _, _) => land::Action::Land(land::Opts {
                sha: sha.clone().unwrap_or_default(),
                dry_run: *dry_run,
                force_discard: *force_discard,
                yaks: yaks.clone(),
            }),
        };
        std::process::exit(land::cli(&action));
    }
    // `render` reads a file; it uses a farm only to resolve a farm path or an
    // attachment, so it works outside one too.
    if let Command::Render { svg, output, scale } = &cli.command {
        return run_render(svg, output.as_deref(), *scale);
    }
    // Keep the user-level skills current. The overwhelmingly common failure is
    // an agent running against a stale skill, and nobody remembers to re-run
    // the installer — so ordinary commands top it up. Strictly narrow: only an
    // absent or cleanly-outdated skill is written (never a local edit, never a
    // downgrade), only ~/.agents/skills, and never when YAKS_SKILLS_AUTOSYNC is
    // off. `skills` and `init` are handled above, so they never trigger it.
    for name in skills::auto_sync() {
        eprintln!(
            "note: updated the {name} skill for yaks {}",
            skills::version()
        );
    }
    // Project-local skills are never written behind your back, so say so once
    // per yaks version per checkout when they are stale. Not for `--json`
    // (machine consumers); `skills` and `init` returned above.
    if !env::args_os().any(|a| a == "--json") {
        if let Some(msg) = skills::project_stale_notice(&env::current_dir()?) {
            eprintln!("note: {msg}");
        }
    }

    // `migrate` opens a farm behind the current schema to migrate it, and
    // `sync` to catch it up to an upstream another machine migrated
    // (yaks-07ff); every other command is refused it.
    let open = if matches!(cli.command, Command::Migrate { .. } | Command::Sync { .. }) {
        Farm::open_for_migration
    } else {
        Farm::open
    };
    let farm = match open(&env::current_dir()?) {
        Ok(h) => h,
        Err(OpenError::SchemaTooNew { found, supported }) => {
            eprintln!(
                "error: this farm uses schema v{found}, newer than this yaks ({}) supports (v{supported}). Upgrade with: {}",
                skills::version(),
                store::UPGRADE_HINT
            );
            std::process::exit(1);
        }
        Err(OpenError::OldLayout(m) | OpenError::NeedsMigration(m)) => {
            eprintln!("error: {m}");
            std::process::exit(1);
        }
        Err(OpenError::NoFarm(m)) => {
            eprintln!("error: {m}");
            std::process::exit(1);
        }
    };
    // The farm's `min_version:` (set by whoever plans a schema bump): warn an
    // older binary on every command, so it upgrades before the bump refuses it.
    if !env::args_os().any(|a| a == "--json") {
        if let Some(msg) = store::min_version_notice(farm.root()) {
            eprintln!("warning: {msg}");
        }
        // An unknown `timezone:` falls back to the machine's zone, once per
        // command, here (and in `doctor`).
        if let Some(msg) = store::timezone_notice(farm.root()) {
            eprintln!("warning: {msg}");
        }
    }
    // The prose a command stores is linted: findings on stderr after the
    // write's text is known, never a refusal (yaks-87b1). Not under the TUI,
    // whose screen stderr would tear.
    let farm = if matches!(cli.command, Command::Tui { .. }) {
        farm
    } else {
        farm.linting_writes(cli.command.fix_links())
    };
    // The farm's clock, for every calendar date this command reads or writes.
    let zone = farm.zone();

    match cli.command {
        Command::List {
            filter,
            shape,
            all,
            before,
            view,
            arrange,
            json,
        } => {
            let ShapeFlags { kind, due, sort } = shape;
            let mut include_dead = all;
            let mut kinds = parse_kinds(&kind)?;
            let mut spec = build_spec(farm.root(), filter)?;
            // `--due` is the Due view's predicate (open dated yaks, and shorn
            // recurring ones at their next occurrence).
            spec.due_only = due;
            let mut sort_by_flag = sort.map(lens::Sort::by);
            let mut family = arrange.family;
            // `--family` alone scopes the tree another source gives: a saved
            // view's. Without a view it is an error, as it always was.
            let mut arrangement = if arrange.tree
                || arrange.group.is_some()
                || (arrange.family.is_some() && view.is_none())
            {
                Some(arrange.arrange()?)
            } else {
                None
            };
            // A saved view is the base; each flag given replaces its part.
            if let Some(name) = &view {
                let v = named_view(farm.root(), name)?;
                if kind.is_empty() {
                    kinds = views::kinds_of(v.lens.scope);
                    if kinds.is_empty() {
                        anyhow::bail!(
                            "{:?} shows the pinned working set, which `list` cannot select",
                            v.name
                        );
                    }
                }
                let mut base = v.spec.clone();
                // Every status is no status filter but dead included (a
                // status filter would leave the documents out).
                if views::every_status(&base) {
                    base.statuses.clear();
                    include_dead = true;
                }
                spec = spec.over(base);
                sort_by_flag = sort_by_flag.or(Some(v.lens.sort));
                if arrangement.is_none() {
                    if arrange.family.is_some() && !v.lens.arrange.is_tree() {
                        anyhow::bail!("--family scopes a tree, and {:?} is not one", v.name);
                    }
                    arrangement = Some(v.lens.arrange.clone());
                }
                family = family.or(Some(v.lens.family));
            }
            // Flat is no arrangement: the plain listing.
            let arrangement = arrangement.filter(|a| *a != lens::Arrange::Flat);
            let due = spec.due_only;
            if due && sort.is_some() {
                anyhow::bail!("--due is its own order; drop --sort");
            }
            // `--due` and the default order need no sort pass.
            let sort = sort_by_flag.filter(|s| !due && *s != lens::Sort::LIST);
            let narrow = narrow_for(&farm, spec.search.as_deref());
            if let Some(arrangement) = arrangement {
                if due {
                    anyhow::bail!("--due is its own order; drop --tree, --family and --group");
                }
                let rows = if kinds.contains(&query::Kind::Yak) {
                    farm.list_narrowed(spec.clone(), include_dead, narrow.as_ref())?
                } else {
                    Vec::new()
                };
                let docs = query_docs(&farm, &spec, &kinds, include_dead, narrow.as_ref())?;
                let pool = farm.list(FilterSpec::default(), true)?;
                return render_arranged(
                    &farm,
                    &pool,
                    &rows,
                    &docs,
                    &kinds,
                    arrangement,
                    family,
                    sort.unwrap_or(lens::Sort::LIST),
                    None,
                    json,
                    zone,
                );
            }
            if kinds != [query::Kind::Yak] {
                if due {
                    anyhow::bail!("--due lists yaks; drop --kind");
                }
                let mut rows = if kinds.contains(&query::Kind::Yak) {
                    farm.list_narrowed(spec.clone(), include_dead, narrow.as_ref())?
                } else {
                    Vec::new()
                };
                let mut docs = query_docs(&farm, &spec, &kinds, include_dead, narrow.as_ref())?;
                let times = (json || sort.is_some()).then(|| index::lookup::times(farm.root()));
                if let Some(sort) = sort {
                    (rows, docs) = sort_by(rows, docs, sort, times.as_ref(), None, zone);
                }
                return render_mixed(&rows, &docs, json, zone, times.as_ref());
            }
            let mut rows = farm.list_narrowed(spec, include_dead, narrow.as_ref())?;
            let times = (json || sort.is_some()).then(|| index::lookup::times(farm.root()));
            if let Some(sort) = sort {
                (rows, _) = sort_by(rows, Vec::new(), sort, times.as_ref(), None, zone);
            }
            // The shorn yaks that will regrow: only `--due` lists them.
            let regrows = if due {
                farm.regrows(&rows)
            } else {
                recur::Regrows::default()
            };
            if due {
                let before = before
                    .as_deref()
                    .map(|b| {
                        recur::When::parse(b).map(|w| w.instant(zone)).ok_or_else(|| {
                            anyhow::anyhow!(
                                "--before {b:?}: expected a date (2026-11-15) or an RFC 3339 datetime"
                            )
                        })
                    })
                    .transpose()?;
                rows = recur::due_rows(rows, &regrows, before, zone);
            }
            render_rows(
                &rows,
                &regrows,
                json,
                "No tasks found.",
                zone,
                times.as_ref(),
            )?;
        }
        Command::Search {
            query: q,
            filter,
            kind,
            sort,
            arrange,
            json,
        } => {
            let kinds = parse_kinds(&kind)?;
            let mut spec = build_spec(farm.root(), filter)?;
            spec.search = Some(q.clone());
            let text = query::text(&q, false);
            if arrange.active() {
                let narrow = narrow_for(&farm, Some(&q));
                let rows = if kinds.contains(&query::Kind::Yak) {
                    farm.list_narrowed(spec.clone(), true, narrow.as_ref())?
                } else {
                    Vec::new()
                };
                let docs = query_docs(&farm, &spec, &kinds, true, narrow.as_ref())?;
                let sort = lens::Sort::by(sort.unwrap_or(lens::SortKey::Rank));
                let pool = farm.list(FilterSpec::default(), true)?;
                return render_arranged(
                    &farm,
                    &pool,
                    &rows,
                    &docs,
                    &kinds,
                    arrange.arrange()?,
                    arrange.family,
                    sort,
                    Some(&text),
                    json,
                    zone,
                );
            }
            let narrow = narrow_for(&farm, Some(&q));
            let rows = if kinds.contains(&query::Kind::Yak) {
                farm.list_narrowed(spec.clone(), true, narrow.as_ref())?
            } else {
                Vec::new()
            };
            let docs = if kinds == [query::Kind::Yak] {
                Vec::new()
            } else {
                query_docs(&farm, &spec, &kinds, true, narrow.as_ref())?
            };
            let times = (json || sort.is_some()).then(|| index::lookup::times(farm.root()));
            // Best match first unless told otherwise; ties by id or path.
            let key = sort.unwrap_or(lens::SortKey::Rank);
            let (rows, docs) = sort_by(
                rows,
                docs,
                lens::Sort::by(key),
                times.as_ref(),
                Some(&text),
                zone,
            );
            if kinds == [query::Kind::Yak] {
                render_rows(
                    &rows,
                    &recur::Regrows::default(),
                    json,
                    "No tasks found.",
                    zone,
                    times.as_ref(),
                )?;
            } else {
                render_mixed(&rows, &docs, json, zone, times.as_ref())?;
            }
        }
        Command::Find {
            pattern,
            regex,
            path,
            kind,
            case_sensitive,
            ignore_case: _,
            json,
        } => {
            let fold = !case_sensitive;
            let search = if regex {
                find::Search::Lines(
                    find::Pattern::regex(&pattern, fold)
                        .map_err(|e| anyhow::anyhow!("invalid pattern: {e}"))?,
                )
            } else if case_sensitive {
                find::Search::Lines(
                    find::Pattern::literal(&pattern, false)
                        .map_err(|e| anyhow::anyhow!("invalid pattern: {e}"))?,
                )
            } else {
                let node = query::text(&pattern, false);
                if node.is_all() {
                    anyhow::bail!(
                        "the pattern has no words to search for (use --regex for punctuation)"
                    );
                }
                find::Search::Query(node)
            };
            let kinds = kind
                .iter()
                .map(|k| match k.as_str() {
                    "yaks" => find::Kind::Yaks,
                    "doks" => find::Kind::Doks,
                    "sources" => find::Kind::Sources,
                    _ => find::Kind::Sessions,
                })
                .collect();
            let narrow = match &search {
                find::Search::Query(node) => node
                    .text()
                    .and_then(|q| index::lookup::text(farm.root(), q)),
                find::Search::Lines(_) => None,
            };
            let hits = find::find(
                farm.root(),
                &find::Options {
                    search,
                    scopes: path.paths,
                    kinds,
                    narrow,
                },
            );
            if json {
                json::print(&find::to_json(&hits))?;
            } else {
                print!("{}", find::render_text(&hits));
            }
            if hits.is_empty() {
                std::process::exit(1);
            }
        }
        Command::Log {
            filter,
            since,
            by,
            kind,
            grep,
            json,
        } => {
            let entries = farm.log(
                build_spec(farm.root(), filter)?,
                since.as_deref(),
                by.as_deref(),
                &kind,
                &grep,
            )?;
            render_log(&entries, json)?;
        }
        Command::Show { id, json } => {
            let shown = match address::parse(farm.root(), &id)? {
                Address::Doc { rel, .. } => {
                    show_document(&farm, &rel, json)?;
                    None
                }
                Address::Yak(id) => match farm.show(&id)? {
                    Some(s) => Some(s),
                    None => {
                        eprintln!("no such task: {id}");
                        std::process::exit(1);
                    }
                },
            };
            match shown {
                Some(shown) if json => {
                    let times = index::lookup::times(farm.root());
                    json::print(&with_modified(
                        json::show_value(&shown.task, &shown.children, zone),
                        Some(&times),
                        &query::yak_path(&shown.task.id),
                    ))?
                }
                Some(shown) => render_show(&shown, zone),
                None => {}
            }
        }
        Command::Path { ids, filter, all } => {
            let code = run_path(
                &farm,
                &ids,
                filter,
                all,
                &mut std::io::stdout().lock(),
                &mut std::io::stderr().lock(),
            )?;
            if code != 0 {
                std::process::exit(code);
            }
        }
        Command::RenamePrefix { old, new, dry_run } => {
            report_rename(farm.rename_prefix(&old, &new, dry_run)?)
        }
        Command::Merge { source, dry_run } => {
            match farm.merge(std::path::Path::new(&source), dry_run)? {
                MergeOutcome::NoSource(p) => {
                    eprintln!("error: no .yaks/ farm found at {p}");
                    std::process::exit(1);
                }
                MergeOutcome::Collision(ids) => {
                    eprintln!(
                        "error: {} id(s) exist in both farms; reconcile the source's herd with `yaks rename-herd` first:",
                        ids.len()
                    );
                    for id in ids {
                        eprintln!("  {id}");
                    }
                    std::process::exit(1);
                }
                MergeOutcome::Done(plan) => {
                    let verb = if plan.applied {
                        "merged"
                    } else {
                        "would merge"
                    };
                    println!(
                        "{verb} {} yak(s) from {}",
                        plan.yaks.len(),
                        plan.source.display()
                    );
                    for (id, st) in &plan.yaks {
                        println!("  {id} [{}]", st.as_str());
                    }
                    if !plan.artifacts.is_empty() {
                        let a = if plan.applied { "copied" } else { "to copy" };
                        println!("{} artifact set(s) {a}", plan.artifacts.len());
                    }
                    if !plan.herds.is_empty() {
                        let h = if plan.applied {
                            "declared herd(s)"
                        } else {
                            "would declare herd(s)"
                        };
                        println!("{h}: {}", plan.herds.join(", "));
                    }
                    if plan.applied {
                        println!("source left intact at {}", plan.source.display());
                    } else {
                        println!("(dry run — nothing written; re-run without --dry-run to apply)");
                    }
                }
            }
        }
        Command::Migrate { dry_run, .. } => report_migrate(&farm.migrate(dry_run)?),
        Command::Init { .. } => unreachable!("init is handled before opening a farm"),
        Command::Skills { .. } => unreachable!("skills is handled before opening a farm"),
        Command::Render { .. } => unreachable!("render is handled before opening a farm"),
        Command::Whoami { .. } => unreachable!("whoami is handled before opening a farm"),
        Command::Api { .. } => unreachable!("api is handled before opening a farm"),
        Command::Private { .. } => unreachable!("private is handled before opening a farm"),
        Command::Farms { .. } => unreachable!("farms is handled before opening a farm"),
        Command::Land { .. } => unreachable!("land is handled before opening a farm"),
        Command::MergeDriver { .. } => {
            unreachable!("merge-driver is handled before opening a farm")
        }
        Command::Refs { id, incoming, json } if id.contains('/') || id.ends_with(".md") => {
            match address::parse(farm.root(), &id)? {
                Address::Doc { rel, .. } => run_dok_refs(&farm, &rel, incoming, json)?,
                Address::Yak(y) => run_yak_refs(&farm, &y, incoming, json)?,
            }
        }
        Command::Peek { link, context } => {
            let cwd = env::current_dir()?;
            let code = links::code_base(farm.root(), Some(&cwd));
            let parsed = open::cli_link(&farm, &link);
            // A link into another repository: read in its checkout on this
            // machine when there is one (the listing is read only for this).
            let foreign = match &parsed {
                links::Link::Foreign(f) => Some(neighbors::peek(
                    f,
                    &farms::Farms::on_machine().home_of(f),
                    context,
                )),
                _ => None,
            };
            let bases = links::Bases {
                farm: farm.root(),
                code: code.as_deref(),
            };
            match foreign.unwrap_or_else(|| links::peek(&parsed, &bases, context)) {
                Ok(p) => {
                    println!("── {}", p.label);
                    print!("{}", p.text);
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Command::Url { target, pin } => {
            let cwd = env::current_dir()?;
            let space = locate::Space::new(farm.root(), links::code_base(farm.root(), Some(&cwd)));
            let link = locate::parse_target(&space, &cwd, &target);
            match space.web_url(&space.resolve(&link), pin) {
                Ok(web) => {
                    println!("{}", web.url);
                    if let Some(note) = web.note {
                        eprintln!("note: {note}");
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Command::Weight { json } => {
            let r = weight::report(farm.root())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r.to_json())?);
            } else {
                print!("{}", r.render());
            }
        }
        Command::Index { action } => run_index(farm.root(), action)?,
        Command::View { action } => run_view(farm.root(), action)?,
        Command::Lfs => match weight::enable_lfs(farm.root())? {
            weight::LfsOutcome::Enabled { commit, converted } => println!(
                "lfs: binary originals under .yaks/ now go to Git LFS (commit {commit}: \
                 .gitattributes, and {converted} file(s) already in the tree converted to pointers; \
                 older history keeps their bytes)"
            ),
            weight::LfsOutcome::Already => println!("lfs: already on"),
        },
        Command::Conflicts { json } => {
            let found = conflicts::scan(farm.root());
            if json {
                let out: Vec<serde_json::Value> = found
                    .iter()
                    .map(|c| {
                        serde_json::json!({
                            "path": c.path,
                            "marker_lines": c.marker_lines,
                            "fields": c.fields,
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else if found.is_empty() {
                println!("no merge conflicts");
            } else {
                for c in &found {
                    println!("{}: {}", c.path, farm::conflict_summary(c));
                }
            }
            if !found.is_empty() {
                std::process::exit(1);
            }
        }
        Command::Undo {
            commits,
            by,
            since,
            yes,
        } => {
            let shas = if commits.is_empty() {
                if by.is_none() && since.is_none() {
                    anyhow::bail!(
                        "name the commits to undo, or select them with --by and/or --since"
                    );
                }
                let since = since
                    .as_deref()
                    .map(|s| store::parse_since(s, chrono::Utc::now()).map(|t| t.timestamp()))
                    .transpose()?;
                let list = autocommit::farm_commits(farm.root(), by.as_deref(), since)?;
                if list.is_empty() {
                    println!("No farm commits match.");
                    return Ok(());
                }
                for c in &list {
                    println!(
                        "  {}  {}  [{}]",
                        &c.sha[..7],
                        c.subject,
                        c.actor.as_deref().unwrap_or("-")
                    );
                }
                if !yes {
                    println!("{} commit(s); add --yes to undo them.", list.len());
                    return Ok(());
                }
                list.into_iter().map(|c| c.sha).collect()
            } else {
                commits
            };
            let _lock = crate::farmlock::lock_uncommitted(farm.root())?;
            let new = autocommit::revert(farm.root(), &shas)?;
            println!("Undid {} commit(s) as {new}", shas.len());
        }
        Command::Archive { paths, dry_run } => {
            let r = farm.archive(&paths, dry_run)?;
            let verb = if dry_run { "Would archive" } else { "Archived" };
            print!("{}", archive::summary(&r, verb));
        }
        Command::Unarchive { paths, dry_run } => {
            let r = farm.unarchive(&paths, dry_run)?;
            let verb = if dry_run { "Would restore" } else { "Restored" };
            print!("{}", archive::summary(&r, verb));
            if !dry_run {
                println!("Links that `yaks archive` removed are not restored.");
            }
        }
        Command::Mv { from, to, dry_run } => match address::parse(farm.root(), &from)? {
            Address::Yak(id) => report_rename(farm.rename(&id, &to, dry_run)?),
            Address::Doc { rel, kind } if is_dok_kind(kind) => {
                let changed = farm.dok_move(&rel, &to, dry_run)?;
                let verb = if dry_run { "Would move" } else { "Moved" };
                println!("{verb} {rel} -> {}", doks::normalize(&to));
                for (doc, n) in &changed {
                    let s = if *n == 1 { "" } else { "s" };
                    println!("  {doc}: {n} link{s}");
                }
            }
            other => anyhow::bail!(
                "{}: {} keeps the path yaks gave it; mv moves yaks and doks",
                other.label(),
                other.a_kind()
            ),
        },
        Command::Refs { id, incoming, json } => run_yak_refs(&farm, &id, incoming, json)?,
        Command::Commits { id, fetch, json } => {
            match farm.commits(&id, &env::current_dir()?, fetch)? {
                None => {
                    eprintln!("no such task: {id}");
                    std::process::exit(1);
                }
                Some(c) if json => json::print(&commits_json(&c))?,
                Some(c) => render_commits(&c),
            }
        }
        Command::Release { action } => match action {
            ReleaseCmd::Dok {
                version,
                range,
                dry_run,
            } => release::dok_cli(
                &farm,
                &env::current_dir()?,
                &version,
                range.as_deref(),
                dry_run,
            )?,
            ReleaseCmd::Changelog { output, release } => release::changelog_cli(
                &farm,
                &env::current_dir()?,
                output.as_deref(),
                release.as_deref(),
            )?,
            ReleaseCmd::Changes { range, json, check } => {
                let code =
                    release::cli(&farm, &env::current_dir()?, range.as_deref(), json, check)?;
                if code != 0 {
                    std::process::exit(code);
                }
            }
        },
        Command::Verify { ids } => {
            let actor = actor::resolve(None);
            let cfg = farm.config();
            let mut all_ok = true;
            for id in &ids {
                let Some(show) = farm.show(id)? else {
                    eprintln!("no such task: {id}");
                    std::process::exit(1);
                };
                // Explicit per-yak verify: wins; otherwise fall back to the
                // config `verify:` default resolved by the yak's labels.
                let (cmd, source) = match show.task.verify.clone() {
                    Some(c) => (c, "yak".to_string()),
                    None => {
                        match cfg.resolve_verify(&show.task.tags, show.task.id.split('-').next()) {
                            Some(c) => (c, "config".to_string()),
                            None => {
                                eprintln!(
                                    "error: {id} has no verify: command and no config default \
                                 for its labels (set one with `yaks update {id} --verify \
                                 '<cmd>'`, or add a config `verify:` entry)"
                                );
                                std::process::exit(1);
                            }
                        }
                    }
                };
                println!("verify {id} ({source}): {cmd}");
                let (ok, verdict) = run_verify_command(&cmd)?;
                all_ok &= ok;
                farm.update(
                    id,
                    TaskEdit {
                        note: Some(format!("verify: `{cmd}` -> {verdict}")),
                        meta: vec![
                            ("kind".into(), "verify".into()),
                            ("result".into(), if ok { "pass" } else { "fail" }.into()),
                        ],
                        actor: actor.clone(),
                        ..Default::default()
                    },
                )?;
                println!("{id}: {verdict}");
            }
            if !all_ok {
                std::process::exit(1);
            }
        }
        Command::Attach {
            id,
            paths,
            name,
            no_link,
            caption,
            note,
        } => {
            if name.is_some() && paths.len() > 1 {
                eprintln!("error: --name names one file; attach several without it");
                std::process::exit(1);
            }
            if caption.is_some() && (paths.len() > 1 || no_link) {
                eprintln!(
                    "error: --caption captions the one image it links; use it with a single file, without --no-link"
                );
                std::process::exit(1);
            }
            let mut files: Vec<(String, Vec<u8>)> = Vec::new();
            let mut any_dir = false;
            let mut dir_skipped: Vec<String> = Vec::new();
            for path in &paths {
                if path.is_dir() {
                    // A directory keeps its layout under its own name: the
                    // directory source's walk, skip rules and limits.
                    any_dir = true;
                    let abs = match std::fs::canonicalize(path) {
                        Ok(a) => a,
                        Err(e) => {
                            eprintln!("error reading {}: {e}", path.display());
                            std::process::exit(1);
                        }
                    };
                    let Some(dir_name) = abs.file_name().and_then(|s| s.to_str()) else {
                        eprintln!("error: attachment path has no name: {}", path.display());
                        std::process::exit(1);
                    };
                    let raw = name.as_deref().unwrap_or(dir_name);
                    let Some(stored) = farm::attachment_name(raw, "") else {
                        eprintln!("error: invalid attachment name: {raw:?}");
                        std::process::exit(1);
                    };
                    if files
                        .iter()
                        .any(|(n, _)| n.split('/').next() == Some(stored.as_str()))
                    {
                        eprintln!("error: two attachments would be stored as {stored}");
                        std::process::exit(1);
                    }
                    let inner = match sources::walk_dir(&abs) {
                        Ok((f, left_out)) => {
                            dir_skipped
                                .extend(left_out.into_iter().map(|s| format!("{stored}/{s}")));
                            f
                        }
                        Err(e) => {
                            eprintln!("error: {e}");
                            std::process::exit(1);
                        }
                    };
                    if inner.is_empty() {
                        eprintln!(
                            "error: {} holds no files to attach (.git, .DS_Store, node_modules, target, symlinks and the like are skipped)",
                            path.display()
                        );
                        std::process::exit(1);
                    }
                    files.extend(
                        inner
                            .into_iter()
                            .map(|(rel, data)| (format!("{stored}/{rel}"), data)),
                    );
                    continue;
                }
                let data = match std::fs::read(path) {
                    Ok(d) => d,
                    Err(e) => {
                        eprintln!("error reading {}: {e}", path.display());
                        std::process::exit(1);
                    }
                };
                let Some(src_name) = path.file_name().and_then(|s| s.to_str()) else {
                    eprintln!("error: attachment path has no filename: {}", path.display());
                    std::process::exit(1);
                };
                let stored = match &name {
                    None => src_name.to_string(),
                    Some(raw) => match farm::attachment_name(raw, src_name) {
                        Some(n) => n,
                        None => {
                            eprintln!("error: invalid attachment name: {raw:?}");
                            std::process::exit(1);
                        }
                    },
                };
                files.push((stored, data));
            }
            if caption.is_some() && any_dir {
                eprintln!("error: --caption captions an image; a directory is linked by name");
                std::process::exit(1);
            }
            let owner = address::parse(farm.root(), &id)?;
            let Some(dir) = owner.attachment_dir() else {
                anyhow::bail!(
                    "{}: {} has no attachments (its sibling directory is its original); \
                     cite it from a dok or a yak instead",
                    owner.label(),
                    owner.a_kind()
                );
            };
            let is_doc = owner.yak().is_none();
            if is_doc && note.is_some() {
                eprintln!(
                    "error: attach --note is for a yak; note a dok with `yaks update <path> --note` after attaching"
                );
                std::process::exit(1);
            }
            let id = owner.label().to_string();
            let outcome = if is_doc {
                farm.attach_doc_many(&id, &files, !no_link, caption.as_deref())?
            } else {
                farm.attach_many(&id, &files, !no_link, caption.as_deref())?
            };
            match outcome {
                AttachOutcome::NotFound => {
                    let what = if is_doc {
                        "no such dok or session note"
                    } else {
                        "no such task"
                    };
                    eprintln!("{what}: {id}");
                    std::process::exit(1);
                }
                AttachOutcome::Attached(n) => {
                    let linked = if no_link { ", not linked" } else { "" };
                    println!("attached {n} to {id} ({dir}{linked})");
                    // What a directory's walk left out, as `source add` says it.
                    if !dir_skipped.is_empty() {
                        println!("{}", sources::skipped_summary(&dir_skipped));
                    }
                    if let Some(text) = note {
                        let actor = actor::resolve(None);
                        farm.update(
                            &id,
                            TaskEdit {
                                note: Some(text),
                                actor,
                                ..Default::default()
                            },
                        )?;
                    }
                }
            }
        }
        Command::RenameAttachment { id, old, new } => run_attachment(
            &farm,
            AttachmentAction::Rename {
                owner: id,
                old,
                new,
            },
        )?,
        Command::Attachment {
            action,
            id,
            file,
            json,
        } => {
            let action = match (action, id) {
                (Some(a), _) => a,
                (None, Some(owner)) => AttachmentAction::List {
                    owner,
                    file,
                    recursive: false,
                    json,
                },
                (None, None) => {
                    anyhow::bail!("name a subcommand: `attachment list|rename|promote <owner> ...`")
                }
            };
            run_attachment(&farm, action)?
        }
        Command::ScanIds { file, json } => {
            let text = read_scan_input(file.as_deref())?;
            // Validate against the farm's real ids, the same membership test the
            // renderer highlights links with (refs is prefix-agnostic).
            let known = store::all_ids(farm.root());
            let found = refs::scan_text(&text, |t| known.contains(t));
            render_scan_ids(&found, json)?;
            if !found.is_empty() {
                // Non-zero so the command is usable as a pre-commit / CI gate.
                std::process::exit(1);
            }
        }
        Command::Next { filter, json } => {
            let rows = farm.next(build_spec(farm.root(), filter)?)?;
            if json {
                json::print(&stamped(&farm, json::tasks_array(&rows, zone)))?;
            } else if rows.is_empty() {
                println!("No yaks ready to shave.");
            } else {
                println!("Ready to shave (all dependencies met):");
                print_columns(
                    &rows
                        .iter()
                        .map(|t| yak_columns(t, zone))
                        .collect::<Vec<_>>(),
                );
            }
        }
        Command::Tangled { filter, json } => {
            let rows = farm.tangled(build_spec(farm.root(), filter)?)?;
            if json {
                json::print(&stamped(&farm, json::tangled_array(&rows, zone)))?;
            } else if rows.is_empty() {
                println!("No tangled yaks.");
            } else {
                println!("Tangled yaks:");
                let cols: Vec<columns::Columns> = rows
                    .iter()
                    .map(|(t, waiting)| yak_columns(t, zone).waiting_on(waiting.clone()))
                    .collect();
                print_columns(&cols);
            }
        }
        Command::Sheds { json, all } => {
            let report = sheds::collect(farm.root())?;
            if json {
                json::print(&sheds::to_json(&report))?;
            } else {
                print!("{}", sheds::render(&report, all));
            }
        }
        Command::Tags { json } => {
            let usage = tag_usage(&farm)?;
            if json {
                json::print(&serde_json::Value::Array(
                    usage
                        .iter()
                        .map(|u| {
                            serde_json::json!({
                                "tag": u.tag, "description": u.description,
                                "known": u.known, "yaks": u.counts[0],
                                "doks": u.counts[1], "sessions": u.counts[2],
                                "sources": u.counts[3],
                            })
                        })
                        .collect(),
                ))?;
            } else {
                print!("{}", render_tags(&usage));
            }
        }
        Command::Stats { json } => {
            let s = farm.stats()?;
            if json {
                json::print(&json::stats_value(&s))?;
            } else {
                render_stats(&s);
            }
        }
        Command::Create {
            title,
            title_flag,
            kind,
            priority,
            parent,
            prefix,
            tags,
            depends_on,
            source,
            key,
            prs,
            body:
                BodyFlags {
                    description,
                    description_file,
                },
            verify,
            due,
            every,
            wake,
            set,
            lint: _,
            json,
        } => {
            if key.as_deref().is_some_and(|k| k.trim().is_empty()) {
                anyhow::bail!("--key: the key is empty (it is the external issue or PR URL)");
            }
            let is_keyed = key.is_some();
            warn_unknown_tags(farm.root(), &tags);
            // The sugar flags go first, so a later `--set due=...` wins.
            let mut fields = due_every_fields(due, every, wake, zone)?;
            fields.extend(parse_field_args(&set, &[])?);
            let description = resolve_text(
                "--description",
                description,
                description_file,
                &mut StdinText::real(),
            )?;
            let title = match title.or(title_flag) {
                Some(t) => t,
                None => {
                    eprintln!("error: a title is required (positional or --title)");
                    std::process::exit(1);
                }
            };
            let new = NewTask {
                title,
                prefix,
                kind,
                priority,
                parent,
                tags,
                depends_on,
                source,
                key: key.map(|k| k.trim().to_string()),
                prs,
                description,
                verify,
                fields,
            };
            match farm.create(new)? {
                CreateOutcome::ParentNotFound(p) => {
                    eprintln!("error: parent task {p} not found");
                    std::process::exit(1);
                }
                CreateOutcome::ParentFinished(msg) => {
                    eprintln!("error: {msg}");
                    std::process::exit(1);
                }
                CreateOutcome::InvalidPrefix(p) => {
                    eprintln!("error: invalid prefix {p:?} (use lowercase letters and digits)");
                    std::process::exit(1);
                }
                outcome @ (CreateOutcome::Created(_) | CreateOutcome::Exists(_)) => {
                    let (t, created) = match outcome {
                        CreateOutcome::Created(t) => (t, true),
                        CreateOutcome::Exists(t) => (t, false),
                        _ => unreachable!(),
                    };
                    if json {
                        let path = store::task_path(farm.root(), &t.id);
                        let mut v = json::create_value(&t, &path, zone);
                        // `created` only where the caller could have asked for
                        // either outcome, so plain `create --json` is unchanged.
                        if !created || is_keyed {
                            v["created"] = serde_json::json!(created);
                        }
                        json::print(&v)?;
                    } else if created {
                        println!("Created {}: {}", t.id, t.title);
                    } else {
                        println!("Exists {}: {}", t.id, t.title);
                    }
                }
            }
        }
        Command::Update {
            ids,
            title,
            kind,
            priority,
            body:
                BodyFlags {
                    description,
                    description_file,
                },
            add_tag,
            remove_tag,
            source,
            add_pr,
            remove_pr,
            verify,
            due,
            every,
            wake,
            set,
            unset,
            note: NoteFlags { note, note_file },
            meta,
            commit,
            if_hash,
            all_notes,
            old,
            old_file,
            new,
            new_file,
            lint,
        } => {
            let addrs = ids
                .iter()
                .map(|i| address::parse(farm.root(), i))
                .collect::<Result<Vec<_>>>()?;
            let docs: Vec<&Address> = addrs.iter().filter(|a| a.yak().is_none()).collect();
            let doc_flags: Vec<&str> = [
                (if_hash.is_some(), "--if-hash"),
                (old.is_some() || old_file.is_some(), "--old"),
                (new.is_some() || new_file.is_some(), "--new"),
            ]
            .into_iter()
            .filter_map(|(on, f)| on.then_some(f))
            .collect();
            if !docs.is_empty() {
                let yak_flags: Vec<&str> = [
                    (priority.is_some(), "--priority"),
                    (source.is_some(), "--source"),
                    (!add_pr.is_empty(), "--pr"),
                    (!remove_pr.is_empty(), "--remove-pr"),
                    (verify.is_some(), "--verify"),
                    (due.is_some(), "--due"),
                    (every.is_some(), "--every"),
                    (wake.is_some(), "--wake"),
                ]
                .into_iter()
                .filter_map(|(on, f)| on.then_some(f))
                .collect();
                if !yak_flags.is_empty() {
                    anyhow::bail!(
                        "{} {} for a yak; {} has no priority or schedule \
                         (on a document: --set/--unset, --title, --type, --add-tag/--remove-tag, \
                         --description, --old/--new, --note/--meta/--commit, --if-hash)",
                        yak_flags.join(", "),
                        if yak_flags.len() == 1 { "is" } else { "are" },
                        docs[0].label()
                    );
                }
                if let Some(d) = docs.iter().find(|d| !is_dok_kind(d.kind())) {
                    let instead = if *d.kind() == kinds::SOURCE {
                        "`source set` corrects its title and text"
                    } else {
                        "edit its text by hand; `session promote` stamps it"
                    };
                    anyhow::bail!(
                        "{}: {} is written by yaks, not by update ({instead})",
                        d.label(),
                        d.a_kind()
                    );
                }
            }
            if docs.len() < addrs.len() && !doc_flags.is_empty() {
                anyhow::bail!(
                    "{} {} for a dok, not a yak (a yak's description is replaced whole with \
                     --description; its notes are kept)",
                    doc_flags.join(", "),
                    if doc_flags.len() == 1 { "is" } else { "are" }
                );
            }
            // `--fix-links` with no text of its own to write fixes what is
            // stored (yaks-33ef); with any edit it is the flag of that text.
            let writes_nothing = title.is_none()
                && kind.is_none()
                && priority.is_none()
                && description.is_none()
                && description_file.is_none()
                && add_tag.is_empty()
                && remove_tag.is_empty()
                && source.is_none()
                && add_pr.is_empty()
                && remove_pr.is_empty()
                && verify.is_none()
                && due.is_none()
                && every.is_none()
                && wake.is_none()
                && set.is_empty()
                && unset.is_empty()
                && note.is_none()
                && note_file.is_none()
                && meta.is_empty()
                && commit.is_none()
                && doc_flags.is_empty();
            if all_notes && !(lint.fix_links && writes_nothing) {
                anyhow::bail!(
                    "--all-notes goes with --fix-links alone: it fixes the text already \
                     stored; to fix a text you are writing, `--fix-links` is enough"
                );
            }
            if lint.fix_links && writes_nothing {
                let mut any_failed = false;
                for a in &addrs {
                    if !fix_stored_one(&farm, a, all_notes)? {
                        any_failed = true;
                    }
                }
                if any_failed {
                    std::process::exit(1);
                }
            } else if !docs.is_empty() {
                if addrs.len() > 1 {
                    anyhow::bail!(
                        "update edits one document at a time (its hash is per file); give one path"
                    );
                }
                let mut set = set;
                if let Some(t) = title {
                    set.push(format!("title={t}"));
                }
                if let Some(k) = kind {
                    set.push(format!("type={k}"));
                }
                update_document(
                    &farm,
                    docs[0].label(),
                    DocEditArgs {
                        set,
                        unset,
                        add_tag,
                        remove_tag,
                        body: description,
                        body_file: description_file,
                        body_flag: "--description",
                        note,
                        note_file,
                        meta,
                        commit,
                        if_hash,
                        old,
                        old_file,
                        new,
                        new_file,
                    },
                )?;
            } else {
                update_yaks(
                    &farm,
                    &ids,
                    YakEditArgs {
                        title,
                        kind,
                        priority,
                        description,
                        description_file,
                        add_tag,
                        remove_tag,
                        source,
                        add_pr,
                        remove_pr,
                        verify,
                        due,
                        every,
                        wake,
                        set,
                        unset,
                        note,
                        note_file,
                        meta,
                        commit,
                    },
                    zone,
                )?;
            }
        }
        Command::Ask {
            id,
            note: NoteFlags { note, note_file },
            lint: _,
            needs,
        } => {
            let note = resolve_text("--note", note, note_file, &mut StdinText::real())?;
            let actor = actor::resolve(None);
            let Some(c) = farm.ask(&id, &needs, actor.as_deref(), note.as_deref())? else {
                eprintln!("error: task {id} not found");
                std::process::exit(1);
            };
            if matches!(c.status, Status::Shorn | Status::Dead) {
                eprintln!(
                    "warning: {id} is {:?} \u{2014} blocking finished work; did you mean a hairy yak? (it will still show in `inbox`)",
                    c.status
                );
            }
            let mut msg = format!("Asked {id}: needs {needs}");
            if c.before.as_deref() == Some(NEEDS_AGENT) {
                msg.push_str(" (was answered, awaiting an agent; now awaiting a human again)");
            } else if !matches!(c.status, Status::Shorn | Status::Dead) {
                msg.push_str(" (dropped from next until answered)");
            }
            println!("{msg}");
        }
        Command::Answer {
            id,
            note: NoteFlags { note, note_file },
            lint: _,
            done,
        } => {
            let note = resolve_text("--note", note, note_file, &mut StdinText::real())?;
            let actor = actor::resolve(None);
            let Some(c) = farm.answer(&id, actor.as_deref(), note.as_deref(), done)? else {
                eprintln!("error: task {id} not found");
                std::process::exit(1);
            };
            match (&c.before, &c.after) {
                (None, _) => println!("Answered {id}: no needs block was set (note recorded)"),
                (_, None) => println!("Answered {id}: needs cleared (done, no follow-up)"),
                (Some(b), Some(_)) if b == NEEDS_AGENT => {
                    println!("Answered {id}: still needs agent (note appended)")
                }
                _ => println!("Answered {id}: needs agent (awaiting pickup; see `yaks inbox`)"),
            }
        }
        Command::Pickup {
            id,
            note: NoteFlags { note, note_file },
            lint: _,
            drop_request,
        } => {
            let note = resolve_text("--note", note, note_file, &mut StdinText::real())?;
            let actor = actor::resolve(None);
            match farm.pickup(&id, actor.as_deref(), note.as_deref(), drop_request)? {
                Pickup::NotARequest => {
                    eprintln!(
                        "error: {id} is awaiting an agent because of an answer, not a request; `--drop-request` never removes an answer (pick it up without it)"
                    );
                    std::process::exit(1);
                }
                Pickup::Picked if drop_request => {
                    println!("Picked up {id}: needs cleared, request note removed")
                }
                Pickup::NotFound => {
                    eprintln!("error: task {id} not found");
                    std::process::exit(1);
                }
                Pickup::NotAwaitingAgent(state) => {
                    let state = match state {
                        Some(n) => format!("needs: {n}"),
                        None => "no needs block set".to_string(),
                    };
                    eprintln!("error: {id} is not awaiting an agent ({state}); nothing to pick up");
                    std::process::exit(1);
                }
                Pickup::Picked => println!("Picked up {id}: needs cleared"),
            }
        }
        Command::Request {
            id,
            kind,
            note: NoteFlags { note, note_file },
            lint: _,
        } => {
            let note = resolve_text("--note", note, note_file, &mut StdinText::real())?;
            let note = store::compose_request(&id, kind, note.as_deref());
            let actor = actor::resolve(None);
            match farm.request(&id, actor.as_deref(), note.as_deref())? {
                farm::Request::NotFound => {
                    eprintln!("error: task {id} not found");
                    std::process::exit(1);
                }
                farm::Request::AwaitingHuman(n) => {
                    eprintln!(
                        "error: {id} is awaiting a human (needs: {n}); answer it instead (`yaks answer {id}`)"
                    );
                    std::process::exit(1);
                }
                farm::Request::Requested(c) => {
                    if c.before.as_deref() == Some(NEEDS_AGENT) {
                        println!("Requested {id}: still needs agent (request appended)");
                    } else {
                        println!("Requested {id}: needs agent (awaiting pickup; see `yaks inbox`)");
                    }
                }
            }
        }
        Command::Inbox {
            filter,
            audience,
            json,
            ..
        } => {
            let rows = farm.inbox(build_spec(farm.root(), filter)?)?;
            render_inbox(&farm, &rows, audience, json, zone)?;
        }
        Command::Wait {
            filter,
            audience,
            timeout,
            new,
            interval,
            json,
        } => {
            let opts = wait::WaitOpts {
                timeout: timeout
                    .as_deref()
                    .map(|s| parse_wait_duration("--timeout", s))
                    .transpose()?,
                interval: parse_wait_duration("--interval", &interval)?,
                new_only: new,
            };
            if opts.interval.is_zero() {
                anyhow::bail!("--interval must be at least 1s");
            }
            let spec = build_spec(farm.root(), filter)?;
            let keep = |t: &Task| match audience {
                Some(Audience::Human) => t.awaiting_human(),
                Some(Audience::Agent) => t.awaiting_agent(),
                None => t.needs.is_some(),
            };
            match wait::wait_for(|| farm.inbox(spec.clone()), keep, &opts, &wait::RealClock)? {
                Some(rows) => render_inbox(&farm, &rows, audience, json, zone)?,
                None => {
                    let who = match audience {
                        Some(Audience::Human) => "awaiting a human",
                        Some(Audience::Agent) => "awaiting an agent",
                        None => "awaiting a human or an agent",
                    };
                    let new = if new { "new " } else { "" };
                    eprintln!(
                        "yaks wait: timed out after {}: nothing {new}{who}",
                        timeout.as_deref().unwrap_or_default()
                    );
                    std::process::exit(2);
                }
            }
        }
        Command::Shave { ids } => {
            let actor = actor::resolve(None);
            transition_many(
                &farm,
                &ids,
                Status::Shaving,
                "already being shaved",
                "Shaving",
                actor.as_deref(),
                None,
            )?
        }
        Command::Shorn {
            ids,
            change,
            section,
            no_change,
            lint: _,
        } => {
            let note = if no_change {
                Some(changeline::ChangeNote::none())
            } else if let Some(line) = change {
                if ids.len() > 1 {
                    anyhow::bail!(
                        "--change takes one yak: a change line describes one yak \
                         (use `--no-change` for a batch of internal work)"
                    );
                }
                if line.trim().is_empty() {
                    anyhow::bail!("--change needs a line; `--no-change` says there is none");
                }
                Some(changeline::ChangeNote::line(&line, section.as_deref()))
            } else {
                None
            };
            let actor = actor::resolve(None);
            transition_many(
                &farm,
                &ids,
                Status::Shorn,
                "already shorn",
                "Shorn!",
                actor.as_deref(),
                note.as_ref(),
            )?
        }
        Command::Regrow { ids } => {
            let actor = actor::resolve(None);
            transition_many(
                &farm,
                &ids,
                Status::Hairy,
                "already hairy",
                "Regrown:",
                actor.as_deref(),
                None,
            )?
        }
        Command::Tick {
            dry_run,
            within,
            json,
        } => {
            let within = store::parse_duration(&within)
                .filter(|d| *d >= chrono::Duration::zero())
                .with_context(|| {
                    format!("could not parse --within '{within}'; use a span like 3d, 36h or 1w")
                })?;
            let actor = actor::resolve(None);
            let now = chrono::Utc::now();
            let regrow = farm.regrow_due(now, dry_run, actor.as_deref())?;
            let tasks = tick::open_tasks(farm.root())?;
            let inbox = farm.inbox(FilterSpec::default())?;
            // `check` is the slowest part and only a count here; a farm it
            // cannot read is said as "unknown", not a failed tick.
            let findings = check::run(&farm).ok().map(|f| f.len());
            // The knowledge loop: unreviewed session notes, and actors whose
            // yak notes no session note follows. Unreadable is "unknown".
            let knowledge = store::load(farm.root(), &store::EVERY)
                .ok()
                .zip(sessions::load_all(farm.root()).ok())
                .map(|(all, notes)| tick::knowledge(&all, &notes, now));
            let digest = tick::build(
                &tasks, inbox, regrow, findings, knowledge, now, zone, within, dry_run,
            );
            if json {
                json::print(&stamped(&farm, tick::to_json(&digest)))?;
            } else {
                print!(
                    "{}",
                    tick::render(&digest, |t| columns::Layout::PIPED
                        .line(&yak_columns(t, zone)))
                );
            }
        }
        Command::Context { limit, json } => {
            let root = farm.root();
            let sync = status::sync_state(root);
            let uncommitted = status::collect(root)
                .ok()
                .map(|r| r.yaks.len() + r.other.len());
            let lessons = root.join("doks/lessons.md");
            let ctx = context::build(context::Inputs {
                open: &tick::open_tasks(root)?,
                inbox: &farm.inbox(FilterSpec::default())?,
                ready: &farm.next(FilterSpec::default())?,
                farm: context::FarmInfo {
                    path: root.display().to_string(),
                    branch: sync.as_ref().map(|s| s.branch.clone()),
                    herds: store::read_config(root).known_herds(),
                    sync,
                    uncommitted,
                },
                actor: context::current_actor(root),
                read: if lessons.is_file() {
                    vec![context::Pointer {
                        path: "doks/lessons.md".into(),
                        why: "how to work in this project, learned from earlier sessions",
                    }]
                } else {
                    vec![]
                },
                now: chrono::Utc::now(),
                zone,
                limit,
            });
            if json {
                json::print(&context::to_json(&ctx))?;
            } else {
                print!("{}", context::render(&ctx));
            }
        }
        Command::Open {
            target,
            place,
            dir,
            size,
            dry_run,
            json,
        } => {
            let fail = |e: String| -> ! {
                eprintln!("error: {e}");
                std::process::exit(1);
            };
            let (cfg, problems) = userconfig::open();
            for p in problems {
                eprintln!("warning: {}: {p}", userconfig::path().display());
            }
            let place = place.map(|p| {
                userconfig::Place::parse(&p)
                    .unwrap_or_else(|| fail(format!("--in takes split or full, not `{p}`")))
            });
            let direction = dir.map(|d| {
                userconfig::Direction::parse(&d).unwrap_or_else(|| {
                    fail(format!(
                        "--dir takes auto, right, left, below or above, not `{d}`"
                    ))
                })
            });
            if size.is_some_and(|s| !(10..=90).contains(&s)) {
                fail("--size is a percent from 10 to 90".into());
            }
            let target = open::target(&farm, target.as_deref()).unwrap_or_else(|e| fail(e));
            let env = open::Env::current();
            let req = open::Request {
                place,
                direction,
                size,
                dry_run,
            };
            let out = open::open(target, &cfg, &req, &env).unwrap_or_else(|e| fail(e));
            if json {
                json::print(&out.json(&env.exe))?;
            } else if out.placement == userconfig::Place::Full && !dry_run {
                // This terminal: the TUI, in place of this process.
                #[allow(clippy::disallowed_methods)] // this same binary, `tui`
                let mut cmd = std::process::Command::new(&env.exe);
                cmd.args(&out.argv);
                #[cfg(unix)]
                {
                    use std::os::unix::process::CommandExt;
                    fail(format!("could not start the TUI: {}", cmd.exec()));
                }
                #[cfg(not(unix))]
                {
                    let status = cmd.status()?;
                    std::process::exit(status.code().unwrap_or(1));
                }
            } else {
                println!("{}", out.say());
            }
        }
        Command::Goto {
            query,
            kind,
            limit,
            ids,
            json,
        } => {
            let want: Vec<goto::What> = if kind.is_empty() || !ids.is_empty() {
                goto::What::ALL.to_vec()
            } else {
                kind.iter()
                    .map(|k| {
                        goto::What::parse(k).unwrap_or_else(|| {
                            eprintln!(
                                "error: --kind takes yak, dok, source, session or view, not `{k}`"
                            );
                            std::process::exit(1);
                        })
                    })
                    .collect()
            };
            let corpus = goto::Corpus::load(&farm, &want)?;
            let hits = if ids.is_empty() {
                corpus.lookup(&query.join(" "), limit)
            } else {
                corpus.exactly(&ids)
            };
            if json {
                json::print(&serde_json::Value::Array(
                    hits.iter().map(goto::Hit::json).collect(),
                ))?;
            } else {
                for h in &hits {
                    println!("{}", h.line());
                }
            }
        }
        Command::Snooze { ids, to } => {
            let due = recur::resolve_due(&to, zone.today())
                .map_err(|why| anyhow::anyhow!("--to: {why}"))?;
            let actor = actor::resolve(None);
            let mut any_failed = false;
            for id in &ids {
                match farm.snooze(id, &due, actor.as_deref())? {
                    SnoozeOutcome::Snoozed => println!("Snoozed {id} until {due}"),
                    SnoozeOutcome::NotFound => {
                        eprintln!("error: task {id} not found");
                        any_failed = true;
                    }
                    SnoozeOutcome::Finished(st) => {
                        eprintln!(
                            "error: {id} is {} and has nothing to put off; `yaks regrow {id}` reopens it",
                            st.as_str()
                        );
                        any_failed = true;
                    }
                }
            }
            if any_failed {
                std::process::exit(1);
            }
        }
        Command::RegrowDue { dry_run, json } => {
            let actor = actor::resolve(None);
            let report = farm.regrow_due(chrono::Utc::now(), dry_run, actor.as_deref())?;
            if json {
                json::print(&json::regrow_due_value(&report, dry_run))?;
            } else {
                print!("{}", render_regrow_due(&report, dry_run));
            }
        }
        Command::Slaughter { ids, family } => {
            let actor = actor::resolve(None);
            slaughter_many(&farm, &ids, family, actor.as_deref())?
        }
        Command::Revive { ids } => {
            let actor = actor::resolve(None);
            transition_many(
                &farm,
                &ids,
                Status::Hairy,
                "already hairy",
                "Revived:",
                actor.as_deref(),
                None,
            )?
        }
        Command::Dep { action } => match action {
            DepAction::Add { id, dep_id } => match farm.dep_add(&id, &dep_id)? {
                DepOutcome::TaskNotFound => {
                    eprintln!("error: task {id} not found");
                    std::process::exit(1);
                }
                DepOutcome::DepNotFound => {
                    eprintln!("error: dependency task {dep_id} not found");
                    std::process::exit(1);
                }
                DepOutcome::AlreadyDep => println!("{dep_id} is already a dependency of {id}"),
                DepOutcome::Added => println!("Added dependency: {id} -> {dep_id}"),
                _ => {}
            },
            DepAction::Remove { id, dep_id } => match farm.dep_remove(&id, &dep_id)? {
                DepOutcome::TaskNotFound => {
                    eprintln!("error: task {id} not found");
                    std::process::exit(1);
                }
                DepOutcome::NotDep => println!("{dep_id} is not a dependency of {id}"),
                DepOutcome::Removed => println!("Removed dependency: {id} -> {dep_id}"),
                _ => {}
            },
        },
        Command::Dok { action } => run_dok(&farm, action)?,
        Command::Session { action } => run_session(&farm, action)?,
        Command::Source { action } => match action {
            SourceAction::Add {
                path,
                title,
                url,
                text,
                part_of,
                refresh,
                text_only,
            } => {
                let actor = actor::resolve(None).unwrap_or_default();
                let (saved, report) = farm.source_add_reporting(&sources::Request {
                    path,
                    title,
                    url,
                    part_of,
                    text,
                    actor,
                    origin: None,
                    refresh,
                    text_only,
                })?;
                match &saved {
                    sources::Saved::New(d) => {
                        println!("Saved {}{}", sources::source_file(d), report.summary())
                    }
                    sources::Saved::Already(d) => {
                        println!(
                            "Already saved: {}{}{}",
                            sources::source_file(d),
                            report.summary(),
                            report.title_note(d)
                        )
                    }
                    sources::Saved::Refreshed(d) => {
                        println!("Refreshed {}{}", sources::source_file(d), report.summary())
                    }
                }
            }
            SourceAction::Set {
                source,
                title,
                description,
                description_file,
            } => {
                let text = match description_file.as_deref() {
                    None => description,
                    Some("-") => {
                        let mut s = String::new();
                        std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)?;
                        Some(s)
                    }
                    Some(p) => Some(std::fs::read_to_string(p).with_context(|| {
                        format!("--description-file {p}: not a readable UTF-8 file")
                    })?),
                };
                let how = sources::SetFields {
                    title: title.clone(),
                    text: text.clone(),
                    actor: actor::resolve(None).unwrap_or_default(),
                };
                let (dir, changed) = farm.source_set(&source, &how)?;
                let file = sources::source_file(&dir);
                if !changed {
                    println!("No changes to {file}");
                } else {
                    let mut what = Vec::new();
                    if let Some(t) = &title {
                        what.push(format!("title: {}", t.trim()));
                    }
                    if text.is_some() {
                        what.push("text replaced".to_string());
                    }
                    println!("Updated {file} ({})", what.join("; "));
                }
            }
            SourceAction::Mark {
                source,
                uncited,
                superseded_by,
                clear,
            } => {
                let how = match (uncited, superseded_by, clear) {
                    (Some(why), None, false) => sources::Mark::Uncited(why),
                    (None, Some(by), false) => sources::Mark::SupersededBy(by),
                    (None, None, true) => sources::Mark::Clear,
                    _ => anyhow::bail!(
                        "give one of --uncited <why>, --superseded-by <source> or --clear"
                    ),
                };
                let (dir, changed) = farm.source_mark(&source, &how)?;
                match (&how, changed) {
                    (_, false) => println!("No changes to {}", sources::source_file(&dir)),
                    (sources::Mark::Clear, true) => {
                        println!("Cleared the mark on {}", sources::source_file(&dir))
                    }
                    (sources::Mark::Uncited(_), true) => {
                        println!("Marked {} uncited on purpose", sources::source_file(&dir))
                    }
                    (sources::Mark::SupersededBy(_), true) => {
                        println!("Marked {} superseded", sources::source_file(&dir))
                    }
                }
            }
            SourceAction::List { json } => {
                let all = sources::list(farm.root());
                if json {
                    let times = index::lookup::times(farm.root());
                    json::print(&serde_json::Value::Array(
                        all.iter()
                            .map(|s| {
                                with_modified(
                                    json::source_value(s),
                                    Some(&times),
                                    &sources::source_file(&s.dir),
                                )
                            })
                            .collect(),
                    ))?;
                } else if all.is_empty() {
                    println!("No sources.");
                } else {
                    for row in sources::list_rows(farm.root(), &all) {
                        println!("{row}");
                    }
                }
            }
        },
        Command::Promote { attachment, dok } => {
            let Some((id, name)) = attachment.split_once('/') else {
                anyhow::bail!("{attachment}: give the attachment as <id>/<file>");
            };
            run_attachment(
                &farm,
                AttachmentAction::Promote {
                    owner: id.to_string(),
                    file: name.to_string(),
                    dok,
                },
            )?
        }
        Command::Reparent {
            ids,
            parent,
            unparent,
        } => {
            let new_parent = if unparent {
                None
            } else if parent.is_some() {
                parent
            } else {
                eprintln!("error: specify --parent TASK_ID or --unparent");
                std::process::exit(1);
            };
            reparent_many(&farm, &ids, new_parent)?;
        }
        Command::Bulk {
            filter,
            add_tag,
            remove_tag,
            set_priority,
            set_type,
            reparent,
            unparent,
            request,
            note,
            set,
            unset,
            kind,
            yes: commit,
        } => {
            let kind = query::Kind::parse(&kind)
                .ok_or_else(|| anyhow::anyhow!("--kind {kind:?}: expected yak or dok"))?;
            // Safety rule 1: never operate on the whole farm implicitly.
            if !filter.any_set() {
                eprintln!(
                    "error: bulk requires at least one filter flag (e.g. --tag, --status, --priority); refusing to select the whole farm"
                );
                std::process::exit(1);
            }
            // Reparent target: --reparent and --unparent are mutually exclusive.
            if unparent && reparent.is_some() {
                eprintln!("error: specify either --reparent ID or --unparent, not both");
                std::process::exit(1);
            }
            // Normalize up front so the dry-run preview shows the labels that
            // will actually be written (yaks-7cb3).
            let add_tag = normalize_tags(&add_tag);
            let remove_tag = normalize_tags(&remove_tag);
            warn_unknown_tags(farm.root(), &add_tag);
            if kind != query::Kind::Yak {
                return bulk_docs(
                    &farm,
                    kind,
                    filter,
                    BulkDocEdit {
                        add_tag,
                        remove_tag,
                        set_type,
                        set,
                        unset,
                    },
                    set_priority.is_some() || reparent.is_some() || unparent || request.is_some(),
                    commit,
                );
            }
            let fields = parse_field_args(&set, &unset)?;
            let does_field_edit = !add_tag.is_empty()
                || !remove_tag.is_empty()
                || set_priority.is_some()
                || set_type.is_some()
                || !fields.is_empty();
            let does_reparent = unparent || reparent.is_some();
            // Safety rule 2: require at least one mutation flag.
            if !does_field_edit && !does_reparent && request.is_none() {
                eprintln!(
                    "error: bulk requires at least one mutation flag (--add-tag/--remove-tag/--set-priority/--set-type/--set/--unset/--reparent/--unparent/--request)"
                );
                std::process::exit(1);
            }
            let note = resolve_text("--note", note, None, &mut StdinText::real())?;

            let rows = farm.list(build_spec(farm.root(), filter)?, false)?;
            if rows.is_empty() {
                println!("No yaks matched the filter; nothing to do.");
                return Ok(());
            }
            let ids: Vec<String> = rows.iter().map(|t| t.id.clone()).collect();
            let mut mutation = describe_bulk_mutation(
                &add_tag,
                &remove_tag,
                set_priority,
                set_type.as_deref(),
                reparent.as_deref(),
                unparent,
                request,
                note.as_deref(),
            );
            if !fields.is_empty() {
                let f = describe_field_edits(&fields);
                mutation = if mutation.is_empty() {
                    f
                } else {
                    format!("{mutation}; {f}")
                };
            }

            // Safety rule 3: dry-run is the default — print and change nothing.
            if !commit {
                println!("would update {} yaks:", rows.len());
                for t in &rows {
                    let skip = if request.is_some() && t.awaiting_human() {
                        "  (awaiting a human: request skipped)"
                    } else {
                        ""
                    };
                    println!("  {}  {}{skip}", t.id, t.title);
                }
                println!("mutation: {mutation}");
                println!("(dry run — pass --yes to apply)");
                return Ok(());
            }

            // Safety rule 4: only with --yes do we apply, reusing the same
            // per-id update/reparent path as the id-list commands. update_many /
            // reparent_many exit non-zero if any id failed.
            println!("updating {} yaks: {mutation}", rows.len());
            // One edit over many yaks is not a change to each one's content
            // in the sense `--sort modified` means: stamp its commits.
            let _mechanical = autocommit::mechanical("bulk");
            if does_field_edit {
                let edit = TaskEdit {
                    title: None,
                    kind: set_type,
                    priority: set_priority,
                    description: None,
                    base: None,
                    add_tags: add_tag,
                    remove_tags: remove_tag,
                    source: None,
                    add_prs: Vec::new(),
                    remove_prs: Vec::new(),
                    verify: None,
                    fields,
                    note: None,
                    meta: Vec::new(),
                    actor: None,
                };
                update_many(&farm, &ids, edit)?;
            }
            if does_reparent {
                let new_parent = if unparent { None } else { reparent };
                reparent_many(&farm, &ids, new_parent)?;
            }
            if let Some(kind) = request {
                request_many(&farm, &ids, kind, note.as_deref())?;
            }
        }
        Command::Rollup(args) => {
            let (groups, unsourced) = farm.rollup(&build_spec(farm.root(), args.filter)?)?;
            if args.keys {
                let mut seen = std::collections::HashSet::new();
                let keys: Vec<String> = groups
                    .iter()
                    .map(|g| g.head())
                    .filter(|k| seen.insert(k.clone()))
                    .collect();
                if args.json {
                    json::print(&serde_json::json!(keys))?;
                } else {
                    for k in keys {
                        println!("{k}");
                    }
                }
            } else if args.json {
                json::print(&json::rollup_value(&groups))?;
            } else if groups.is_empty() {
                println!("No yaks with an external source.");
            } else {
                for g in &groups {
                    println!("{}  ({})  {}", g.head(), g.tracker, g.source);
                    let cols: Vec<columns::Columns> = g
                        .yaks
                        .iter()
                        .map(|y| {
                            let c = yak_columns(&y.task, zone);
                            match &y.inherited_from {
                                Some(from) => c.badge(columns::Badge::Note(format!("via {from}"))),
                                None => c,
                            }
                        })
                        .collect();
                    print_columns(&cols);
                    println!();
                }
                if unsourced > 0 {
                    let noun = if unsourced == 1 { "yak" } else { "yaks" };
                    println!("{unsourced} {noun} in scope with no external source (omitted).");
                }
            }
        }
        Command::Doctor { json, strict } => {
            let mut issues = farm.doctor(strict)?;
            // Links into a neighbour whose repository is checked out here:
            // asked of the machine's farms, which the farm handle cannot see.
            let cwd = env::current_dir()?;
            let more = farms::neighbor_link_issues(&farm, &cwd);
            if !more.is_empty() {
                issues.extend(more);
                farm::sort_issues(&mut issues);
            }
            if json {
                json::print(&json::doctor_array(&issues))?;
            } else {
                render_doctor(&issues);
            }
            if !issues.is_empty() {
                std::process::exit(1);
            }
        }
        Command::Check { json } => {
            let check::Report { findings, notes } = check::report(&farm)?;
            if json {
                json::print(&check::to_json(&findings))?;
                // stdout stays the findings array; the info lines are not findings.
                for n in &notes {
                    eprintln!("note: {n}");
                }
            } else {
                print!("{}", check::render(&findings));
                for n in &notes {
                    println!("\nnote: {n}");
                }
            }
            if !findings.is_empty() {
                std::process::exit(1);
            }
        }
        Command::Preflight {
            ids,
            all,
            push_main,
            json,
        } => {
            let report = preflight::run(&farm, &env::current_dir()?, &ids, all, push_main)?;
            if json {
                json::print(&serde_json::json!({
                    "ok": report.ok(),
                    "failures": report.failures.iter().map(|f| serde_json::json!({
                        "check": f.check.code(),
                        "message": f.message,
                        "subjects": f.subjects,
                    })).collect::<Vec<_>>(),
                    "skipped": report.skipped,
                    "warnings": report.warnings,
                }))?;
            } else {
                for line in &report.skipped {
                    println!("preflight: {line}");
                }
                for line in &report.warnings {
                    println!("preflight: warning: {line}");
                }
                for f in &report.failures {
                    println!("preflight: FAIL {}: {}", f.check.code(), f.message);
                }
                if report.ok() {
                    println!("preflight: ok");
                }
            }
            if !report.ok() {
                std::process::exit(1);
            }
        }
        Command::Sync {
            no_commit,
            no_pull,
            no_push,
            message,
        } => {
            let opts = sync::Opts {
                no_commit,
                no_pull,
                no_push,
                message,
                detached: false,
            };
            print!("{}", sync::run(farm.root(), &opts)?.render());
        }
        Command::Commit { message, dry_run } => {
            // Under the farm lock, so a writer's per-change commit cannot
            // land between the read and the stage (yaks-879e); a dry run
            // only reads.
            let _lock = (!dry_run)
                .then(|| crate::farmlock::lock_for_commit(farm.root()))
                .transpose()?;
            match commit::run_as(
                farm.root(),
                message.as_deref(),
                dry_run,
                // Only an explicit `--as` stamps a hand edit as an actor's.
                actor::explicit(),
            )? {
                commit::Outcome::Nothing => println!("commit: nothing to commit under the farm"),
                commit::Outcome::Done(plan) => {
                    let verb = if dry_run { "would commit" } else { "committed" };
                    for (state, path) in &plan.files {
                        println!("  {state} {path}");
                    }
                    if !plan.left_staged.is_empty() {
                        println!(
                            "commit: left {} other staged file(s) out of the commit: {}",
                            plan.left_staged.len(),
                            plan.left_staged.join(", ")
                        );
                    }
                    if !plan.left_out.is_empty() {
                        println!(
                            "commit: left {} new file(s) out that are not yaks paths: {}",
                            plan.left_out.len(),
                            plan.left_out.join(", ")
                        );
                    }
                    let by = plan
                        .actor
                        .as_ref()
                        .map(|a| format!(" (as {a})"))
                        .unwrap_or_default();
                    match &plan.commit {
                        Some(sha) => println!("commit: {verb} {sha} {}{by}", plan.message),
                        None => println!("commit: {verb}: {}{by}", plan.message),
                    }
                }
            }
        }
        Command::Status { check, json } => {
            let report = status::collect(farm.root())?;
            if json {
                json::print(&status::to_json(&report))?;
            } else {
                print!("{}", status::render(&report));
            }
            if check && !report.clean() {
                std::process::exit(1);
            }
        }
        Command::Brief {
            id,
            as_actor,
            yaks_dir,
        } => {
            // A worker's name must be fresh: notes under a reused name merge two
            // workers into one sheds row (yaks-5d1c).
            if let Some(w) = sheds::reuse_warning(farm.root(), as_actor.trim(), None) {
                eprintln!("warning: {w}; brief a fresh worker name instead");
            }
            let code = brief::run(
                &farm,
                &brief::Request {
                    id: &id,
                    actor: &as_actor,
                    explicit_dir: yaks_dir.as_deref(),
                    cwd: &env::current_dir()?,
                    binary: &env::current_exe()?,
                },
                &mut std::io::stdout().lock(),
                &mut std::io::stderr().lock(),
            )?;
            if code != 0 {
                std::process::exit(code);
            }
        }
        Command::Tui {
            headless,
            size,
            diff,
            embed,
            open,
            view,
        } => {
            if let Some(name) = &view {
                let all = views::load_views(farm.root());
                if views::find(&all, name).is_none() {
                    let names: Vec<String> = all.iter().map(views::plain_name_of).collect();
                    eprintln!("error: no view `{name}` (views: {})", names.join(", "));
                    std::process::exit(1);
                }
            }
            // What to open on, checked before the terminal is taken: an error is a plain line on
            // stderr, not a screen that flashes and goes.
            let open = match open {
                Some(arg) => match open::tui_target(&farm, &arg) {
                    Ok(link) => Some(link),
                    Err(e) => {
                        eprintln!("error: {e}");
                        std::process::exit(1);
                    }
                },
                None => None,
            };
            // Embedding is headless driving with another encoder.
            let headless = headless || embed;
            // Each saved field is a write; fold a quick burst into one commit.
            autocommit::set_coalesce(true);
            // And commit on a worker holding the farm lock, so a write does not
            // wait for its dozen `git` processes (yaks-768f). Not headless: a
            // scripted frame should show a write's commit as it is today.
            autocommit::set_deferred(!headless);
            let mut app = tui::App::with_farm(farm)?;
            if let Some(name) = &view {
                app.start_in_view(name);
            }
            if let Some(link) = open {
                app.open_solo(link);
            }
            if headless {
                app.set_embedded(embed);
                let (w, h) = parse_size(size.as_deref());
                toque::run(
                    app,
                    toque::DriverOpts {
                        width: w,
                        height: h,
                        diff,
                        format: if embed {
                            toque::Format::Embed
                        } else {
                            toque::Format::Text
                        },
                    },
                )?;
            } else {
                tui::run(app)?;
            }
        }
    }
    if let Some(e) = autocommit::take_error() {
        eprintln!("yaks: {e}");
    }
    Ok(())
}

/// Parse a "WxH" size string; falls back to 80x24 on absence or bad input.
fn parse_size(s: Option<&str>) -> (u16, u16) {
    let default = (80, 24);
    let Some(s) = s else { return default };
    let Some((w, h)) = s.split_once(['x', 'X']) else {
        return default;
    };
    match (w.trim().parse(), h.trim().parse()) {
        (Ok(w), Ok(h)) if w > 0 && h > 0 => (w, h),
        _ => default,
    }
}

// -- CLI arg mapping ------------------------------------------------------

/// `yaks path`: print the file path of each yak named by `ids`, or selected by
/// `filter`. Returns the process exit code (non-zero on a usage error or an
/// unknown id); writers are injected so the exit behavior is testable.
fn run_path(
    farm: &Farm,
    ids: &[String],
    filter: FilterFlags,
    all: bool,
    out: &mut impl std::io::Write,
    err: &mut impl std::io::Write,
) -> Result<i32> {
    // `--all` selects too: alone, it is every yak, dead included (yaks-d794).
    let selecting = filter.any_set() || all;
    if ids.is_empty() && !selecting {
        // Which farm am I on? The root discovery resolved, redirects included.
        writeln!(out, "{}", farm.root().display())?;
        return Ok(0);
    }
    if !ids.is_empty() && selecting {
        writeln!(err, "error: path takes yak ids or filter flags, not both")?;
        return Ok(1);
    }
    if ids.is_empty() {
        for p in farm.paths(build_spec(farm.root(), filter)?, all)? {
            writeln!(out, "{}", p.display())?;
        }
        return Ok(0);
    }
    let mut code = 0;
    for id in ids {
        let found = match address::parse(farm.root(), id) {
            Ok(Address::Yak(y)) => farm.path_of(&y).ok_or("task"),
            Ok(a @ Address::Doc { .. }) => {
                let f = a.file(farm.root());
                if f.is_file() { Ok(f) } else { Err("document") }
            }
            Err(e) => {
                writeln!(err, "error: {e}")?;
                code = 1;
                continue;
            }
        };
        match found {
            Ok(p) => writeln!(out, "{}", p.display())?,
            Err(what) => {
                writeln!(err, "no such {what}: {id}")?;
                code = 1;
            }
        }
    }
    Ok(code)
}

/// A `wait` duration flag (`30s`, `10m`, `2h`), in the grammar `log --since`
/// uses for its relative form.
fn parse_wait_duration(flag: &str, s: &str) -> Result<std::time::Duration> {
    store::parse_duration(s)
        .and_then(|d| d.to_std().ok())
        .with_context(|| {
            format!("could not parse {flag} '{s}'; use a duration like 30s, 10m or 2h")
        })
}

/// The shared filter flags as a [`FilterSpec`] (the query tree's builder).
/// Fails on a malformed `--where`.
fn build_spec(root: &Path, f: FilterFlags) -> Result<FilterSpec> {
    // `--lint run-on` is `--run-on`; any other kind (or none) asks the lint.
    let kind = f.lint.as_deref().and_then(markdown_lint::Kind::parse);
    let lint = f
        .lint
        .as_ref()
        .filter(|_| kind != Some(markdown_lint::Kind::RunOn))
        .map(|_| {
            markdown_lint::LintFilter::new(
                kind,
                std::sync::Arc::new(lintfacts::FarmFacts::new(root)),
            )
        });
    let wheres = f
        .where_
        .iter()
        .map(|w| query::Where::parse(w).map_err(anyhow::Error::msg))
        .collect::<Result<Vec<_>>>()?;
    Ok(FilterSpec {
        wheres,
        statuses: f.status.iter().filter_map(|s| parse_status(s)).collect(),
        types: f.types,
        priorities: f.priority,
        tags: normalize_tags(&f.tag),
        herds: f.herd,
        paths: f.path.paths,
        search: f.search,
        source: f.source,
        due_only: false,
        ready_only: f.ready,
        tangled_only: f.tangled,
        needs_only: f.needs,
        run_on: f.run_on || kind == Some(markdown_lint::Kind::RunOn),
        lint,
        parent: f.parent_of,
    })
}

fn parse_status(s: &str) -> Option<Status> {
    match s.to_lowercase().as_str() {
        "hairy" => Some(Status::Hairy),
        "shaving" => Some(Status::Shaving),
        "shorn" => Some(Status::Shorn),
        "dead" => Some(Status::Dead),
        _ => None,
    }
}

// -- rendering ------------------------------------------------------------

/// Transition a single yak, printing a per-id result line. Returns `true` on
/// success (moved or already there) and `false` on failure (not found, or a
/// move the family invariant refuses), so a batch caller can process
/// every id and set the exit code once at the end.
fn transition(
    farm: &Farm,
    id: &str,
    dest: Status,
    already: &str,
    done: &str,
    actor: Option<&str>,
    change: Option<&changeline::ChangeNote>,
) -> Result<bool> {
    let (outcome, lifted) = match farm.transition_noting(id, dest, actor, change) {
        Ok(o) => o,
        Err(e)
            if e.downcast_ref::<farm::UnfinishedChildren>().is_some()
                || e.downcast_ref::<farm::FinishedParent>().is_some() =>
        {
            eprintln!("error: {e}");
            return Ok(false);
        }
        Err(e) => return Err(e),
    };
    match outcome {
        MoveOutcome::NotFound => {
            eprintln!("error: task {id} not found");
            Ok(false)
        }
        MoveOutcome::AlreadyThere => {
            println!("{id} is {already}");
            if change.is_some() {
                // The line rides on the move; one that did not happen writes
                // none, so say how to record it rather than drop it silently.
                eprintln!(
                    "warning: no change line written for {id}; record one with \
                     `yaks update {id} --note \"<line>\" --meta kind=change`"
                );
            }
            Ok(true)
        }
        MoveOutcome::Moved => {
            println!("{done} {id}");
            for a in lifted {
                println!("{done} {a} (parent of {id})");
            }
            Ok(true)
        }
    }
}

/// Transition every id in `ids`, one at a time. All ids are processed even if
/// one fails (no abort-on-first-error); if any id was not found or refused,
/// the process exits non-zero after the whole batch is handled. The ids go in
/// [`Farm::batch_order`]: a shear takes children before their parents, a
/// regrow or revive parents before their children, whatever order they were
/// given in (yaks-62f2, yaks-35a4).
fn transition_many(
    farm: &Farm,
    ids: &[String],
    dest: Status,
    already: &str,
    done: &str,
    actor: Option<&str>,
    change: Option<&changeline::ChangeNote>,
) -> Result<()> {
    let ids = farm.batch_order(ids, dest)?;
    let mut any_failed = false;
    for id in &ids {
        if !transition(farm, id, dest, already, done, actor, change)? {
            any_failed = true;
        }
    }
    if any_failed {
        std::process::exit(1);
    }
    Ok(())
}

/// Slaughter every id in `ids` (see [`Farm::slaughter`]). Like
/// [`transition_many`], the whole batch is processed; a missing id or a yak
/// refused for having open descendants exits non-zero afterwards (yaks-05da).
fn slaughter_many(farm: &Farm, ids: &[String], family: bool, actor: Option<&str>) -> Result<()> {
    let mut any_failed = false;
    for id in ids {
        match farm.slaughter(id, family, actor)? {
            SlaughterOutcome::NotFound => {
                eprintln!("error: task {id} not found");
                any_failed = true;
            }
            SlaughterOutcome::AlreadyDead => println!("{id} is already dead"),
            SlaughterOutcome::HasOpenDescendants(kids) => {
                let n = kids.len();
                let noun = if n == 1 { "descendant" } else { "descendants" };
                eprintln!(
                    "error: {id} has {n} unfinished {noun} ({}); finish or slaughter them \
                     first, use --family to slaughter them with it, or graduate them out of \
                     the family: `yaks reparent <child> --parent <other>` or `--unparent`",
                    kids.join(", ")
                );
                any_failed = true;
            }
            SlaughterOutcome::Slaughtered(moved) => {
                for m in moved {
                    println!("Slaughtered: {m}");
                }
            }
        }
    }
    if any_failed {
        std::process::exit(1);
    }
    Ok(())
}

/// Apply `edit` to a single id, printing the per-id result. Returns false only
/// when the id was not found or (never, without a `base`) conflicted, so the
/// caller can exit non-zero.
fn update_one(farm: &Farm, id: &str, edit: TaskEdit) -> Result<bool> {
    let noted = edit.note.is_some();
    match farm.update(id, edit)? {
        UpdateOutcome::NotFound => {
            eprintln!("error: task {id} not found");
            Ok(false)
        }
        UpdateOutcome::Updated => {
            // A new note's link (yaks-c5bd), so nobody builds one by hand.
            let link = noted
                .then(|| store::load_task_by_id(farm.root(), id).ok().flatten())
                .flatten()
                .and_then(|t| links::latest_note_link(id, &t.body));
            match link {
                Some(l) => println!("Updated {id}: note {l}"),
                None => println!("Updated {id}"),
            }
            Ok(true)
        }
        UpdateOutcome::NoChanges => {
            println!("No changes specified.");
            Ok(true)
        }
        // Only an edit with a `base` can conflict: a `--description` whose
        // yak was rewritten (not just noted) while the command ran.
        UpdateOutcome::Conflict => {
            eprintln!("error: task {id} changed on disk; not updated");
            Ok(false)
        }
    }
}

/// Apply the same `edit` to every id, one at a time. All ids are processed even
/// if one is missing (no abort-on-first-error); if any id was not found, the
/// process exits non-zero after the whole batch is handled. Mirrors
/// `transition_many`.
/// Run a yak's `verify:` command via the shell, streaming its output live so the
/// human/agent sees the real artifact. Returns `(passed, verdict-string)`;
/// `passed` is true iff the command exited 0.
fn run_verify_command(cmd: &str) -> std::io::Result<(bool, String)> {
    #[allow(clippy::disallowed_methods)] // a yak's `verify:` shell command
    let status = std::process::Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .status()?;
    let verdict = match status.code() {
        Some(0) => "PASS (exit 0)".to_string(),
        Some(n) => format!("FAIL (exit {n})"),
        None => "FAIL (terminated by signal)".to_string(),
    };
    Ok((status.success(), verdict))
}

/// The `--meta key=value` arguments of `update`, split and checked: each needs
/// a `=` and a key that is a valid metadata key, and any needs a note to
/// attach to. Values may contain `=`.
/// Warn when a recorded `branch:` sits under the farm branch's name (`yaks/...`
/// beside a farm branch `yaks`): git cannot hold both refs, so that branch can
/// never have been pushed, and nobody can fetch what the note names.
fn warn_branch_under_farm(meta: &[(String, String)], root: &std::path::Path) {
    let Some(farm) = store::farm_branch(root) else {
        return;
    };
    let prefix = format!("{farm}/");
    for (k, v) in meta {
        if k == "branch" && v.starts_with(&prefix) {
            eprintln!(
                "warning: branch `{v}` is under `{prefix}`, which the farm branch `{farm}` blocks (git cannot have both refs), so it cannot be pushed; use another prefix, e.g. `work/...`"
            );
        }
    }
}

/// `update --commit <rev>` (yaks-f009): the full sha `rev` names in the code
/// checkout, for the note's `commit:` field. Refuses without a note, beside
/// `--meta commit=...`, with no code checkout, for a rev that does not resolve,
/// and for a commit the remote lacks as last fetched (yaks-ab81: runners lost
/// work to checkpoints that were never pushed). With no remote at all there is
/// nothing to have pushed to, so it only warns.
fn resolve_commit_arg(
    farm_root: &std::path::Path,
    rev: &str,
    has_note: bool,
    meta: &[(String, String)],
) -> Result<String> {
    if !has_note {
        anyhow::bail!(
            "--commit needs a note to attach to (give --note, --note-file or `--note -`)"
        );
    }
    if meta.iter().any(|(k, _)| k == "commit") {
        anyhow::bail!("--commit and `--meta commit=...` both set `commit`; use one");
    }
    let cwd = env::current_dir()?;
    let Some(code) = links::code_base(farm_root, Some(&cwd)) else {
        anyhow::bail!("--commit: no code checkout to read {rev} from (run from one)");
    };
    let Some(full) = gitrepo::commit_of(&code, rev) else {
        anyhow::bail!("--commit: {rev:?} is not a commit in {}", code.display());
    };
    let short = &full[..7];
    let branch = gitrepo::current_branch(&code);
    match gitrepo::pushed(&code, branch.as_deref(), &full) {
        gitrepo::Pushed::Yes(_) => {}
        gitrepo::Pushed::NoRemote => eprintln!(
            "warning: {short} cannot be on a remote: {} has none; nobody on another machine can fetch it",
            code.display()
        ),
        gitrepo::Pushed::No(remote) => {
            let push = match &branch {
                Some(b) => format!("git push {remote} {b}"),
                None => format!("git push {remote} HEAD:refs/heads/<branch>"),
            };
            anyhow::bail!(
                "--commit: {short} is on no branch of {remote} as last fetched; push it first \
                 (`{push}`; `git fetch {remote}` if it was pushed from elsewhere), then record it"
            );
        }
    }
    Ok(full)
}

fn parse_meta_args(args: &[String], has_note: bool) -> Result<Vec<(String, String)>> {
    if !args.is_empty() && !has_note {
        anyhow::bail!("--meta needs a note to attach to (give --note, --note-file or `--note -`)");
    }
    args.iter()
        .map(|a| {
            let Some((k, v)) = a.split_once('=') else {
                anyhow::bail!("--meta {a:?}: expected key=value");
            };
            if !store::is_meta_key(k) {
                anyhow::bail!("--meta {a:?}: {k:?} is not a valid key (letters, digits, `_` and `-`; not starting with a digit or `-`)");
            }
            Ok((k.to_string(), v.to_string()))
        })
        .collect()
}

/// `--set key=value` and `--unset key` as field edits, in that order. A key
/// must be a plain YAML key and not one [`model::BUILT_IN_KEYS`] names.
fn parse_field_args(set: &[String], unset: &[String]) -> Result<Vec<(String, fields::Value)>> {
    let check = |flag: &str, k: &str| -> Result<()> {
        if !store::is_meta_key(k) {
            anyhow::bail!(
                "{flag} {k:?}: not a valid field name (letters, digits, `_` and `-`; not starting with a digit or `-`)"
            );
        }
        if model::BUILT_IN_KEYS.contains(&k) {
            anyhow::bail!("{flag} {k:?}: a built-in field; use its own flag (see `--help`)");
        }
        Ok(())
    };
    let mut out = Vec::new();
    for a in set {
        let Some((k, v)) = a.split_once('=') else {
            anyhow::bail!("--set {a:?}: expected key=value");
        };
        check("--set", k)?;
        out.push((k.to_string(), fields::Value::from_cli(v)));
    }
    for k in unset {
        check("--unset", k)?;
        out.push((k.clone(), fields::Value::Null));
    }
    Ok(out)
}

/// `--due`, `--every` and `--wake` as field edits; an empty string clears the field.
/// An unreadable value is refused here, before anything is written.
fn due_every_fields(
    due: Option<String>,
    every: Option<String>,
    wake: Option<String>,
    zone: zone::Zone,
) -> Result<Vec<(String, fields::Value)>> {
    let mut out = Vec::new();
    for (flag, key, text) in [
        ("--due", recur::DUE, due),
        ("--every", recur::EVERY, every),
        ("--wake", recur::WAKE, wake),
    ] {
        let Some(text) = text else { continue };
        // A deadline may be typed relative (`+2d`, counted from today on the
        // farm's calendar); it is stored as a date.
        let text = match key {
            recur::DUE if !text.trim().is_empty() => recur::resolve_due(&text, zone.today())
                .map_err(|why| anyhow::anyhow!("{flag}: {why}"))?,
            _ => text,
        };
        let value = fields::Value::from_cli(&text);
        if let Some(why) = recur::field_problem(key, &value) {
            anyhow::bail!("{flag} {text:?}: {why}");
        }
        out.push((key.to_string(), value));
    }
    Ok(out)
}

/// `regrow-due`'s report, one line per yak, and what it held back.
fn render_regrow_due(r: &recur::Report, dry_run: bool) -> String {
    let mut out = String::new();
    if r.regrew.is_empty() && r.held.is_empty() {
        return "Nothing to regrow.\n".into();
    }
    let verb = if dry_run { "Would regrow" } else { "Regrown" };
    for g in &r.regrew {
        for a in &g.reopened {
            out.push_str(&format!("{verb}: {a} (parent of {})\n", g.id));
        }
        let skipped = match g.plan.skipped {
            0 => String::new(),
            n => format!(", {n} skipped"),
        };
        let waits = match &g.awaiting {
            Some(a) if a.already => format!("; already awaiting {}", a.who),
            Some(a) => format!("; awaiting {}", a.who),
            None => String::new(),
        };
        out.push_str(&format!(
            "{verb}: {}  {} (for {}{skipped}; due {}{waits})\n",
            g.id,
            g.title,
            g.plan.occurrence.render(),
            g.plan.due.render()
        ));
    }
    for (id, why) in &r.held {
        out.push_str(&format!("Held: {id}: {why}\n"));
    }
    if dry_run && !r.regrew.is_empty() {
        out.push_str("(dry run \u{2014} nothing written; re-run without --dry-run to apply)\n");
    }
    out
}

/// One tag of `yaks tags`: in the vocabulary or only in use, and how many
/// yaks, doks, session notes and sources carry it.
struct TagUse {
    tag: String,
    description: String,
    known: bool,
    counts: [usize; 4],
}

/// The vocabulary in its order, then the tags in use that it lacks, most used
/// first. A farm with no vocabulary lists every tag in use as unlisted.
fn tag_usage(farm: &Farm) -> Result<Vec<TagUse>> {
    let mut rows: Vec<TagUse> = schemas::vocabulary(farm.root())
        .into_iter()
        .map(|(tag, description)| TagUse {
            tag,
            description,
            known: true,
            counts: [0; 4],
        })
        .collect();
    let mut bump = |tag: &str, col: usize| match rows.iter_mut().find(|r| r.tag == tag) {
        Some(r) => r.counts[col] += 1,
        None => {
            let mut counts = [0; 4];
            counts[col] = 1;
            rows.push(TagUse {
                tag: tag.to_string(),
                description: String::new(),
                known: false,
                counts,
            });
        }
    };
    for t in store::load(farm.root(), &farm::EVERY)? {
        for tag in normalize_tags(&t.tags) {
            bump(&tag, 0);
        }
    }
    for (kind, d) in kinds::documents(farm.root())? {
        let col = match kind.name {
            "session" => 2,
            "source" => 3,
            _ => 1,
        };
        for tag in normalize_tags(d.tags()) {
            bump(&tag, col);
        }
    }
    let known = rows.iter().filter(|r| r.known).count();
    rows[known..].sort_by(|a, b| {
        let n = |r: &TagUse| r.counts.iter().sum::<usize>();
        n(b).cmp(&n(a)).then_with(|| a.tag.cmp(&b.tag))
    });
    Ok(rows)
}

fn render_tags(rows: &[TagUse]) -> String {
    if rows.is_empty() {
        return "No tags yet: add schemas/tags.md (a `tags:` map of tag to description).\n".into();
    }
    let w = rows
        .iter()
        .map(|r| r.tag.chars().count())
        .max()
        .unwrap_or(0);
    let mut out = String::new();
    let mut shown_unlisted = false;
    for r in rows {
        if !r.known && !shown_unlisted {
            shown_unlisted = true;
            out.push_str("\nIn use, not in the vocabulary:\n");
        }
        let parts: Vec<String> = ["yak", "dok", "session", "source"]
            .iter()
            .zip(r.counts)
            .filter(|(_, n)| *n > 0)
            .map(|(k, n)| format!("{n} {k}{}", if n == 1 { "" } else { "s" }))
            .collect();
        let uses = if parts.is_empty() {
            "unused".to_string()
        } else {
            parts.join(", ")
        };
        let what = if r.description.is_empty() {
            uses
        } else {
            format!("{}  ({uses})", r.description)
        };
        out.push_str(&format!("{:w$}  {what}\n", r.tag));
    }
    out
}

/// Warn on stderr for each of `tags` (raw flag values) that the farm's known
/// tags (`schemas/tags.md`) do not list. Advice only: the write goes ahead, and
/// a farm with no known tags says nothing (yaks-bcd7).
fn warn_unknown_tags(root: &Path, tags: &[String]) {
    for w in schemas::unknown_tag_warnings(root, &normalize_tags(tags)) {
        eprintln!("warning: {w}");
    }
}

/// The flags `update` takes for yaks, by name (the document flags are
/// [`DocEditArgs`]).
struct YakEditArgs {
    title: Option<String>,
    kind: Option<String>,
    priority: Option<u8>,
    description: Option<String>,
    description_file: Option<String>,
    add_tag: Vec<String>,
    remove_tag: Vec<String>,
    source: Option<String>,
    add_pr: Vec<String>,
    remove_pr: Vec<String>,
    verify: Option<String>,
    due: Option<String>,
    every: Option<String>,
    wake: Option<String>,
    set: Vec<String>,
    unset: Vec<String>,
    note: Option<String>,
    note_file: Option<String>,
    meta: Vec<String>,
    commit: Option<String>,
}

/// `update <id-or-dok> --fix-links` with nothing to write (yaks-33ef): the
/// lint's one-answer fixes applied in place to what is stored. Says what it
/// fixed; `false` when the yak or dok does not exist.
fn fix_stored_one(farm: &Farm, a: &Address, all_notes: bool) -> Result<bool> {
    let label = a.label();
    let done = match a.yak() {
        Some(id) => farm.fix_stored_yak(id, all_notes)?,
        None => farm.fix_stored_dok(label, all_notes)?,
    };
    let Some(done) = done else {
        eprintln!("error: {} {label} not found", a.kind().name);
        return Ok(false);
    };
    let left = match done.left {
        0 => String::new(),
        n => format!("; left {n} for you (an enumeration or run-on lines)"),
    };
    if done.fixed == 0 {
        println!("nothing to fix in {label}{left}");
    } else {
        println!("Fixed {} in {label}{left}", done.fixed);
    }
    if let Some(h) = done.hash {
        println!("hash: {h}");
    }
    Ok(true)
}

/// `update <id>...`: the same edit applied to each yak.
fn update_yaks(farm: &Farm, ids: &[String], a: YakEditArgs, zone: zone::Zone) -> Result<()> {
    let YakEditArgs {
        title,
        kind,
        priority,
        description,
        description_file,
        add_tag,
        remove_tag,
        source,
        add_pr,
        remove_pr,
        verify,
        due,
        every,
        wake,
        set,
        unset,
        note,
        note_file,
        meta,
        commit,
    } = a;
    warn_unknown_tags(farm.root(), &add_tag);
    // The sugar flags go first, so a later `--set due=...` wins.
    let mut fields = due_every_fields(due, every, wake, zone)?;
    fields.extend(parse_field_args(&set, &unset)?);
    let mut stdin = StdinText::real();
    let description = resolve_text("--description", description, description_file, &mut stdin)?;
    let note = resolve_text("--note", note, note_file, &mut stdin)?;
    let mut meta = parse_meta_args(&meta, note.is_some())?;
    warn_branch_under_farm(&meta, farm.root());
    if let Some(rev) = &commit {
        let full = resolve_commit_arg(farm.root(), rev, note.is_some(), &meta)?;
        meta.push(("commit".to_string(), full));
    }
    let actor = note.as_ref().and_then(|_| actor::resolve(None));
    let edit = TaskEdit {
        title,
        kind,
        priority,
        description,
        // `update_many` gives each yak's description edit its own
        // base: the new text replaces the description, the notes stay.
        base: None,
        add_tags: add_tag,
        remove_tags: remove_tag,
        source,
        add_prs: add_pr,
        remove_prs: remove_pr,
        verify,
        fields,
        note,
        meta,
        actor,
    };
    update_many(farm, ids, edit)
}

fn update_many(farm: &Farm, ids: &[String], edit: TaskEdit) -> Result<()> {
    let mut any_failed = false;
    for id in ids {
        let mut edit = edit.clone();
        // A description replaces the description only: each yak keeps its own
        // notes (`store::with_description`, as the TUI does). The body it was
        // read as is the edit's `base`, so a note appended meanwhile is kept
        // too, and a rewrite is refused rather than overwritten.
        if let (Some(text), None) = (&edit.description, &edit.base) {
            if let Some(task) = store::load_task_by_id(farm.root(), id)? {
                edit.description = Some(store::with_description(&task.body, text));
                edit.base = Some(task.doc.body);
            }
        }
        if !update_one(farm, id, edit)? {
            any_failed = true;
        }
    }
    if any_failed {
        std::process::exit(1);
    }
    Ok(())
}

/// Reparent a single id, printing the per-id result. Returns false on any
/// reparent error (not found, cycle, already-a-child, ...) so the caller can
/// exit non-zero, matching the single-id command's behavior.
fn reparent_one(farm: &Farm, id: &str, new_parent: Option<String>) -> Result<bool> {
    match farm.reparent(id, new_parent)? {
        Reparent::Error(msg) => {
            eprintln!("error: {msg}");
            Ok(false)
        }
        Reparent::Done { new_parent: None } => {
            println!("Promoted {id} to top-level");
            Ok(true)
        }
        Reparent::Done {
            new_parent: Some(p),
        } => {
            println!("Reparented {id} under {p}");
            Ok(true)
        }
    }
}

/// Reparent every id to the same destination, one at a time. All ids are
/// processed even if one fails; if any failed, the process exits non-zero after
/// the whole batch is handled. Mirrors `transition_many`.
fn reparent_many(farm: &Farm, ids: &[String], new_parent: Option<String>) -> Result<()> {
    let mut any_failed = false;
    for id in ids {
        if !reparent_one(farm, id, new_parent.clone())? {
            any_failed = true;
        }
    }
    if any_failed {
        std::process::exit(1);
    }
    Ok(())
}

/// Queue the canned request `kind` (plus `note`) on each id, as `request
/// --kind` does, printing one line per id. A yak awaiting a human is skipped
/// and reported, not failed; an unknown id fails the run (exit 1) after the
/// rest are done, like `update_many`.
fn request_many(
    farm: &Farm,
    ids: &[String],
    kind: store::RequestKind,
    note: Option<&str>,
) -> Result<()> {
    let actor = actor::resolve(None);
    let mut skipped = Vec::new();
    let mut any_failed = false;
    for id in ids {
        let text = store::compose_request(id, Some(kind), note);
        match farm.request(id, actor.as_deref(), text.as_deref())? {
            farm::Request::NotFound => {
                eprintln!("error: task {id} not found");
                any_failed = true;
            }
            farm::Request::AwaitingHuman(_) => skipped.push(id.as_str()),
            farm::Request::Requested(_) => {
                println!("Requested {id}: {} (needs agent)", kind.as_str())
            }
        }
    }
    if !skipped.is_empty() {
        println!(
            "skipped {} awaiting a human (answer instead): {}",
            skipped.len(),
            skipped.join(", ")
        );
    }
    if any_failed {
        std::process::exit(1);
    }
    Ok(())
}

/// Human-readable one-line summary of the field edit, reparent and/or request
/// a bulk run would apply. Used in both the dry-run preview and the commit log
/// line.
#[allow(clippy::too_many_arguments)]
fn describe_bulk_mutation(
    add_tag: &[String],
    remove_tag: &[String],
    set_priority: Option<u8>,
    set_type: Option<&str>,
    reparent: Option<&str>,
    unparent: bool,
    request: Option<store::RequestKind>,
    note: Option<&str>,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !add_tag.is_empty() {
        parts.push(format!("add tags [{}]", add_tag.join(", ")));
    }
    if !remove_tag.is_empty() {
        parts.push(format!("remove tags [{}]", remove_tag.join(", ")));
    }
    if let Some(p) = set_priority {
        parts.push(format!("set priority {p}"));
    }
    if let Some(t) = set_type {
        parts.push(format!("set type {t}"));
    }
    if unparent {
        parts.push("reparent to top-level".to_string());
    } else if let Some(id) = reparent {
        parts.push(format!("reparent under {id}"));
    }
    if let Some(k) = request {
        match note {
            Some(n) => parts.push(format!("request {} (note: {n:?})", k.as_str())),
            None => parts.push(format!("request {}", k.as_str())),
        }
    }
    parts.join("; ")
}

/// `set k=v; unset k` for a dry run's mutation line.
fn describe_field_edits(fields: &[(String, fields::Value)]) -> String {
    fields
        .iter()
        .map(|(k, v)| match v {
            fields::Value::Null => format!("unset {k}"),
            v => format!("set {k}={}", v.to_json()),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The field edits `bulk --kind dok` makes.
struct BulkDocEdit {
    add_tag: Vec<String>,
    remove_tag: Vec<String>,
    set_type: Option<String>,
    set: Vec<String>,
    unset: Vec<String>,
}

/// `bulk` on documents: the filter flags as the one query over the doks,
/// then each match's fields edited through `dok set`'s path (dry run unless
/// `commit`).
fn bulk_docs(
    farm: &Farm,
    kind: query::Kind,
    filter: FilterFlags,
    edit: BulkDocEdit,
    yak_only_flags: bool,
    commit: bool,
) -> Result<()> {
    if kind != query::Kind::Dok {
        anyhow::bail!(
            "bulk edits yaks and doks; {}s' frontmatter is yaks' to write",
            kind.name()
        );
    }
    if yak_only_flags {
        anyhow::bail!(
            "--set-priority, --reparent, --unparent and --request are yak edits; drop them or --kind"
        );
    }
    let mut fields = parse_dok_fields(&edit.set, &edit.unset)?;
    if let Some(t) = &edit.set_type {
        fields.push(("type".into(), fields::Value::Plain(t.clone())));
    }
    if fields.is_empty() && edit.add_tag.is_empty() && edit.remove_tag.is_empty() {
        anyhow::bail!(
            "bulk requires at least one mutation flag (--add-tag/--remove-tag/--set-type/--set/--unset)"
        );
    }
    let spec = build_spec(farm.root(), filter)?;
    let docs = query_docs(farm, &spec, &[kind], true, None)?;
    if docs.is_empty() {
        println!("No doks matched the filter; nothing to do.");
        return Ok(());
    }
    let mut parts = Vec::new();
    if !edit.add_tag.is_empty() {
        parts.push(format!("add tags [{}]", edit.add_tag.join(", ")));
    }
    if !edit.remove_tag.is_empty() {
        parts.push(format!("remove tags [{}]", edit.remove_tag.join(", ")));
    }
    if !fields.is_empty() {
        parts.push(describe_field_edits(&fields));
    }
    let mutation = parts.join("; ");
    if !commit {
        println!("would update {} doks:", docs.len());
        for d in &docs {
            println!("  {}  {}", d.dok.path, d.dok.title());
        }
        println!("mutation: {mutation}");
        println!("(dry run — pass --yes to apply)");
        return Ok(());
    }
    println!("updating {} doks: {mutation}", docs.len());
    let _mechanical = autocommit::mechanical("bulk");
    for d in &docs {
        let mut mine = fields.clone();
        if !edit.add_tag.is_empty() || !edit.remove_tag.is_empty() {
            let mut tags = d.dok.tags();
            for t in &edit.add_tag {
                if !tags.contains(t) {
                    tags.push(t.clone());
                }
            }
            tags.retain(|t| !edit.remove_tag.contains(t));
            let v = if tags.is_empty() {
                fields::Value::Null
            } else {
                fields::Value::List(tags.into_iter().map(fields::Value::Plain).collect())
            };
            mine.push(("tags".into(), v));
        }
        match farm.dok_set(&d.dok.path, &mine, None, None, None, None)? {
            Some(done) if done.changed => println!("Updated {}", d.dok.path),
            Some(_) => println!("No changes to {}", d.dok.path),
            None => println!("error: no dok {}", d.dok.path),
        }
    }
    Ok(())
}

/// Which side of the `needs` hand-off `inbox --for` keeps.
#[derive(Clone, Copy, clap::ValueEnum)]
enum Audience {
    /// Open questions (`needs: human`).
    Human,
    /// Awaiting pickup (`needs: agent`): answered or requested.
    Agent,
}

/// The rows of `rows` awaiting a human and awaiting an agent, as `audience`
/// keeps them.
fn split_inbox(rows: &[Task], audience: Option<Audience>) -> (Vec<&Task>, Vec<&Task>) {
    let human = rows
        .iter()
        .filter(|t| t.awaiting_human() && !matches!(audience, Some(Audience::Agent)))
        .collect();
    let agent = rows
        .iter()
        .filter(|t| t.awaiting_agent() && !matches!(audience, Some(Audience::Human)))
        .collect();
    (human, agent)
}

/// What `inbox` prints when `audience` has nothing waiting.
fn inbox_empty(audience: Option<Audience>) -> &'static str {
    match audience {
        Some(Audience::Human) => "Inbox empty: nothing awaiting a human.",
        Some(Audience::Agent) => "Inbox empty: nothing awaiting an agent.",
        None => "Inbox empty: nothing awaiting a human or an agent.",
    }
}

/// The two text sections of an inbox, "awaiting a human" and "awaiting an
/// agent" (each agent row marked `answered` or `requested`); a section with
/// no rows is left out.
fn print_inbox_sections(human: &[&Task], agent: &[&Task], zone: zone::Zone) {
    for (title, section) in [
        ("Awaiting a human:", human),
        ("Awaiting an agent (`yaks pickup <id>`):", agent),
    ] {
        if section.is_empty() {
            continue;
        }
        println!("{title}");
        // An agent row's `answered`/`requested` mark is its agent badge.
        let cols: Vec<columns::Columns> = section
            .iter()
            .map(|t| {
                let c = yak_columns(t, zone);
                if store::is_replied(t) {
                    c.badge(columns::Badge::Note("\u{21a9} replied".into()))
                } else {
                    c
                }
            })
            .collect();
        print_columns(&cols);
    }
}

/// `inbox` output: a flat JSON array (each yak with `needs`, `replied` and
/// `why`), or the two text sections.
fn render_inbox(
    farm: &Farm,
    rows: &[Task],
    audience: Option<Audience>,
    json: bool,
    zone: zone::Zone,
) -> Result<()> {
    let (human, agent) = split_inbox(rows, audience);
    if json {
        let kept: Vec<&Task> = human.iter().chain(agent.iter()).copied().collect();
        json::print(&stamped(farm, json::inbox_array(&kept, zone)))?;
        return Ok(());
    }
    if human.is_empty() && agent.is_empty() {
        println!("{}", inbox_empty(audience));
    }
    print_inbox_sections(&human, &agent, zone);
    Ok(())
}

/// `yaks inbox --farm <dir>... | --all-farms`: the inbox of each farm, the
/// filter flags applied in each. A directory with no farm and a farm that
/// cannot be read are warnings on stderr; a bad filter is an error.
fn run_inbox_farms(
    dirs: &[PathBuf],
    all_farms: bool,
    filter: &FilterFlags,
    audience: Option<Audience>,
    json: bool,
) -> Result<()> {
    let farms = if all_farms {
        farms::Farms::on_machine()
    } else {
        let (farms, missed) = farms::Farms::resolve(dirs);
        for d in missed {
            eprintln!("warning: no farm for {}", d.display());
        }
        farms
    };
    let mut out: Vec<serde_json::Value> = Vec::new();
    let mut shown = false;
    for info in &farms {
        let farm = match info.open() {
            Ok(f) => f,
            Err(e) => {
                eprintln!("warning: farm {} ({}): {e}", info.name, info.root.display());
                continue;
            }
        };
        let spec = build_spec(farm.root(), filter.clone())?;
        let rows = match farm.inbox(spec) {
            Ok(r) => r,
            Err(e) => {
                eprintln!(
                    "warning: farm {} ({}): {e:#}",
                    info.name,
                    info.root.display()
                );
                continue;
            }
        };
        let zone = farm.zone();
        let (human, agent) = split_inbox(&rows, audience);
        if human.is_empty() && agent.is_empty() {
            continue;
        }
        if json {
            let kept: Vec<&Task> = human.iter().chain(agent.iter()).copied().collect();
            let mut array = stamped(&farm, json::inbox_array(&kept, zone));
            for row in array.as_array_mut().into_iter().flatten() {
                if let Some(m) = row.as_object_mut() {
                    m.insert("farm".into(), serde_json::json!(info.name));
                    m.insert("farm_path".into(), serde_json::json!(info.root));
                    m.insert("checkout".into(), serde_json::json!(info.checkout));
                }
            }
            out.extend(array.as_array().cloned().unwrap_or_default());
        } else {
            if shown {
                println!();
            }
            shown = true;
            match &info.checkout {
                Some(c) => println!("{} ({})", info.name, c.display()),
                None => println!("{} (no checkout; farm {})", info.name, info.root.display()),
            }
            print_inbox_sections(&human, &agent, zone);
        }
    }
    if json {
        json::print(&serde_json::Value::Array(out))?;
    } else if !shown {
        println!("{}", inbox_empty(audience));
    }
    Ok(())
}

/// The saved or built-in view `name` names (`yaks view list`), from the file
/// the TUI shares.
fn named_view(farm: &Path, name: &str) -> Result<views::View> {
    views::adopt_legacy_config(farm);
    let all = views::load_views(farm);
    match views::find(&all, name) {
        Some(i) => Ok(all.into_iter().nth(i).expect("find returns an index")),
        None => anyhow::bail!("no such view: {name} (`yaks view list` names them)"),
    }
}

/// `yaks view list|show|save|rm`: the views the TUI's tabs and picker keep
/// ([`views`]), read and written through the one store.
fn run_view(farm: &Path, action: ViewAction) -> Result<()> {
    use unicode_width::UnicodeWidthStr;
    views::adopt_legacy_config(farm);
    let write = |all: &[views::View]| {
        views::save_views(farm, all)
            .with_context(|| format!("writing {}", views::views_path(farm).display()))
    };
    match action {
        ViewAction::List { json } => {
            let all = views::load_views(farm);
            if json {
                let rows: Vec<_> = all.iter().map(views::describe).collect();
                return json::print(&serde_json::Value::Array(rows));
            }
            let width = all.iter().map(|v| v.name.width()).max().unwrap_or(0);
            for v in &all {
                let (flags, _) = views::as_flags(v);
                let kind = match (v.builtin, v.pinned) {
                    (true, true) => "built-in, tab",
                    (true, false) => "built-in",
                    (false, true) => "saved, tab",
                    (false, false) => "saved",
                };
                let pad = " ".repeat(width - v.name.width());
                let line = format!("{}{pad}  {kind:<13}  {flags}", v.name);
                println!("{}", line.trim_end());
            }
        }
        ViewAction::Show { name, json } => {
            let v = named_view(farm, &name)?;
            if json {
                return json::print(&views::describe(&v));
            }
            let (flags, notes) = views::as_flags(&v);
            let sort = v.lens.sort;
            let dir = if sort.dir == lens::SortDir::Asc {
                "asc"
            } else {
                "desc"
            };
            println!("name:    {}", v.name);
            println!("key:     {}", v.key);
            println!("kind:    {}", if v.builtin { "built-in" } else { "saved" });
            println!("tab:     {}", if v.pinned { "yes" } else { "no" });
            println!("scope:   {}", v.lens.scope.as_str());
            println!("arrange: {}", v.lens.arrange.name());
            if v.lens.takes_family() {
                println!("family:  {}", v.lens.family.as_str());
            }
            println!("sort:    {} {dir}", sort.key.as_str());
            println!("flags:   {flags}");
            for n in notes {
                println!("note:    {n}");
            }
        }
        ViewAction::Save {
            name,
            filter,
            shape,
            arrange,
            all,
            pin,
        } => {
            let ShapeFlags { kind, due, sort } = shape;
            let kinds = parse_kinds(&kind)?;
            let scope = views::scope_of(&kinds).ok_or_else(|| {
                anyhow::anyhow!(
                    "a view lists yaks, every kind, or the documents: --kind dok --kind session --kind source"
                )
            })?;
            if filter.lint.is_some() {
                anyhow::bail!("a saved view cannot keep --lint (it asks the code checkout)");
            }
            let mut spec = build_spec(farm, filter)?;
            spec.due_only = due;
            if all && !spec.statuses.is_empty() {
                anyhow::bail!("--all is every status; drop --status");
            }
            if all {
                spec.statuses = Status::ALL.to_vec();
            }
            let arrangement = arrange.arrange()?;
            if due && (arrangement != lens::Arrange::Flat || kinds != [query::Kind::Yak]) {
                anyhow::bail!(
                    "--due is its own order and lists yaks; drop --tree, --group and --kind"
                );
            }
            let sort = match sort {
                Some(k) => lens::Sort::by(k),
                None if due => lens::Sort::of(lens::SortKey::Due, lens::SortDir::Asc),
                None => lens::Sort::LIST,
            };
            let lens = lens::Lens::new(scope, arrangement, sort)
                .with_family(arrange.family.unwrap_or(lens::FamilyScope::DEFAULT));
            let mut all = views::load_views(farm);
            let existed = views::find(&all, &name).is_some_and(|i| !all[i].builtin);
            let at = views::upsert(&mut all, &name, spec, lens, pin).map_err(anyhow::Error::msg)?;
            write(&all)?;
            let v = &all[at];
            println!(
                "{} view {}{}",
                if existed { "replaced" } else { "saved" },
                v.name,
                if v.pinned { " (tab)" } else { "" }
            );
        }
        ViewAction::Rm { name } => {
            let mut all = views::load_views(farm);
            let gone = views::remove(&mut all, &name).map_err(anyhow::Error::msg)?;
            write(&all)?;
            println!("removed view {}", gone.name);
        }
    }
    Ok(())
}

/// `yaks index status|rebuild|clear`.
fn run_index(farm: &Path, action: IndexAction) -> Result<()> {
    let dir = index::dir_of(farm);
    let clear = || -> Result<()> {
        // Only a directory that is an index is deleted.
        if dir.join("meta.json").is_file() {
            std::fs::remove_dir_all(&dir).with_context(|| format!("removing {}", dir.display()))?;
        }
        Ok(())
    };
    match action {
        IndexAction::Status { json } => {
            let exists = index::exists(farm);
            let status = if exists {
                index::Index::open(farm).and_then(|i| i.status()).ok()
            } else {
                None
            };
            let enabled = index::lookup::enabled();
            if json {
                json::print(&serde_json::json!({
                    "path": dir.display().to_string(),
                    "exists": exists,
                    "enabled": enabled,
                    "documents": status.as_ref().map_or(0, |s| s.documents),
                    "bytes": status.as_ref().map_or(0, |s| s.bytes),
                    "version": status.as_ref().map(|s| s.version),
                    "commit": status.as_ref().and_then(|s| s.last_commit.clone()),
                }))?;
                return Ok(());
            }
            println!("path:       {}", dir.display());
            match &status {
                Some(s) => {
                    println!("documents:  {}", s.documents);
                    println!("size:       {} bytes", s.bytes);
                    println!("version:    {}", s.version);
                    println!("commit:     {}", s.last_commit.as_deref().unwrap_or("-"));
                }
                None if exists => println!("state:      unreadable (`yaks index rebuild`)"),
                None => println!("state:      not built yet (the first search builds it)"),
            }
            if !enabled {
                println!("disabled:   YAKS_NO_INDEX is set; commands scan the farm");
            }
        }
        IndexAction::Clear => {
            clear()?;
            println!("cleared {}", dir.display());
        }
        IndexAction::Rebuild => {
            clear()?;
            let mut i = index::Index::open(farm)?;
            let r = i.refresh()?;
            let s = i.status()?;
            println!(
                "rebuilt {}: {} documents ({} bytes)",
                dir.display(),
                r.indexed,
                s.bytes
            );
        }
    }
    Ok(())
}

/// The modified time of every markdown file of the farm, seconds, by
/// farm-relative path ([`index::lookup::times`]).
type Times = std::collections::HashMap<String, i64>;

/// The files `text` (a `--search` or `find` query) can match, from the
/// index; `None` (read every file) when there is no text, no usable index or
/// `YAKS_NO_INDEX=1`. Only the compiled query's text clause is used
/// ([`query::Node::text`]): the shorthand scopes (`status:`, `tag:`) are
/// field tests, which the evaluator decides on the files it reads.
fn narrow_for(farm: &Farm, text: Option<&str>) -> Option<index::lookup::Narrow> {
    let node = query::text(text?, false);
    index::lookup::text(farm.root(), node.text()?)
}

/// `v` with `modified` (RFC 3339, UTC) set from the file at `path`; without
/// times, or for a file with none, unchanged.
fn with_modified(mut v: serde_json::Value, times: Option<&Times>, path: &str) -> serde_json::Value {
    let at = times.and_then(|t| t.get(path)).and_then(|s| {
        chrono::DateTime::from_timestamp(*s, 0).map(|d| d.format("%Y-%m-%dT%H:%M:%SZ").to_string())
    });
    if let (serde_json::Value::Object(m), Some(at)) = (&mut v, at) {
        stamp_modified(m, at);
    }
    v
}

/// Set `modified` on a JSON document, and on a yak its old `updated` too:
/// schema 11 retired the `updated:` field, and for one release `updated`
/// stays in a yak's JSON with the modified time in it (contract 3).
fn stamp_modified(m: &mut serde_json::Map<String, serde_json::Value>, at: String) {
    if m.get("kind").and_then(|k| k.as_str()) == Some("yak") {
        m.insert("updated".into(), at.clone().into());
    }
    m.insert("modified".into(), at.into());
}

/// `v` with `modified` on every yak object in it (any depth: `tick`'s sections
/// hold yaks), so a yak is the same wherever a command prints it.
fn stamped(farm: &Farm, mut v: serde_json::Value) -> serde_json::Value {
    fn walk(v: &mut serde_json::Value, times: &Times) {
        match v {
            serde_json::Value::Array(a) => a.iter_mut().for_each(|x| walk(x, times)),
            serde_json::Value::Object(m) => {
                let yak = m.get("kind").and_then(|k| k.as_str()) == Some("yak");
                if let (true, Some(p)) = (yak, m.get("path").and_then(|p| p.as_str())) {
                    let at = times
                        .get(p)
                        .and_then(|s| chrono::DateTime::from_timestamp(*s, 0));
                    if let Some(at) = at {
                        let at = at.format("%Y-%m-%dT%H:%M:%SZ").to_string();
                        stamp_modified(m, at);
                    }
                } else {
                    m.values_mut().for_each(|x| walk(x, times));
                }
            }
            _ => {}
        }
    }
    walk(&mut v, &index::lookup::times(farm.root()));
    v
}

/// The documents `rows` as `--json` rows: each as [`json::dok_value`] has it,
/// with its `modified` time.
fn dok_rows_json(farm: &Farm, rows: &[&doks::Dok]) -> serde_json::Value {
    let times = index::lookup::times(farm.root());
    serde_json::Value::Array(
        rows.iter()
            .map(|d| with_modified(json::dok_value(d, false), Some(&times), &d.path))
            .collect(),
    )
}

/// The yaks and (separately) the documents in `key` order, through the
/// lens's comparators ([`lens::compare`]): `times` gives the modified
/// times, `text` (a search) the match rank.
fn sort_by(
    rows: Vec<Task>,
    docs: Vec<query::Doc>,
    sort: lens::Sort,
    times: Option<&Times>,
    text: Option<&query::Node>,
    zone: zone::Zone,
) -> (Vec<Task>, Vec<query::Doc>) {
    let at = |p: &str| times.and_then(|t| t.get(p).copied());
    let rank = |s: &dyn query::Subject| text.map(|n| query::rank(n, s));
    let rows = lens::sorted(rows, sort, |t| {
        lens::Facts::yak(t, zone)
            .modified(at(&query::yak_path(&t.id)))
            .rank(rank(t))
    });
    let docs = lens::sorted(docs, sort, |d| {
        lens::Facts::query_doc(d)
            .modified(at(&d.dok.path))
            .rank(rank(d))
    });
    (rows, docs)
}

/// `--kind` values as kinds; none given is yaks alone.
fn parse_kinds(names: &[String]) -> Result<Vec<query::Kind>> {
    if names.is_empty() {
        return Ok(vec![query::Kind::Yak]);
    }
    let mut out = Vec::new();
    for n in names.iter().flat_map(|n| n.split(',')) {
        let k = query::Kind::parse(n)
            .ok_or_else(|| anyhow::anyhow!("--kind {n:?}: expected yak, dok, session or source"))?;
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out.sort();
    Ok(out)
}

/// The documents of `kinds` (yaks excepted) that `spec` keeps, in kind
/// then path order.
fn query_docs(
    farm: &Farm,
    spec: &FilterSpec,
    kinds: &[query::Kind],
    include_dead: bool,
    narrow: Option<&index::lookup::Narrow>,
) -> Result<Vec<query::Doc>> {
    let node = spec.node(include_dead);
    let cx = query::Ctx::empty();
    let skip = |p: &str| narrow.is_some_and(|n| n.skips(p));
    Ok(query::load_docs(farm.root(), kinds, &skip)?
        .into_iter()
        .filter(|d| node.eval(d, &cx))
        .collect())
}

/// Yak rows, then document rows, in the one column layout
/// ([`print_columns`]). JSON: one
/// array, the yaks as `list --json` has them, then each document as `dok
/// show --json` has it plus its `kind`.
fn render_mixed(
    rows: &[Task],
    docs: &[query::Doc],
    json: bool,
    zone: zone::Zone,
    times: Option<&Times>,
) -> Result<()> {
    if json {
        let mut out: Vec<serde_json::Value> = rows
            .iter()
            .map(|t| with_modified(json::task_value(t, zone), times, &query::yak_path(&t.id)))
            .collect();
        for d in docs {
            out.push(with_modified(
                json::dok_value(&d.dok, false),
                times,
                &d.dok.path,
            ));
        }
        return json::print(&serde_json::Value::Array(out));
    }
    if rows.is_empty() && docs.is_empty() {
        println!("Nothing found.");
        return Ok(());
    }
    let form = doc_key_form(false);
    let cols: Vec<columns::Columns> = rows
        .iter()
        .map(|t| yak_columns(t, zone))
        .chain(
            docs.iter()
                .map(|d| columns::Columns::dok(&d.dok, d.kind, form)),
        )
        .collect();
    print_columns(&cols);
    Ok(())
}

/// A row of an arranged listing: a yak, a document, or a directory of a
/// tree of documents.
#[derive(Clone, Copy)]
enum Listed<'a> {
    Yak(&'a Task),
    Doc(&'a query::Doc),
    Dir(&'a str),
}

impl<'a> Listed<'a> {
    /// The row's key: a yak's id, a document's or directory's path.
    fn key(&self) -> &'a str {
        match *self {
            Listed::Yak(t) => &t.id,
            Listed::Doc(d) => &d.dok.path,
            Listed::Dir(p) => p,
        }
    }
}

/// One line of an arranged listing.
struct ListedRow<'a> {
    item: Listed<'a>,
    depth: u16,
    /// Context, not a match (an ancestor, a family row).
    ghost: bool,
    parent: Option<&'a str>,
}

/// `list`/`search` with `--tree`, `--family` or `--group`: the rows (and
/// documents) laid out by the lens, as the TUI's views are. Text: a header
/// line per group, each row indented two spaces per level. `--json`: the
/// usual rows, each with its `depth` and `parent` (a tree) or `group`.
/// `pool` is every yak of the farm: where a tree's ancestors and family
/// and the actors' sheds come from.
#[allow(clippy::too_many_arguments)]
fn render_arranged<'a>(
    farm: &Farm,
    pool: &'a [Task],
    rows: &'a [Task],
    docs: &'a [query::Doc],
    kinds: &[query::Kind],
    arrange: lens::Arrange,
    family: Option<lens::FamilyScope>,
    sort: lens::Sort,
    text: Option<&query::Node>,
    json: bool,
    zone: zone::Zone,
) -> Result<()> {
    use lens::{Arrange, GroupBy, Inner};
    let scope = if kinds.contains(&query::Kind::Yak) {
        lens::Scope::All
    } else {
        lens::Scope::Docs
    };
    let lens = lens::Lens::new(scope, arrange.clone(), sort);
    let family = lens.family_in_effect(family);
    let times = index::lookup::times(farm.root());
    let at = |p: &str| times.get(p).copied();
    let facts = |l: Listed<'_>| match l {
        Listed::Yak(t) => lens::Facts::yak(t, zone)
            .modified(at(&query::yak_path(&t.id)))
            .rank(text.map(|n| query::rank(n, t))),
        Listed::Doc(d) => lens::Facts::query_doc(d)
            .modified(at(&d.dok.path))
            .rank(text.map(|n| query::rank(n, d))),
        Listed::Dir(p) => lens::Facts::doc(lens::KIND_DOK, p, p, None),
    };
    let items: Vec<Listed<'a>> = rows
        .iter()
        .map(Listed::Yak)
        .chain(docs.iter().map(Listed::Doc))
        .collect();
    let lay = |members: Vec<Listed<'a>>| -> Vec<ListedRow<'a>> {
        if arrange.is_tree() {
            let listed = |t: lens::Treed<'a, Listed<'a>>| match t {
                lens::Treed::Item(i) => i,
                lens::Treed::Dir(d) => Listed::Dir(d),
            };
            lens::tree(
                &members,
                pool.iter().map(Listed::Yak),
                |l| match l {
                    Listed::Yak(t) => Some(t),
                    _ => None,
                },
                |l| l.key(),
                family,
                sort,
                &|t| facts(listed(t)),
                &|_| false,
            )
            .into_iter()
            .map(|(p, parent, t)| ListedRow {
                item: listed(t),
                depth: p.depth,
                ghost: p.ghost,
                parent,
            })
            .collect()
        } else {
            lens::sorted(members, sort, |&l| facts(l))
                .into_iter()
                .map(|item| ListedRow {
                    item,
                    depth: 0,
                    ghost: false,
                    parent: None,
                })
                .collect()
        }
    };
    // (group value, header) and the rows under it.
    let mut groups: Vec<(Option<(String, String)>, Vec<ListedRow<'_>>)> = Vec::new();
    match &arrange {
        Arrange::Group(by, _) => {
            // The actors: each yak's note authors, in the sheds' attention
            // order, each headed by its shed summary.
            let report = (*by == GroupBy::Actor).then(|| sheds::collect_from(farm.root(), pool));
            let order: Vec<&str> = match &report {
                Some(r) => r.sheds.iter().map(|s| s.name.as_str()).collect(),
                None => by.order().to_vec(),
            };
            let values = |l: &Listed<'_>| match (*by == GroupBy::Actor, l) {
                (true, Listed::Yak(t)) => {
                    let mut a: Vec<String> = store::parse_notes(&t.body)
                        .into_iter()
                        .filter_map(|n| n.actor)
                        .collect();
                    a.sort();
                    a.dedup();
                    if a.is_empty() {
                        vec![lens::NO_VALUE.to_string()]
                    } else {
                        a
                    }
                }
                (true, _) => vec![lens::NO_VALUE.to_string()],
                (false, Listed::Yak(t)) => by.values(*t),
                (false, Listed::Doc(d)) => by.values(*d),
                (false, Listed::Dir(_)) => vec![lens::NO_VALUE.to_string()],
            };
            for (value, members) in lens::group(items, values, &order) {
                let shed = report
                    .as_ref()
                    .and_then(|r| r.sheds.iter().find(|s| s.name == value).map(|s| (s, r.now)));
                let header = match shed {
                    Some((s, now)) => format!("{}  {}", s.name, sheds::status_text(s, now)),
                    None => by.header(&value, members.len()),
                };
                groups.push((Some((value, header)), lay(members)));
            }
        }
        Arrange::Flat | Arrange::Tree => groups.push((None, lay(items))),
    }
    let tree = matches!(&arrange, Arrange::Tree | Arrange::Group(_, Inner::Tree));
    if json {
        let mut out = Vec::new();
        for (group, lines) in &groups {
            for r in lines {
                let mut v = match r.item {
                    Listed::Yak(t) => with_modified(
                        json::task_value(t, zone),
                        Some(&times),
                        &query::yak_path(&t.id),
                    ),
                    Listed::Doc(d) => {
                        with_modified(json::dok_value(&d.dok, false), Some(&times), &d.dok.path)
                    }
                    Listed::Dir(p) => serde_json::json!({"kind": "dir", "path": p}),
                };
                if let serde_json::Value::Object(m) = &mut v {
                    if tree {
                        m.insert("depth".into(), r.depth.into());
                        m.insert("parent".into(), r.parent.into());
                        m.insert("context".into(), r.ghost.into());
                    }
                    if let Some((value, _)) = group {
                        m.insert("group".into(), value.clone().into());
                    }
                }
                out.push(v);
            }
        }
        return json::print(&serde_json::Value::Array(out));
    }
    if groups.iter().all(|(_, lines)| lines.is_empty()) {
        println!("Nothing found.");
        return Ok(());
    }
    // One layout over every group, so the columns line up under each header.
    let form = doc_key_form(tree);
    let cols = |r: &ListedRow<'_>| {
        let c = match r.item {
            Listed::Yak(t) => yak_columns(t, zone),
            Listed::Doc(d) => columns::Columns::dok(&d.dok, d.kind, form),
            Listed::Dir(p) => {
                let name = columns::display_key(p.trim_end_matches('/'), columns::KeyForm::Tree);
                return columns::Columns::other(format!("{name}/"), "", "", &[]).depth(r.depth);
            }
        };
        let c = c.depth(r.depth);
        if r.ghost {
            c.badge(columns::Badge::Note("(context)".into()))
        } else {
            c
        }
    };
    let all: Vec<columns::Columns> = groups
        .iter()
        .flat_map(|(_, l)| l.iter().map(cols))
        .collect();
    let layout = cli_layout(&all);
    let mut at = 0;
    for (group, lines) in &groups {
        if let Some((_, header)) = group {
            println!("{header}:");
        }
        for c in &all[at..at + lines.len()] {
            println!("{}", layout.line(c));
        }
        at += lines.len();
    }
    Ok(())
}

fn render_rows(
    rows: &[Task],
    regrows: &recur::Regrows,
    json: bool,
    empty_msg: &str,
    zone: zone::Zone,
    times: Option<&Times>,
) -> Result<()> {
    if json {
        let out = rows
            .iter()
            .map(|t| {
                let mut v =
                    with_modified(json::task_value(t, zone), times, &query::yak_path(&t.id));
                if let (Some(at), Some(m)) = (regrows.get(&t.id), v.as_object_mut()) {
                    m.insert("regrows".into(), serde_json::json!(at.render()));
                }
                v
            })
            .collect();
        json::print(&serde_json::Value::Array(out))?;
    } else if rows.is_empty() {
        println!("{empty_msg}");
    } else {
        print_columns(
            &rows
                .iter()
                .map(|t| yak_columns(t, zone).regrows(regrows, zone))
                .collect::<Vec<_>>(),
        );
    }
    Ok(())
}

fn render_log(entries: &[LogEntry], json: bool) -> Result<()> {
    if json {
        json::print(&json::log_array(entries))?;
    } else if entries.is_empty() {
        println!("No notes found.");
    } else {
        for e in entries {
            let who = e
                .actor
                .as_deref()
                .map(|a| format!("  [{a}]"))
                .unwrap_or_default();
            println!("\u{25b8} {}  {}  {}{}", e.ts, e.id, e.title, who);
            for line in e.note.lines() {
                println!("    {line}");
            }
        }
    }
    Ok(())
}

/// Print a `yaks migrate` report: one line per fixup (with the yaks it
/// touches), then the total and, after a real run on a git-tracked farm, the
/// commit to make.
fn report_migrate(r: &migrate::Report) {
    if r.is_noop() {
        println!(
            "nothing to migrate: the farm is on schema {}",
            store::SCHEMA
        );
        return;
    }
    let from = r
        .from
        .map_or("unmarked".to_string(), |v| format!("schema {v}"));
    println!(
        "{} ({from} -> schema {}):",
        if r.applied {
            "migrated"
        } else {
            "would migrate"
        },
        store::SCHEMA
    );
    if !r.layout.is_empty() {
        let (files, dirs) = r
            .layout
            .iter()
            .fold((0, 0), |(f, d), (_, hf, hd)| (f + hf, d + hd));
        println!(
            "  herd-directories: {files} yak file(s) and {dirs} attachment dir(s) {} <herd>/yaks/",
            if r.applied {
                "moved into"
            } else {
                "to move into"
            }
        );
        for (herd, f, d) in &r.layout {
            println!("    {herd}/yaks/: {f} yak(s), {d} attachment dir(s)");
        }
    }
    if !r.doks_roots.is_empty() {
        println!(
            "  doks-directories: {} wiki director{} {} doks",
            r.doks_roots.len(),
            if r.doks_roots.len() == 1 { "y" } else { "ies" },
            if r.applied { "moved to" } else { "to move to" }
        );
        for (from, to) in &r.doks_roots {
            println!("    {from}/ -> {to}/");
        }
    }
    if !r.docs.is_empty() {
        let total: usize = r.docs.iter().map(|(_, n)| n).sum();
        println!(
            "  wiki-links-in-doks: {total} edit(s) in {} dok/schema/session file(s) \
             (`/wiki/` links, `type: Page Type`)",
            r.docs.len()
        );
        if !r.applied {
            for (path, n) in &r.docs {
                println!("    {path}: {n}");
            }
        }
    }
    for f in r.fixups.iter().filter(|f| !f.yaks.is_empty()) {
        let total: usize = f.yaks.iter().map(|(_, n)| n).sum();
        println!(
            "  {}: {total} {} in {} yak(s)",
            f.name,
            f.unit,
            f.yaks.len()
        );
        if !r.applied {
            for (id, n) in &f.yaks {
                println!("    {id}: {n}");
            }
        }
    }
    report_schema9(r);
    report_schema11(r);
    report_schema12(r);
    let mut line = format!(
        "{} yak file(s) {}",
        r.files,
        if r.applied { "rewritten" } else { "to rewrite" }
    );
    let s11 = [
        &r.s11.move_commit,
        &r.s11.links_commit,
        &r.s11.fields_commit,
        &r.s12.move_commit,
        &r.s12.links_commit,
        &r.s12.marker_commit,
    ];
    let commits: Vec<&str> = [&r.s9.move_commit, &r.s9.commit]
        .into_iter()
        .chain(s11)
        .filter_map(|c| c.as_deref())
        .collect();
    if r.applied && !commits.is_empty() {
        line.push_str(&format!(
            "; the migration is committed ({} commit(s), each marked Mechanical: {})",
            commits.len(),
            commits.join(" ")
        ));
    } else if r.applied && r.git_tracked {
        line.push_str(&format!(
            "; commit with: yaks commit -m \"yaks: migrate the farm to schema {}\"",
            store::SCHEMA
        ));
    } else if !r.applied {
        line.push_str(" (dry run: nothing written; re-run without --dry-run)");
    }
    println!("{line}");
}

/// The schema-9 part of a `yaks migrate` report: the layout move, the link
/// and note rewrites, the source renames, and what stops a real run. A dry
/// run and a real run print the same numbers (one plan feeds both).
fn report_schema9(r: &migrate::Report) {
    let s = &r.s9;
    let done = r.applied;
    if s.move_to_root {
        let n = if done { s.moved.len() } else { s.files_to_move };
        println!(
            "  farm-at-branch-root: {n} file(s) {} `.yaks/` -> the branch root (git renames, no content change{})",
            if done {
                "moved out of"
            } else {
                "to move out of"
            },
            s.move_commit
                .as_deref()
                .map(|c| format!("; commit {c}"))
                .unwrap_or_default()
        );
    }
    if s.links.total() > 0 {
        let l = &s.links;
        println!(
            "  links: {} edit(s) in {} file(s) ({} yak, {} attachment, {} sessions/sources path, {} source name)",
            l.total(),
            s.link_files,
            l.yak,
            l.attachment,
            l.namespace,
            l.source
        );
    }
    if s.notes > 0 {
        println!(
            "  notes: {} note(s) in {} yak(s) {} the schema-9 shape (`#### <timestamp>` + an italic line)",
            s.notes,
            s.note_yaks,
            if done { "put into" } else { "to put into" }
        );
    }
    if !s.old_shape.is_empty() {
        println!(
            "  notes left as written: {} yak(s) have note headers that are not timestamps",
            s.old_shape.len()
        );
        if !done {
            println!("    {}", s.old_shape.join(" "));
        }
    }
    if !s.sources.is_empty() {
        println!(
            "  sources: {} director{} {} a slug (`<date>-<sha8>-<slug>`)",
            s.sources.len(),
            if s.sources.len() == 1 { "y" } else { "ies" },
            if done { "given" } else { "to give" }
        );
    }
    let t = &r.s10;
    if t.sources > 0 {
        println!(
            "  sources: {} source(s) {} one file each (`sources/<name>.md`: provenance and text){}{}",
            t.sources,
            if done { "made" } else { "to make" },
            if t.trees > 0 {
                format!("; {} directory tree(s) lifted out of `files/`", t.trees)
            } else {
                String::new()
            },
            if t.duplicates > 0 {
                format!("; {} duplicate copy(ies) of the text removed", t.duplicates)
            } else {
                String::new()
            }
        );
    }
    if t.links > 0 {
        println!(
            "  source references: {} edit(s) in {} file(s) (`.../source.md`, `.../extracted.md`, `.../files/`)",
            t.links, t.link_files
        );
    }
    if let Some(c) = &s.commit {
        println!("  rewrite commit {c}");
    }
    for why in s.blocked.iter().chain(&s.plan_blocked) {
        println!("  BLOCKED: {why}");
    }
}

/// The schema-11 part of a `yaks migrate` report (yaks-48b6): one line per
/// step, with its commit when it made one. A dry run and a real run print the
/// same numbers ([`migrate11::plan`] feeds both).
fn report_schema11(r: &migrate::Report) {
    let s = &r.s11;
    let done = r.applied;
    let commit = |c: &Option<String>| {
        c.as_deref()
            .map(|c| format!("; commit {c}"))
            .unwrap_or_default()
    };
    if s.moved_files + s.moved_dirs > 0 {
        println!(
            "  shards: {} yak file(s) and {} attachment dir(s) {} <herd>/yaks/<s1>/ (git renames, no content change{})",
            s.moved_files,
            s.moved_dirs,
            if done { "moved into" } else { "to move into" },
            commit(&s.move_commit)
        );
    }
    if s.links + s.mentions > 0 {
        println!(
            "  yak links: {} link(s) in {} file(s) {} their sharded path; {} bare mention(s) in {} file(s) {} links{}",
            s.links,
            s.link_files,
            if done { "moved to" } else { "to move to" },
            s.mentions,
            s.mention_files,
            if done { "made" } else { "to make" },
            commit(&s.links_commit)
        );
    }
    if s.source_links > 0 {
        println!(
            "  sources as links: {} `sources:`/`part_of:`/`superseded_by:` entr(ies) in {} file(s) {} /sources/<id>.md",
            s.source_links,
            s.source_link_files,
            if done { "written as" } else { "to write as" }
        );
    }
    if s.updated_removed > 0 {
        println!(
            "  updated: retired: {} yak(s) {} their `updated:` line (the modified time comes from git)",
            s.updated_removed,
            if done { "lost" } else { "to lose" }
        );
    }
    if s.normalized > 0 {
        println!(
            "  canonical frontmatter: {} yak(s) and dok(s) {} the one writer (quoting, key order){}",
            s.normalized,
            if done {
                "rewritten by"
            } else {
                "to rewrite by"
            },
            commit(&s.fields_commit)
        );
    }
}

/// The schema-12 part of a `yaks migrate` report (yaks-adb5): the sources
/// filed by month and the references that follow them. A dry run and a real
/// run print the same numbers ([`migrate12::plan`] feeds both).
fn report_schema12(r: &migrate::Report) {
    let s = &r.s12;
    let done = r.applied;
    let commit = |c: &Option<String>| {
        c.as_deref()
            .map(|c| format!("; commit {c}"))
            .unwrap_or_default()
    };
    if s.moved_files + s.moved_dirs > 0 {
        println!(
            "  sources by month: {} source file(s) and {} director(ies) {} sources/YYYY/MM/ (git renames, no content change{})",
            s.moved_files,
            s.moved_dirs,
            if done { "moved into" } else { "to move into" },
            commit(&s.move_commit)
        );
    }
    if s.links > 0 {
        println!(
            "  source links: {} reference(s) in {} file(s) {} sources/YYYY/MM/{}",
            s.links,
            s.link_files,
            if done { "moved to" } else { "to move to" },
            commit(&s.links_commit)
        );
    }
    if !s.undated.is_empty() {
        println!(
            "  left in place: {} entr(ies) of sources/ with no leading YYYY-MM-DD date (not a source yaks wrote):",
            s.undated.len()
        );
        for u in &s.undated {
            println!("    {u}");
        }
    }
}

/// `--set key=value` for a dok: any key (doks have no built-in fields
/// besides what OKF suggests), checked like note metadata keys.
fn parse_dok_fields(set: &[String], unset: &[String]) -> Result<Vec<(String, fields::Value)>> {
    let mut out = Vec::new();
    for a in set {
        let Some((k, v)) = a.split_once('=') else {
            anyhow::bail!("--set {a:?}: expected key=value");
        };
        if !store::is_meta_key(k) {
            anyhow::bail!("--set {a:?}: {k:?} is not a valid field name");
        }
        out.push((k.to_string(), fields::Value::from_cli(v)));
    }
    for k in unset {
        if !store::is_meta_key(k) {
            anyhow::bail!("--unset {k:?}: not a valid field name");
        }
        out.push((k.clone(), fields::Value::Null));
    }
    Ok(out)
}

/// Warnings for the dok at `path` after a write (advice; the write stands):
/// its schema, the fields its kind gives no behaviour, and, when the write set
/// `tags`, the tags the farm's vocabulary does not list.
fn print_schema_warnings(
    farm: &Farm,
    path: &str,
    written: &[(String, fields::Value)],
) -> Result<()> {
    if let Some(p) = farm.dok(path)? {
        for w in schemas::check_dok(farm.root(), &p) {
            eprintln!("warning: {w}");
        }
        if written
            .iter()
            .any(|(k, v)| k == "tags" && *v != fields::Value::Null)
        {
            warn_unknown_tags(farm.root(), &p.tags());
        }
    }
    Ok(())
}

/// `dok list` and `dok query`: one row each ([`print_columns`]), and its
/// `description:` (the farm's index line) on the line under it.
fn print_dok_rows(doks: &[&doks::Dok]) {
    if doks.is_empty() {
        println!("No doks found.");
        return;
    }
    let form = doc_key_form(false);
    let cols: Vec<columns::Columns> = doks
        .iter()
        .map(|p| columns::Columns::dok(p, query::Kind::Dok, form))
        .collect();
    let layout = cli_layout(&cols);
    // Under the title on a terminal; four spaces in when piped.
    let under = match layout.width {
        Some(_) => 2 + layout.key_w + 2 + layout.meta_w + 2,
        None => 4,
    };
    for (p, c) in doks.iter().zip(&cols) {
        println!("{}", layout.line(c));
        if let Some(d) = p.description() {
            let line = format!("{}{d}", " ".repeat(under));
            match layout.width {
                Some(w) => println!("{}", columns::cut_end(&line, w)),
                None => println!("{line}"),
            }
        }
    }
}

/// The start of a session: `--since`, else the actor's latest session note,
/// at most 12 hours back.
fn session_since(
    farm: &Farm,
    actor: &str,
    since: Option<&str>,
) -> Result<chrono::DateTime<chrono::Utc>> {
    let now = chrono::Utc::now();
    match since {
        Some(s) => store::parse_since(s, now),
        None => Ok(sessions::default_since(
            farm.root(),
            actor,
            now - chrono::Duration::hours(12),
        )),
    }
}

/// The agent app the environment names, if any.
fn harness_from_env() -> Option<String> {
    let set = |k: &str| env::var(k).is_ok_and(|v| !v.is_empty());
    if set("DELTA_CURRENT_THREAD_ID") || set("DELTA_THREAD_TITLE") {
        Some("delta".into())
    } else if set("CLAUDECODE") {
        Some("claude-code".into())
    } else {
        None
    }
}

fn run_session(farm: &Farm, action: SessionAction) -> Result<()> {
    let me = || {
        actor::resolve(None).ok_or_else(|| {
            anyhow::anyhow!("no actor name: name yourself once with `yaks whoami --set <name>`")
        })
    };
    match action {
        SessionAction::Note {
            title,
            body:
                BodyFlags {
                    description: body,
                    description_file: body_file,
                },
            since,
            harness,
            lint: _,
        } => {
            let Some(body) =
                resolve_text("--description", body, body_file, &mut StdinText::real())?
            else {
                anyhow::bail!(
                    "give the note's markdown with --description or --description-file (`-` reads stdin)"
                );
            };
            let actor = me()?;
            let from = session_since(farm, &actor, since.as_deref())?;
            let saved = sessions::render_saved(&sessions::touched(farm.root(), &actor, from)?);
            let person = crate::git::command(crate::git::Env::Inherit)
                .arg("-C")
                .arg(farm.root())
                .args(["config", "user.name"])
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .filter(|s| !s.is_empty());
            let origin = sessions::Origin {
                actor,
                person,
                host: Some(sources::host()),
                harness: harness.or_else(harness_from_env),
                thread: actor::harness_thread(),
            };
            let path = farm.session_note(&title, &body, Some(&saved), &origin)?;
            println!("Saved session note {path}");
            println!("{}", farm.root().join(&path).display());
        }
        SessionAction::Touched { since, by, json } => {
            let actor = match by {
                Some(b) => b,
                None => me()?,
            };
            let from = session_since(farm, &actor, since.as_deref())?;
            let t = sessions::touched(farm.root(), &actor, from)?;
            if json {
                json::print(&serde_json::json!({
                    "actor": actor,
                    "since": from.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
                    "yaks": t.yaks.iter().map(|y| serde_json::json!({
                        "id": y.id,
                        "title": y.title,
                        "created": y.created,
                        "moves": y.moves.iter().map(|(a, b)| serde_json::json!({"from": a, "to": b})).collect::<Vec<_>>(),
                        "notes": y.notes.iter().map(|n| serde_json::json!({
                            "link": format!("{}#{}", y.id, n.anchor),
                            "kind": n.kind,
                            "gist": n.gist,
                        })).collect::<Vec<_>>(),
                    })).collect::<Vec<_>>(),
                    "files": t.files.iter().map(|f| serde_json::json!({
                        "path": f.path, "verb": f.verb, "title": f.title,
                    })).collect::<Vec<_>>(),
                }))?;
            } else {
                print!("{}", sessions::render_saved(&t));
            }
        }
        SessionAction::List {
            unreviewed,
            since,
            where_,
            json,
        } => {
            let mut parts = Vec::new();
            if let Some(s) = since {
                let day = match chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d") {
                    Ok(d) => d,
                    Err(_) => store::parse_since(&s, chrono::Utc::now())
                        .with_context(|| {
                            format!(
                                "--since {s:?}: expected a date (YYYY-MM-DD) or a duration (7d)"
                            )
                        })?
                        .date_naive(),
                };
                parts.push(query::Node::Where(query::Where::new(
                    "day",
                    query::Op::Ge,
                    day.format("%Y-%m-%d").to_string(),
                )));
            }
            for w in &where_ {
                parts.push(query::Node::Where(
                    query::Where::parse(w).map_err(anyhow::Error::msg)?,
                ));
            }
            let node = query::Node::and(parts);
            let cx = query::Ctx::empty();
            let all: Vec<query::Doc> = sessions::load_all(farm.root())?
                .into_iter()
                .map(|dok| query::Doc {
                    kind: query::Kind::Session,
                    dok,
                })
                .collect();
            let rows: Vec<&doks::Dok> = all
                .iter()
                .filter(|d| node.eval(*d, &cx))
                .map(|d| &d.dok)
                .filter(|d| !unreviewed || sessions::is_unreviewed(d))
                .collect();
            let verdicts = |d: &doks::Dok| {
                sessions::VERDICTS
                    .iter()
                    .filter_map(|v| d.str_field(v).map(|n| format!("{v} {n}")))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let who = |d: &doks::Dok| {
                d.str_field("actor")
                    .or_else(|| d.str_field("person"))
                    .unwrap_or_default()
            };
            if json {
                json::print(&dok_rows_json(farm, &rows))?;
            } else if rows.is_empty() {
                println!(
                    "{}",
                    if unreviewed {
                        "No unreviewed session notes."
                    } else {
                        "No session notes."
                    }
                );
            } else {
                for d in rows {
                    let promoted = d
                        .str_field(sessions::PROMOTED)
                        .map(|p| format!("  promoted {p}"))
                        .unwrap_or_default();
                    println!(
                        "{}  {}  {}  [{}]  {}{promoted}",
                        d.path,
                        d.str_field("day").unwrap_or_default(),
                        who(d),
                        verdicts(d),
                        d.title()
                    );
                }
            }
        }
        SessionAction::Promote { paths } => {
            let day = farm.zone().today().format("%Y-%m-%d").to_string();
            let done = farm.session_promote(&paths, &day)?;
            for p in &paths {
                let p = doks::normalize(p);
                if done.contains(&p) {
                    println!("Promoted {p}");
                } else {
                    println!("{p} was already promoted");
                }
            }
        }
    }
    Ok(())
}

fn run_dok(farm: &Farm, action: DokAction) -> Result<()> {
    // `dok list [PREFIX]` and `dok query --path`: one rule, `query::under`.
    let under = |p: &doks::Dok, prefixes: &[String]| query::under_any(&p.path, prefixes);
    match action {
        DokAction::List { prefix, json } => {
            let all = farm.doks()?;
            let rows: Vec<&doks::Dok> =
                all.iter().filter(|p| under(p, prefix.as_slice())).collect();
            if json {
                json::print(&dok_rows_json(farm, &rows))?;
            } else {
                print_dok_rows(&rows);
            }
        }
        // The old spelling of `show <path>`: a dok only, as it always was.
        DokAction::Show { path, json } => {
            if !doks::is_dok_path(&doks::normalize(&path)) {
                eprintln!(
                    "error: no dok {path} (doks live under doks/ or <herd>/doks/; `yaks dok list`)"
                );
                std::process::exit(1);
            }
            show_document(farm, &path, json)?
        }
        DokAction::New {
            path,
            kind,
            title,
            set,
            body:
                BodyFlags {
                    description: body,
                    description_file: body_file,
                },
            lint: _,
        } => {
            let fields = parse_dok_fields(&set, &[])?;
            let body = resolve_text("--description", body, body_file, &mut StdinText::real())?
                .unwrap_or_default();
            let file = farm.dok_new(&path, kind.as_deref(), title.as_deref(), &fields, &body)?;
            println!("Created {}", doks::normalize(&path));
            println!("{}", file.display());
            print_schema_warnings(&farm, &path, &fields)?;
        }
        // The old spelling of `update <path>`.
        DokAction::Set {
            path,
            set,
            unset,
            body:
                BodyFlags {
                    description: body,
                    description_file: body_file,
                },
            if_hash,
            old,
            old_file,
            new,
            new_file,
            lint: _,
        } => update_document(
            farm,
            &path,
            DocEditArgs {
                set,
                unset,
                add_tag: Vec::new(),
                remove_tag: Vec::new(),
                body,
                body_file,
                body_flag: "--body",
                note: None,
                note_file: None,
                meta: Vec::new(),
                commit: None,
                if_hash,
                old,
                old_file,
                new,
                new_file,
            },
        )?,
        DokAction::Define {
            kind,
            field,
            title,
            description,
            stale_after,
            replace,
        } => {
            let fields = field
                .iter()
                .map(|f| schemas::FieldSpec::parse(f))
                .collect::<Result<Vec<_>>>()?;
            let done = farm.dok_define(&schemas::Define {
                kind,
                fields,
                title,
                description,
                stale_after,
                replace,
            })?;
            if done.is_noop() {
                println!("No changes to {}", done.path);
            } else if done.created {
                println!(
                    "Created {} ({})",
                    done.path,
                    match done.added.len() {
                        1 => "1 field".to_string(),
                        n => format!("{n} fields"),
                    }
                );
            } else {
                let mut what = Vec::new();
                if !done.added.is_empty() {
                    what.push(format!("added {}", done.added.join(", ")));
                }
                if !done.changed.is_empty() {
                    what.push(format!("changed {}", done.changed.join(", ")));
                }
                if !done.keys.is_empty() {
                    what.push(format!("set {}", done.keys.join(", ")));
                }
                println!("Updated {}: {}", done.path, what.join("; "));
            }
        }
        DokAction::Row { action } => {
            let (RowAction::Set { address, .. } | RowAction::Delete { address }) = &action;
            let (path, key) = rows::split_address(address)?;
            let done = match &action {
                RowAction::Set { set, .. } => {
                    let mut cells = Vec::new();
                    for a in set {
                        let Some((c, v)) = a.split_once('=') else {
                            anyhow::bail!("--set {a:?}: expected column=value");
                        };
                        cells.push((c.trim().to_string(), v.to_string()));
                    }
                    farm.dok_row_set(path, key, &cells)?.map(|c| match c {
                        rows::RowChange::Created => format!("Created row {key:?} in"),
                        rows::RowChange::Updated => format!("Updated row {key:?} in"),
                        rows::RowChange::Unchanged => format!("No changes to row {key:?} in"),
                    })
                }
                RowAction::Delete { .. } => farm
                    .dok_row_delete(path, key)?
                    .then(|| format!("Deleted row {key:?} from")),
            };
            match done {
                Some(msg) => println!("{msg} {}", doks::normalize(path)),
                None => {
                    eprintln!(
                        "error: no dok {path} (doks live under doks/ or <herd>/doks/; `yaks dok list`)"
                    );
                    std::process::exit(1);
                }
            }
        }
        DokAction::Types => {
            println!(
                "Untyped kinds (no schema): {} ({} is the default)",
                doks::UNTYPED_KINDS.join(", "),
                doks::DEFAULT_KIND
            );
            let all = schemas::load_all(farm.root());
            if all.is_empty() {
                println!("No typed kinds yet (add schemas/<type>.md).");
            }
            for s in &all {
                println!("{}", schemas::describe(s));
                for w in &s.warnings {
                    println!("    warning: {w}");
                }
            }
        }
        DokAction::Query {
            rows: true,
            kind,
            where_,
            path,
            json,
        } => {
            let tests = where_
                .iter()
                .map(|w| query::Where::parse(w).map_err(anyhow::Error::msg))
                .collect::<Result<Vec<_>>>()?;
            let all = farm.doks()?;
            let mut out: Vec<serde_json::Value> = Vec::new();
            for p in all
                .iter()
                .filter(|p| under(p, &path.paths) && kind.as_ref().is_none_or(|k| &p.kind() == k))
            {
                for row in schemas::table_rows(&p.body) {
                    if tests.iter().all(|w| {
                        let cells: Vec<String> = row
                            .iter()
                            .filter(|(c, _)| query::canonical_key(c) == w.key)
                            .map(|(_, x)| x.clone())
                            .collect();
                        w.test(&cells)
                    }) {
                        let mut m = serde_json::Map::new();
                        m.insert("dok".into(), p.path.clone().into());
                        for (c, x) in row {
                            m.insert(c, x.into());
                        }
                        out.push(serde_json::Value::Object(m));
                    }
                }
            }
            if json {
                json::print(&serde_json::Value::Array(out))?;
            } else if out.is_empty() {
                println!("No rows found.");
            } else {
                for r in &out {
                    let o = r.as_object().expect("row");
                    let cells: Vec<String> = o
                        .iter()
                        .filter(|(k, _)| *k != "dok")
                        .map(|(k, v)| format!("{k}={}", v.as_str().unwrap_or("")))
                        .collect();
                    println!(
                        "  {}  {}",
                        o["dok"].as_str().unwrap_or(""),
                        cells.join("  ")
                    );
                }
            }
        }
        DokAction::Query {
            rows: false,
            kind,
            where_,
            path,
            json,
        } => {
            // The one query tree: `--type` is `type=<T>`, each `--where` a
            // field predicate, as `list --kind dok --where` runs it.
            let mut parts = Vec::new();
            if let Some(k) = kind {
                parts.push(query::Node::Where(query::Where::new(
                    "type",
                    query::Op::Eq,
                    k,
                )));
            }
            for w in &where_ {
                parts.push(query::Node::Where(
                    query::Where::parse(w).map_err(anyhow::Error::msg)?,
                ));
            }
            let node = query::Node::and(parts);
            let all: Vec<query::Doc> = farm
                .doks()?
                .into_iter()
                .map(|dok| query::Doc {
                    kind: query::Kind::Dok,
                    dok,
                })
                .collect();
            let cx = query::Ctx::empty();
            let rows: Vec<&doks::Dok> = all
                .iter()
                .filter(|d| under(&d.dok, &path.paths) && node.eval(*d, &cx))
                .map(|d| &d.dok)
                .collect();
            if json {
                json::print(&dok_rows_json(farm, &rows))?;
            } else {
                print_dok_rows(&rows);
            }
        }
    }
    Ok(())
}

fn render_doctor(issues: &[Issue]) {
    if issues.is_empty() {
        println!("All clear: no farm-integrity issues found.");
    } else {
        let noun = if issues.len() == 1 { "issue" } else { "issues" };
        println!("Found {} farm-integrity {noun}:", issues.len());
        let mut last: Option<IssueKind> = None;
        for i in issues {
            if last != Some(i.kind) {
                println!("\n{}:", i.kind.heading());
                last = Some(i.kind);
            }
            println!("  {}", i.message);
        }
    }
    render_skill_advisory();
}

/// Report installed skills that startup auto-sync deliberately won't touch.
///
/// This is an *environment* advisory, not farm integrity, so it sits outside
/// `Farm::doctor` and never affects its exit code. Auto-sync silently handles
/// absent and cleanly-stale user-level skills; what it can't resolve is a skill
/// someone edited by hand — which would otherwise sit stale forever with no
/// signal — and a stale project-local install, which is never written behind
/// your back (the ordinary-command notice says it once; this says it whenever
/// asked, in the same words).
fn render_skill_advisory() {
    let base = skills::default_dir();
    let stuck: Vec<_> = skills::status(&base)
        .into_iter()
        .filter(|s| s.state.has_local_edits())
        .collect();
    let stale = env::current_dir()
        .ok()
        .and_then(|cwd| skills::project_stale(&cwd));
    if stuck.is_empty() && stale.is_none() {
        return;
    }
    println!("\nSkills needing attention (not farm integrity):");
    for s in &stuck {
        println!("  {} [{}] {}", s.name, s.state.word(), s.path.display());
    }
    if !stuck.is_empty() {
        println!(
            "  These were edited after install, so yaks leaves them alone. \
             Run `yaks skills status` to compare, or `yaks skills install --user --force` to replace."
        );
    }
    if let Some(stale) = stale {
        println!("  {}", stale.message());
    }
}

fn render_stats(s: &Stats) {
    println!(
        "Total: {}  Hairy: {}  Shaving: {}  Shorn: {}",
        s.total, s.hairy, s.shaving, s.shorn
    );
    if !s.by_type.is_empty() {
        println!("By type:");
        for (k, v) in &s.by_type {
            println!("  {k}: {v}");
        }
    }
    if !s.by_priority.is_empty() {
        println!("By priority:");
        for (k, v) in &s.by_priority {
            println!("  p{k}: {v}");
        }
    }
}

fn report_rename(out: RenameOutcome) {
    match out {
        RenameOutcome::NotFound(id) => {
            eprintln!("error: no such task: {id}");
            std::process::exit(1);
        }
        RenameOutcome::Invalid(id) => {
            eprintln!("error: invalid target id: {id}");
            std::process::exit(1);
        }
        RenameOutcome::Collision(id) => {
            eprintln!("error: target id already exists: {id}");
            std::process::exit(1);
        }
        RenameOutcome::NothingToRename => println!("Nothing to rename."),
        RenameOutcome::Done(plan) => render_rename(&plan),
    }
}

/// `yaks whoami [--set <name>]`.
/// `yaks render`: see [`render`].
/// `yaks farms`: this machine's farms, or those of `dirs`, with inbox counts.
fn run_farms(dirs: &[PathBuf], json: bool) -> Result<()> {
    for d in dirs.iter().filter(|d| !d.is_dir()) {
        eprintln!("warning: {} is not a directory", d.display());
    }
    let farms = if dirs.is_empty() {
        farms::Farms::on_machine()
    } else {
        farms::Farms::of_dirs(dirs)
    };
    let rows = farms::rows(&farms);
    if json {
        json::print(&farms::to_json(&rows))?;
    } else {
        print!("{}", farms::render(&rows));
    }
    Ok(())
}

fn run_render(svg: &str, output: Option<&str>, scale: f32) -> Result<()> {
    let cwd = env::current_dir()?;
    let farm = Farm::open(&cwd).ok();
    let fail = |e: anyhow::Error| -> ! {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    };
    let path =
        render::resolve(svg, &cwd, farm.as_ref().map(|f| f.root())).unwrap_or_else(|e| fail(e));
    let png = render::png_of(&path, scale).unwrap_or_else(|e| fail(e));
    if output == Some("-") {
        use std::io::Write;
        // A reader that stops early (`| head`) is not an error.
        return match std::io::stdout().write_all(&png) {
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(e.into()),
            _ => Ok(()),
        };
    }
    let out = output.map_or_else(|| render::default_output(&path, &cwd), |o| cwd.join(o));
    std::fs::write(&out, &png).with_context(|| format!("writing {}", out.display()))?;
    println!("{}", out.display());
    Ok(())
}

fn run_whoami(set: Option<&str>) -> Result<()> {
    let cwd = env::current_dir()?;
    if let Some(name) = set {
        let wrote = actor::set_config(&cwd, name)?;
        println!("actor: {} (set in {wrote})", name.trim());
        if let Some((now, src @ (actor::Source::Env | actor::Source::Explicit))) =
            actor::resolve_detail(None)
        {
            eprintln!(
                "note: {} ({now}) still overrides it in this shell",
                src.as_str()
            );
        }
    }
    match actor::resolve_detail(None) {
        Some((name, source)) => {
            if set.is_none() {
                println!("actor: {name} (from {})", source.as_str());
            }
            if let Some(t) = actor::harness_thread() {
                println!("thread: {t}");
            }
            if let Ok(found) = store::discover(&cwd) {
                if let Some(w) =
                    sheds::reuse_warning(&found.root, &name, actor::harness_thread().as_deref())
                {
                    eprintln!("warning: {w}");
                }
            }
            if source == actor::Source::Harness {
                eprintln!("hint: name yourself once with `yaks whoami --set <name>`");
            }
        }
        None => println!("actor: none (notes are written unattributed)"),
    }
    Ok(())
}

fn run_skills(action: &SkillsAction) -> Result<()> {
    match action {
        SkillsAction::Install { dir, user, force } => {
            let target = skills::resolve_target(dir.as_deref(), *user, &env::current_dir()?);
            let base = target.dir.clone();
            println!("Installing skills into {}", target.describe());
            let installed = skills::install(&base, *force)?;
            for i in &installed {
                println!(
                    "{}",
                    skills::render_installed(i, " (use --force to overwrite)")
                );
            }
            println!(
                "\nFor another agent, re-run with --dir pointing at its skills directory (e.g. --dir ~/.claude/skills)."
            );
            if matches!(target.kind, skills::TargetKind::Project { .. }) {
                println!(
                    "These are files in your working tree: commit them to share them, and re-run `yaks skills install` after upgrading yaks (only ~/.agents/skills is refreshed automatically; yaks tells you once per release when these fall behind)."
                );
            }
            Ok(())
        }
        SkillsAction::Status { dir, user } => {
            let target = skills::resolve_target(dir.as_deref(), *user, &env::current_dir()?);
            let base = target.dir.clone();
            println!("{}", target.describe());
            let mut blocked = 0;
            let statuses = skills::status(&base);
            for s in &statuses {
                let detail = match &s.state {
                    skills::SkillState::Upgradable { from } => {
                        format!("  (installed {from}, this yaks is {})", skills::version())
                    }
                    skills::SkillState::Held { installed } => {
                        format!("  (installed {installed} is not older than this yaks)")
                    }
                    skills::SkillState::Modified { installed } => {
                        blocked += 1;
                        format!("  (edited since install of {installed})")
                    }
                    skills::SkillState::Unmanaged => {
                        blocked += 1;
                        "  (no yaks stamp \u{2014} hand-written or another tool's)".to_string()
                    }
                    skills::SkillState::Retired { from } => {
                        format!("  (retired; installed by {from}; `yaks skills install` removes it)")
                    }
                    skills::SkillState::RetiredKept { stamped } => {
                        if *stamped {
                            "  (retired, and edited since install \u{2014} remove it by hand)"
                        } else {
                            "  (retired, and no yaks stamp \u{2014} remove it by hand)"
                        }
                        .to_string()
                    }
                    skills::SkillState::SourceLinked => {
                        "  (resolves onto yaks' own .agents/skills/ source \u{2014} nothing to install)"
                            .to_string()
                    }
                    _ => String::new(),
                };
                // A file other than SKILL.md being the issue: say which.
                let file = match s.path.file_name().and_then(|f| f.to_str()) {
                    Some(f) if f != "SKILL.md" => format!(" [{f}]"),
                    _ => String::new(),
                };
                println!("  {:<9} {}{}{}", s.state.word(), s.name, file, detail);
            }
            if let Some(stale) = skills::Stale::of(&statuses) {
                let flag = match &target.kind {
                    skills::TargetKind::User => " --user".to_string(),
                    skills::TargetKind::Dir => format!(" --dir {}", base.display()),
                    _ => String::new(),
                };
                println!(
                    "\n{} stale or retired; run `{}` to update them.",
                    stale.count,
                    stale.command(&flag)
                );
            }
            if blocked > 0 {
                println!(
                    "{blocked} left alone because overwriting would lose local edits; \
                     re-run with --force to replace them."
                );
            }
            Ok(())
        }
    }
}

fn render_rename(plan: &RenamePlan) {
    let head = if plan.applied {
        "Renamed"
    } else {
        "Dry run \u{2014} would rename"
    };
    println!("{head}:");
    for (old, new) in &plan.renames {
        println!("  {old} -> {new}");
    }
    println!("Reference edits: {} file(s)", plan.edits.len());
    for e in &plan.edits {
        let mut parts: Vec<String> = Vec::new();
        if let Some(to) = &e.to {
            parts.push(if e.yak {
                "id".to_string()
            } else {
                format!("-> {to}")
            });
        }
        for f in &e.fields {
            if f != "body" {
                parts.push(f.clone());
            }
        }
        if !e.lines.is_empty() {
            let lines: Vec<String> = e.lines.iter().map(|n| format!("L{n}")).collect();
            parts.push(format!("body:{}", lines.join(",")));
        }
        println!("  {:<14} {}", e.doc, parts.join(", "));
    }
}

/// `refs` for a dok: its outgoing links, or with `incoming` the links to it.
/// `refs <id>` and `refs <id> --incoming` for a yak.
fn run_yak_refs(farm: &Farm, id: &str, incoming: bool, json: bool) -> Result<()> {
    if incoming {
        match farm.backrefs(id, index::lookup::mentions(farm.root(), id).as_ref())? {
            None => {
                eprintln!("no such task: {id}");
                std::process::exit(1);
            }
            Some(r) if json => json::print(&backrefs_json(&r))?,
            Some(r) => render_backrefs(&r),
        }
    } else {
        match farm.refs(id)? {
            None => {
                eprintln!("no such task: {id}");
                std::process::exit(1);
            }
            Some(r) => render_refs(&r),
        }
    }
    Ok(())
}

/// `show <path>` (and `dok show`): any farm document's file text, its hash
/// on stderr, or `--json` with its fields parsed and the hash.
fn show_document(farm: &Farm, path: &str, json: bool) -> Result<()> {
    let Some((p, hash)) = farm.document_hashed(path)? else {
        let rel = doks::normalize(path);
        if doks::is_dok_path(&rel) {
            eprintln!("error: no dok {rel} (`yaks dok list` lists them)");
        } else {
            eprintln!("error: no document {rel}");
        }
        std::process::exit(1);
    };
    if json {
        let times = index::lookup::times(farm.root());
        json::print(&with_modified(
            json::dok_value_hashed(&p, true, Some(&hash)),
            Some(&times),
            &p.path,
        ))?;
    } else {
        print!("{}", p.render());
        eprintln!("hash: {hash}");
    }
    Ok(())
}

/// Whether documents of `kind` are the ones `update` and `mv` write: doks
/// (a release dok is one), never a session note or source, whose frontmatter
/// yaks writes itself.
fn is_dok_kind(kind: &kinds::Kind) -> bool {
    *kind == kinds::DOK || *kind == kinds::RELEASE
}

/// The flags a document edit takes (`update <path>`, `dok set`).
struct DocEditArgs {
    set: Vec<String>,
    unset: Vec<String>,
    add_tag: Vec<String>,
    remove_tag: Vec<String>,
    body: Option<String>,
    body_file: Option<String>,
    /// How the body flag is spelt in messages (`--description`, `--body`).
    body_flag: &'static str,
    /// The notes capability: a note for the dok's log, with its metadata
    /// and `--commit`, as `update <id>` takes them for a yak.
    note: Option<String>,
    note_file: Option<String>,
    meta: Vec<String>,
    commit: Option<String>,
    if_hash: Option<String>,
    old: Option<String>,
    old_file: Option<String>,
    new: Option<String>,
    new_file: Option<String>,
}

/// Edit the dok at `path` (`update <path>`, `dok set`): fields, tags, the
/// body or one exact piece of it, then print the file's new hash.
fn update_document(farm: &Farm, path: &str, a: DocEditArgs) -> Result<()> {
    let mut fields = parse_dok_fields(&a.set, &a.unset)?;
    let mut stdin = StdinText::real();
    let body = resolve_text(a.body_flag, a.body, a.body_file, &mut stdin)?;
    let old = resolve_text("--old", a.old, a.old_file, &mut stdin)?;
    let new = resolve_text("--new", a.new, a.new_file, &mut stdin)?;
    let edit = match (old, new) {
        (Some(old), Some(new)) => Some(farm::DokEdit { old, new }),
        (None, None) => None,
        _ => anyhow::bail!("--old and --new go together: give both"),
    };
    let note = resolve_text("--note", a.note, a.note_file, &mut stdin)?;
    let mut meta = parse_meta_args(&a.meta, note.is_some())?;
    warn_branch_under_farm(&meta, farm.root());
    if let Some(rev) = &a.commit {
        let full = resolve_commit_arg(farm.root(), rev, note.is_some(), &meta)?;
        meta.push(("commit".to_string(), full));
    }
    let note = note.map(|text| farm::DokNote {
        text,
        meta,
        actor: actor::resolve(None),
    });
    if !a.add_tag.is_empty() || !a.remove_tag.is_empty() {
        let Some(dok) = farm.dok(path)? else {
            eprintln!("error: no dok {}", doks::normalize(path));
            std::process::exit(1);
        };
        let add = normalize_tags(&a.add_tag);
        let remove = normalize_tags(&a.remove_tag);
        let mut tags = dok.tags();
        for t in &add {
            if !tags.contains(t) {
                tags.push(t.clone());
            }
        }
        tags.retain(|t| !remove.contains(t));
        let v = if tags.is_empty() {
            fields::Value::Null
        } else {
            fields::Value::List(tags.into_iter().map(fields::Value::Plain).collect())
        };
        fields.push(("tags".into(), v));
    }
    if fields.is_empty() && body.is_none() && edit.is_none() && note.is_none() {
        anyhow::bail!(
            "nothing to set: give --set, --unset, {flag}, --old/--new or --note",
            flag = a.body_flag
        );
    }
    match farm.dok_set(
        path,
        &fields,
        body.as_deref(),
        edit.as_ref(),
        note.as_ref(),
        a.if_hash.as_deref(),
    )? {
        None => {
            eprintln!("error: no dok {}", doks::normalize(path));
            std::process::exit(1);
        }
        Some(done) => {
            let name = doks::normalize(path);
            if done.changed {
                println!("Updated {name}");
            } else {
                println!("No changes to {name}");
            }
            println!("hash: {}", done.hash);
        }
    }
    print_schema_warnings(farm, path, &fields)
}

/// `attachment list|rename|promote`, for any owner with attachments (and
/// the old `attachment`, `rename-attachment` and `promote`).
fn run_attachment(farm: &Farm, action: AttachmentAction) -> Result<()> {
    let owner_of = |arg: &str| -> Result<(Address, String)> {
        let owner = address::parse(farm.root(), arg)?;
        match owner.attachment_dir() {
            Some(dir) => Ok((owner, dir)),
            None => anyhow::bail!(
                "{}: {} has no attachments (its sibling directory is its original)",
                owner.label(),
                owner.a_kind()
            ),
        }
    };
    match action {
        AttachmentAction::List {
            owner,
            file,
            recursive,
            json,
        } => {
            let (owner, _) = owner_of(&owner)?;
            let label = owner.label();
            if !owner.exists(farm.root()) {
                eprintln!("no such {}: {label}", owner.kind().name);
                std::process::exit(1);
            }
            let file = file.map(|f| attachments::attachment_name_arg(farm.root(), &owner, &f));
            let found = match (&file, recursive) {
                (_, true) => farm::attachment_files_of(farm.root(), &owner, file.as_deref()),
                (Some(f), false) => farm::find_attachment_of(farm.root(), &owner, f)
                    .into_iter()
                    .collect(),
                (None, false) => farm::attachments_of(farm.root(), &owner),
            };
            if json {
                let items: Vec<serde_json::Value> = found
                    .iter()
                    .map(|a| {
                        // `path` is the farm-relative one, `file` the one on this
                        // machine (before the contract `path` held that).
                        // A directory's `name` and `path` end in `/`, as its
                        // link does; there is no separate key for it.
                        let dir = owner.attachment_dir().unwrap_or_default();
                        let name = format!("{}{}", a.name, if a.is_dir { "/" } else { "" });
                        serde_json::json!({
                            "kind": "attachment",
                            "path": format!("{dir}/{name}"),
                            "name": name,
                            "owner": label,
                            "file": a.path.display().to_string(),
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                for a in &found {
                    let slash = if a.is_dir { "/" } else { "" };
                    println!("{}{slash}", a.path.display());
                }
            }
            if found.is_empty() {
                match &file {
                    Some(f) => eprintln!("no attachment {f} on {label}"),
                    None => eprintln!("no attachments on {label}"),
                }
                std::process::exit(1);
            }
        }
        AttachmentAction::Rename { owner, old, new } => {
            use RenameAttachmentOutcome as R;
            let (owner, dir) = owner_of(&owner)?;
            let id = owner.label();
            let old = attachments::attachment_name_arg(farm.root(), &owner, &old);
            match farm.rename_attachment_of(&owner, &old, &new)? {
                R::Renamed { name, rewritten } => println!(
                    "renamed {old} -> {name} on {id} ({dir}/{name}); \
                     links rewritten in {rewritten} document(s)"
                ),
                R::Unchanged => println!("{old}: name unchanged"),
                refused => {
                    let why = match refused {
                        R::TaskNotFound => format!("no such {}: {id}", owner.kind().name),
                        R::NoSuchAttachment(n) => format!("no attachment {n} on {id} ({dir}/)"),
                        R::Invalid(n) if n.ends_with(".md") && owner.yak().is_none() => format!(
                            "{n}: a .md file beside a document would read as another document"
                        ),
                        R::Invalid(n) => format!("invalid attachment name: {n:?}"),
                        R::Collision(n) => format!("{id} already has an attachment named {n}"),
                        R::Renamed { .. } | R::Unchanged => unreachable!("handled above"),
                    };
                    eprintln!("error: {why}");
                    std::process::exit(1);
                }
            }
        }
        AttachmentAction::Promote { owner, file, dok } => {
            let (owner, dir) = owner_of(&owner)?;
            let actor = actor::resolve(None).unwrap_or_default();
            let file = attachments::attachment_name_arg(farm.root(), &owner, &file);
            let to = farm.promote_of(&owner, &file, dok.as_deref(), &actor)?;
            // As its links name it: `<id>/<file>` for a yak's, the farm path
            // for a document's.
            let from = owner.yak().unwrap_or(&dir);
            println!("Promoted {from}/{file} -> {to}; links to it now point there");
        }
    }
    Ok(())
}

fn run_dok_refs(farm: &Farm, path: &str, incoming: bool, json: bool) -> Result<()> {
    let path = doks::normalize(path);
    let Some((dok, _)) = farm.document_hashed(&path)? else {
        eprintln!("error: no document {path}");
        std::process::exit(1);
    };
    let edges: Vec<links::Edge> = if incoming {
        farm.links_to(&path, index::lookup::links_to(farm.root(), &path).as_ref())?
    } else {
        let ids = store::all_ids(farm.root());
        links::extract(&dok.body)
            .into_iter()
            .map(|f| links::Edge {
                from: path.clone(),
                line: f.line,
                link: links::parse(&f.dest, links::From::Dok(&path), |s| ids.contains(s)),
                dest: f.dest,
            })
            .collect()
    };
    // Incoming: what came of each referring yak (status, closing note,
    // release), one git call for all of them.
    let (by_yak, rest) = release::outcome::group_by_yak(&edges);
    let outcomes = if incoming && !by_yak.is_empty() {
        let ids: Vec<String> = by_yak.iter().map(|(id, _)| id.to_string()).collect();
        Some(release::outcome::of_yaks(farm, &env::current_dir()?, &ids)?)
    } else {
        None
    };
    if json {
        let rows: Vec<serde_json::Value> = edges
            .iter()
            .map(|e| {
                let mut row = serde_json::json!({
                    "from": e.from,
                    "line": e.line,
                    "dest": e.dest,
                    "target": links::label(&e.link),
                    "exists": links::exists(farm.root(), &e.link),
                });
                if let Some(o) = outcomes.as_ref().and_then(|o| o.get(&e.from)) {
                    row["title"] = o.title.clone().into();
                    row["status"] = o.status.as_str().into();
                    row["closing"] = match &o.closing {
                        Some(c) => {
                            serde_json::json!({"ts": c.ts, "actor": c.actor, "text": c.text})
                        }
                        None => serde_json::Value::Null,
                    };
                    row["release"] = o.release.clone().into();
                }
                row
            })
            .collect();
        let key = if incoming { "incoming" } else { "links" };
        let kind = kinds::of_path(&path, Some(&dok)).unwrap_or(&kinds::DOK);
        let mut doc = serde_json::json!({
            "kind": kind.name, "path": path, "title": dok.title(), key: rows,
        });
        if incoming {
            doc["releases_checked"] = outcomes.as_ref().is_some_and(|o| o.releases_checked).into();
        }
        json::print(&doc)?;
        return Ok(());
    }
    println!("{path}  {}", dok.title());
    if edges.is_empty() {
        println!("  (no {}links)", if incoming { "incoming " } else { "" });
    }
    if !incoming {
        for e in &edges {
            let mark = match links::exists(farm.root(), &e.link) {
                Some(false) => "  BROKEN",
                _ => "",
            };
            println!("  L{:<4} {}{mark}", e.line, links::label(&e.link));
        }
        return Ok(());
    }
    // A yak is one entry: its status and release, its closing note, then
    // its links. Docs and session notes keep a row per link.
    for (id, links) in &by_yak {
        let Some(o) = outcomes.as_ref().and_then(|o| o.get(id)) else {
            // Not a loadable yak (it vanished mid-run): the plain rows.
            for e in links {
                println!("  {}  L{}  {}", e.from, e.line, e.dest);
            }
            continue;
        };
        let release = match (
            &o.release,
            outcomes.as_ref().is_some_and(|o| o.releases_checked),
        ) {
            (Some(tag), _) => format!("  {tag}"),
            (None, true) => "  unreleased".to_string(),
            (None, false) => String::new(),
        };
        println!("  {id}  {}{release}", o.status.as_str());
        if let Some(c) = &o.closing {
            println!("    closed: {}", c.headline(100));
        }
        for e in links {
            println!("    L{}  {}", e.line, e.dest);
        }
    }
    for e in rest {
        println!("  {}  L{}  {}", e.from, e.line, e.dest);
    }
    Ok(())
}

fn render_refs(r: &TaskRefs) {
    println!("{}  {}", r.id, r.title);
    if r.entries.is_empty() {
        println!("  (no references)");
        return;
    }
    for e in &r.entries {
        let kind = match e.kind {
            RefKind::Parent => "parent",
            RefKind::Depends => "depends",
            RefKind::Mention => "mention",
        };
        let status = if e.resolved { "ok" } else { "DANGLING" };
        let loc = e.line.map(|n| format!("  body:L{n}")).unwrap_or_default();
        println!("  {kind:<8} {:<14} {status}{loc}", e.id);
    }
}

fn render_backrefs(r: &TaskBackRefs) {
    println!("{}  {}", r.id, r.title);
    if r.entries.is_empty() && r.docs.is_empty() {
        println!("  (no incoming references)");
        return;
    }
    for e in &r.entries {
        let loc = e.via.location();
        let loc = if loc.is_empty() {
            String::new()
        } else {
            format!("  {loc}")
        };
        println!(
            "  {:<8} {:<14} {}  {}{loc}",
            e.via.kind(),
            e.id,
            e.status.emoji(),
            e.title
        );
    }
    // Doks and session notes follow the yaks: `dok` or `session`, the path,
    // the line of the link, and the note it names when it names one.
    for d in &r.docs {
        let note = d
            .note
            .as_ref()
            .map(|n| format!("  {}#{n}", r.id))
            .unwrap_or_default();
        println!("  {:<8} {}:L{}{note}", doc_kind(&d.path), d.path, d.line);
    }
}

/// `dok` or `session`: what kind of farm document a back-reference sits in.
fn doc_kind(path: &str) -> &'static str {
    if path.starts_with(&format!("{}/", sessions::DIR)) {
        "session"
    } else {
        "dok"
    }
}

/// `refs --incoming --json`: `{kind, path, id, title, incoming: [...], docs:
/// [...]}`. Each `incoming` object is a referring yak's `kind`, `path`, `id`,
/// `title`, `status`, `via` (`child`/`depends`/`mention`), and for a mention
/// `in` (`title`/`body`/
/// `note`) plus `line` (body) or `ts` and `actor` (note, `actor` may be null).
/// Each `docs` object is a dok or session note that links the yak: `kind`
/// (`dok`/`session`), `path`, `line` and `note` (the yak note's timestamp, or
/// null for a link to the yak itself).
fn backrefs_json(r: &TaskBackRefs) -> serde_json::Value {
    use farm::BackRefVia;
    let incoming: Vec<serde_json::Value> = r
        .entries
        .iter()
        .map(|e| {
            let mut v = serde_json::json!({
                "kind": kinds::YAK.name,
                "path": query::yak_path(&e.id),
                "id": e.id,
                "title": e.title,
                "status": e.status.as_str(),
                "via": e.via.kind(),
            });
            let m = v.as_object_mut().expect("object");
            match &e.via {
                BackRefVia::Child | BackRefVia::Depends => {}
                BackRefVia::Title => {
                    m.insert("in".into(), "title".into());
                }
                BackRefVia::Body { line } => {
                    m.insert("in".into(), "body".into());
                    m.insert("line".into(), (*line).into());
                }
                BackRefVia::Note { ts, actor } => {
                    m.insert("in".into(), "note".into());
                    m.insert("ts".into(), ts.clone().into());
                    m.insert("actor".into(), actor.clone().into());
                }
            }
            v
        })
        .collect();
    let docs: Vec<serde_json::Value> = r
        .docs
        .iter()
        .map(|d| {
            serde_json::json!({
                "kind": doc_kind(&d.path),
                "path": d.path,
                "line": d.line,
                "note": d.note,
            })
        })
        .collect();
    serde_json::json!({
        "kind": kinds::YAK.name,
        "path": query::yak_path(&r.id),
        "id": r.id,
        "title": r.title,
        "incoming": incoming,
        "docs": docs,
    })
}

fn commit_json(c: &farm::CommitRef) -> serde_json::Value {
    serde_json::json!({ "sha": c.sha, "short": c.short, "subject": c.subject })
}

fn branch_json(b: &branchlog::BranchCommits) -> serde_json::Value {
    serde_json::json!({
        "branch": b.branch,
        "remote": b.remote,
        "tracking": b.tracking,
        "base": b.base,
        "fetched": b.fetched,
        "fetch_error": b.fetch_error,
        "error": b.error,
        "commits": b.commits.iter().map(|c| {
            let mut v = commit_json(c);
            v["checkpoint"] = serde_json::json!(b.is_checkpoint(c));
            v
        }).collect::<Vec<_>>(),
        "checkpoints": b.checkpoints.iter().map(|k| serde_json::json!({
            "commit": k.commit,
            "ts": k.ts,
            "actor": k.actor,
            "state": k.state.as_str(),
        })).collect::<Vec<_>>(),
    })
}

fn render_branches(c: &Commits) {
    for b in &c.branches {
        println!();
        let base = b
            .base
            .as_deref()
            .map(|x| format!(" (since {x})"))
            .unwrap_or_default();
        println!("Branch {}{base}:", b.tracking);
        if let Some(e) = &b.fetch_error {
            println!("  fetch failed: {e}");
        }
        match (&b.error, b.fetched) {
            (Some(e), _) => println!("  {e}"),
            (None, true) => println!("  fetched just now"),
            (None, false) => println!(
                "  as of the last fetch of {} (yaks commits --fetch refreshes it)",
                b.remote
            ),
        }
        if b.error.is_none() {
            if b.commits.is_empty() {
                println!("  (no commits beyond the base)");
            }
            for l in &b.commits {
                let mark = if b.is_checkpoint(l) {
                    "  \u{2190} checkpoint"
                } else {
                    ""
                };
                println!("  {} {}{mark}", l.short, l.subject);
            }
        }
        for k in &b.checkpoints {
            let short: String = k.commit.chars().take(7).collect();
            let who = k
                .actor
                .as_deref()
                .map(|a| format!(" [{a}]"))
                .unwrap_or_default();
            match k.state {
                branchlog::CheckpointState::Listed => {}
                branchlog::CheckpointState::InBase => println!(
                    "  checkpoint {short} ({}{who}) is already in the base: landed or merged",
                    k.ts
                ),
                branchlog::CheckpointState::NotOnBranch => println!(
                    "  checkpoint {short} ({}{who}) is NOT on {}: the branch was rewritten, or the commit was never pushed",
                    k.ts, b.tracking
                ),
            }
        }
    }
}

fn commits_json(c: &Commits) -> serde_json::Value {
    let recorded: Vec<_> = c
        .recorded
        .iter()
        .map(|r| {
            serde_json::json!({
                "kind": r.kind,
                "commit": r.commit,
                "source": r.source,
                "branch": r.branch,
                "ts": r.ts,
                "actor": r.actor,
                "found": r.found.as_ref().map(commit_json),
            })
        })
        .collect();
    serde_json::json!({
        "id": c.id,
        "code_repo": c.code_repo.as_ref().map(|p| p.display().to_string()),
        "recorded": recorded,
        "fetch": c.fetch,
        "branches": c.branches.iter().map(branch_json).collect::<Vec<_>>(),
        "named": c.by_message.iter().map(commit_json).collect::<Vec<_>>(),
        "farm_history": c.by_file.iter().map(commit_json).collect::<Vec<_>>(),
    })
}

fn render_commits(c: &Commits) {
    println!("Recorded in {}'s notes:", c.id);
    if c.recorded.is_empty() {
        println!("  (none)");
    }
    for r in &c.recorded {
        let short: String = r.commit.chars().take(7).collect();
        let branch = r
            .branch
            .as_deref()
            .map(|b| format!(" on {b}"))
            .unwrap_or_default();
        let what = match &r.found {
            Some(f) => f.subject.clone(),
            None => "(not in this repository)".to_string(),
        };
        let who = r
            .actor
            .as_deref()
            .map(|a| format!(" [{a}]"))
            .unwrap_or_default();
        println!("  {} {short}{branch}  {what}  ({}{who})", r.kind, r.ts);
    }
    render_branches(c);
    println!();
    match &c.code_repo {
        Some(top) => println!("Commits naming {} in {}:", c.id, top.display()),
        None => println!("Commits naming {}:", c.id),
    }
    if c.code_repo.is_none() {
        println!(
            "  (not run from a code checkout: only the farm is here, so nothing was searched; run yaks from the code repository or pass -C)"
        );
    } else if c.by_message.is_empty() {
        println!("  (none)");
    }
    for l in &c.by_message {
        println!("  {} {}", l.short, l.subject);
    }
    println!(
        "\nFarm history of {} (edits to the yak file, not code):",
        c.path.display()
    );
    if c.by_file.is_empty() {
        println!("  (none)");
    }
    for l in &c.by_file {
        println!("  {} {}", l.short, l.subject);
    }
}

/// The process's stdin as a one-shot text source for `--note -` and
/// `--description -`. There is only one stdin, so the second `-` in a call is
/// an error. The reader and tty flag are fields so the rules are unit-testable.
struct StdinText {
    reader: Box<dyn std::io::Read>,
    is_tty: bool,
    used: bool,
}

impl StdinText {
    fn real() -> Self {
        use std::io::IsTerminal;
        StdinText {
            reader: Box::new(std::io::stdin()),
            is_tty: std::io::stdin().is_terminal(),
            used: false,
        }
    }

    fn take(&mut self, flag: &str) -> Result<String> {
        if self.used {
            anyhow::bail!(
                "stdin can be read only once per command; `-` was given for more than one of --note/--description"
            );
        }
        self.used = true;
        if self.is_tty {
            anyhow::bail!(
                "{flag} - reads stdin, but stdin is a terminal; pipe or redirect the text in (a heredoc works: `{flag} - <<'EOF'`)"
            );
        }
        let mut text = String::new();
        self.reader
            .read_to_string(&mut text)
            .map_err(|e| anyhow::anyhow!("cannot read {flag} text from stdin: {e}"))?;
        Ok(text)
    }
}

/// Resolve a text flag that accepts inline text, `-` (stdin), or a `-file`
/// path (`-` there is stdin too). Text is stored as given except trailing line
/// terminators are trimmed (a heredoc/`echo` always adds one); interior and
/// leading whitespace survive. Text from stdin or a file that is empty (or only
/// whitespace) is an error rather than an empty note. Inline text is returned
/// untouched, so `--description ""` still clears a body. Inline-plus-file is
/// rejected by clap (`conflicts_with`).
fn resolve_text(
    flag: &str,
    inline: Option<String>,
    file: Option<String>,
    stdin: &mut StdinText,
) -> Result<Option<String>> {
    let (text, origin) = match (inline, file) {
        (Some(t), _) if t != "-" => return Ok(Some(t)),
        (None, None) => return Ok(None),
        (_, Some(path)) if path != "-" => (
            std::fs::read_to_string(&path)
                .map_err(|e| anyhow::anyhow!("cannot read {flag}-file {path}: {e}"))?,
            format!("{flag}-file {path}"),
        ),
        _ => (stdin.take(flag)?, format!("{flag} - (stdin)")),
    };
    if text.trim().is_empty() {
        anyhow::bail!("{origin} is empty; refusing to store an empty text");
    }
    Ok(Some(text.trim_end_matches(['\n', '\r']).to_string()))
}

/// Gather the text `scan-ids` should scan: the contents of `file` (when given)
/// and piped stdin (when stdin is not a terminal), so a file arg, a `... |`
/// pipe, or both together all work. Joined with a newline so line numbers stay
/// sane across the two sources.
fn read_scan_input(file: Option<&str>) -> Result<String> {
    use std::io::{IsTerminal, Read};
    let mut text = String::new();
    if let Some(path) = file {
        let body = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("cannot read {path}: {e}"))?;
        text.push_str(&body);
    }
    if !std::io::stdin().is_terminal() {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s)?;
        if !s.is_empty() {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&s);
        }
    }
    Ok(text)
}

/// Report the yak-ids `scan-ids` found. Text mode prints one `line:col  id`
/// per hit (nothing when clean); JSON mode emits an array of `{line,col,id}`.
/// The non-zero exit is the caller's job so this stays a pure renderer.
fn render_scan_ids(found: &[refs::FoundRef], json: bool) -> Result<()> {
    if json {
        let arr: Vec<serde_json::Value> = found
            .iter()
            .map(|f| serde_json::json!({ "line": f.line, "col": f.col, "id": f.id }))
            .collect();
        json::print(&serde_json::Value::Array(arr))?;
    } else {
        for f in found {
            println!("{}:{}  {}", f.line, f.col, f.id);
        }
    }
    Ok(())
}

fn render_show(s: &Show, zone: zone::Zone) {
    let t = &s.task;
    println!("id:       {}", t.id);
    println!("title:    {}", t.title);
    println!("status:   {:?}", t.status);
    println!("type:     {}", t.kind);
    println!("priority: {}", t.priority);
    if let Some(c) = &t.created {
        println!("created:  {c}");
    }
    if let Some(p) = &t.parent {
        println!("parent:   {p}");
    }
    if !t.tags.is_empty() {
        println!("tags:     {}", t.tags.join(", "));
    }
    if !t.depends_on.is_empty() {
        println!("depends:  {}", t.depends_on.join(", "));
    }
    if let Some(src) = &t.source {
        println!("source:   {src}");
    }
    if !t.prs.is_empty() {
        println!("prs:      {}", t.prs.join(", "));
    }
    if let Some(n) = &t.needs {
        println!("needs:    {n}");
    }
    for key in recur::KEYS {
        if let Some(v) = t.fields.get(key).and_then(|v| v.as_str().map(String::from)) {
            let late = if key == recur::DUE && recur::is_overdue(t, chrono::Utc::now(), zone) {
                " (overdue)"
            } else {
                ""
            };
            println!("{key:<9} {v}{late}");
        }
    }
    // Preserved but unmodeled frontmatter (`Task::extra`), surfaced read-only so a
    // hand-added/newer key is visible in `show` without this binary owning it.
    let mut other = t.extra();
    for key in recur::KEYS {
        if t.fields.get(key).is_some_and(|v| v.as_str().is_some()) {
            other.remove(key);
        }
    }
    if !other.is_empty() {
        println!("\nOther fields:");
        for line in other.lines() {
            println!("  {line}");
        }
    }
    if !t.body.is_empty() {
        println!("\n{}", t.body);
    }
    if !s.children.is_empty() {
        println!("\nChildren:");
        for c in &s.children {
            println!("  [{}] {}  {}", c.status.glyph(), c.id, c.title);
        }
    }
}

/// A yak's row ([`columns::Columns::yak`]) at the time of the command.
fn yak_columns(t: &Task, zone: zone::Zone) -> columns::Columns {
    columns::Columns::yak(t, chrono::Utc::now(), zone)
}

/// The width of the terminal standard output is, `None` when it is piped.
fn stdout_width() -> Option<usize> {
    use std::io::IsTerminal;
    if !std::io::stdout().is_terminal() {
        return None;
    }
    let cols = ratatui::crossterm::terminal::size().map_or(80, |(w, _)| w);
    Some(cols.max(20) as usize)
}

/// The CLI's layout of `rows`: fitted to the terminal on a tty, unpadded
/// when piped ([`columns::Layout`]).
fn cli_layout(rows: &[columns::Columns]) -> columns::Layout {
    match stdout_width() {
        Some(w) => columns::Layout::fitted(rows, w, columns::KEY_W),
        None => columns::Layout::PIPED,
    }
}

/// How a listing writes a document's key: its file name in a tree; flat,
/// its display key on a terminal and its farm path when piped (what a
/// script or an agent can pass back to `show`).
fn doc_key_form(tree: bool) -> columns::KeyForm {
    match (tree, stdout_width()) {
        (true, _) => columns::KeyForm::Tree,
        (false, Some(_)) => columns::KeyForm::Flat,
        (false, None) => columns::KeyForm::Path,
    }
}

/// Print `rows` in the one column layout ([`cli_layout`]).
fn print_columns(rows: &[columns::Columns]) {
    let layout = cli_layout(rows);
    for c in rows {
        println!("{}", layout.line(c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stdin(text: &'static str, is_tty: bool) -> StdinText {
        StdinText {
            reader: Box::new(text.as_bytes()),
            is_tty,
            used: false,
        }
    }

    #[test]
    fn resolve_text_refuses_a_terminal_stdin_instead_of_hanging() {
        let mut s = stdin("never read", true);
        let e = resolve_text("--note", Some("-".into()), None, &mut s).unwrap_err();
        assert!(e.to_string().contains("stdin is a terminal"), "{e}");
    }

    #[test]
    fn resolve_text_reads_stdin_once() {
        let mut s = stdin("a\n\nb\n", false);
        let got = resolve_text("--note", Some("-".into()), None, &mut s).unwrap();
        assert_eq!(got.as_deref(), Some("a\n\nb"));
        let e = resolve_text("--description", Some("-".into()), None, &mut s).unwrap_err();
        assert!(e.to_string().contains("only once"), "{e}");
    }

    #[test]
    fn resolve_text_passes_inline_and_absent_through() {
        let mut s = stdin("unused", true);
        assert_eq!(resolve_text("--note", None, None, &mut s).unwrap(), None);
        let got = resolve_text("--note", Some("x\n".into()), None, &mut s).unwrap();
        assert_eq!(got.as_deref(), Some("x\n"), "inline text is not trimmed");
        assert!(!s.used);
    }

    #[test]
    fn run_verify_command_reports_pass_and_fail() {
        let (ok, verdict) = run_verify_command("true").unwrap();
        assert!(ok);
        assert_eq!(verdict, "PASS (exit 0)");
        let (ok, verdict) = run_verify_command("exit 3").unwrap();
        assert!(!ok);
        assert_eq!(verdict, "FAIL (exit 3)");
    }

    /// A temp farm with one yak per status directory (`yak-0001` hairy,
    /// `-0002` shaving, `-0003` shorn, `-0004` dead; 0003 carries label `cli`).
    fn path_farm(tag: &str) -> (PathBuf, Farm) {
        let parent = env::temp_dir().join(format!("yaks-path-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&parent);
        let root = parent.join(".yaks");
        std::fs::create_dir_all(&root).unwrap();
        for (n, st) in [
            (1, Status::Hairy),
            (2, Status::Shaving),
            (3, Status::Shorn),
            (4, Status::Dead),
        ] {
            let mut t = task();
            t.id = format!("yak-000{n}");
            t.status = st;
            if n == 3 {
                t.tags = vec!["cli".into()];
            }
            store::write::save(&root, &t).unwrap();
        }
        let farm = match Farm::at(&root) {
            Ok(f) => f,
            Err(_) => panic!("failed to open temp farm"),
        };
        (root, farm)
    }

    /// Run `run_path`; returns (exit code, stdout lines, stderr).
    fn path_cmd(
        farm: &Farm,
        ids: &[&str],
        filter: FilterFlags,
        all: bool,
    ) -> (i32, Vec<String>, String) {
        let ids: Vec<String> = ids.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_path(farm, &ids, filter, all, &mut out, &mut err).unwrap();
        let lines = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        (code, lines, String::from_utf8(err).unwrap())
    }

    #[test]
    fn path_resolves_a_yak_in_each_status_dir() {
        let (root, farm) = path_farm("each");
        // One flat path per yak, whatever its status.
        for id in ["yak-0001", "yak-0002", "yak-0003", "yak-0004"] {
            let (code, out, _) = path_cmd(&farm, &[id], FilterFlags::default(), false);
            let want = store::task_path(&root, id);
            assert_eq!(code, 0);
            assert_eq!(out, vec![want.display().to_string()]);
            assert!(want.is_file());
        }
    }

    #[test]
    fn path_is_stable_across_a_transition() {
        let (root, farm) = path_farm("move");
        let before = farm.path_of("yak-0001").unwrap();
        store::move_task(&root, "yak-0001", Status::Shorn, None).unwrap();
        assert_eq!(farm.path_of("yak-0001").unwrap(), before);
        assert_eq!(before, store::task_path(&root, "yak-0001"));
    }

    #[test]
    fn path_takes_several_ids_in_order() {
        let (root, farm) = path_farm("many");
        let (code, out, _) = path_cmd(
            &farm,
            &["yak-0003", "yak-0001"],
            FilterFlags::default(),
            false,
        );
        assert_eq!(code, 0);
        assert_eq!(
            out,
            vec![
                store::task_path(&root, "yak-0003").display().to_string(),
                store::task_path(&root, "yak-0001").display().to_string(),
            ]
        );
    }

    #[test]
    fn path_unknown_id_fails_but_still_prints_known_ones() {
        let (root, farm) = path_farm("unknown");
        let (code, out, err) = path_cmd(
            &farm,
            &["yak-0001", "yak-nope"],
            FilterFlags::default(),
            false,
        );
        assert_eq!(code, 1);
        assert_eq!(
            out,
            vec![store::task_path(&root, "yak-0001").display().to_string()]
        );
        assert!(err.contains("no such task: yak-nope"), "{err}");
    }

    #[test]
    fn path_filter_form_selects_like_list() {
        let (root, farm) = path_farm("filter");
        let by = |f: FilterFlags, all| path_cmd(&farm, &[], f, all);
        let label = FilterFlags {
            tag: vec!["cli".into()],
            ..Default::default()
        };
        let (code, out, _) = by(label, false);
        assert_eq!(code, 0);
        assert_eq!(
            out,
            vec![store::task_path(&root, "yak-0003").display().to_string()]
        );

        // Dead yaks are excluded by default, included with --all, and always
        // reachable by an explicit --status dead.
        let herd = || FilterFlags {
            herd: vec!["yak".into()],
            ..Default::default()
        };
        assert_eq!(by(herd(), false).1.len(), 3);
        assert_eq!(by(herd(), true).1.len(), 4);
        let dead = FilterFlags {
            status: vec!["dead".into()],
            ..Default::default()
        };
        assert_eq!(
            by(dead, false).1,
            vec![store::task_path(&root, "yak-0004").display().to_string()]
        );
    }

    #[test]
    fn path_with_nothing_prints_the_farm_root_and_refuses_ids_plus_filter() {
        let (root, farm) = path_farm("xor");
        // Which farm am I on?
        let (code, out, err) = path_cmd(&farm, &[], FilterFlags::default(), false);
        assert_eq!((code, out), (0, vec![root.display().to_string()]));
        assert!(err.is_empty(), "{err}");
        let label = FilterFlags {
            tag: vec!["cli".into()],
            ..Default::default()
        };
        let (code, out, _) = path_cmd(&farm, &["yak-0001"], label, false);
        assert_eq!((code, out.len()), (1, 0));
        // `--all` with ids is the same usage error.
        let (code, out, _) = path_cmd(&farm, &["yak-0001"], FilterFlags::default(), true);
        assert_eq!((code, out.len()), (1, 0));
    }

    #[test]
    fn path_all_alone_lists_every_yak_dead_included() {
        // yaks-d794: `--all` alone used to print the farm root.
        let (root, farm) = path_farm("all");
        let (code, out, _) = path_cmd(&farm, &[], FilterFlags::default(), true);
        assert_eq!(code, 0);
        let mut want: Vec<String> = ["yak-0001", "yak-0002", "yak-0003", "yak-0004"]
            .iter()
            .map(|id| store::task_path(&root, id).display().to_string())
            .collect();
        let mut got = out;
        want.sort();
        got.sort();
        assert_eq!(got, want);
    }

    fn task() -> Task {
        Task {
            id: "yak-0001".into(),
            title: "a title".into(),
            kind: "feature".into(),
            priority: 3,
            status: Status::Hairy,
            created: None,
            parent: None,
            tags: vec![],
            depends_on: vec![],
            source: None,
            prs: Vec::new(),
            needs: None,
            verify: None,
            doc: Default::default(),
        }
    }

    #[test]
    fn a_row_marks_needs_blocked() {
        let mut t = task();
        t.needs = Some("human".into());
        let row = columns::Layout::PIPED.line(&yak_columns(&t, zone::Zone::Machine));
        // A blocked yak carries a visible, greppable marker naming who it needs.
        assert!(row.contains("\u{26a0} needs:human"), "row was: {row:?}");
    }

    #[test]
    fn a_ready_row_has_no_needs_marker() {
        // A ready yak (needs == None) must stay distinguishable: no marker at all.
        let row = columns::Layout::PIPED.line(&yak_columns(&task(), zone::Zone::Machine));
        assert!(!row.contains("needs:"), "row was: {row:?}");
        assert!(!row.contains('\u{26a0}'), "row was: {row:?}");
    }
}
