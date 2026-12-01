//! `App`'s view-model / read-model layer: the farm-derived row lists (tree +
//! flat + working-set), selection and cursor, per-view family-scope, view/tab
//! management, and the reload paths. Split out of `tui.rs` (yaks-b1cc / b1cc/6)
//! as an `impl App` block. `use super::*` inherits everything `tui.rs` has in
//! scope; the methods are `pub(crate)` so the rest of the crate can call them.

use super::*;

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

    /// The family scope in effect for `v`: its persisted override, else the global
    /// default. Only meaningful for tree views.
    pub(crate) fn resolved_family_scope(&self, v: &view::View) -> view::FamilyScope {
        self.family_scope
            .get(&v.key)
            .copied()
            .unwrap_or(view::FamilyScope::DEFAULT)
    }

    /// Cycle the active view's family scope (the `F` key): lone -> remaining
    /// -> all -> lone, with remaining, the default, kept as no override (so it
    /// reads `~remaining`). Flat/working-set views have no tree, so it's a
    /// no-op there with a hint.
    pub(crate) fn cycle_family_scope(&mut self) {
        let v = self.active_view();
        if v.is_flat() || v.key == "working-set" || v.key == view::SHEDS_KEY {
            self.notification = Some("family scope applies to tree views".into());
            return;
        }
        let key = v.key.clone();
        let next = view::FamilyScope::cycle(self.family_scope.get(&key).copied());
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
            None => format!("family: ~{}", view::FamilyScope::DEFAULT.as_str()),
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
    /// the same task by id. Silent: it must not clobber a mutation's own
    /// notification, and the event loop only calls it while idle (no overlay).
    pub(crate) fn reload_preserving_selection(&mut self) {
        let sel = self.row_yak().map(|t| t.id.clone());
        if let Some(h) = &self.farm {
            if let Ok(all) = h.list(FilterSpec::default(), true) {
                self.all = all;
                self.touch();
            }
        }
        self.refresh_farm_sync();
        self.reload_doks();
        match sel.and_then(|id| {
            self.rows()
                .iter()
                .position(|r| r.yak().is_some_and(|t| t.id == id))
        }) {
            Some(pos) => self.cursor = pos,
            None => self.clamp_cursor(),
        }
    }

    pub(crate) fn active_view(&self) -> &view::View {
        &self.views[self.view]
    }

    /// Whether a yak passes the query (all of them without one).
    pub(crate) fn query_keeps(&self, t: &Task) -> bool {
        self.query
            .as_deref()
            .is_none_or(|q| self.matches_query(tree::Item::Yak(t), q))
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
    /// its matches). The Sheds tab counts the busy sheds, not the yaks under
    /// them.
    pub(super) fn count_rows(&self, v: &view::View) -> usize {
        let rows = self.view_rows(v, self.filter_of(v));
        if v.key == view::SHEDS_KEY {
            return rows
                .iter()
                .filter(|r| matches!(r.item, tree::Item::Shed(s) if !s.quiet()))
                .count();
        }
        rows.iter().filter(|r| !r.ghost).count()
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

    /// Rows the starred working set resolves to, flat: the starred yaks in
    /// star order, then the starred documents (doks, sources, session notes),
    /// then every other starred place (an attachment, a directory, a code
    /// file, a commit), each in star order. A star that no longer resolves
    /// (a deleted yak or file) is skipped.
    pub(crate) fn working_set_rows(&self) -> Vec<tree::Row<'_>> {
        let q = self.query.as_deref();
        let mut items: Vec<tree::Item<'_>> = self
            .working_set
            .iter()
            .filter_map(|s| self.resolve_star(s))
            .filter(|&item| q.is_none_or(|q| self.matches_query(item, q)))
            .collect();
        // Yaks, then documents, then other places; star order within each.
        items.sort_by_key(|item| match item.kind() {
            tree::RowKind::Yak => 0,
            tree::RowKind::Doc => 1,
            tree::RowKind::Place | tree::RowKind::Shed => 2,
        });
        items.into_iter().map(tree::Row::of).collect()
    }

    /// Flat, sorted rows for a sorted view (All / Inbox / custom sorted) under
    /// `filter`. Scope comes from the one evaluator, [`filter::mask`] (as the
    /// CLI's `list`): the filter's status chips, or with none lit every status
    /// but dead (fe00), the `parent` facet, and the content facets.
    fn flat_rows(&self, v: &view::View, filter: &FilterSpec) -> Vec<tree::Row<'_>> {
        let mut matched: Vec<&Task> = self
            .all
            .iter()
            .zip(filter::mask(&self.all, filter, false))
            .filter(|(t, keep)| *keep && self.query_keeps(t))
            .map(|(t, _)| t)
            .collect();
        let sort_by = v.sort_by.unwrap_or(view::SortField::Modified);
        let zone = self.clock.zone();
        let key = |t: &Task| {
            let m = (sort_by == view::SortField::Modified)
                .then(|| self.modified_at(tree::Item::Yak(t)))
                .flatten();
            sort_key(t, sort_by, zone, m)
        };
        // Stable either way: yaks with the same key (no modified time yet)
        // keep their order, descending as ascending.
        if v.sort_dir == view::SortDir::Desc {
            matched.sort_by_cached_key(|t| std::cmp::Reverse(key(t)));
        } else {
            matched.sort_by_cached_key(|t| key(t));
        }
        if let Some(lim) = v.limit {
            matched.truncate(lim);
        }
        let mut rows: Vec<tree::Row<'_>> = matched.into_iter().map(tree::Row::leaf).collect();
        // The All view lists the documents too, unless a facet was narrowed:
        // a document has none of a yak's, so it would not match.
        if v.key == view::ALL_KEY && facets_are_the_views(filter, &v.spec) {
            rows.extend(self.doks_rows_under(filter).into_iter().map(tree::Row::doc));
            // Every kind, newest first by the index's modified time (the
            // `list --sort modified` order). Without an index the yaks then
            // the documents stay as they are: the sort is
            // stable and there is no time to sort by.
            if self.index.has_times() {
                rows.sort_by_key(|r| std::cmp::Reverse(self.modified_at(r.item)));
            }
        }
        rows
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

    /// The uncached [`App::rows`]: the memo's one source of truth.
    pub(super) fn build_rows(&self) -> Vec<tree::Row<'_>> {
        tree::apply_collapse(
            self.view_rows(self.active_view(), &self.filter),
            &self.collapsed,
        )
    }

    /// The rows of view `v` under `filter`, nothing collapsed: the one row
    /// builder, which [`App::build_rows`] collapses and [`App::count_rows`]
    /// counts.
    fn view_rows(&self, v: &view::View, filter: &FilterSpec) -> Vec<tree::Row<'_>> {
        if v.key == "working-set" {
            return self.working_set_rows();
        }
        if v.key == view::SHEDS_KEY {
            return self.shed_rows_under(filter);
        }
        if v.key == view::DOKS_KEY {
            return self
                .doks_rows_under(filter)
                .into_iter()
                .map(tree::Row::doc)
                .collect();
        }
        if v.is_flat() {
            return self.flat_rows(v, filter);
        }
        tree::build_with(
            &self.all,
            filter,
            self.query.as_deref(),
            self.resolved_family_scope(v),
            &|t, q| self.matches_query(tree::Item::Yak(t), q),
            &|t| self.modified_at(tree::Item::Yak(t)),
        )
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
        let row = *self.cached_rows().get(self.cursor)?;
        Some(self.resolve_item(row.loc))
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
        match self.selected_row() {
            Some(item) => item.kind(),
            None if self.on_doks_tab() => tree::RowKind::Doc,
            None if self.on_sheds_tab() => tree::RowKind::Shed,
            None => tree::RowKind::Yak,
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
        self.filter = clone_spec(&self.views[i].spec);
        self.cursor = 0;
        self.detail.scroll = 0;
        self.back_to_list();
        self.clamp_cursor();
    }

    /// Give the focus to the list: the pane's own yak, if it showed one, goes.
    pub(crate) fn back_to_list(&mut self) {
        self.focus = Focus::List;
        self.pane_yak = None;
    }

    /// Cycle through the pinned views (the visible tabs) only: a jump. With
    /// the pane open (a yak's detail, a shed, a dok, an image) it stays open,
    /// on the new view's selected row, as `J`/`K` step rows with it open
    /// (yaks-7c6e); an empty new view leaves the list.
    pub(crate) fn switch_tab(&mut self, delta: i32) {
        let pinned = self.pinned_indices();
        if pinned.is_empty() {
            return;
        }
        let cur = pinned.iter().position(|&i| i == self.view).unwrap_or(0);
        let n = pinned.len() as i32;
        let next = pinned[(((cur as i32 + delta) % n + n) % n) as usize];
        let pane_open = self.focus == Focus::Detail;
        self.jump(|app| {
            app.set_view(next);
            if pane_open {
                app.show_selected_row_in_pane();
            }
        });
    }

    /// Put the pane on the selected row, from its top: a yak's or a shed's
    /// detail, or a dok in the viewer. Nothing on an empty list.
    fn show_selected_row_in_pane(&mut self) {
        match self.selected_row() {
            Some(tree::Item::Yak(_) | tree::Item::Shed(_)) => {
                self.focus = Focus::Detail;
                self.pane_yak = None;
                self.detail.to_top();
            }
            Some(tree::Item::Doc(e)) => {
                let path = e.path.clone();
                match self.read_farm_doc(&path, None) {
                    Ok(v) => {
                        self.show_doc(DocView::Text(v));
                    }
                    Err(msg) => self.notification = Some(msg),
                }
            }
            Some(tree::Item::Place(dest)) => {
                let place = self.place_of_dest(dest);
                match self.read_place(&place) {
                    Ok(v) => {
                        self.show_doc(v);
                    }
                    Err(msg) => self.notification = Some(msg),
                }
            }
            None => {}
        }
    }

    /// True when the live filter has been edited away from the active view spec.
    pub(crate) fn is_view_modified(&self) -> bool {
        !spec_eq(&self.filter, &self.active_view().spec)
    }

    /// Esc: revert the live filter to the active view's saved spec.
    pub(crate) fn revert_filter_to_view(&mut self) {
        if self.is_view_modified() {
            let i = self.view;
            self.set_view(i);
        }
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
