//! The architecture ratchet (yaks-9fd2, design:
//! `/doks/design/architecture-boundaries.md`, "Enforcement").
//!
//! It reads `src/` as text and checks the boundaries the design draws: who
//! may run `git`, who may name `.git/` internals, which way module edges
//! point, where process-wide caches and farm walkers live, and what the TUI
//! may call around `Farm`. Today's violations are written down below as an
//! allowlist with exact counts. A new violation fails the test, and so does a
//! fixed one that is still listed: lower the count (or delete the line) in
//! the same change, so the list only ever shrinks.
//!
//! The scan skips comments, string contents (except where a rule looks for a
//! literal) and `#[cfg(test)]` code, including test-only module files. It is
//! textual: it catches the patterns it names, not every way around them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// The layers (bottom to top). A module may use modules in its own layer or
// below. Every top-level module of the crate must be placed here: a new one
// fails `every_module_has_a_layer` until it is.

const LAYERS: &[(&str, &[&str])] = &[
    (
        "L0 vocabulary",
        &[
            "model", "document", "fields", "matcher", "zone", "wait", "skills", "times",
        ],
    ),
    (
        "L1 git",
        &["git", "gitrepo", "hosting", "branchfarm", "actor"],
    ),
    (
        "L2 farm read",
        &[
            "store",
            "notes",
            "discovery",
            "layout",
            "farmconfig",
            "farmschema",
            "doks",
            "sessions",
            "sources",
            "links",
            "locate",
            "neighbors",
            "refs",
            "entries",
            "query",
            "filter",
            "recur",
            "lens",
            "rollup",
            "rows",
            "schemas",
            "kinds",
            "markdown_lint",
            "lintfacts",
            "archive",
            "address",
            "columns",
            "attachments",
            "changeset",
            "changeline",
            "privatefarm",
        ],
    ),
    (
        "L3 farm tx",
        &[
            "farmlock",
            "autocommit",
            "commit",
            "changes",
            "status",
            "mergedriver",
            "conflicts",
            "sync",
            "yakcommits",
            "branchlog",
            "migrate12",
            "migrate11",
            "migrate10",
            "migrate",
            "relocate",
            "index",
        ],
    ),
    ("L4 handle", &["farm", "farmops"]),
    (
        "L5 commands",
        &[
            "find",
            "farms",
            "check",
            "preflight",
            "land",
            "release",
            "weight",
            "sheds",
            "init",
            "brief",
            "tick",
            "context",
            "open",
            "goto",
            "userconfig",
            "json",
            "render",
            "views",
        ],
    ),
    ("L6 frontends", &["main", "tui", "help", "clipboard"]),
];

/// Module edges that point up a layer: `(from, to)`. None since slice 6
/// (yaks-a19a): the module graph is layered. A new one is a decision, made
/// here with its reason, not a way around the layers.
const UPWARD_EDGES: &[(&str, &str)] = &[];

// ---------------------------------------------------------------------------
// Allowlists: file (relative to `src/`) -> how many matches it holds today.

/// `Command::new("git")` outside `src/git/`: none since slice 3 (yaks-d65a).
/// Every git process starts at `crate::git::command`.
const GIT_SPAWNS: &[(&str, usize)] = &[];

/// Literals naming paths into git's own files (`".git"`, `join("HEAD")`,
/// `reftable`, `commondir`, `packed-refs`) outside `src/git/` (slices 3-4).
const GIT_INTERNALS: &[(&str, usize)] = &[
    ("discovery.rs", 1),
    ("entries.rs", 3),
    ("gitrepo.rs", 1),
    ("hosting.rs", 1),
    ("layout.rs", 3), // classify: the one rule that names .git
    ("preflight.rs", 1),
    ("skills.rs", 2),
    ("sources.rs", 1),
];

/// Process-wide mutable statics (`Mutex`, `RwLock`, `OnceLock`, `LazyLock`,
/// atomics, `thread_local!`). The ones that cache git facts or carry write
/// policy go in slices 4 and 9; the rest are listed with their reason.
const STATICS: &[(&str, usize)] = &[
    ("actor.rs", 3),       // --as name, warn-once flags
    ("autocommit.rs", 5), // MODE (the TUI's choices: coalesce, defer; yaks-768f), LAST_ERROR (read by the UI), OURS; MECHANICAL thread_local (yaks-304e)
    ("clipboard.rs", 1),  // the system clipboard handle
    ("entries.rs", 1),    // archive index cache, keyed by (path, mtime, size)
    ("farmlock.rs", 1), // PENDING: deferred commits in flight (yaks-768f), told apart from a sync holding the lock
    ("git/facts.rs", 1), // the one registry of git facts (slice 4)
    ("lens.rs", 1),     // warn-once set
    ("mergedriver.rs", 1), // temp-file counter
    ("query.rs", 2),    // empty defaults
    ("tui/detail.rs", 2), // image dimensions, thread_local (UI thread)
];

/// `read_dir(` call sites. Walks over the farm's content move to
/// `farm::layout::walk` in slice 7 (yaks-158b); what stays lists a non-farm
/// directory or one level of a known layout.
const READ_DIRS: &[(&str, usize)] = &[
    ("archive.rs", 1),
    ("check.rs", 1),
    ("conflicts.rs", 1),
    ("discovery.rs", 1),
    ("doks.rs", 2),
    ("entries.rs", 1),
    ("farm.rs", 2),
    ("farmschema.rs", 1),
    ("index/mod.rs", 1),
    ("layout.rs", 3), // yak_files, herd_dirs, walk_files: the farm walks
    ("migrate.rs", 5),
    ("migrate10.rs", 5),
    ("migrate11.rs", 2),
    ("migrate12.rs", 6),
    ("schemas.rs", 1),
    ("sessions.rs", 1),
    ("skills.rs", 1),
    ("sources.rs", 5),
    ("tui/doks_tab.rs", 1),
    ("tui/drafts.rs", 1),
    ("tui/fuzzy.rs", 1),
    ("views.rs", 1),
];

/// The commit plumbing (`read-tree`, `write-tree`, `commit-tree`,
/// `update-ref`) outside `src/git/`: farm commits are built by
/// `git::write` (yaks-6a75), so a faster builder is a change there alone.
const COMMIT_PLUMBING: &[(&str, usize)] = &[
    ("land.rs", 1), // lands a worker's commit in the code repository, not a farm commit
];

/// The TUI reaching around `Farm`: the farm lock and raw writes, the commit
/// and sync commands, the per-change commit, git helpers. Since yaks-6115 the
/// TUI's farm operations are `Farm` methods (`farmops`); what is left reads a
/// code commit, nothing of the farm.
const TUI_AROUND_FARM: &[(&str, usize)] = &[
    ("tui/commitview.rs", 3), // read-only views of a code commit (gitrepo::commit_info, commit_file_diff)
    ("tui/takeout.rs", 1),    // read-only: resolves a code commit sha for a link
];

// ---------------------------------------------------------------------------

fn src_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// One source file, with comments blanked and `#[cfg(test)]` items blanked.
/// `code` also blanks string contents (for rules about code); `lits` keeps
/// them (for rules about literals).
struct Source {
    rel: String,
    code: String,
    lits: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Class {
    Code,
    Comment,
    Str,
}

/// Classify every byte of Rust source: code, comment, or string/char
/// literal contents (the quotes themselves count as code).
fn classify(src: &str) -> Vec<Class> {
    let b = src.as_bytes();
    let mut out = vec![Class::Code; b.len()];
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                out[i] = Class::Comment;
                i += 1;
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    out[i] = Class::Comment;
                    out[i + 1] = Class::Comment;
                    i += 2;
                } else if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    out[i] = Class::Comment;
                    out[i + 1] = Class::Comment;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out[i] = Class::Comment;
                    i += 1;
                }
            }
        } else if c == b'r'
            && (b.get(i + 1) == Some(&b'"') || b.get(i + 1) == Some(&b'#'))
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            // Raw string r"..." / r#"..."#.
            let mut j = i + 1;
            let mut hashes = 0;
            while b.get(j) == Some(&b'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) != Some(&b'"') {
                i += 1;
                continue;
            }
            j += 1;
            let start = j;
            loop {
                if j >= b.len() {
                    break;
                }
                if b[j] == b'"' && (0..hashes).all(|k| b.get(j + 1 + k) == Some(&b'#')) {
                    break;
                }
                j += 1;
            }
            for k in start..j.min(b.len()) {
                out[k] = Class::Str;
            }
            i = j + 1 + hashes;
        } else if c == b'"' {
            let mut j = i + 1;
            while j < b.len() && b[j] != b'"' {
                if b[j] == b'\\' {
                    out[j] = Class::Str;
                    j += 1;
                }
                if j < b.len() {
                    out[j] = Class::Str;
                }
                j += 1;
            }
            i = j + 1;
        } else if c == b'\'' {
            // A char literal ('x', '\n', '\u{..}'), not a lifetime ('a).
            let close = if b.get(i + 1) == Some(&b'\\') {
                (i + 2..b.len().min(i + 12)).find(|&k| b[k] == b'\'')
            } else {
                // One UTF-8 char then a quote.
                let len = utf8_len(b.get(i + 1).copied().unwrap_or(0));
                (b.get(i + 1 + len) == Some(&b'\'')).then_some(i + 1 + len)
            };
            match close {
                Some(e) => {
                    for k in i + 1..e {
                        out[k] = Class::Str;
                    }
                    i = e + 1;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    out
}

fn utf8_len(first: u8) -> usize {
    match first {
        0..=0x7f => 1,
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        _ => 4,
    }
}

/// Blank `#[cfg(test)]` items: the attribute through the end of the item it
/// guards (a `;` or a balanced `{}` block, counting only code bytes).
/// Returns the names of `#[cfg(test)] mod name;` declarations (test-only
/// module files).
fn blank_test_items(text: &mut Vec<u8>, class: &[Class]) -> Vec<String> {
    let mut test_mods = Vec::new();
    let needle = b"#[cfg(test)]";
    let mut i = 0;
    while i + needle.len() <= text.len() {
        if class[i] != Class::Code || &text[i..i + needle.len()] != needle {
            i += 1;
            continue;
        }
        let start = i;
        let mut j = i + needle.len();
        while j < text.len() && !(class[j] == Class::Code && (text[j] == b'{' || text[j] == b';')) {
            j += 1;
        }
        let header = String::from_utf8_lossy(&text[start + needle.len()..j]).to_string();
        let end = if j < text.len() && text[j] == b';' {
            if let Some(name) = header.trim().strip_prefix("mod ") {
                test_mods.push(name.trim().to_string());
            } else if let Some(name) = header.trim().strip_prefix("pub(crate) mod ") {
                test_mods.push(name.trim().to_string());
            }
            j + 1
        } else {
            let mut depth = 0;
            let mut k = j;
            while k < text.len() {
                if class[k] == Class::Code {
                    if text[k] == b'{' {
                        depth += 1;
                    } else if text[k] == b'}' {
                        depth -= 1;
                        if depth == 0 {
                            k += 1;
                            break;
                        }
                    }
                }
                k += 1;
            }
            k
        };
        let end = end.min(text.len());
        for b in &mut text[start..end] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
        i = end;
    }
    test_mods
}

/// Every non-test source file under `src/`.
fn sources() -> Vec<Source> {
    let root = src_root();
    let mut files = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                files.push(p);
            }
        }
    }
    files.sort();
    let mut test_only: BTreeSet<PathBuf> = BTreeSet::new();
    let mut parsed = Vec::new();
    for p in &files {
        let raw = std::fs::read_to_string(p).unwrap();
        let class = classify(&raw);
        let mut text = raw.clone().into_bytes();
        let mods = blank_test_items(&mut text, &class);
        // A file's child modules live in `<dir>/<stem>/` (or `<dir>/` for
        // main.rs and mod.rs).
        let stem = p.file_stem().unwrap().to_string_lossy().to_string();
        let child_dir = if stem == "main" || stem == "mod" {
            p.parent().unwrap().to_path_buf()
        } else {
            p.with_extension("")
        };
        for m in mods {
            test_only.insert(child_dir.join(format!("{m}.rs")));
            test_only.insert(child_dir.join(&m).join("mod.rs"));
            test_only.insert(child_dir.join(&m));
        }
        parsed.push((p.clone(), text, class));
    }
    parsed
        .into_iter()
        .filter(|(p, _, _)| !test_only.iter().any(|t| p == t || p.starts_with(t)))
        .map(|(p, text, class)| {
            let mut code = text.clone();
            let mut lits = text;
            for (k, c) in class.iter().enumerate() {
                match c {
                    Class::Comment => {
                        if code[k] != b'\n' {
                            code[k] = b' ';
                            lits[k] = b' ';
                        }
                    }
                    Class::Str => {
                        if code[k] != b'\n' {
                            code[k] = b' ';
                        }
                    }
                    Class::Code => {}
                }
            }
            Source {
                rel: p
                    .strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
                code: String::from_utf8_lossy(&code).into_owned(),
                lits: String::from_utf8_lossy(&lits).into_owned(),
            }
        })
        .collect()
}

/// The crate's top-level module a file belongs to (`tui/x.rs` -> `tui`).
fn top_module(rel: &str) -> String {
    let first = rel.split('/').next().unwrap();
    first.strip_suffix(".rs").unwrap_or(first).to_string()
}

fn layer_of(module: &str) -> Option<usize> {
    LAYERS.iter().position(|(_, ms)| ms.contains(&module))
}

/// `(from, to)` module edges, from `crate::x` paths (and, in `main.rs`, the
/// crate root, bare `x::` paths).
fn edges(srcs: &[Source]) -> BTreeMap<(String, String), String> {
    let modules: BTreeSet<String> = srcs.iter().map(|s| top_module(&s.rel)).collect();
    let mut out = BTreeMap::new();
    for s in srcs {
        let from = top_module(&s.rel);
        let text = &s.code;
        let mut add = |to: &str, at: usize| {
            if to != from && modules.contains(to) {
                let line = text[..at].matches('\n').count() + 1;
                out.entry((from.clone(), to.to_string()))
                    .or_insert_with(|| format!("{}:{line}", s.rel));
            }
        };
        let bytes = text.as_bytes();
        let ident = |k: usize| -> (String, usize) {
            let mut e = k;
            while e < bytes.len() && (bytes[e].is_ascii_alphanumeric() || bytes[e] == b'_') {
                e += 1;
            }
            (text[k..e].to_string(), e)
        };
        let mut k = 0;
        while let Some(off) = text[k..].find("crate::") {
            let at = k + off;
            let after = at + "crate::".len();
            if bytes.get(after) == Some(&b'{') {
                // `crate::{a, b::c, ...}`: each top-level name in the group.
                let close = text[after..].find('}').map_or(text.len(), |e| after + e);
                let mut depth = 0;
                let mut start = after + 1;
                for (q, ch) in text[after + 1..close].char_indices() {
                    let q = after + 1 + q;
                    match ch {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        ',' if depth == 0 => {
                            let name = text[start..q].trim().split("::").next().unwrap_or("");
                            add(name.trim(), at);
                            start = q + 1;
                        }
                        _ => {}
                    }
                }
                let name = text[start..close].trim().split("::").next().unwrap_or("");
                add(name.trim(), at);
                k = after;
            } else {
                let (name, e) = ident(after);
                add(&name, at);
                k = e.max(after);
            }
        }
        if from == "main" {
            // The crate root names its modules directly: `store::x`.
            let mut k = 0;
            while let Some(off) = text[k..].find("::") {
                let at = k + off;
                let mut b0 = at;
                while b0 > 0 && (bytes[b0 - 1].is_ascii_alphanumeric() || bytes[b0 - 1] == b'_') {
                    b0 -= 1;
                }
                let preceded_by_path = b0 >= 2 && &text[b0 - 2..b0] == "::";
                if !preceded_by_path && b0 < at {
                    add(&text[b0..at], b0);
                }
                k = at + 2;
            }
        }
    }
    out
}

/// Count `pattern` matches per file, over `text(source)`, for files `scope`
/// selects.
fn count(
    srcs: &[Source],
    scope: impl Fn(&str) -> bool,
    text: impl Fn(&Source) -> &str,
    matches: impl Fn(&str) -> Vec<usize>,
) -> BTreeMap<String, (usize, usize)> {
    let mut out = BTreeMap::new();
    for s in srcs.iter().filter(|s| scope(&s.rel)) {
        let t = text(s);
        let hits = matches(t);
        if let Some(&first) = hits.first() {
            let line = t[..first].matches('\n').count() + 1;
            out.insert(s.rel.clone(), (hits.len(), line));
        }
    }
    out
}

fn find_all(t: &str, needles: &[&str]) -> Vec<usize> {
    let mut v: Vec<usize> = needles
        .iter()
        .flat_map(|n| t.match_indices(n).map(|(i, _)| i).collect::<Vec<_>>())
        .collect();
    v.sort();
    v
}

/// Compare what the scan found with the allowlist, both ways.
fn ratchet(rule: &str, found: BTreeMap<String, (usize, usize)>, allowed: &[(&str, usize)]) {
    let allowed: BTreeMap<&str, usize> = allowed.iter().copied().collect();
    let mut problems = Vec::new();
    for (file, (n, line)) in &found {
        match allowed.get(file.as_str()) {
            None => problems.push(format!("  new: {file}:{line} ({n})")),
            Some(&a) if *n > a => {
                problems.push(format!("  more: {file}:{line} has {n}, allowed {a}"))
            }
            Some(&a) if *n < a => problems.push(format!(
                "  fewer: {file} has {n}, allowed {a}: lower its count in the allowlist"
            )),
            _ => {}
        }
    }
    for (file, a) in &allowed {
        if !found.contains_key(*file) {
            problems.push(format!(
                "  gone: {file} (allowed {a}): delete its line from the allowlist"
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "{rule}: the code no longer matches the allowlist in tests/architecture.rs \
         (design: /doks/design/architecture-boundaries.md, \"Enforcement\").\n\
         A new or extra match goes around a boundary: use the module that owns it.\n\
         A fixed one: shrink the list in the same change.\n{}",
        problems.join("\n")
    );
}

#[test]
fn every_module_has_a_layer() {
    let srcs = sources();
    let modules: BTreeSet<String> = srcs.iter().map(|s| top_module(&s.rel)).collect();
    let missing: Vec<_> = modules.iter().filter(|m| layer_of(m).is_none()).collect();
    assert!(
        missing.is_empty(),
        "modules with no layer in tests/architecture.rs LAYERS: {missing:?}"
    );
    let placed: Vec<&str> = LAYERS
        .iter()
        .flat_map(|(_, ms)| ms.iter().copied())
        .collect();
    let stale: Vec<_> = placed.iter().filter(|m| !modules.contains(**m)).collect();
    assert!(
        stale.is_empty(),
        "LAYERS names modules that no longer exist: {stale:?}"
    );
}

#[test]
fn module_edges_point_down() {
    let srcs = sources();
    let allowed: BTreeSet<(&str, &str)> = UPWARD_EDGES.iter().copied().collect();
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for ((from, to), at) in edges(&srcs) {
        let (Some(lf), Some(lt)) = (layer_of(&from), layer_of(&to)) else {
            continue; // every_module_has_a_layer reports it
        };
        if lt > lf {
            seen.insert((from.clone(), to.clone()));
            if !allowed.contains(&(from.as_str(), to.as_str())) {
                problems.push(format!(
                    "  new: {from} ({}) -> {to} ({}) at {at}",
                    LAYERS[lf].0, LAYERS[lt].0
                ));
            }
        }
    }
    for (from, to) in &allowed {
        if !seen.contains(&(from.to_string(), to.to_string())) {
            problems.push(format!(
                "  gone: {from} -> {to}: delete it from UPWARD_EDGES"
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "module edges against the layers in tests/architecture.rs \
         (design: /doks/design/architecture-boundaries.md):\n{}",
        problems.join("\n")
    );
}

#[test]
fn only_the_git_module_runs_git() {
    let srcs = sources();
    let found = count(
        &srcs,
        |rel| !rel.starts_with("git/"),
        |s| &s.lits,
        |t| find_all(t, &["Command::new(\"git\")"]),
    );
    ratchet("only_the_git_module_runs_git", found, GIT_SPAWNS);
}

#[test]
fn only_the_git_module_names_git_internals() {
    let srcs = sources();
    // Paths into a git dir, not git's arguments (`"HEAD"` as a rev is a
    // query, and the typed reads of slice 10 take those).
    let needles = [
        "\".git\"",
        "\".git/",
        "join(\"HEAD\")",
        "\"reftable\"",
        "\"commondir\"",
        "\"packed-refs\"",
    ];
    let found = count(
        &srcs,
        |rel| !rel.starts_with("git/"),
        |s| &s.lits,
        |t| find_all(t, &needles),
    );
    ratchet(
        "only_the_git_module_names_git_internals",
        found,
        GIT_INTERNALS,
    );
}

#[test]
fn no_new_process_wide_state() {
    let srcs = sources();
    let found = count(
        &srcs,
        |_| true,
        |s| &s.code,
        |t| {
            let mut hits = Vec::new();
            for (i, _) in t.match_indices("static ") {
                let line_end = t[i..].find('\n').map_or(t.len(), |e| i + e);
                // The declaration up to its `=` (a type may span lines).
                let decl_end = t[i..].find('=').map_or(line_end, |e| i + e);
                let decl = &t[i..decl_end];
                let before = &t[t[..i].rfind('\n').map_or(0, |n| n + 1)..i];
                let is_item = before.trim().is_empty()
                    || before.trim() == "pub"
                    || before.trim().starts_with("pub(");
                if is_item
                    && [
                        "Mutex", "RwLock", "OnceLock", "LazyLock", "Atomic", "RefCell", "Cell<",
                    ]
                    .iter()
                    .any(|w| decl.contains(w))
                {
                    hits.push(i);
                }
            }
            hits.extend(t.match_indices("thread_local!").map(|(i, _)| i));
            hits.sort();
            hits
        },
    );
    ratchet("no_new_process_wide_state", found, STATICS);
}

#[test]
fn farm_walks_go_through_the_layout() {
    let srcs = sources();
    let found = count(
        &srcs,
        |_| true,
        |s| &s.code,
        |t| find_all(t, &["read_dir("]),
    );
    ratchet("farm_walks_go_through_the_layout", found, READ_DIRS);
}

#[test]
fn the_tui_reaches_the_farm_through_farm() {
    let srcs = sources();
    let needles = [
        "farmlock::",
        "atomic_write(",
        "store::write::",
        "doks::save(",
        "commit::run(",
        "commit::run_as(",
        "sync::run(",
        "branchfarm::git(",
        "gitrepo::",
        "changes::",
        "autocommit::",
    ];
    let found = count(
        &srcs,
        |rel| rel == "tui.rs" || rel.starts_with("tui/"),
        |s| &s.code,
        |t| find_all(t, &needles),
    );
    ratchet(
        "the_tui_reaches_the_farm_through_farm",
        found,
        TUI_AROUND_FARM,
    );
}

#[test]
fn only_the_git_module_builds_commits() {
    let srcs = sources();
    let needles = [
        "\"read-tree\"",
        "\"write-tree\"",
        "\"commit-tree\"",
        "\"update-ref\"",
    ];
    let found = count(
        &srcs,
        |rel| !rel.starts_with("git/"),
        |s| &s.lits,
        |t| find_all(t, &needles),
    );
    ratchet("only_the_git_module_builds_commits", found, COMMIT_PLUMBING);
}
