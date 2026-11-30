//! The derived per-user index (yaks-9bcd; design: the farm dok
//! `/doks/design/one-document-model.md`, section 9; storage chosen in the
//! prototype yaks-2704): one tantivy index serving four needs.
//!
//! - **Positional text.** `title`, `tags`, `body`, the other frontmatter
//!   values and the path's words, tokenized by the matcher's identifier-aware
//!   tokens ([`tokenizer`]), so a phrase, a prefix and `issues/123` as one
//!   identifier all match as [`crate::matcher`] says.
//! - **Link edges.** Every outgoing link target of a document as a raw term
//!   ([`Index::backlinks`], [`Index::outgoing`]).
//! - **Field terms.** Every frontmatter value as a raw `key:value` term.
//! - **Modified time**, from git: the last commit that changed the file and is
//!   not marked mechanical (a `Mechanical:` trailer), else the file's own time
//!   while it is uncommitted ([`Index::modified`]).
//!
//! It is a cache: it lives in the per-user cache directory ([`cache`]), never
//! in the farm, and is rebuilt when missing, of another [`schema::VERSION`] or
//! unreadable. [`Index::refresh`] brings it up to date: it walks the farm,
//! compares each markdown file's size and mtime with what was indexed, and
//! reindexes only what changed, in one tantivy commit. The last commit it
//! indexed is the commit's payload, so the modified times come from
//! `git log <last>..HEAD`, never the whole history again.
//!
//! The commands use it through [`lookup`], which only *narrows*: the index
//! names the files that can match ([`Index::candidates`], a superset of the
//! scan's answer), and the command's own evaluator decides among them, so a
//! command answers the same with the index, without it, or when the cache
//! cannot be written. The query it answers is the matcher's [`Query`]; if
//! the shared query tree (yaks-23c9) grows other clauses,
//! [`Index::translate`] is the one place that translates them.

// Some of the library's queries are not used by a command yet (`search`, `outgoing`).
#![allow(dead_code)]

mod build;
mod cache;
mod git;
pub mod lookup;
mod schema;
mod tokenizer;

use crate::matcher::{Query, Seq};
use anyhow::{Context, Result, bail};
use schema::{Fields, Stat};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tantivy::collector::{DocSetCollector, TopDocs};
use tantivy::directory::MmapDirectory;
use tantivy::query::{
    AllQuery, BooleanQuery, Occur, PhrasePrefixQuery, PhraseQuery, Query as TantivyQuery,
    RegexQuery, TermQuery,
};
use tantivy::schema::{IndexRecordOption, Value};
use tantivy::{DocAddress, Order, ReloadPolicy, Searcher, TantivyDocument, Term};

/// One search result.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    /// The document, from the farm root.
    pub path: String,
    /// BM25 (0 when sorted by [`Sort::Modified`]).
    pub score: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// Best match first.
    Relevance,
    /// Most recently modified first.
    Modified,
}

/// What is known of an index on disk (`yaks index status`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub dir: PathBuf,
    pub documents: usize,
    /// Size of the directory, bytes.
    pub bytes: u64,
    /// The schema version this build writes ([`schema::VERSION`]).
    pub version: u64,
    /// The farm commit the modified times are read up to; `None` outside git.
    pub last_commit: Option<String>,
}

fn dir_size(dir: &Path) -> u64 {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .map(|m| if m.is_file() { m.len() } else { 0 })
        .sum()
}

/// Whether an index of the farm at `farm` exists on disk (opening one would
/// create it).
pub fn exists(farm: &Path) -> bool {
    cache::dir(farm).join("meta.json").is_file()
}

/// The directory a farm's index lives in.
pub fn dir_of(farm: &Path) -> PathBuf {
    cache::dir(farm)
}

/// What a [`Index::refresh`] did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Refreshed {
    /// Documents written (new, changed, or with a new modified time).
    pub indexed: usize,
    /// Documents dropped because their file is gone.
    pub removed: usize,
}

pub struct Index {
    root: PathBuf,
    dir: PathBuf,
    index: tantivy::Index,
    reader: tantivy::IndexReader,
    f: Fields,
}

/// What is stored about an indexed file.
#[derive(Clone, Copy)]
struct Stored {
    stat: Stat,
    mtime: i64,
}

/// The commit payload: the schema version and the last indexed farm commit.
fn payload(head: Option<&str>) -> String {
    format!("v{} {}", schema::VERSION, head.unwrap_or("-"))
}

fn parse_payload(p: &str) -> Option<Option<String>> {
    let rest = p.strip_prefix(&format!("v{} ", schema::VERSION))?;
    Some((rest != "-").then(|| rest.to_string()))
}

impl Index {
    /// The index of the farm at `farm`, in its per-user cache directory
    /// ([`cache::dir`]). Cheap: it opens what is there (or an empty index)
    /// and reads nothing of the farm; call [`Index::refresh`] to bring it up
    /// to date.
    pub fn open(farm: &Path) -> Result<Index> {
        Index::open_in(farm, &cache::dir(farm))
    }

    /// [`Index::open`] with the index directory chosen (a test's scratch
    /// directory). An existing index that is of another version, does not
    /// match the schema or cannot be read is deleted and started again.
    pub fn open_in(farm: &Path, dir: &Path) -> Result<Index> {
        let (schema, f) = schema::build();
        let index = match open_tantivy(dir, &schema) {
            Ok(i) => i,
            Err(_) => {
                // Only a directory that is an index (has `meta.json`) is wiped.
                if dir.join("meta.json").exists() {
                    std::fs::remove_dir_all(dir)
                        .with_context(|| format!("removing the stale index {}", dir.display()))?;
                }
                open_tantivy(dir, &schema)
                    .with_context(|| format!("creating the index in {}", dir.display()))?
            }
        };
        index
            .tokenizers()
            .register(tokenizer::NAME, tokenizer::IdentTokenizer::default());
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()?;
        Ok(Index {
            root: farm.to_path_buf(),
            dir: dir.to_path_buf(),
            index,
            reader,
            f,
        })
    }

    /// The directory the index is kept in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// How many documents are indexed.
    pub fn len(&self) -> usize {
        self.reader.searcher().num_docs() as usize
    }

    fn searcher(&self) -> Searcher {
        self.reader.searcher()
    }

    // ------------------------------------------------------------ freshness

    /// Bring the index up to date with the farm: reindex the files that are
    /// new or changed (size or mtime), whose git state changed or whose
    /// modified time moved with a commit, and drop the deleted. One tantivy
    /// commit for the lot, none when nothing changed; a warm refresh of an
    /// untouched farm is a walk and a stat per file.
    pub fn refresh(&mut self) -> Result<Refreshed> {
        let files = walk(&self.root)?;
        let stored = self.stored()?;
        let git = git::Git::open(&self.root);
        let last_head = self
            .index
            .load_metas()?
            .payload
            .as_deref()
            .and_then(parse_payload)
            .flatten();
        let head = git.as_ref().map(|g| g.head.clone());
        let head_changed = head != last_head;

        // 1. Which files may have changed, by their stat alone.
        let changed_stat = |p: &str, s: &Stat| {
            stored
                .get(p)
                .is_none_or(|o| o.stat.size != s.size || o.stat.stat != s.stat)
        };
        let removed: Vec<&String> = stored.keys().filter(|p| !files.contains_key(*p)).collect();
        let by_stat: HashSet<String> = files
            .iter()
            .filter(|(p, s)| {
                changed_stat(p, s) || (head_changed && stored.get(*p).is_some_and(|o| o.stat.dirty))
            })
            .map(|(p, _)| p.clone())
            .collect();
        let mut todo = by_stat.clone();
        if todo.is_empty() && removed.is_empty() && !head_changed {
            return Ok(Refreshed::default());
        }

        // 2. What git says: the commits since the last refresh (all of them
        // when that one is not in this history any more), the dirty files.
        let mut full = true;
        let (times, dirty) = match &git {
            Some(g) => {
                let since = last_head.as_deref().filter(|h| g.is_ancestor(h));
                full = since.is_none();
                let times = if head_changed {
                    g.log(since)?
                } else {
                    git::Times::default()
                };
                (times, g.dirty_among(&by_stat)?)
            }
            None => (git::Times::default(), HashSet::new()),
        };
        // A commit moves the time of a file that did not change on disk.
        for (p, t) in &times.edited {
            if let Some(o) = stored.get(p) {
                if files.contains_key(p) && !o.stat.dirty && o.mtime != *t {
                    todo.insert(p.clone());
                }
            }
        }

        // 3. A yak that appeared or vanished changes what a bare id in other
        // documents means: reindex the documents that mention it.
        let ids_now: HashSet<&str> = files.keys().filter_map(|p| build::yak_id(p)).collect();
        let ids_before: HashSet<&str> = stored.keys().filter_map(|p| build::yak_id(p)).collect();
        for id in ids_now.difference(&ids_before) {
            todo.extend(self.mentioning(id)?);
        }
        for id in ids_before.difference(&ids_now) {
            todo.extend(self.backlinks(id)?);
        }
        todo.retain(|p| files.contains_key(p));

        // 4. Write them, in one commit.
        let is_yak = |s: &str| ids_now.contains(s);
        let mut docs = Vec::with_capacity(todo.len());
        let mut todo: Vec<String> = todo.into_iter().collect();
        todo.sort();
        for path in &todo {
            let abs = self.root.join(path);
            let stat = files[path];
            let bytes =
                std::fs::read(&abs).with_context(|| format!("reading {}", abs.display()))?;
            let entry = build::entry(path, &String::from_utf8_lossy(&bytes), &is_yak);
            let was = stored.get(path);
            // Git was asked about the files whose stat moved; the others keep
            // the state they had.
            let is_dirty = if by_stat.contains(path) {
                dirty.contains(path)
            } else {
                was.is_some_and(|o| o.stat.dirty)
            };
            let file_time = stat.stat.div_euclid(1_000_000_000);
            let mtime = match &git {
                Some(g) if !is_dirty => times
                    .edited
                    .get(path)
                    .copied()
                    // Unchanged since the last refresh, and not committed
                    // after it: the time it had.
                    .or_else(|| was.filter(|o| !o.stat.dirty).map(|o| o.mtime))
                    // Renamed by a mechanical commit: the old path's time.
                    .or_else(|| {
                        times.inherited(path, |o| {
                            stored.get(o).filter(|s| !s.stat.dirty).map(|s| s.mtime)
                        })
                    })
                    // New to the index, or just clean again, and no commit of
                    // the pass changed it: its own history. A cold pass read
                    // all of history, so there is nothing more to ask.
                    .or_else(|| if full { None } else { g.last_modified(path) })
                    // Only mechanical commits ever touched it.
                    .or_else(|| times.mechanical.get(path).copied())
                    .unwrap_or(file_time),
                _ => file_time,
            };
            let stat = Stat {
                dirty: is_dirty,
                ..stat
            };
            docs.push(schema::document(&self.f, &entry, mtime, stat));
        }
        let report = Refreshed {
            indexed: docs.len(),
            removed: removed.len(),
        };
        self.write(&todo, removed, docs, head.as_deref())?;
        Ok(report)
    }

    /// Delete `replace` and `removed`, add `docs`, record `head`: one commit.
    fn write(
        &mut self,
        replace: &[String],
        removed: Vec<&String>,
        docs: Vec<TantivyDocument>,
        head: Option<&str>,
    ) -> Result<()> {
        // One writer thread: a single-threaded build is faster than the
        // default pool on a farm-sized corpus (yaks-2704).
        let mut writer = {
            let mut tries = 0;
            loop {
                match self
                    .index
                    .writer_with_num_threads::<TantivyDocument>(1, 50_000_000)
                {
                    Ok(w) => break w,
                    // Another process is refreshing: wait for its commit.
                    Err(tantivy::TantivyError::LockFailure(..)) if tries < 50 => {
                        tries += 1;
                        std::thread::sleep(std::time::Duration::from_millis(100));
                    }
                    Err(e) => bail!("the index is locked by another process: {e}"),
                }
            }
        };
        for p in replace.iter().chain(removed.iter().copied()) {
            writer.delete_term(Term::from_field_text(self.f.path, p));
        }
        for d in docs {
            writer.add_document(d)?;
        }
        let mut commit = writer.prepare_commit()?;
        commit.set_payload(&payload(head));
        commit.commit()?;
        // Drop the replaced segments' files, and let the merges finish.
        writer.garbage_collect_files().wait()?;
        writer.wait_merging_threads()?;
        self.reader.reload()?;
        Ok(())
    }

    /// Path to size, mtime, dirty flag and modified time of every document,
    /// from the fast fields.
    fn stored(&self) -> Result<HashMap<String, Stored>> {
        let searcher = self.searcher();
        let mut out = HashMap::new();
        for seg in searcher.segment_readers() {
            let ff = seg.fast_fields();
            let Some(paths) = ff.str("path")? else {
                continue;
            };
            let (size, stat, dirty, mtime) = (
                ff.u64("size")?,
                ff.i64("stat")?,
                ff.u64("dirty")?,
                ff.i64("mtime")?,
            );
            let alive = seg.alive_bitset();
            let mut buf = String::new();
            for doc in 0..seg.max_doc() {
                if alive.is_some_and(|b| !b.is_alive(doc)) {
                    continue;
                }
                let Some(ord) = paths.term_ords(doc).next() else {
                    continue;
                };
                buf.clear();
                paths.ord_to_str(ord, &mut buf)?;
                out.insert(
                    buf.clone(),
                    Stored {
                        stat: Stat {
                            size: size.first(doc).unwrap_or(0),
                            stat: stat.first(doc).unwrap_or(0),
                            dirty: dirty.first(doc).unwrap_or(0) != 0,
                        },
                        mtime: mtime.first(doc).unwrap_or(0),
                    },
                );
            }
        }
        Ok(out)
    }

    // -------------------------------------------------------------- queries

    /// The documents `query` matches, best `limit` first. Words are the
    /// matcher's folded words and meet the index's tokens as they do in
    /// [`Query::matches`]: a run of consecutive words is a phrase, the last
    /// one a prefix when the query says so, `-x` excludes. A scope names
    /// `title`, `tags` (or `tag`), `body`, `path`, `kind`, or any frontmatter
    /// key; the key's value is matched whole (a prefix when asked), since the
    /// index keeps frontmatter values as raw terms.
    pub fn search(&self, query: &Query, sort: Sort, limit: usize) -> Result<Vec<Hit>> {
        let q = self.translate(query);
        let searcher = self.searcher();
        let hits: Vec<(f32, DocAddress)> = match sort {
            Sort::Relevance => {
                searcher.search(&*q, &TopDocs::with_limit(limit).order_by_score())?
            }
            Sort::Modified => searcher
                .search(
                    &*q,
                    &TopDocs::with_limit(limit).order_by_fast_field::<i64>("mtime", Order::Desc),
                )?
                .into_iter()
                .map(|(_, a)| (0.0, a))
                .collect(),
        };
        hits.into_iter()
            .map(|(score, a)| {
                Ok(Hit {
                    path: self.path_at(&searcher, a)?,
                    score,
                })
            })
            .collect()
    }

    /// Every file that can match the text of `query`: a superset of what
    /// scanning the files finds ([`crate::matcher::Query::matches`] over
    /// their fields), which the caller confirms by evaluating its own query on
    /// each. `None` when the query has no positive text (it names no file).
    ///
    /// Only the clauses that must hold are used: a negation is dropped (the
    /// scan decides it), and a scope is looked for in every text field, since
    /// the scan reads a scope's field however the file spells it (a yak's
    /// `title:` is its frontmatter title, a dok's may be its heading). A
    /// superset costs only a few extra files to read.
    pub fn candidates(&self, query: &Query) -> Result<Option<HashSet<String>>> {
        let Some(q) = self.positive(query) else {
            return Ok(None);
        };
        let searcher = self.searcher();
        searcher
            .search(&*q, &DocSetCollector)?
            .into_iter()
            .map(|a| self.path_at(&searcher, a))
            .collect::<Result<HashSet<_>>>()
            .map(Some)
    }

    /// Every indexed path.
    pub fn paths(&self) -> Result<HashSet<String>> {
        Ok(self.stored()?.into_keys().collect())
    }

    fn positive(&self, q: &Query) -> Option<Box<dyn TantivyQuery>> {
        let f = &self.f;
        let all = [f.title, f.tags, f.body, f.meta, f.path_text];
        match q {
            Query::All | Query::Not(_) => None,
            Query::Text(seq) => Some(text_query(&all, &seq.words, seq.prefix)),
            Query::Field { value, .. } => Some(text_query(&all, &value.words, value.prefix)),
            Query::And(parts) => {
                let clauses: Vec<(Occur, Box<dyn TantivyQuery>)> = parts
                    .iter()
                    .filter_map(|p| self.positive(p))
                    .map(|q| (Occur::Must, q))
                    .collect();
                (!clauses.is_empty()).then(|| Box::new(BooleanQuery::new(clauses)) as _)
            }
        }
    }

    /// Every file that can refer to yak `id` (a superset of what
    /// [`crate::farm::backrefs_in`] and the link scan find): it links to it,
    /// has it as `parent:` or `depends_on:`, or spells it in its title or
    /// body (every form of a reference spells the id).
    pub fn mentions_of(&self, id: &str) -> Result<HashSet<String>> {
        let mut out: HashSet<String> = self.backlinks(id)?.into_iter().collect();
        let f = &self.f;
        let mut clauses: Vec<Box<dyn TantivyQuery>> = ["parent", "depends_on"]
            .iter()
            .map(|k| {
                let id = Seq {
                    words: Vec::new(),
                    prefix: false,
                    raw: id.to_string(),
                };
                raw_query(f.terms, &format!("{k}:"), &id)
            })
            .collect();
        let words: Vec<String> = crate::matcher::tokenize(id)
            .into_iter()
            .filter(|t| t.is_word())
            .map(|t| t.text)
            .collect();
        if !words.is_empty() {
            clauses.push(text_query(&[f.title, f.body], &words, false));
        }
        let searcher = self.searcher();
        for q in clauses {
            for a in searcher.search(&*q, &DocSetCollector)? {
                out.insert(self.path_at(&searcher, a)?);
            }
        }
        Ok(out)
    }

    /// The modified time of every indexed document, by path.
    pub fn times(&self) -> Result<HashMap<String, i64>> {
        Ok(self
            .stored()?
            .into_iter()
            .map(|(p, s)| (p, s.mtime))
            .collect())
    }

    /// The same times as [`Index::times`], by reading the farm and its whole
    /// history now, with no index: what a command uses when the cache cannot
    /// be written. One rule ([`Index::refresh`] applies it incrementally): the
    /// last commit that changed the file and is not mechanical, else the
    /// last mechanical one, else the file's own time (uncommitted, or outside
    /// git).
    pub fn scan_times(farm: &Path) -> Result<HashMap<String, i64>> {
        let files = walk(farm)?;
        let git = git::Git::open(farm);
        let (times, dirty) = match &git {
            Some(g) => (
                g.log(None)?,
                g.dirty_among(&files.keys().cloned().collect())?,
            ),
            None => (git::Times::default(), HashSet::new()),
        };
        Ok(files
            .into_iter()
            .map(|(p, stat)| {
                let own = stat.stat.div_euclid(1_000_000_000);
                let t = if git.is_some() && !dirty.contains(&p) {
                    times
                        .edited
                        .get(&p)
                        .copied()
                        .or_else(|| times.inherited(&p, |_| None))
                        .or_else(|| times.mechanical.get(&p).copied())
                        .unwrap_or(own)
                } else {
                    own
                };
                (p, t)
            })
            .collect())
    }

    /// What `yaks index status` shows.
    pub fn status(&self) -> Result<Status> {
        let payload = self.index.load_metas()?.payload;
        Ok(Status {
            dir: self.dir.clone(),
            documents: self.len(),
            bytes: dir_size(&self.dir),
            version: schema::VERSION,
            last_commit: payload.as_deref().and_then(parse_payload).flatten(),
        })
    }

    /// The documents that link to `target`, sorted by path. `target` is a
    /// link's destination as [`crate::links::dest`] spells it: a yak id
    /// (`yaks-1a2b`, or `yaks-1a2b#<note>`), a farm path (`doks/x.md`, or
    /// `doks/x.md#setup` for one section), an attachment (`yaks-1a2b/shot.png`),
    /// `code:src/a.rs`, `commit:<sha>`, a URL. A bare mention of a yak's id in
    /// prose counts as a link to it.
    pub fn backlinks(&self, target: &str) -> Result<Vec<String>> {
        let target = target.strip_prefix('/').unwrap_or(target);
        let q = TermQuery::new(
            Term::from_field_text(self.f.links, target),
            IndexRecordOption::Basic,
        );
        let searcher = self.searcher();
        let mut paths = searcher
            .search(&q, &DocSetCollector)?
            .into_iter()
            .map(|a| self.path_at(&searcher, a))
            .collect::<Result<Vec<_>>>()?;
        paths.sort();
        Ok(paths)
    }

    /// The targets `path` links to, sorted (see [`Index::backlinks`] for the
    /// spelling). `None` when the document is not indexed.
    pub fn outgoing(&self, path: &str) -> Result<Option<Vec<String>>> {
        Ok(self.doc(path)?.map(|d| {
            d.get_all(self.f.links)
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        }))
    }

    /// When `path` was last modified, in seconds since the epoch: the time of
    /// the last commit that changed it and is not mechanical, else the time of
    /// the last mechanical one, else the file's own time (while it is
    /// uncommitted, or outside git). `None` when the document is not indexed.
    pub fn modified(&self, path: &str) -> Result<Option<i64>> {
        Ok(self
            .doc(path)?
            .and_then(|d| d.get_first(self.f.mtime).and_then(|v| v.as_i64())))
    }

    fn doc(&self, path: &str) -> Result<Option<TantivyDocument>> {
        let q = TermQuery::new(
            Term::from_field_text(self.f.path, path),
            IndexRecordOption::Basic,
        );
        let searcher = self.searcher();
        match searcher
            .search(&q, &TopDocs::with_limit(1).order_by_score())?
            .first()
        {
            Some((_, a)) => Ok(Some(searcher.doc(*a)?)),
            None => Ok(None),
        }
    }

    fn path_at(&self, searcher: &Searcher, a: DocAddress) -> Result<String> {
        let d: TantivyDocument = searcher.doc(a)?;
        d.get_first(self.f.path)
            .and_then(|v| v.as_str())
            .map(String::from)
            .context("an indexed document without a path")
    }

    /// The documents whose text mentions yak `id` (as the tokens of its id).
    fn mentioning(&self, id: &str) -> Result<Vec<String>> {
        let words: Vec<String> = crate::matcher::tokenize(id)
            .into_iter()
            .filter(|t| t.is_word())
            .map(|t| t.text)
            .collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let q = text_query(&[self.f.body], &words, false);
        let searcher = self.searcher();
        searcher
            .search(&*q, &DocSetCollector)?
            .into_iter()
            .map(|a| self.path_at(&searcher, a))
            .collect()
    }

    fn translate(&self, q: &Query) -> Box<dyn TantivyQuery> {
        let f = &self.f;
        match q {
            Query::All => Box::new(AllQuery),
            Query::Text(seq) => text_query(
                &[f.title, f.tags, f.body, f.meta, f.path_text],
                &seq.words,
                seq.prefix,
            ),
            Query::Field { name, value } => match name.as_str() {
                "title" => text_query(&[f.title], &value.words, value.prefix),
                "tags" | "tag" => text_query(&[f.tags], &value.words, value.prefix),
                "body" => text_query(&[f.body], &value.words, value.prefix),
                "path" => text_query(&[f.path_text], &value.words, value.prefix),
                "kind" => raw_query(f.kind, "", value),
                key => raw_query(f.terms, &format!("{key}:"), value),
            },
            Query::Not(inner) => Box::new(BooleanQuery::new(vec![
                (Occur::Must, Box::new(AllQuery)),
                (Occur::MustNot, self.translate(inner)),
            ])),
            Query::And(parts) => {
                let mut clauses: Vec<(Occur, Box<dyn TantivyQuery>)> = Vec::new();
                for p in parts {
                    match p {
                        Query::Not(inner) => clauses.push((Occur::MustNot, self.translate(inner))),
                        p => clauses.push((Occur::Must, self.translate(p))),
                    }
                }
                if clauses.iter().all(|(o, _)| *o == Occur::MustNot) {
                    clauses.push((Occur::Must, Box::new(AllQuery)));
                }
                Box::new(BooleanQuery::new(clauses))
            }
        }
    }
}

/// The words as a phrase (one word: a term; the last a prefix when asked) in
/// any of `fields`.
fn text_query(
    fields: &[tantivy::schema::Field],
    words: &[String],
    prefix: bool,
) -> Box<dyn TantivyQuery> {
    let per_field = |field| -> Box<dyn TantivyQuery> {
        let terms: Vec<Term> = words
            .iter()
            .map(|w| Term::from_field_text(field, w))
            .collect();
        if prefix {
            let mut q = PhrasePrefixQuery::new(terms);
            // The default cuts a prefix off at 50 terms; a farm's dictionary
            // is small, and a silently short result is worse than a scan.
            q.set_max_expansions(u32::MAX);
            Box::new(q)
        } else if terms.len() == 1 {
            Box::new(TermQuery::new(
                terms.into_iter().next().unwrap(),
                IndexRecordOption::WithFreqs,
            ))
        } else {
            Box::new(PhraseQuery::new(terms))
        }
    };
    if let [one] = fields {
        return per_field(*one);
    }
    Box::new(BooleanQuery::union(
        fields.iter().map(|f| per_field(*f)).collect(),
    ))
}

/// A raw term `<key_prefix><value>`, the value folded the way the matcher
/// folds it (`seq.raw`), or the prefix of one.
fn raw_query(field: tantivy::schema::Field, key_prefix: &str, seq: &Seq) -> Box<dyn TantivyQuery> {
    let value = format!("{key_prefix}{}", seq.raw.trim());
    if seq.prefix {
        let pattern = format!("{}.*", regex_escape(&value));
        match RegexQuery::from_pattern(&pattern, field) {
            Ok(q) => return Box::new(q),
            Err(_) => return Box::new(BooleanQuery::new(Vec::new())),
        }
    }
    Box::new(TermQuery::new(
        Term::from_field_text(field, &value),
        IndexRecordOption::Basic,
    ))
}

fn regex_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if "\\.+*?()|[]{}^$#&-~".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn open_tantivy(dir: &Path, schema: &tantivy::schema::Schema) -> Result<tantivy::Index> {
    std::fs::create_dir_all(dir)?;
    let index = tantivy::Index::open_or_create(MmapDirectory::open(dir)?, schema.clone())?;
    if let Some(p) = index.load_metas()?.payload {
        if parse_payload(&p).is_none() {
            bail!("an index of another version");
        }
    }
    Ok(index)
}

/// Every markdown file of the farm at `root` (not under a dot directory) with
/// its size and mtime, by farm-relative `/` path.
fn walk(root: &Path) -> Result<HashMap<String, Stat>> {
    fn go(dir: &Path, rel: &str, out: &mut HashMap<String, Stat>) -> Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            let Ok(meta) = e.metadata() else { continue };
            if e.file_type().is_ok_and(|t| t.is_symlink()) {
                continue;
            }
            if meta.is_dir() {
                go(&e.path(), &path, out)?;
            } else if meta.is_file() && crate::links::is_markdown_name(&name) {
                let ns = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos() as i64);
                out.insert(
                    path,
                    Stat {
                        size: meta.len(),
                        stat: ns,
                        dirty: false,
                    },
                );
            }
        }
        Ok(())
    }
    let mut out = HashMap::new();
    go(root, "", &mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests;
