//! Finding a thing by name: the lookup behind the TUI's `#` and `yaks goto` (yaks-95e2).
//!
//! One definition of "the best match" for both. [`Matcher`] scores a candidate (its id or path,
//! its title, its tags) against what was typed, as the farm's query language reads it (whole words,
//! the last one a prefix, case and accents ignored, `tag:` and `status:` scopes); [`order`] is the
//! order of the answers: a better rank first (an id or path prefix before a title hit before a tag
//! or id hit), then yaks before everything else by priority, then the most recently changed, then
//! the key. The TUI ranks the rows it already holds in memory with them; `yaks goto` loads the farm
//! and does the same, so a completion in another program ranks exactly as `#` does.
//!
//! A picker names a thing, so bodies are not searched: a yak is found by its id, title and tags, a
//! document by its path, title and tags.

use crate::farm::Farm;
use crate::filter::FilterSpec;
use crate::matcher::Field;
use crate::query::{self, Ctx, Kind, Loose, Node, Rank};
use crate::{doks, index, sessions, sources, views};
use anyhow::Result;
use serde_json::{Value as Json, json};
use std::cmp::Ordering;
use std::collections::HashMap;

/// What was typed, read once, to score many candidates against.
pub struct Matcher {
    node: Node,
}

impl Matcher {
    pub fn new(text: &str) -> Matcher {
        Matcher {
            node: query::text(text, true),
        }
    }

    /// How well a candidate matches, or `None` when it does not. With nothing typed every candidate
    /// matches, equally. `extra` are more fields a scope can
    /// name (`status:`, `type:`).
    pub fn score(
        &self,
        kind: Kind,
        key: &str,
        title: &str,
        tags: &[String],
        extra: Vec<(&'static str, Vec<String>)>,
    ) -> Option<Rank> {
        if self.node.is_all() {
            return Some(Rank::default());
        }
        let key_name = if kind == Kind::Yak { "id" } else { "path" };
        let mut fields = vec![
            Field::id(key_name, key.to_string()),
            Field::new("title", title.to_string()),
        ];
        fields.extend(tags.iter().map(|t| Field::new("tags", t.clone())));
        let mut values = vec![
            (key_name, vec![key.to_string()]),
            ("title", vec![title.to_string()]),
            ("tags", tags.to_vec()),
        ];
        values.extend(extra);
        let subject = Loose {
            kind,
            values,
            fields,
        };
        let cx = Ctx::empty();
        self.node
            .eval(&subject, &cx)
            .then(|| query::rank(&self.node, &subject))
    }
}

/// What the answers are sorted by (see the module docs).
pub struct Order<'a> {
    pub rank: Rank,
    /// A yak's priority; everything else sorts after the yaks of its tier.
    pub priority: u8,
    /// When the file last changed (newest first); a row with none last.
    pub at: Option<i64>,
    pub key: &'a str,
}

/// The order of two answers: the better first.
pub fn order(a: &Order, b: &Order) -> Ordering {
    b.rank
        .cmp(&a.rank)
        .then(a.priority.cmp(&b.priority))
        .then(b.at.cmp(&a.at))
        .then_with(|| a.key.cmp(b.key))
}

// ---- the command ------------------------------------------------------------------------------

/// What a hit is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Yak,
    Dok,
    Source,
    Session,
    View,
}

impl What {
    pub fn parse(s: &str) -> Option<What> {
        match s.trim().to_ascii_lowercase().as_str() {
            "yak" | "yaks" => Some(What::Yak),
            "dok" | "doks" => Some(What::Dok),
            "source" | "sources" => Some(What::Source),
            "session" | "sessions" => Some(What::Session),
            "view" | "views" => Some(What::View),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            What::Yak => "yak",
            What::Dok => "dok",
            What::Source => "source",
            What::Session => "session",
            What::View => "view",
        }
    }

    pub const ALL: [What; 5] = [
        What::Yak,
        What::Dok,
        What::Source,
        What::Session,
        What::View,
    ];
}

/// One answer: what it is, how to name it, and what `yaks open` takes to open it.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub what: What,
    /// A yak's id, a document's farm path, a view's name.
    pub key: String,
    pub title: String,
    pub status: Option<String>,
    pub priority: Option<u8>,
    pub tags: Vec<String>,
    /// For `yaks open` / `yaks tui --open`: the id, `/doks/x.md`, or the view's name.
    pub link: String,
}

impl Hit {
    pub fn json(&self) -> Json {
        json!({
            "kind": self.what.as_str(),
            "key": self.key,
            "title": self.title,
            "status": self.status,
            "priority": self.priority,
            "tags": self.tags,
            "link": self.link,
        })
    }

    pub fn line(&self) -> String {
        let facts = match (&self.status, self.priority) {
            (Some(s), Some(p)) => format!("p{p} {s}"),
            (Some(s), None) => s.clone(),
            _ => String::new(),
        };
        format!(
            "{:<8}{:<26} {:<14}{}",
            self.what.as_str(),
            self.key,
            facts,
            self.title
        )
    }
}

/// What the farm has to be found among, read once.
pub struct Corpus {
    yaks: Vec<crate::model::Task>,
    docs: Vec<Doc>,
    views: Vec<views::View>,
    times: HashMap<String, i64>,
}

struct Doc {
    what: What,
    path: String,
    title: String,
    kind: String,
    tags: Vec<String>,
}

impl Corpus {
    /// Read the farm: its yaks and documents (not their bodies), its views, and when each file
    /// last changed (the derived index's answer, or a scan).
    pub fn load(farm: &Farm, want: &[What]) -> Result<Corpus> {
        let root = farm.root();
        let has = |w: What| want.contains(&w);
        let yaks = if has(What::Yak) {
            farm.list(FilterSpec::default(), true)?
        } else {
            Vec::new()
        };
        let mut docs = Vec::new();
        if has(What::Dok) {
            for d in doks::load_all(root)? {
                docs.push(Doc {
                    what: What::Dok,
                    title: d.title(),
                    kind: d.kind(),
                    tags: d.tags(),
                    path: d.0.path,
                });
            }
        }
        if has(What::Source) {
            for s in sources::list(root) {
                docs.push(Doc {
                    what: What::Source,
                    path: sources::source_file(&s.dir),
                    title: s.title,
                    kind: "source".into(),
                    tags: doks::Dok::new("", s.fields, "").tags(),
                });
            }
        }
        if has(What::Session) {
            for s in sessions::load_all(root)? {
                docs.push(Doc {
                    what: What::Session,
                    title: s.title(),
                    kind: "session".into(),
                    tags: s.tags(),
                    path: s.0.path,
                });
            }
        }
        Ok(Corpus {
            yaks,
            docs,
            views: if has(What::View) {
                views::load_views(root)
            } else {
                Vec::new()
            },
            times: index::lookup::times(root),
        })
    }

    fn yak_hit(t: &crate::model::Task) -> Hit {
        Hit {
            what: What::Yak,
            key: t.id.clone(),
            title: t.title.clone(),
            status: Some(t.status.as_str().to_string()),
            priority: Some(t.priority),
            tags: t.tags.clone(),
            link: t.id.clone(),
        }
    }

    fn doc_hit(d: &Doc) -> Hit {
        Hit {
            what: d.what,
            key: d.path.clone(),
            title: d.title.clone(),
            status: Some(d.kind.clone()),
            priority: None,
            tags: d.tags.clone(),
            link: format!("/{}", d.path),
        }
    }

    fn view_hit(v: &views::View) -> Hit {
        let name = views::plain_name_of(v);
        Hit {
            what: What::View,
            key: v.key.clone(),
            title: v.name.clone(),
            status: None,
            priority: None,
            tags: Vec::new(),
            link: name,
        }
    }

    /// The best `limit` answers to `text`: the views whose name starts with it first (they are few,
    /// and a name typed in full is what is meant), then the ranked yaks and documents.
    pub fn lookup(&self, text: &str, limit: usize) -> Vec<Hit> {
        let m = Matcher::new(text);
        let mut hits: Vec<Hit> = Vec::new();
        let typed = text.trim().to_lowercase();
        for v in &self.views {
            let name = views::plain_name_of(v);
            if typed.is_empty() || name.starts_with(&typed) {
                hits.push(Self::view_hit(v));
            }
        }
        struct Scored<'a> {
            order: Order<'a>,
            hit: Hit,
        }
        let mut scored: Vec<Scored> = Vec::new();
        for t in &self.yaks {
            let extra = vec![
                ("status", vec![t.status.as_str().to_string()]),
                ("type", vec![t.kind.clone()]),
                ("priority", vec![t.priority.to_string()]),
                ("herd", vec![crate::store::herd_of(&t.id).to_string()]),
            ];
            if let Some(rank) = m.score(Kind::Yak, &t.id, &t.title, &t.tags, extra) {
                scored.push(Scored {
                    order: Order {
                        rank,
                        priority: t.priority,
                        at: self
                            .times
                            .get(&query::yak_path(&t.id))
                            .copied()
                            .or(Some(i64::MAX)),
                        key: &t.id,
                    },
                    hit: Self::yak_hit(t),
                });
            }
        }
        for d in &self.docs {
            let kind = match d.what {
                What::Source => Kind::Source,
                What::Session => Kind::Session,
                _ => Kind::Dok,
            };
            let extra = vec![("type", vec![d.kind.clone()])];
            if let Some(rank) = m.score(kind, &d.path, &d.title, &d.tags, extra) {
                scored.push(Scored {
                    order: Order {
                        rank,
                        priority: u8::MAX,
                        at: self.times.get(&d.path).copied().or(Some(i64::MAX)),
                        key: &d.path,
                    },
                    hit: Self::doc_hit(d),
                });
            }
        }
        scored.sort_by(|a, b| order(&a.order, &b.order));
        hits.extend(scored.into_iter().map(|s| s.hit));
        hits.truncate(limit);
        hits
    }

    /// Exactly these, in the order given: a yak by id, a document by path (with or without the
    /// leading `/`), a view by name. What is not found is left out.
    pub fn exactly(&self, ids: &[String]) -> Vec<Hit> {
        ids.iter()
            .filter_map(|raw| {
                let id = raw.trim();
                let path = id.trim_start_matches('/');
                self.yaks
                    .iter()
                    .find(|t| t.id == id)
                    .map(Self::yak_hit)
                    .or_else(|| self.docs.iter().find(|d| d.path == path).map(Self::doc_hit))
                    .or_else(|| {
                        let name = id.to_lowercase();
                        self.views
                            .iter()
                            .find(|v| {
                                views::plain_name_of(v) == name || v.key.to_lowercase() == name
                            })
                            .map(Self::view_hit)
                    })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rank_of(m: &Matcher, key: &str, title: &str) -> Option<Rank> {
        m.score(Kind::Yak, key, title, &[], Vec::new())
    }

    #[test]
    fn an_id_prefix_beats_a_title_hit_and_nothing_typed_matches_everything() {
        let m = Matcher::new("yaks-c7");
        let by_id = rank_of(&m, "yaks-c701", "Something else").unwrap();
        let m2 = Matcher::new("single");
        let by_title = rank_of(&m2, "yaks-0001", "The single-yak view").unwrap();
        assert!(rank_of(&m, "yaks-0001", "Unrelated").is_none());
        assert!(rank_of(&Matcher::new(""), "x-1", "y").is_some());
        // A prefix of the id outranks the same word in a title.
        let m3 = Matcher::new("foot");
        assert!(
            rank_of(&m3, "foot-0001", "Other").unwrap()
                > rank_of(&m3, "yaks-0002", "The footer").unwrap()
        );
        let _ = (by_id, by_title);
    }

    #[test]
    fn the_order_is_rank_then_priority_then_newest_then_key() {
        let r = |n: &str| {
            Matcher::new(n)
                .score(Kind::Yak, "yaks-aaaa", "alpha", &[], Vec::new())
                .unwrap()
        };
        let o = |rank: Rank, priority: u8, at: Option<i64>, key: &'static str| Order {
            rank,
            priority,
            at,
            key,
        };
        // equal rank: lower priority number first, then the newer, then the key
        assert_eq!(
            order(
                &o(r("alpha"), 1, Some(5), "b"),
                &o(r("alpha"), 2, Some(9), "a")
            ),
            Ordering::Less
        );
        assert_eq!(
            order(
                &o(r("alpha"), 2, Some(9), "b"),
                &o(r("alpha"), 2, Some(5), "a")
            ),
            Ordering::Less
        );
        assert_eq!(
            order(
                &o(r("alpha"), 2, None, "a"),
                &o(r("alpha"), 2, Some(5), "b")
            ),
            Ordering::Greater,
            "no time: last"
        );
        assert_eq!(
            order(
                &o(r("alpha"), 2, Some(5), "a"),
                &o(r("alpha"), 2, Some(5), "b")
            ),
            Ordering::Less
        );
    }

    fn yak(id: &str, title: &str, priority: u8, tags: &[&str]) -> crate::model::Task {
        let mut t = crate::model::Task::new(id, title);
        t.priority = priority;
        t.tags = tags.iter().map(|s| s.to_string()).collect();
        t
    }

    fn corpus() -> Corpus {
        let mut times = HashMap::new();
        for (id, at) in [("yaks-0001", 10), ("yaks-0002", 30), ("yaks-0003", 20)] {
            times.insert(query::yak_path(id), at);
        }
        times.insert("doks/design.md".to_string(), 99);
        times.insert("doks/newer.md".to_string(), 150);
        Corpus {
            yaks: vec![
                yak("yaks-0001", "Footer for the sidebar", 2, &[]),
                yak("yaks-0002", "The footer line", 2, &["pi"]),
                yak("yaks-0003", "A footer note", 1, &[]),
                yak("yaks-0004", "Unrelated", 1, &[]),
                yak("yaks-0005", "Pi extension", 3, &[]),
            ],
            docs: vec![
                Doc {
                    what: What::Dok,
                    path: "doks/design.md".into(),
                    title: "Design of the footer".into(),
                    kind: "topic".into(),
                    tags: vec![],
                },
                Doc {
                    what: What::Dok,
                    path: "doks/newer.md".into(),
                    title: "Notes on the footer".into(),
                    kind: "topic".into(),
                    tags: vec![],
                },
            ],
            views: crate::views::load_views(std::path::Path::new("/nonexistent")),
            times,
        }
    }

    fn keys(hits: &[Hit]) -> Vec<&str> {
        hits.iter().map(|h| h.key.as_str()).collect()
    }

    #[test]
    fn equal_matches_go_by_priority_then_the_newest_and_documents_after_yaks() {
        let c = corpus();
        let got = c.lookup("footer", 10);
        // the word is a whole word in each title, so all tie on rank: the p1 yak, then the p2 yaks newest first, then the documents, newest first
        assert_eq!(
            keys(&got),
            [
                "yaks-0003",
                "yaks-0002",
                "yaks-0001",
                "doks/newer.md",
                "doks/design.md"
            ],
            "{got:?}"
        );
        assert_eq!(
            keys(&c.lookup("footer", 2)),
            ["yaks-0003", "yaks-0002"],
            "the limit cuts the tail"
        );
        // a scope narrows as it does in `#`
        assert_eq!(keys(&c.lookup("tag:pi", 10)), ["yaks-0002"]);
    }

    #[test]
    fn a_better_match_beats_a_better_priority() {
        let c = corpus();
        // yaks-0002 carries the tag `pi` at p2; yaks-0005 has it in its title at p3: the title wins
        // although its priority is lower, so the rank, not the priority, decides first.
        // (the view `pinned` starts with "pi" too, and comes first by its own rule)
        let got: Vec<Hit> = c
            .lookup("pi", 10)
            .into_iter()
            .filter(|h| h.what == What::Yak)
            .collect();
        assert_eq!(keys(&got), ["yaks-0005", "yaks-0002"], "{got:?}");
        // an id prefix beats a title word
        assert_eq!(c.lookup("yaks-0005", 10)[0].key, "yaks-0005");
    }

    #[test]
    fn views_whose_name_starts_with_it_come_first_and_ids_answer_in_order() {
        let c = corpus();
        let got = c.lookup("inb", 5);
        assert_eq!(
            (got[0].what, got[0].link.as_str()),
            (What::View, "inbox"),
            "{got:?}"
        );
        assert!(got.iter().skip(1).all(|h| h.what != What::View));
        let got = c.exactly(&[
            "/doks/design.md".into(),
            "nope".into(),
            "yaks-0002".into(),
            "inbox".into(),
        ]);
        assert_eq!(keys(&got), ["doks/design.md", "yaks-0002", "inbox"]);
        // with nothing typed, the views come before the yaks
        assert_eq!(c.lookup("", 100)[0].what, What::View);
    }

    #[test]
    fn kinds_parse_and_a_hit_names_how_to_open_it() {
        assert_eq!(What::parse("Doks"), Some(What::Dok));
        assert_eq!(What::parse("x"), None);
        let h = Corpus::doc_hit(&Doc {
            what: What::Dok,
            path: "doks/x.md".into(),
            title: "X".into(),
            kind: "topic".into(),
            tags: vec![],
        });
        assert_eq!(
            (h.link.as_str(), h.key.as_str()),
            ("/doks/x.md", "doks/x.md")
        );
        assert_eq!(h.json()["kind"], "dok");
    }
}
