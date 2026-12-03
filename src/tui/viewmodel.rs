//! `App`'s view-model / read-model layer: the farm-derived row lists (tree +
//! flat + working-set), selection and cursor, per-view family-scope, view/tab
//! management, and the reload paths. Split out of `tui.rs` (yaks-b1cc / b1cc/6)
//! as an `impl App` block. `use super::*` inherits everything `tui.rs` has in
//! scope; the methods are `pub(crate)` so the rest of the crate can call them.

use super::*;
use crate::lens::{self, Arrange, GroupBy, Inner};
use crate::recur;

impl App {
    /// Persist the (rebuildable) UI state — collapsed rows and family-scope
    /// overrides — to the per-user cache.
    pub(crate) fn save_ui_state(&self) {
        if let Some(h) = &self.farm {
            cache::save(
                h.root(),
                &cache::UiState {
                    collapsed: self.collapsed.clone(),
                    family: self.family_scope.clone(),
                },
            );
        }
    }

    /// The family scope in effect for `v`: its persisted override, else its
    /// lens's own ([`lens::Lens::family_in_effect`]). Only a tree reads it.
    pub(crate) fn resolved_family_scope(&self, v: &view::View) -> view::FamilyScope {
        v.lens
            .family_in_effect(self.family_scope.get(&v.key).copied())
    }

    /// Cycle the active view's family scope (the `F` key) over the scopes
    /// its lens offers (lone, remaining, all; lone and all on a tree of
    /// documents), the lens's default kept as no override (so it reads
    /// `~remaining`). Any tree has a family to scope, Sheds included;
    /// elsewhere it's a no-op with a hint.
    pub(crate) fn cycle_family_scope(&mut self) {
        let v = self.active_view();
        if !v.lens.takes_family() {
            self.notification = Some("family scope applies to tree views".into());
            return;
        }
        let key = v.key.clone();
        let default = v.lens.family;
        let next = view::FamilyScope::cycle(&v.lens, self.family_scope.get(&key).copied());
        match next {
            Some(s) => {
                self.family_scope.insert(key, s);
            }
            None => {
                self.family_scope.remove(&key);
            }
        }
        self.save_ui_state();
        self.notification = Some(match next {
            Some(s) => format!("family: {}", s.as_str()),
            None => format!("family: ~{}", default.as_str()),
        });
    }

    /// The create-form herd picker's choices: the farm's declared herds unioned
    /// with the id prefixes actually present, sorted and de-duplicated.
    pub(crate) fn herd_choices(&self) -> Vec<String> {
        let mut set: std::collections::BTreeSet<String> =
            self.config_herds.iter().cloned().collect();
        for t in &self.all {
            // A herd is a real id prefix (`prefix-tail`); ids without a `-`
            // (only test fixtures) don't name a herd.
            if let Some((prefix, _)) = t.id.split_once('-') {
                set.insert(prefix.to_string());
            }
        }
        set.into_iter().collect()
    }

    /// True when the farm spans more than one herd (declared or present) — what
    /// activates the per-herd id colour and the create-form herd picker.
    pub(crate) fn is_multi_herd(&self) -> bool {
        self.herd_choices().len() > 1
    }

    /// Re-query the farm view after a mutation and keep the cursor in range.
    pub(crate) fn reload(&mut self) {
        if let Some(h) = &self.farm {
            if let Ok(all) = h.list(FilterSpec::default(), true) {
                self.all = all;
                self.touch();
            }
        }
        self.refresh_farm_sync();
        self.reload_doks();
        let len = self.row_count();
        self.cursor = if len == 0 {
            0
        } else {
            self.cursor.min(len - 1)
        };
    }

    /// Re-read the farm from disk (external change) while keeping the cursor on
    /// the same row ([`App::keeping_cursor`]). Silent: it must not clobber a
    /// mutation's own notification, and the event loop only calls it while
    /// idle (no overlay).
    pub(crate) fn reload_preserving_selection(&mut self) {
        self.keeping_cursor(|app| {
            if let Some(h) = &app.farm {
                if let Ok(all) = h.list(FilterSpec::default(), true) {
                    app.all = all;
                    app.touch();
                }
            }
            app.refresh_farm_sync();
            app.reload_doks();
        });
    }

    /// Run `change` (new data under the rows) and keep the cursor on the row
    /// it was on, by its key: under the same group header when the row is
    /// listed under several (a yak under two sheds), else anywhere, else on
    /// that group's header, else clamped. The one cursor keeper of every
    /// view.
    pub(crate) fn keeping_cursor(&mut self, change: impl FnOnce(&mut App)) {
        let at = |app: &App| {
            let rows = app.cached_rows();
            let row = rows.get(app.cursor)?;
            let group = rows[..=app.cursor]
                .iter()
                .rev()
                .find(|r| matches!(r.loc, memo::Loc::Shed(_) | memo::Loc::Header(_)))
                .map(|r| app.resolve_item(r.loc).key());
            Some((app.resolve_item(row.loc).key(), group))
        };
        let was = at(self);
        change(self);
        let Some((key, group)) = was else {
            return self.clamp_cursor();
        };
        let rows = self.cached_rows();
        let mut under = None;
        let (mut same, mut anywhere, mut head) = (None, None, None);
        for (i, r) in rows.iter().enumerate() {
            let k = self.resolve_item(r.loc).key();
            if matches!(r.loc, memo::Loc::Shed(_) | memo::Loc::Header(_)) {
                under = Some(k.clone());
                if group.as_ref() == Some(&k) {
                    head = head.or(Some(i));
                }
            }
            if k == key {
                anywhere = anywhere.or(Some(i));
                if under == group {
                    same = same.or(Some(i));
                }
            }
        }
        match same.or(anywhere).or(head) {
            Some(i) => self.cursor = i,
            None => self.clamp_cursor(),
        }
    }

    /// The active view: the saved one, or All as [`App::widen`] arranged it
    /// while that is what is showing.
    pub(crate) fn active_view(&self) -> &view::View {
        let saved = &self.views[self.view];
        self.widened
            .as_ref()
            .filter(|w| w.key == saved.key)
            .unwrap_or(saved)
    }

    /// Whether the query narrows view `v`'s rows to its matches, rather than
    /// highlighting them among the others: the live mode (`z`,
    /// [`App::narrowed`]) for the active view, else the view's own default
    /// ([`starts_narrowed`]).
    pub(crate) fn narrows(&self, v: &view::View) -> bool {
        if v.key == self.active_view().key {
            self.narrowed
        } else {
            starts_narrowed(v)
        }
    }

    /// `z`: switch the active view between highlighting the query's matches
    /// and narrowing to them, the cursor kept on its row (or, narrowing
    /// from a row that does not match, the nearest match).
    pub(crate) fn toggle_narrow(&mut self) {
        if self.query.is_none() {
            self.notification = Some("nothing to narrow: / sets the search".into());
            return;
        }
        self.keeping_cursor(|app| app.narrowed = !app.narrowed);
        if self.narrowed {
            self.seek_match();
        }
        self.notification = Some(
            if self.narrowed {
                "narrowed to the matches (z: show every row)"
            } else {
                "every row, the matches highlighted (z: narrow)"
            }
            .into(),
        );
    }

    /// The next row from the cursor, in the direction of `delta`, that
    /// `hit` accepts: the one stepping rule of `n`/`N` in the list and, past
    /// a yak's last match, in the pane. `None` past the last (first) row.
    pub(crate) fn step_row(
        &self,
        delta: i32,
        hit: impl Fn(&tree::Row<'_>) -> bool,
    ) -> Option<usize> {
        let rows = self.rows();
        if delta >= 0 {
            (self.cursor + 1..rows.len()).find(|&i| hit(&rows[i]))
        } else {
            (0..self.cursor.min(rows.len()))
                .rev()
                .find(|&i| hit(&rows[i]))
        }
    }

    /// `n`/`N` in the list with a query: the cursor to the next (previous)
    /// row that matches it.
    pub(crate) fn list_step(&mut self, delta: i32) {
        match self.step_row(delta, |r| r.matched) {
            Some(i) => self.cursor = i,
            None => {
                let q = self.query.as_deref().unwrap_or_default();
                self.notification = Some(format!("no more matches for \"{q}\""));
            }
        }
    }

    /// After the query changed: narrowed, the cursor kept in range; else on
    /// a match ([`App::seek_match`]), as a search box puts it while you type.
    pub(crate) fn query_changed(&mut self) {
        if self.narrowed {
            self.clamp_cursor();
        } else {
            self.seek_match();
        }
    }

    /// Keep the cursor on a match: when its row does not match, the next
    /// row that does (from the top past the last). Nothing moves when no
    /// row matches.
    pub(crate) fn seek_match(&mut self) {
        self.clamp_cursor();
        let rows = self.cached_rows();
        if rows.get(self.cursor).is_none_or(|r| r.matched) {
            return;
        }
        let n = rows.len();
        if let Some(i) = (1..n)
            .map(|s| (self.cursor + s) % n)
            .find(|&i| rows[i].matched)
        {
            self.cursor = i;
        }
    }

    /// The filter a view's rows are built under: the live one for the active
    /// view (the drawer's edits preview there), else the view's own saved spec.
    pub(crate) fn filter_of<'a>(&'a self, v: &'a view::View) -> &'a FilterSpec {
        if v.key == self.active_view().key {
            &self.filter
        } else {
            &v.spec
        }
    }

    /// A tab's count: what the view's rows are, built by the same builder
    /// as [`App::rows`] under the same query and (for the active view) the
    /// live facets, so a tab never disagrees with its list. Memoized per view
    /// (`memo.rs`): every pinned tab asks on every frame.
    pub(crate) fn view_count(&self, v: &view::View) -> usize {
        self.cached_count(v)
    }

    /// The uncached [`App::view_count`]: the rows a person would see with
    /// nothing collapsed, less the ghosts (dimmed context a tree keeps to root
    /// its matches), the headers and the directories. A list grouped by
    /// actor counts its groups that want a look (the busy sheds) instead.
    ///
    /// It counts the rows narrowed to the query's matches, whatever the
    /// view's mode: highlighted, the same rows are the marked ones.
    pub(super) fn count_rows(&self, v: &view::View) -> usize {
        let groups = matches!(&v.lens.arrange, Arrange::Group(by, _) if by.counts_groups());
        self.view_rows(v, self.filter_of(v), true)
            .iter()
            .filter(|r| match r.item {
                tree::Item::Shed(s) => !s.quiet(),
                tree::Item::Header(_) | tree::Item::Dir(_) => false,
                _ => !r.ghost && !groups,
            })
            .count()
    }

    /// Hairy tasks with at least one unresolved dependency (the blocked set;
    /// Python marks these with a magenta `*`).
    pub(crate) fn blocked_ids(&self) -> HashSet<String> {
        let resolved = filter::resolved_ids(&self.all);
        self.all
            .iter()
            .filter(|t| {
                t.status == Status::Hairy
                    && t.depends_on.iter().any(|d| !resolved.contains(d.as_str()))
            })
            .map(|t| t.id.clone())
            .collect()
    }

    /// How many open yaks are past their `due:` now: the tab row's `⏰N` chip
    /// (yaks-f561). Counted over every yak, not the active view's rows, so it
    /// says the same thing on every tab.
    pub(crate) fn overdue_count(&self) -> usize {
        let now = self.clock.now();
        let zone = self.clock.zone();
        self.all
            .iter()
            .filter(|t| crate::recur::is_overdue(t, now, zone))
            .count()
    }

    /// Indices of pinned views — exactly the tab strip, in order.
    pub(crate) fn pinned_indices(&self) -> Vec<usize> {
        (0..self.views.len())
            .filter(|&i| self.views[i].pinned)
            .collect()
    }

    /// The facts the comparators read about a row ([`lens::Facts`]): a
    /// yak's fields, a document's path and title, a place's destination, each
    /// with its modified time (the index's) and, for a star, its place in the
    /// working set.
    fn facts(&self, item: tree::Item<'_>, regrows: &recur::Regrows) -> lens::Facts {
        let f = match item {
            tree::Item::Yak(t) => {
                let zone = self.clock.zone();
                let f = lens::Facts::yak(t, zone);
                match regrows.get(&t.id) {
                    Some(at) => f.due_at(Some(at.instant(zone))),
                    None => f,
                }
            }
            tree::Item::Doc(e) => {
                let kind = match e.group {
                    doks_tab::DocGroup::Dok => lens::KIND_DOK,
                    doks_tab::DocGroup::Source => lens::KIND_SOURCE,
                    doks_tab::DocGroup::Session => lens::KIND_SESSION,
                };
                lens::Facts::doc(kind, &e.path, &e.title, None)
            }
            tree::Item::Place(d) => lens::Facts::doc(lens::KIND_PLACE, d, d, None),
            tree::Item::Dir(d) => lens::Facts::doc(lens::KIND_DOK, d, d, None),
            tree::Item::Shed(_) | tree::Item::Header(_) => lens::Facts::default(),
        };
        let f = f.modified(self.modified_at(item));
        match item.key() {
            tree::Key::Dest(d) => match self.working_set.iter().position(|s| *s == d) {
                Some(at) => f.star(at),
                None => f,
            },
            _ => f,
        }
    }

    /// The shorn yaks that will regrow, each at its next occurrence
    /// ([`recur::upcoming`]), when `filter` is the Due view's: the yaks it
    /// lists beside the open dated ones ([`recur::next_due`]). Nothing for any
    /// other filter, which never lists them.
    pub(crate) fn regrows_of(&self, filter: &FilterSpec) -> recur::Regrows {
        if !filter.due_only {
            return recur::Regrows::default();
        }
        recur::upcoming(&self.all, self.clock.now(), self.clock.zone(), &|t| {
            let secs = self.modified_at_path(&crate::store::yak_rel(&t.id))?;
            chrono::DateTime::from_timestamp(secs, 0)
        })
    }

    /// What view `v` lists under `filter`, before it is arranged: the yaks
    /// the one scope evaluator keeps ([`filter::mask`], as the CLI's `list`:
    /// the status chips, or with none lit every status but dead, the
    /// `parent` facet and the content facets) and the query `q` keeps (the
    /// query when it narrows, else `None`); the documents the searches keep
    /// (All's only while no yak facet is narrowed: a document has none of a
    /// yak's, so it would not match); the starred places that resolve.
    /// Sheds lists yaks: the actors are its groups.
    fn scoped_items(
        &self,
        v: &view::View,
        q: Option<&str>,
        filter: &FilterSpec,
        regrows: &recur::Regrows,
    ) -> Vec<tree::Item<'_>> {
        let keeps = |item: tree::Item<'_>| q.is_none_or(|q| self.matches_query(item, q));
        let yaks = || {
            self.all
                .iter()
                .zip(filter::mask_with(&self.all, filter, false, regrows))
                .filter(|(t, keep)| *keep && keeps(tree::Item::Yak(t)))
                .map(|(t, _)| tree::Item::Yak(t))
        };
        let docs = || {
            self.doks
                .entries
                .iter()
                .flatten()
                .map(tree::Item::Doc)
                .filter(|&d| self.search_keeps(d, q, filter))
        };
        match v.lens.scope {
            Scope::Yaks | Scope::Sheds => yaks().collect(),
            Scope::All if facets_are_the_views(filter, &v.spec) => yaks().chain(docs()).collect(),
            Scope::All => yaks().collect(),
            Scope::Docs => docs().collect(),
            Scope::Starred => self
                .working_set
                .iter()
                .filter_map(|s| self.resolve_star(s))
                .filter(|&item| keeps(item))
                .collect(),
        }
    }

    /// `items` as a tree ([`tree::tree_of`]): the farm's yaks are the pool
    /// a family comes from; a directory is a match when every search names
    /// it.
    fn tree_rows<'a>(
        &'a self,
        v: &view::View,
        items: &[tree::Item<'a>],
        q: Option<&'a str>,
        filter: &FilterSpec,
        regrows: &recur::Regrows,
    ) -> Vec<tree::Row<'a>> {
        let searching = self.searches_under(q, filter).next().is_some();
        tree::tree_of(
            items,
            &self.all,
            self.resolved_family_scope(v),
            v.lens.sort,
            &|i| self.facts(i, regrows),
            &|d| searching && self.search_keeps(tree::Item::Dir(lens::intern(d)), q, filter),
        )
    }

    /// The groups of `items` under `by`, each with its header row: the
    /// header provider. An actor's header is its shed (the Sheds summary),
    /// the sheds in attention order, each holding the yaks it touched; a
    /// shed with none of them hides unless every search names it. Any other
    /// key's header is its value and count ([`GroupBy::header`]), an item
    /// under each value it has ([`lens::group`]).
    fn groups<'a>(
        &'a self,
        by: &GroupBy,
        items: Vec<tree::Item<'a>>,
        q: Option<&str>,
        filter: &FilterSpec,
    ) -> Vec<(tree::Item<'a>, Vec<tree::Item<'a>>)> {
        if *by == GroupBy::Actor {
            let Some(snap) = &self.sheds.snapshot else {
                return Vec::new();
            };
            let searching = self.searches_under(q, filter).next().is_some();
            return snap
                .sheds()
                .iter()
                .filter_map(|shed| {
                    let mine: Vec<tree::Item<'a>> = items
                        .iter()
                        .copied()
                        .filter(|i| {
                            matches!(i, tree::Item::Yak(t) if shed.touched.iter().any(|y| y.id == t.id))
                        })
                        .collect();
                    let head = tree::Item::Shed(shed);
                    (!mine.is_empty() || (searching && self.search_keeps(head, q, filter)))
                        .then_some((head, mine))
                })
                .collect();
        }
        let values = |i: &tree::Item<'_>| match i {
            tree::Item::Yak(t) => by.values(*t),
            tree::Item::Doc(e) => by.values(&tree::doc_subject(e)),
            _ => vec![lens::NO_VALUE.to_string()],
        };
        lens::group(items, values, by.order())
            .into_iter()
            .map(|(value, members)| {
                let label = lens::intern(&by.header(&value, members.len()));
                (tree::Item::Header(label), members)
            })
            .collect()
    }

    /// `items` flat in `v`'s order, cut at its limit. A yak that will
    /// regrow is context, dimmed like a tree's ghost rows: not one of the
    /// view's own rows, so not in its count.
    fn flat_rows<'a>(
        &'a self,
        v: &view::View,
        items: Vec<tree::Item<'a>>,
        regrows: &recur::Regrows,
    ) -> Vec<tree::Row<'a>> {
        let mut items = lens::sorted(items, v.lens.sort, |&i| self.facts(i, regrows));
        if let Some(lim) = v.limit {
            items.truncate(lim);
        }
        items
            .into_iter()
            .map(|item| tree::Row {
                ghost: matches!(item, tree::Item::Yak(t) if regrows.get(&t.id).is_some()),
                ..tree::Row::of(item)
            })
            .collect()
    }

    /// Visible rows for the active view (dispatch: working-set / flat / tree),
    /// memoized (`memo.rs`, yaks-bc30): the tree, filters and shed overlay are
    /// rebuilt (about 1.5 ms on a 450-yak farm) only when an input changed, so
    /// this is cheap enough for a keypress's several asks. Per-row loops should
    /// still hoist it, and ask [`App::row_count`] / [`App::selected`] when that
    /// is all they need.
    pub(crate) fn rows(&self) -> Vec<tree::Row<'_>> {
        self.cached_rows()
            .iter()
            .map(|c| tree::Row {
                item: self.resolve_item(c.loc),
                depth: c.depth,
                ghost: c.ghost,
                matched: c.matched,
                has_children: c.has_children,
                collapsed: c.collapsed,
                hidden: c.hidden,
            })
            .collect()
    }

    /// How many rows [`App::rows`] has.
    pub(crate) fn row_count(&self) -> usize {
        self.cached_rows().len()
    }

    /// The rows of view `v` under `filter`, nothing collapsed: the one row
    /// builder, which [`App::build_rows`] collapses and [`App::count_rows`]
    /// counts. It reads the view's lens: the scope picks the documents, the
    /// arrangement lays them out, the sort orders them. With a query, each
    /// of the view's own rows that matches it is marked
    /// ([`tree::Row::matched`]); `narrow` drops the rows that do not, as the
    /// facets do (a tree keeps their ancestors as ghosts), else they stay.
    pub(super) fn view_rows(
        &self,
        v: &view::View,
        filter: &FilterSpec,
        narrow: bool,
    ) -> Vec<tree::Row<'_>> {
        let query = self.query.as_deref();
        let q = query.filter(|_| narrow);
        let mut rows = self.arranged_rows(v, q, filter);
        if let Some(query) = query {
            for r in &mut rows {
                r.matched = !r.ghost
                    && !matches!(r.item, tree::Item::Header(_))
                    && self.matches_query(r.item, query);
            }
        }
        rows
    }

    /// [`App::view_rows`] before the matches are marked: what the view's
    /// lens lists under `filter` and the narrowing query `q`.
    fn arranged_rows<'a>(
        &'a self,
        v: &view::View,
        q: Option<&'a str>,
        filter: &FilterSpec,
    ) -> Vec<tree::Row<'a>> {
        let regrows = self.regrows_of(filter);
        let items = self.scoped_items(v, q, filter, &regrows);
        match &v.lens.arrange {
            Arrange::Flat => self.flat_rows(v, items, &regrows),
            Arrange::Tree => self.tree_rows(v, &items, q, filter, &regrows),
            Arrange::Group(by, inner) => {
                let mut rows = Vec::new();
                for (head, members) in self.groups(by, items, q, filter) {
                    let below = match inner {
                        Inner::Flat => self.flat_rows(v, members, &regrows),
                        Inner::Tree => self.tree_rows(v, &members, q, filter, &regrows),
                    };
                    // A shed's name starts three columns in (after its `⏳`
                    // mark), so its rows sit two levels in, clear of the
                    // names (yaks-efc0).
                    let indent = if matches!(head, tree::Item::Shed(_)) {
                        2
                    } else {
                        0
                    };
                    rows.push(tree::Row {
                        has_children: !below.is_empty(),
                        ..tree::Row::of(head)
                    });
                    rows.extend(below.into_iter().map(|r| tree::Row {
                        depth: r.depth + indent,
                        ..r
                    }));
                }
                rows
            }
        }
    }

    /// The kind of row the active view lists: what keys act on when no row
    /// is selected (an empty Doks still takes `c`, an empty Sheds `Ctrl-R`).
    pub(crate) fn scope(&self) -> Scope {
        self.active_view().lens.scope
    }

    /// Keep the cursor within the current row count (after a filter change).
    pub(crate) fn clamp_cursor(&mut self) {
        let len = self.row_count();
        self.cursor = if len == 0 {
            0
        } else {
            self.cursor.min(len - 1)
        };
    }

    /// The row under the cursor, whatever it is.
    pub(crate) fn selected_row(&self) -> Option<tree::Item<'_>> {
        self.selected_row_at(self.cursor)
    }

    /// The yak under the cursor: `None` on an empty list and on any other
    /// kind of row.
    pub(crate) fn row_yak(&self) -> Option<&Task> {
        match self.selected_row()? {
            tree::Item::Yak(t) => Some(t),
            _ => None,
        }
    }

    /// The id of the yak the pane shows when it is not the cursor's row
    /// ([`App::pane_yak`]); `None` unless the pane has the focus.
    pub(crate) fn pane_yak_id(&self) -> Option<&str> {
        self.pane_yak
            .as_deref()
            .filter(|_| self.focus == Focus::Detail)
    }

    /// The selected yak, the one every yak command acts on and the pane
    /// shows: the pane's own yak when it shows one that is not in the list,
    /// else the cursor's. `None` on an empty list and on any other kind of
    /// row, so a yak command finds nothing there.
    pub(crate) fn selected(&self) -> Option<&Task> {
        match self.pane_yak_id() {
            Some(id) => self.task(id),
            None => self.row_yak(),
        }
    }

    /// The selected document (a dok or source), if the row is one.
    pub(crate) fn selected_doc(&self) -> Option<&doks_tab::DoksEntry> {
        match self.selected_row()? {
            tree::Item::Doc(e) => Some(e),
            _ => None,
        }
    }

    /// The kind of row keys act on: the selected row's, else what the active
    /// view lists (so an empty Doks still takes `c` and `Ctrl-R`, an empty Sheds `Ctrl-R`).
    pub(crate) fn row_kind(&self) -> tree::RowKind {
        if self.pane_yak_id().is_some() {
            return tree::RowKind::Yak;
        }
        match (self.selected_row(), self.scope()) {
            (Some(tree::Item::Header(_)) | None, Scope::Docs) => tree::RowKind::Doc,
            (Some(tree::Item::Header(_)) | None, Scope::Sheds) => tree::RowKind::Shed,
            (Some(item), _) => item.kind(),
            (None, _) => tree::RowKind::Yak,
        }
    }

    pub(crate) fn selected_id(&self) -> Option<String> {
        self.selected().map(|t| t.id.clone())
    }

    pub(crate) fn task(&self, id: &str) -> Option<&Task> {
        self.all.iter().find(|t| t.id == id)
    }

    /// Activate view `i`: load its saved spec into the live filter and reset.
    pub(crate) fn set_view(&mut self, i: usize) {
        // A dok open in the pane belongs to the view it was opened from.
        self.close_doc();
        self.view = i;
        self.widened = None;
        self.narrowed = starts_narrowed(&self.views[i]);
        self.filter = clone_spec(&self.views[i].spec);
        // A view opens on its first subject: past a group's header and a
        // tree's directories, onto the first yak or document.
        self.cursor = (0..self.row_count())
            .find(|&i| {
                !matches!(
                    self.selected_row_at(i),
                    Some(tree::Item::Header(_) | tree::Item::Dir(_))
                )
            })
            .unwrap_or(0);
        self.detail.scroll = 0;
        self.back_to_list();
        self.clamp_cursor();
    }

    fn selected_row_at(&self, i: usize) -> Option<tree::Item<'_>> {
        let row = *self.cached_rows().get(i)?;
        Some(self.resolve_item(row.loc))
    }

    /// Give the focus to the list: the pane's own yak, if it showed one, goes.
    pub(crate) fn back_to_list(&mut self) {
        self.focus = Focus::List;
        self.pane_yak = None;
    }

    /// Cycle through the pinned views (the visible tabs) only: a jump. With
    /// the list focused it is a plain view switch. With the pane open (a yak's
    /// detail, a shed, a dok, an image) the pane keeps its subject and the
    /// tabs follow it instead ([`App::follow_pane_to_tab`], yaks-abdc).
    pub(crate) fn switch_tab(&mut self, delta: i32) {
        let pinned = self.pinned_indices();
        if pinned.is_empty() {
            return;
        }
        if self.focus == Focus::Detail {
            return self.follow_pane_to_tab(&pinned, delta);
        }
        let cur = pinned.iter().position(|&i| i == self.view).unwrap_or(0);
        let n = pinned.len() as i32;
        let next = pinned[(((cur as i32 + delta) % n + n) % n) as usize];
        self.jump_view(next);
    }

    /// What the open pane is about, by its [`tree::Key`]: the dok, file or
    /// image in the viewer (a range of it is still it), else the shed or yak
    /// the detail shows. `None` with the list focused.
    pub(crate) fn pane_key(&self) -> Option<tree::Key> {
        if self.focus != Focus::Detail {
            return None;
        }
        if let Some(DocPane { view, .. }) = &self.doc {
            use crate::links::Link;
            let mut link = self.doc_link(view)?;
            if let Link::Farm { anchor, .. }
            | Link::Code { anchor, .. }
            | Link::Attachment { anchor, .. } = &mut link
            {
                *anchor = None;
            }
            return crate::links::dest(&link).map(tree::Key::Dest);
        }
        if let Some(s) = self.selected_shed() {
            return Some(tree::Key::Shed(s.name.clone()));
        }
        self.selected().map(|t| tree::Item::Yak(t).key())
    }

    /// `}`/`{` with the pane open: go to the next (previous) pinned view whose
    /// rows hold the pane's subject, put the cursor on it there and leave the
    /// pane as it is, one jump. A view without it is skipped (and drawn dimmed
    /// in the tab strip); when no other view has it, nothing moves.
    fn follow_pane_to_tab(&mut self, pinned: &[usize], delta: i32) {
        let Some(subject) = self.pane_key() else {
            self.notification = Some("nothing in the pane to follow".into());
            return;
        };
        let n = pinned.len() as i32;
        // An active view that is not pinned has no place in the strip: start
        // before the first tab going forward, after the last going back.
        let from = match pinned.iter().position(|&i| i == self.view) {
            Some(p) => p as i32,
            None if delta > 0 => -1,
            None => 0,
        };
        let target = (1..=n)
            .map(|s| pinned[(from + s * delta).rem_euclid(n) as usize])
            .find(|&i| i != self.view && self.view_holds(&self.views[i], &subject));
        let Some(target) = target else {
            self.notification = Some(format!("no other view has {}", subject.label()));
            return;
        };
        self.jump(|app| {
            app.moving_with_pane(&subject, |app| app.set_view(target));
        });
    }

    /// Run `go`, a change of view, with the pane left as it is (`set_view`
    /// closes it: its state is taken out and put back) and the cursor put on
    /// `subject` in the view `go` lands on. A yak the cursor now stands on is
    /// no longer the pane's own, and a dok closes to its row in the list.
    /// Whether the cursor found `subject` there.
    fn moving_with_pane(&mut self, subject: &tree::Key, go: impl FnOnce(&mut App)) -> bool {
        let (doc, detail) = (self.doc.take(), std::mem::take(&mut self.detail));
        let (pane_yak, focus) = (self.pane_yak.take(), self.focus);
        go(self);
        let landed = self.put_cursor_on(subject);
        self.doc = doc;
        self.detail = detail;
        self.focus = focus;
        if landed {
            if let Some(d) = &mut self.doc {
                d.from = Focus::List;
            }
        } else {
            self.pane_yak = pane_yak;
        }
        landed
    }

    /// `s`, or a click on the query chip's `N in All`: show what the query
    /// finds everywhere. It jumps to All (one history jump, `o` comes back)
    /// with the query kept and the rows arranged as a tree, so each match
    /// shows the chain of its parents (dimmed) and the doks it matched sit
    /// among the yaks. With no query there is nothing to widen: `/` opens
    /// first and widens on `Enter`. The pane, if it has the focus, stays open
    /// on its subject, as `}` leaves it; the cursor goes to that subject, or
    /// to the row it was on, when All's tree lists it.
    pub(crate) fn widen(&mut self) {
        if self.query.is_none() {
            return self.open_search_widening();
        }
        let Some(all) = self.views.iter().position(|v| v.key == view::ALL_KEY) else {
            self.notification = Some("no All view to widen to".into());
            return;
        };
        let subject = self
            .pane_key()
            .or_else(|| self.selected_row().map(|item| item.key()));
        self.jump(|app| {
            let go = |app: &mut App| {
                app.set_view(all);
                app.widened = Some(widened_all(&app.views[all]));
            };
            let landed = match &subject {
                Some(key) if app.focus == Focus::Detail => app.moving_with_pane(key, go),
                Some(key) => {
                    go(app);
                    app.put_cursor_on(key)
                }
                None => {
                    go(app);
                    false
                }
            };
            if !landed {
                // On a match, not on the ancestor a tree opens with.
                let rows = app.cached_rows();
                let first = rows.iter().position(|r| {
                    !r.ghost && !matches!(r.loc, memo::Loc::Header(_) | memo::Loc::Dir(_))
                });
                app.cursor = first.unwrap_or(0);
            }
        });
    }

    /// Put the cursor on the first row of the active view that is `key`,
    /// opening whatever hides it (collapsed ancestors, a collapsed shed).
    /// False, the cursor where it was, when no row is.
    fn put_cursor_on(&mut self, key: &tree::Key) -> bool {
        let at = |app: &App| {
            let rows = app.cached_rows();
            rows.iter()
                .position(|r| !r.ghost && app.resolve_item(r.loc).key() == *key)
        };
        if at(self).is_none() {
            self.expand_around(key);
        }
        match at(self) {
            Some(i) => {
                self.cursor = i;
                true
            }
            None => false,
        }
    }

    /// Open what keeps the row `key` out of the active view's visible rows: a
    /// yak's collapsed ancestors, and the collapsed shed it is listed under.
    fn expand_around(&mut self, key: &tree::Key) {
        if let Some(id) = key.yak_id() {
            self.expand_ancestors(id);
        }
        if self.scope() != Scope::Sheds {
            return;
        }
        let rows = self.view_rows(self.active_view(), &self.filter, self.narrowed);
        let shed = rows
            .iter()
            .position(|r| !r.ghost && r.item.key() == *key)
            .and_then(|i| {
                rows[..i].iter().rev().find_map(|r| match r.item {
                    tree::Item::Shed(s) => Some((s.name.clone(), s.quiet())),
                    _ => None,
                })
            });
        drop(rows);
        let Some((name, quiet)) = shed else { return };
        // A quiet shed starts collapsed: its key in the set means open.
        let changed = if quiet {
            self.collapsed.insert(tree::shed_open_key(&name))
        } else {
            self.collapsed.remove(&tree::shed_collapse_key(&name))
        };
        if changed {
            self.save_ui_state();
        }
    }

    /// True when the live filter has been edited away from the active view spec.
    pub(crate) fn is_view_modified(&self) -> bool {
        !spec_eq(&self.filter, &self.active_view().spec)
    }

    /// Esc: revert the live filter to the active view's saved spec.
    pub(crate) fn revert_filter_to_view(&mut self) {
        if self.is_view_modified() {
            let (i, widened, narrowed) = (self.view, self.widened.take(), self.narrowed);
            self.set_view(i);
            self.widened = widened;
            self.narrowed = narrowed;
        }
    }
}

/// Whether the query narrows view `v` when it is switched to: All, whose
/// every row of the farm would bury the matches, starts narrowed; every
/// other view keeps its rows and highlights the matches (yaks-32d1).
pub(super) fn starts_narrowed(v: &view::View) -> bool {
    v.key == view::ALL_KEY
}

/// All as a tree: its own scope and sort, arranged so each match shows its
/// ancestors, and with the family scope `lone` (a match, the chain above it
/// and nothing below), the answer a search wants; `F` widens it.
pub(super) fn widened_all(all: &view::View) -> view::View {
    let lens = lens::Lens::new(all.lens.scope, Arrange::Tree, all.lens.sort)
        .with_family(view::FamilyScope::Lone);
    view::View {
        lens,
        ..all.clone()
    }
}

/// Whether `live` still has the view's facets (`saved`), apart from its search
/// (which documents match too). The All view shows documents only then: a type,
/// priority, status or readiness facet describes yaks.
fn facets_are_the_views(live: &FilterSpec, saved: &FilterSpec) -> bool {
    let (mut live, mut saved) = (live.clone(), saved.clone());
    live.search = None;
    saved.search = None;
    spec_eq(&live, &saved)
}

#[cfg(test)]
thread_local! {
    /// How many times [`App::rows`] ran on this thread, so tests can pin the
    /// rebuild count of a keypress or a frame (yaks-48d6).
    pub(crate) static ROWS_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
