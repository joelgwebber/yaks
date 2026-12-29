use super::*;
use crate::tui::test_support::*;
use ratatui::style::{Color, Modifier};
use toque::HeadlessApp;

#[test]
fn mark_toggles_selection_and_renders_gutter_dot() {
    let mut app = App::new(vec![
        task("t0", "first", Status::Hairy, 3, None),
        task("t1", "second", Status::Hairy, 3, None),
    ]);
    // Nothing marked yet: no selection dot on screen.
    assert!(!navpos_frame(&app).contains('\u{25cf}'));
    // `m` marks the cursor's yak; the gutter shows a filled dot.
    handle_key(&mut app, key('m'));
    assert!(app.selected.contains("t0"));
    assert!(navpos_frame(&app).contains('\u{25cf}'));
    // `m` again unmarks it, and the dot disappears.
    handle_key(&mut app, key('m'));
    assert!(!app.selected.contains("t0"));
    assert!(!navpos_frame(&app).contains('\u{25cf}'));
}

#[test]
fn tree_with_ghost_family() {
    // Hairy tab under `all` scope: Root A + A1 (focus), A2 (ghost, shorn)
    // pulled in as family.
    let mut app = sample();
    app.family_scope
        .insert("status:hairy".into(), view::FamilyScope::All);
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn family_indicator_on_tab_row() {
    // Wide enough for the right-aligned farm indicator to sit past the tabs.
    // The default Hairy view inherits the global default: shown as `~remaining`.
    insta::assert_snapshot!(draw(&sample(), 100, 8));
}

/// yaks-59be: `F` cycles three scopes, not four. From the default
/// (`~remaining`) it goes to all, lone, and back to `~remaining`: the default
/// is no override, never a fourth state of its own beside `remaining`.
#[test]
fn f_cycles_three_scopes_with_the_default_as_no_override() {
    let mut app = sample();
    let mut seen = Vec::new();
    for _ in 0..4 {
        press(&mut app, "F");
        seen.push(app.notification.clone().unwrap());
    }
    assert_eq!(
        seen,
        [
            "family: all",
            "family: lone",
            "family: ~remaining",
            "family: all"
        ]
    );
    // Back on the default, nothing is stored.
    press(&mut app, "FF");
    assert!(!app.family_scope.contains_key("status:hairy"));
}

#[test]
fn collapsed_root_hides_children() {
    let mut app = sample();
    app.collapsed.insert("a0".into());
    insta::assert_snapshot!(draw(&app, 72, 14));
}

/// The key column is as wide as the view's widest key, collapsed rows
/// included (yaks-60ad): folding the long-keyed child away moves nothing.
#[test]
fn the_key_column_holds_its_width_when_a_subtree_folds() {
    let mut app = App::new(vec![
        task("a0", "Root A", Status::Hairy, 2, None),
        task("a1-with-a-long-key", "Child", Status::Hairy, 3, Some("a0")),
    ]);
    let open = app.column_widths();
    // `a1-with-a-long-key` indented one level: 2 + 18 cells.
    assert_eq!(open.0, 20);
    let col = |frame: &str, title: &str| {
        let row = frame.lines().find(|l| l.contains(title)).unwrap();
        row.find(title).unwrap()
    };
    let expanded = draw(&app, 72, 6);
    assert_eq!(
        col(&expanded, "Root A"),
        col(&expanded, "Child"),
        "{expanded}"
    );
    app.collapsed.insert("a0".into());
    assert_eq!(app.row_count(), 1);
    assert_eq!(app.column_widths(), open, "collapsing moved the columns");
    let folded = draw(&app, 72, 6);
    assert_eq!(col(&folded, "Root A"), col(&expanded, "Root A"), "{folded}");
}

#[test]
fn build_universe_pulls_ghost_descendants() {
    let mut app = sample();
    // `all` scope pulls in every descendant, including the completed a2.
    app.family_scope
        .insert("status:hairy".into(), view::FamilyScope::All);
    let rows = app.rows();
    let ids: Vec<&str> = rows.iter().map(|r| r.yak().unwrap().id.as_str()).collect();
    assert_eq!(ids, vec!["a0", "a1", "a2"]); // b0 (shaving) excluded from Hairy tab
    let a2 = rows.iter().find(|r| r.yak().unwrap().id == "a2").unwrap();
    assert!(a2.ghost, "shorn child should be a ghost in the Hairy tab");
    let a0 = rows.iter().find(|r| r.yak().unwrap().id == "a0").unwrap();
    assert!(a0.has_children && !a0.ghost);
}

#[test]
fn family_remaining_default_hides_completed_leaf() {
    // The default scope (remaining) drops the shorn leaf a2; open a1 stays.
    let app = sample();
    let ids: Vec<&str> = app
        .rows()
        .iter()
        .map(|r| r.yak().unwrap().id.as_str())
        .collect();
    assert_eq!(ids, vec!["a0", "a1"]);
}

// -- overlay rendering (farm-less; opening only needs `selected`) ------

#[test]
fn state_picker_overlay() {
    let mut app = sample();
    handle_key(&mut app, key('S'));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn priority_picker_overlay() {
    let mut app = sample();
    handle_key(&mut app, key('P'));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn type_picker_overlay() {
    let mut app = sample();
    handle_key(&mut app, key('Y'));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn create_targets_the_reference_herd_in_a_multi_herd_farm() {
    // Two herds present -> a new yak inherits the selected row's herd (prefix).
    let mut app = App::new(vec![
        task("api-0001", "api", Status::Hairy, 3, None),
        task("web-0001", "web", Status::Hairy, 3, None),
    ]);
    app.open_create(false);
    match &app.overlay {
        Overlay::Create(f) => assert_eq!(f.target_herd().as_deref(), Some("api")),
        _ => panic!("expected create overlay"),
    }
}

#[test]
fn is_multi_herd_reflects_distinct_id_prefixes() {
    let single = App::new(vec![
        task("yak-0001", "a", Status::Hairy, 3, None),
        task("yak-0002", "b", Status::Hairy, 3, None),
    ]);
    assert!(!single.is_multi_herd());
    let multi = App::new(vec![
        task("web-0001", "a", Status::Hairy, 3, None),
        task("api-0001", "b", Status::Hairy, 3, None),
    ]);
    assert!(multi.is_multi_herd());
    // Exercise the per-herd id-colour render path (colours don't show in the
    // text snapshot, so just assert it renders the ids without panicking).
    let frame = draw(&multi, 80, 12);
    assert!(frame.contains("web-0001") && frame.contains("api-0001"));
}

#[test]
fn create_form_herd_picker_cycles_the_target_in_a_multi_herd_farm() {
    let mut app = App::new(vec![
        task("api-0001", "a", Status::Hairy, 3, None),
        task("web-0001", "w", Status::Hairy, 3, None),
    ]);
    app.open_create(false);
    {
        let Overlay::Create(f) = &mut app.overlay else {
            panic!("expected create overlay")
        };
        assert!(
            f.has_herd_row(),
            "multi-herd farm shows the herd picker row"
        );
        assert_eq!(
            f.target_herd().as_deref(),
            Some("api"),
            "seeded to the selected row's herd"
        );
        f.row = HEADER_ROWS; // move the cursor onto the herd chip row
        f.move_chip(1);
        assert_eq!(f.target_herd().as_deref(), Some("web"));
    }
    // The herd chip row renders (its label is visible text).
    let frame = draw(&app, 80, 16);
    assert!(
        frame.contains("herd"),
        "herd chip row label renders:\n{frame}"
    );
}

#[test]
fn create_has_no_herd_target_in_a_single_herd_farm() {
    // One herd -> no explicit target; create falls through to the config default.
    let mut app = App::new(vec![
        task("yak-0001", "a", Status::Hairy, 3, None),
        task("yak-0002", "b", Status::Hairy, 3, None),
    ]);
    app.open_create(false);
    match &app.overlay {
        Overlay::Create(f) => assert!(f.target_herd().is_none()),
        _ => panic!("expected create overlay"),
    }
}

#[test]
fn slaughter_confirm_overlay() {
    // Move to a childless leaf (Child A1) so the confirm actually opens.
    let mut app = sample();
    handle_key(&mut app, key('j'));
    handle_key(&mut app, key('X'));
    assert!(matches!(app.overlay, Overlay::Confirm { .. }));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn slaughter_family_confirm_overlay() {
    // Root A has an open child (A1; A2 is shorn, which stays shorn), so X
    // offers to slaughter A1 with it, naming the count (yaks-05da, yaks-27c1).
    let mut app = sample();
    handle_key(&mut app, key('X'));
    assert!(matches!(
        app.overlay,
        Overlay::Confirm {
            action: ConfirmAction::SlaughterFamily(_),
            ..
        }
    ));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

fn open_body_editor(app: &mut App) {
    // A multiline comment editor, empty -> opens in Insert mode.
    app.overlay = Overlay::Edit(Editor::new(
        app.editor_vim(),
        false,
        "Comment".into(),
        "",
        EditAction::Comment("a0".into()),
    ));
}

fn tab(app: &mut App) {
    handle_key(app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
}

#[test]
fn tab_after_prefix_autocompletes_and_replaces_the_typed_token() {
    let mut app = sample(); // default ref_prefix "yak"
    open_body_editor(&mut app);
    // Type a partial ref, then Tab: the picker opens seeded by the tail.
    typ(&mut app, "yak-a1");
    tab(&mut app);
    assert!(matches!(app.overlay, Overlay::Fuzzy(_)));
    // Commit; the whole "yak-a1" is replaced by a link to the picked yak.
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    match &app.overlay {
        Overlay::Edit(ed) => assert_eq!(ed.text(), "[a1](/a1/yaks/a1.md)"),
        _ => panic!("expected to return to the editor"),
    }
}

#[test]
fn tab_in_a_content_block_without_context_does_not_navigate() {
    // Tab inside a content block is a normal editor key (Ctrl-N/P navigate
    // fields); it must not jump to the next field or open the picker.
    let mut app = sample();
    app.open_create(false);
    for _ in 0..8 {
        if matches!(&app.overlay, Overlay::Create(f) if f.is_content_row()) {
            break;
        }
        tab(&mut app);
    }
    assert!(matches!(&app.overlay, Overlay::Create(f) if f.is_content_row()));
    typ(&mut app, "hello");
    tab(&mut app);
    assert!(
        matches!(&app.overlay, Overlay::Create(f) if f.is_content_row()),
        "Tab in a content block must stay put, not navigate fields"
    );
}

#[test]
fn typing_prefix_dash_autocompletes_in_the_create_form_description() {
    // Regression: the create/edit form (Overlay::Create) is a separate key
    // path from the comment editor; the trigger must fire there too.
    let mut app = sample(); // default ref_prefix "yak"
    app.open_create(false);
    // Tab to the description content block (empty -> Insert mode).
    for _ in 0..8 {
        if matches!(&app.overlay, Overlay::Create(f) if f.is_content_row()) {
            break;
        }
        handle_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    }
    assert!(
        matches!(&app.overlay, Overlay::Create(f) if f.is_content_row()),
        "expected to reach the description content block"
    );
    typ(&mut app, "yak-");
    tab(&mut app);
    assert!(
        matches!(app.overlay, Overlay::Fuzzy(_)),
        "Tab after the prefix in the create form should open the ref picker"
    );
}

#[test]
fn single_esc_from_normal_closes_the_picker() {
    let mut app = sample(); // vim editor profile by default
    open_body_editor(&mut app);
    typ(&mut app, "yak-");
    tab(&mut app);
    assert!(matches!(app.overlay, Overlay::Fuzzy(_)));
    // First Esc: Insert -> Normal in the query; the picker stays open.
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(
        matches!(app.overlay, Overlay::Fuzzy(_)),
        "first Esc should only drop the query to Normal"
    );
    // A *non-rapid* second Esc (clear the double-Esc timer) still closes it.
    app.last_esc = None;
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    match &app.overlay {
        Overlay::Edit(ed) => assert_eq!(ed.text(), "yak-"),
        _ => panic!("a second Esc from Normal should close the picker"),
    }
}

#[test]
fn ref_picker_cancel_keeps_the_typed_prefix() {
    let mut app = sample();
    open_body_editor(&mut app);
    typ(&mut app, "yak-");
    tab(&mut app);
    assert!(matches!(app.overlay, Overlay::Fuzzy(_)));
    // Ctrl-C cancels the picker; we return to the editor with "yak-" intact.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    );
    match &app.overlay {
        Overlay::Edit(ed) => assert_eq!(ed.text(), "yak-"),
        _ => panic!("expected to return to the editor"),
    }
}

fn set_sample_doks(app: &mut App) {
    use crate::tui::doks_tab::{DocGroup, DoksEntry};
    let dok = |path: &str, title: &str| DoksEntry {
        path: path.into(),
        title: title.into(),
        kind: "note".into(),
        tags: vec![],
        group: DocGroup::Dok,
        text: String::new(),
    };
    app.set_doks_entries(vec![
        dok("doks/design/layout.md", "Layout design"),
        dok("doks/research/search.md", "Search research"),
        dok("yaks/doks/notes/desk.md", "Desk notes"),
        DoksEntry {
            group: DocGroup::Source,
            ..dok("sources/2026-01-01-abcd/source.md", "A paper")
        },
    ]);
}

#[test]
fn tab_after_a_dok_path_opens_the_one_picker_and_replaces_the_token_with_a_link() {
    let mut app = sample();
    set_sample_doks(&mut app);
    open_body_editor(&mut app);
    typ(&mut app, "see /doks/des");
    tab(&mut app);
    match &app.overlay {
        Overlay::Fuzzy(fp) => {
            // The typed path seeds the query whole, so the path-prefix tier
            // matches: the design dok first.
            assert_eq!(fp.query_text(), "doks/des");
            let rows = crate::tui::fuzzy::candidates(&app, fp);
            assert_eq!(rows[0].key, "doks/design/layout.md");
            assert_eq!(rows[0].kind, crate::tui::fuzzy::PickKind::Dok);
        }
        _ => panic!("expected the picker"),
    }
    insta::assert_snapshot!("dok_picker_over_editor", draw(&app, 72, 14));
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    match &app.overlay {
        Overlay::Edit(ed) => {
            assert_eq!(ed.text(), "see [Layout design](/doks/design/layout.md)")
        }
        _ => panic!("expected to return to the editor"),
    }
}

#[test]
fn tab_after_a_herd_dok_link_completes_with_the_herd_path() {
    let mut app = sample();
    set_sample_doks(&mut app);
    open_body_editor(&mut app);
    typ(&mut app, "[x](/yaks/doks/no");
    tab(&mut app);
    assert!(matches!(&app.overlay, Overlay::Fuzzy(fp) if fp.query_text() == "yaks/doks/no"));
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    match &app.overlay {
        Overlay::Edit(ed) => assert_eq!(ed.text(), "[x](/yaks/doks/notes/desk.md"),
        _ => panic!("expected to return to the editor"),
    }
}

#[test]
fn tab_after_a_non_dok_path_is_a_plain_tab() {
    // A relative link, a heading anchor and a reserved "herd" are no dok link.
    for text in ["../doks/x", "/doks", "/docs/doks/x", "/doks/x#top"] {
        let mut app = sample();
        open_body_editor(&mut app);
        typ(&mut app, text);
        tab(&mut app);
        assert!(
            matches!(app.overlay, Overlay::Edit(_)),
            "Tab after {text:?} must not open a picker"
        );
    }
}

#[test]
fn esc_cancels_picker() {
    let mut app = sample();
    handle_key(&mut app, key('P'));
    assert!(!matches!(app.overlay, Overlay::None));
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.notification.as_deref(), Some("cancelled"));
}

// -- editor overlay rendering (farm-less; open + render only) ----------

#[test]
fn label_editor_field() {
    // T opens a single-line field on the status line, seeded with labels.
    let mut app = editable();
    handle_key(&mut app, key('T'));
    assert!(matches!(app.overlay, Overlay::Edit(_)));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

fn editor_state(app: &App) -> (EditorMode, String) {
    let ed = match &app.overlay {
        Overlay::Edit(ed) => ed,
        Overlay::BlockEdit(be) => &be.editor,
        _ => panic!("no editor overlay open"),
    };
    let st = ed.state.borrow();
    (st.mode, st.lines.to_string())
}

#[test]
fn x_and_shift_x_delete_chars() {
    // x deletes under the cursor, X deletes the previous char. (The yank to
    // the system clipboard is best-effort and not asserted here.)
    let mut app = editable();
    app.open_comment();
    typ(&mut app, "abcd");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)); // Normal
    typ(&mut app, "0"); // col 0
    typ(&mut app, "x"); // remove 'a'
    assert_eq!(editor_state(&app).1, "bcd");
    typ(&mut app, "l"); // -> col 1 ('c')
    // X (Shift+X) removes the previous char; terminals send Shift with it.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::SHIFT),
    );
    assert_eq!(editor_state(&app).1, "cd");
}

#[test]
fn join_lines_vim_adds_space() {
    // Vim's J joins the next line onto this one with a single space, dropping
    // the next line's indent (yaks-7fa0).
    let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let mut app = editable();
    app.open_comment();
    typ(&mut app, "hello");
    handle_key(&mut app, enter);
    typ(&mut app, "    world");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)); // Normal
    typ(&mut app, "gg"); // first line
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('J'), KeyModifiers::SHIFT),
    );
    assert_eq!(editor_state(&app).1, "hello world");
}

#[test]
fn enter_continues_lists_and_quotes_in_the_comment_editor() {
    // Insert-mode Enter continues `- `/`> ` prefixes and a second Enter on an
    // empty item drops the marker (edtui fork's markdown continuation,
    // yaks-1f84).
    let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let mut app = editable();
    app.open_comment();
    typ(&mut app, "- a");
    handle_key(&mut app, enter);
    typ(&mut app, "b");
    handle_key(&mut app, enter);
    assert_eq!(editor_state(&app).1, "- a\n- b\n- ");
    handle_key(&mut app, enter); // empty item: ends the list
    assert_eq!(editor_state(&app).1, "- a\n- b\n");
    typ(&mut app, "> q");
    handle_key(&mut app, enter);
    typ(&mut app, "r");
    assert_eq!(editor_state(&app).1, "- a\n- b\n> q\n> r");
}

#[test]
fn enter_does_not_continue_in_a_single_line_field() {
    let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    let mut app = editable();
    handle_key(&mut app, key('T')); // single-line labels editor
    typ(&mut app, "- a");
    handle_key(&mut app, enter); // saves and closes: no continuation
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn single_line_vim_reaches_normal_mode() {
    // In vim mode a single-line field is modal: Esc switches to Normal and
    // never cancels, so the normal-mode keymap is usable; cancel is Ctrl-C
    // (or a rapid double-Esc).
    let mut app = editable();
    assert!(app.editor_vim());
    handle_key(&mut app, key('T')); // single-line labels editor (starts Insert)
    typ(&mut app, "aaa bbb");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    // First Esc: still editing, now in Normal mode.
    let (mode, _) = editor_state(&app);
    assert_eq!(mode, EditorMode::Normal, "first Esc should enter Normal");
    // Normal-mode editing works: `dd` deletes the line.
    typ(&mut app, "dd");
    let (_, text) = editor_state(&app);
    assert_eq!(text, "", "normal-mode dd should clear the line");
    // Esc is modal in vim and never cancels on its own; Ctrl-C cancels.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    );
    assert!(matches!(app.overlay, Overlay::None), "Ctrl-C cancels");
}

#[test]
fn change_line_routes_through_editor() {
    // cc (change whole line) reaches edtui via the fork.
    let mut app = editable();
    app.open_comment();
    typ(&mut app, "hello");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)); // Normal
    typ(&mut app, "cc"); // clear the line, enter Insert
    typ(&mut app, "bye");
    assert_eq!(editor_state(&app).1, "bye");
}

#[test]
fn substitute_routes_through_editor() {
    // s (substitute char) reaches edtui via the fork.
    let mut app = editable();
    app.open_comment();
    typ(&mut app, "abc");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)); // Normal
    typ(&mut app, "0s"); // start of line, substitute 'a'
    typ(&mut app, "X");
    assert_eq!(editor_state(&app).1, "Xbc");
}

#[test]
fn tilde_x_and_r_route_through_editor() {
    let mut app = editable();
    app.open_comment();
    typ(&mut app, "hello");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)); // Normal
    typ(&mut app, "0"); // to col 0
    typ(&mut app, "~"); // Hello, cursor -> col 1
    assert_eq!(editor_state(&app).1, "Hello");
    // Cursor is on col 1 after ~; X (Shift+X) deletes the previous char 'H'.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::SHIFT),
    );
    assert_eq!(editor_state(&app).1, "ello");
    typ(&mut app, "r"); // replace-char prefix
    typ(&mut app, "Y"); // 'e' -> 'Y'
    assert_eq!(editor_state(&app).1, "Yllo");
}

#[test]
fn editor_renders_markdown_highlights() {
    // Our hand-rolled highlighter runs at render for the editor; it must not
    // panic and must still show the text.
    let mut app = editable();
    app.open_comment();
    typ(&mut app, "# Heading");
    let out = draw(&app, 72, 14);
    assert!(out.contains("Heading"));
}

fn body_with_comments() -> Task {
    let mut t = task("c0", "Commented", Status::Hairy, 3, None);
    let b = crate::store::append_note(
        "The description.",
        "2026-01-01T00:00:00Z",
        None,
        "first note",
    );
    t.body = crate::store::append_note(&b, "2026-01-02T00:00:00Z", None, "second note");
    t
}

#[test]
fn vim_seeded_content_opens_in_normal_mode() {
    // Editing existing description/comment content lands in Normal (the vi
    // expectation when reviewing text).
    let mut app = App::new(vec![body_with_comments()]);
    assert!(app.editor_vim());
    app.open_block_edit(Some(0));
    assert_eq!(editor_state(&app).0, EditorMode::Normal);
    app.overlay = Overlay::None;
    app.open_block_edit(Some(1));
    assert_eq!(editor_state(&app).0, EditorMode::Normal);
}

#[test]
fn vim_new_content_opens_in_insert_mode() {
    // Fresh, empty content (new yak description, new comment) opens in Insert
    // so you can type immediately.
    let mut app = App::new(vec![task("t0", "t", Status::Hairy, 3, None)]);
    app.open_create(false);
    match &app.overlay {
        Overlay::Create(f) => assert_eq!(f.description.borrow().mode, EditorMode::Insert),
        _ => panic!("expected create form"),
    }
    app.open_comment();
    assert_eq!(editor_state(&app).0, EditorMode::Insert);
}

#[test]
fn e_on_title_line_opens_form_on_the_title_row() {
    let mut app = App::new(vec![body_with_comments()]);
    enter_key(&mut app);
    let lines = app.detail_dlines();
    let ln = lines
        .iter()
        .position(|l| l.text.starts_with("Title:"))
        .unwrap();
    app.detail.line = ln;
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('E'), KeyModifiers::NONE),
    );
    match &app.overlay {
        Overlay::Create(f) => assert_eq!(f.row, 0),
        _ => panic!("E should open the edit form"),
    }
}

#[test]
fn detail_header_lists_prs_as_links() {
    let mut t = body_with_comments();
    t.source = Some("https://example.com/PROJ-9".into());
    t.prs = vec![
        "https://github.com/o/r/pull/12".into(),
        "https://github.com/o/r/pull/15".into(),
    ];
    let mut app = App::new(vec![t]);
    enter_key(&mut app);
    let lines = app.detail_dlines();
    let first = lines
        .iter()
        .position(|l| l.text.starts_with("PRs:"))
        .unwrap();
    assert_eq!(
        lines[first].text,
        "PRs:         https://github.com/o/r/pull/12"
    );
    assert_eq!(
        lines[first + 1].text,
        "             https://github.com/o/r/pull/15"
    );
    // Each URL is a link, like `Source:`.
    assert_eq!(lines[first].links.len(), 1);
    assert_eq!(lines[first + 1].links.len(), 1);
    insta::assert_snapshot!(draw(&app, 72, 24));
}

#[test]
fn e_on_source_line_opens_form_on_the_source_row() {
    // yaks-b0b4: `E` on the detail pane's `Source:` line focuses the form's
    // source row, seeded with the current URL.
    let mut t = body_with_comments();
    t.source = Some("https://example.com/PROJ-9".into());
    let mut app = App::new(vec![t]);
    enter_key(&mut app);
    let lines = app.detail_dlines();
    let ln = lines
        .iter()
        .position(|l| l.text.starts_with("Source:"))
        .unwrap();
    app.detail.line = ln;
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('E'), KeyModifiers::NONE),
    );
    match &app.overlay {
        Overlay::Create(f) => {
            assert_eq!(f.row, 4);
            assert_eq!(f.source_text(), "https://example.com/PROJ-9");
        }
        _ => panic!("E should open the edit form"),
    }
}

#[test]
fn ctrl_n_p_navigate_content_blocks_in_detail() {
    let mut app = App::new(vec![body_with_comments()]);
    enter_key(&mut app); // detail; line cursor at top
    let starts = app.block_starts();
    let cn = KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL);
    let cp = KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL);
    handle_key(&mut app, cn);
    assert_eq!(app.detail.line, starts[1]); // first comment
    handle_key(&mut app, cn);
    assert_eq!(app.detail.line, starts[2]); // second comment
    handle_key(&mut app, cp);
    assert_eq!(app.detail.line, starts[1]); // back to first
}

/// A yak whose description is one line and whose comments are `lens` rows
/// long (hard breaks keep each source line its own row), drawn once at 80x20
/// with `page` content rows, detail focused, cursor at the top.
fn comments_app(lens: &[usize], page: u16) -> App {
    let mut t = task("c1", "Commented", Status::Hairy, 3, None);
    let mut body = "The description.".to_string();
    for (i, n) in lens.iter().enumerate() {
        let text = (0..*n)
            .map(|r| format!("c{i} row {r}"))
            .collect::<Vec<_>>()
            .join("\\\n");
        body = crate::store::append_note(
            &body,
            &format!("2026-01-{:02}T00:00:00Z", i + 1),
            None,
            &text,
        );
    }
    t.body = body;
    let mut app = App::new(vec![t]);
    enter_key(&mut app);
    draw(&app, 80, 20);
    app.detail_page = page;
    app
}

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

#[test]
fn next_comment_scrolls_a_short_comment_wholly_into_view() {
    // Comments of 3, 3 and 4 rows in a viewport of 8: the second comment
    // starts below the fold and its last row must land in view.
    let mut app = comments_app(&[3, 3, 4], 8);
    let starts = app.block_starts();
    handle_key(&mut app, ctrl('n'));
    handle_key(&mut app, ctrl('n'));
    assert_eq!(app.detail.line, starts[2]);
    let last = starts[3] - 2; // the row before the blank separator
    let (scroll, shown) = (
        app.detail.scroll as usize,
        app.detail_rows_shown(app.detail.scroll),
    );
    assert!(scroll > 0, "had to scroll");
    // Minimal: the comment's last row sits on the bottom visible row.
    assert_eq!(scroll, last + 1 - shown, "{starts:?}");
    assert!(
        starts[2] >= scroll && last < scroll + shown,
        "whole comment visible: {scroll} {starts:?}"
    );
}

#[test]
fn next_comment_longer_than_the_viewport_puts_its_header_at_the_top() {
    let mut app = comments_app(&[2, 30], 8);
    let starts = app.block_starts();
    handle_key(&mut app, ctrl('n'));
    handle_key(&mut app, ctrl('n'));
    assert_eq!(app.detail.line, starts[2]);
    assert_eq!(app.detail.scroll as usize, starts[2]);
}

#[test]
fn previous_comment_goes_to_the_header_first_then_the_one_before() {
    let mut app = comments_app(&[3, 5], 20);
    let starts = app.block_starts();
    // Inside the second comment's body: Ctrl-P lands on its header ...
    app.detail.line = starts[2] + 2;
    handle_key(&mut app, ctrl('p'));
    assert_eq!(app.detail.line, starts[2]);
    // ... and from the header, on the previous comment's.
    handle_key(&mut app, ctrl('p'));
    assert_eq!(app.detail.line, starts[1]);
}

#[test]
fn unfocused_description_preview_wraps() {
    // The create form opens on the title row, so the description shows as the
    // dimmed preview. A long logical line must soft-wrap (like the focused
    // editor and the detail view) rather than truncate at the pane edge, so
    // its tail word stays visible.
    let mut app = App::new(vec![task("e0", "Editable", Status::Hairy, 3, None)]);
    app.open_create(false);
    let vim = app.editor_vim();
    match &mut app.overlay {
        Overlay::Create(f) => {
            f.description = multiline_field(
                "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda",
                vim,
            )
        }
        _ => panic!("create form should open"),
    }
    let out = draw(&app, 40, 20);
    assert!(
        out.contains("lambda"),
        "wrapped tail word should be visible:\n{out}"
    );
}

#[test]
fn editor_header_shows_mode_tag() {
    let mut app = editable();
    app.open_comment(); // multiline editor, starts Insert
    let insert_frame = draw(&app, 72, 14);
    assert!(insert_frame.contains("INSERT"), "insert mode tag in header");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    let normal_frame = draw(&app, 72, 14);
    assert!(normal_frame.contains("NORMAL"), "normal mode tag after Esc");
}

#[test]
fn single_line_emacs_esc_cancels_immediately() {
    // With the emacs profile there is no Normal mode, so Esc must still
    // cancel a single-line field on the first press.
    let mut app = editable();
    app.keymap.family = Family::Standard;
    handle_key(&mut app, key('T'));
    assert!(matches!(app.overlay, Overlay::Edit(_)));
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(matches!(app.overlay, Overlay::None), "emacs Esc cancels");
}

#[test]
fn create_form() {
    // Open the create form, type a title, then move to the priority chip row.
    let mut app = editable();
    handle_key(&mut app, key('c'));
    typ(&mut app, "new idea");
    handle_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)); // -> type
    handle_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)); // -> priority
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn create_form_long_title_scrolls_horizontally() {
    // yaks-4da6: an overflowing single-line field scrolls horizontally (cursor
    // stays visible at the end) instead of wrapping onto a hidden second row
    // under the next field.
    let mut app = editable();
    handle_key(&mut app, key('c'));
    typ(
        &mut app,
        "a very long title that keeps going well past the edge of the form END",
    );
    let frame = draw(&app, 72, 14);
    let title = frame.lines().find(|l| l.contains("title")).unwrap();
    assert!(title.contains("END"), "tail stays visible:\n{frame}");
    assert!(
        !title.contains("a very long"),
        "head scrolled off:\n{frame}"
    );
    let ty = frame.lines().find(|l| l.contains("type")).unwrap();
    assert!(ty.contains("task"), "next row not overdrawn:\n{frame}");
    insta::assert_snapshot!(frame);
}

#[test]
fn create_form_source_field() {
    // yaks-b0b4: a single-line Source row sits under labels.
    let mut app = editable();
    handle_key(&mut app, key('c'));
    typ(&mut app, "linked");
    for _ in 0..4 {
        tab_key(&mut app); // -> type, priority, labels, source
    }
    typ(&mut app, "https://example.com/PROJ-1");
    match &app.overlay {
        Overlay::Create(f) => assert_eq!(f.source_text(), "https://example.com/PROJ-1"),
        _ => panic!("expected create form"),
    }
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn help_overlay() {
    let mut app = sample();
    handle_key(&mut app, key('?'));
    handle_key(&mut app, key('?'));
    insta::assert_snapshot!(draw(&app, 72, 16));
}

#[test]
fn keys_popup() {
    let mut app = sample();
    handle_key(&mut app, key('?'));
    insta::assert_snapshot!(draw(&app, 110, 24));
    // A key it lists runs and closes it (yaks-7c6e): `j` moves the cursor.
    let cursor = app.cursor;
    handle_key(&mut app, key('j'));
    assert!(!app.keys_popup);
    assert_eq!(app.cursor, cursor + 1);
    // Any other key only closes it.
    handle_key(&mut app, key('?'));
    handle_key(&mut app, key('z'));
    assert!(!app.keys_popup);
    assert_eq!(app.cursor, cursor + 1);
    // `?` from the pane shows the pane's keys.
    enter_key(&mut app);
    handle_key(&mut app, key('?'));
    let frame = draw(&app, 110, 24);
    assert!(frame.contains("Keys · detail pane · yak rows"), "{frame}");
    assert!(frame.contains("pane.scroll_left"), "{frame}");
}

#[test]
fn h_collapses_an_expanded_row_then_goes_to_the_parent() {
    let mut app = sample(); // a0 with children a1 and a2 (ghost)
    assert_eq!(app.row_count(), 2, "a0 and a1 (a2 is shorn)");
    // On the root: collapse; again: nothing (no parent, nothing to collapse).
    handle_key(&mut app, key('h'));
    assert_eq!(app.row_count(), 1, "a0 collapsed over its children");
    handle_key(&mut app, key('h'));
    assert_eq!((app.cursor, app.row_count()), (0, 1));
    // Expand, step to a child (no children of its own): h goes to the parent.
    handle_key(&mut app, key(' '));
    handle_key(&mut app, key('j'));
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    handle_key(&mut app, key('h'));
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    assert_eq!(
        app.focus,
        Focus::List,
        "h on a list row never opens the pane"
    );
}

#[test]
fn q_quits_from_a_dok_and_the_family_scope_is_f() {
    let (_dir, mut app) = viewer_on_linked_notes();
    press(&mut app, "q");
    assert!(app.quit, "q quits with a dok open, it does not close it");
    let mut app = sample();
    handle_key(&mut app, key('h')); // used to cycle the family scope
    assert!(app.family_scope.is_empty());
    handle_key(&mut app, key('F'));
    assert_eq!(app.family_scope.len(), 1);
}

#[test]
fn a_user_override_rebinds_a_command_and_the_popup_and_hint_show_it() {
    let mut app = sample();
    let (km, problems) = Keymap::from_config("keys:\n  view.next: [\"Ctrl-L\"]\n", Family::Vim);
    assert!(problems.is_empty());
    app.keymap = km;
    let ctrl_l = KeyEvent::new(KeyCode::Char('l'), KeyModifiers::CONTROL);
    handle_key(&mut app, ctrl_l);
    assert_eq!(
        app.active_view().name.contains("Shaving"),
        true,
        "Ctrl-L is the next view"
    );
    handle_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    assert!(
        app.active_view().name.contains("Shaving"),
        "Tab no longer switches"
    );
    let frame = draw(&app, 110, 24);
    assert!(frame.contains("Ctrl-L:view"), "the hint shows it:\n{frame}");
    handle_key(&mut app, key('?'));
    let frame = draw(&app, 110, 24);
    assert!(
        frame.contains("Ctrl-L") && frame.contains("view.next"),
        "the popup shows it:\n{frame}"
    );
    handle_key(&mut app, key('?'));
    let frame = draw(&app, 110, 40);
    assert!(
        frame.contains("Ctrl-L") && frame.contains("Next view"),
        "the reference:\n{frame}"
    );
}

#[test]
fn priority_palette_matches_python() {
    // P1 red+bold, P2 magenta, P3 yellow, P4 green, P5 blue+dim (yaksrs-bce4).
    assert_eq!(priority_style(1).fg, Some(Color::Red));
    assert!(priority_style(1).add_modifier.contains(Modifier::BOLD));
    assert_eq!(priority_style(2).fg, Some(Color::Magenta));
    assert_eq!(priority_style(3).fg, Some(Color::Yellow));
    assert_eq!(priority_style(4).fg, Some(Color::Green));
    assert_eq!(priority_style(5).fg, Some(Color::Blue));
    assert!(priority_style(5).add_modifier.contains(Modifier::DIM));
}

#[test]
fn help_opens_and_closes() {
    let mut app = sample();
    // `?` is the compact popup of this context's keys; a second `?` is the
    // full reference.
    handle_key(&mut app, key('?'));
    assert!(app.keys_popup);
    handle_key(&mut app, key('?'));
    assert!(matches!(app.overlay, Overlay::Help(_)));
    // Scroll down, then Esc closes.
    handle_key(&mut app, key('j'));
    assert!(matches!(app.overlay, Overlay::Help(s) if s == 1));
    esc_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn edit_form_panel() {
    // E on the list opens the shared form seeded from the task: header fields
    // only (the body is edited in place in the detail pane), focus on title.
    let mut app = editable();
    handle_key(&mut app, key('E'));
    match &app.overlay {
        Overlay::Create(f) => assert!(f.is_editing()),
        _ => panic!("expected edit form"),
    }
    insta::assert_snapshot!(draw(&app, 72, 14));
}

fn typ(app: &mut App, s: &str) {
    for c in s.chars() {
        handle_key(app, key(c));
    }
}

#[test]
fn inline_search_field_and_recolor() {
    // '/' then "child" focuses the hairy matching child; Root A dims as its
    // ancestor, Root B is pruned, and the shorn A2 stays out of the Hairy
    // view although its title matches (yaks-b608: status is a filter axis).
    let mut app = sample();
    handle_key(&mut app, key('/'));
    typ(&mut app, "child");
    assert!(matches!(app.overlay, Overlay::Search(_)));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn inline_search_updates_filter_live() {
    let mut app = sample();
    handle_key(&mut app, key('/'));
    typ(&mut app, "child");
    assert_eq!(app.query.as_deref(), Some("child"));
    assert!(
        app.filter.search.is_none(),
        "the view's own search is untouched"
    );
    let ids: Vec<&str> = app
        .rows()
        .iter()
        .map(|r| r.yak().unwrap().id.as_str())
        .collect();
    assert_eq!(ids, vec!["a0", "a1"]); // b0 and shorn a2 pruned; a0 dimmed ancestor
    // Enter keeps the filter.
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.query.as_deref(), Some("child"));
    // Esc in the list clears the query.
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.query.is_none());
}

#[test]
fn inline_search_ctrl_c_restores_previous() {
    // In vim a lone Esc enters Normal, so cancel-and-restore is Ctrl-C.
    let mut app = sample();
    handle_key(&mut app, key('/'));
    typ(&mut app, "zzz");
    assert_eq!(app.query.as_deref(), Some("zzz"));
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    );
    assert!(matches!(app.overlay, Overlay::None));
    assert!(app.query.is_none());
}

#[test]
fn inline_search_esc_enters_normal_in_vim() {
    let mut app = sample();
    handle_key(&mut app, key('/'));
    typ(&mut app, "zz");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    // Still open, now modal: the live filter is untouched.
    assert!(matches!(app.overlay, Overlay::Search(_)));
    if let Overlay::Search(sb) = &app.overlay {
        assert_eq!(sb.query.borrow().mode, EditorMode::Normal);
    }
    assert_eq!(app.query.as_deref(), Some("zz"));
}

#[test]
fn drawer_text_row_esc_enters_normal_in_vim() {
    let mut app = sample();
    handle_key(&mut app, key('f')); // open filter drawer
    for _ in 0..3 {
        handle_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    }
    typ(&mut app, "ui"); // into the labels text row
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(
        matches!(app.overlay, Overlay::Drawer(_)),
        "a lone Esc on a text row stays in the drawer"
    );
    if let Overlay::Drawer(d) = &app.overlay {
        assert_eq!(d.tags.borrow().mode, EditorMode::Normal);
    }
}

#[test]
fn drawer_normal_jk_navigates_and_carries_mode() {
    let mut app = sample();
    handle_key(&mut app, key('f'));
    for _ in 0..3 {
        handle_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    }
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)); // labels -> Normal
    handle_key(&mut app, key('j')); // next text row, carrying Normal
    if let Overlay::Drawer(d) = &app.overlay {
        assert_eq!(d.row, 4);
        assert_eq!(d.search.borrow().mode, EditorMode::Normal);
    } else {
        panic!("drawer closed");
    }
    handle_key(&mut app, key('k')); // back up to labels, still Normal
    if let Overlay::Drawer(d) = &app.overlay {
        assert_eq!(d.row, 3);
        assert_eq!(d.tags.borrow().mode, EditorMode::Normal);
    }
}

#[test]
fn create_form_normal_j_navigates_rows() {
    let mut app = sample();
    handle_key(&mut app, key('c')); // create form, title row (Insert)
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)); // title -> Normal
    handle_key(&mut app, key('j')); // moves off the title row
    if let Overlay::Create(f) = &app.overlay {
        assert_eq!(f.row, 1);
    } else {
        panic!("form closed");
    }
    // In Insert, j types instead of navigating.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE),
    ); // back to title (chip k-nav)
    handle_key(&mut app, key('i')); // ensure Insert on title
    handle_key(&mut app, key('j'));
    if let Overlay::Create(f) = &app.overlay {
        assert_eq!(f.row, 0, "j types in Insert, does not navigate");
        assert!(f.title_text().contains('j'));
    }
}

#[test]
fn filter_drawer_overlay() {
    // f opens the drawer; toggle the first status chip to show selection.
    let mut app = sample();
    handle_key(&mut app, key('f'));
    handle_key(&mut app, key(' ')); // toggle status=hairy (row 0, chip 0)
    assert!(matches!(app.overlay, Overlay::Drawer(_)));
    insta::assert_snapshot!(draw(&app, 72, 16));
}

#[test]
fn drawer_toggle_applies_live_and_commits() {
    let mut app = sample();
    handle_key(&mut app, key('f')); // row 0 (status)
    handle_key(&mut app, key('j')); // -> row 1 (type)
    handle_key(&mut app, key(' ')); // toggle type=task (chip 0)
    assert_eq!(app.filter.types, vec!["task".to_string()]); // live preview
    enter_key(&mut app); // apply
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.filter.types, vec!["task".to_string()]);
}

#[test]
fn drawer_cancel_restores_saved() {
    let mut app = sample();
    handle_key(&mut app, key('f'));
    handle_key(&mut app, key('j')); // row 1 (type)
    handle_key(&mut app, key(' ')); // toggle task (live)
    assert!(app.filter.content_active());
    esc_key(&mut app); // cancel reverts
    assert!(matches!(app.overlay, Overlay::None));
    assert!(!app.filter.content_active());
}

#[test]
fn drawer_clear_empties_filter() {
    let mut app = sample();
    app.filter.types = vec!["bug".into()];
    handle_key(&mut app, key('f')); // seeded from the active filter
    handle_key(&mut app, key('C')); // clear all
    assert!(!app.filter.content_active());
}

#[test]
fn drawer_text_row_typing_sets_search() {
    let mut app = sample();
    handle_key(&mut app, key('f'));
    // Navigate to the search text row (row 4) with Down (works on all rows).
    for _ in 0..4 {
        down_key(&mut app);
    }
    typ(&mut app, "root");
    assert_eq!(app.filter.search.as_deref(), Some("root"));
    enter_key(&mut app);
    assert_eq!(app.filter.search.as_deref(), Some("root"));
}

#[test]
fn detail_shows_children_and_links() {
    let mut app = linked();
    enter_key(&mut app); // list Enter -> focus detail
    assert_eq!(app.focus, Focus::Detail);
    insta::assert_snapshot!(draw(&app, 72, 16));
}

#[test]
fn detail_jumplist_follows_to_task() {
    let mut app = linked();
    enter_key(&mut app); // enter detail
    assert_eq!(app.focus, Focus::Detail);
    // Jumplist order for a0: child a1, child a2, body a1, body a2.
    assert!(detail::jumplist(&app.detail_dlines()).len() >= 2);
    tab_key(&mut app); // line cursor -> first link line (a1)
    enter_key(&mut app); // follow it -> a1
    // We stay in the detail pane, now showing the followed task (yaksrs-3f19).
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    assert_eq!(app.notification.as_deref(), Some("→ a1"));
}

#[test]
fn follow_link_reveals_collapsed_target() {
    // a1 is hidden under a collapsed a0; following the link must expand a0,
    // select a1, and stay in the detail pane (yaksrs-3f19).
    let mut app = linked();
    app.collapsed.insert("a0".to_string());
    assert!(
        app.rows().iter().all(|r| r.yak().unwrap().id != "a1"),
        "a1 hidden"
    );
    enter_key(&mut app); // focus detail on a0
    tab_key(&mut app); // -> first link line (a1)
    enter_key(&mut app); // follow it -> a1
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    assert!(!app.collapsed.contains("a0"), "ancestor expanded");
}

/// `a0` links to notes of `a1`, which has three notes (two in one second).
fn linked_notes() -> App {
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "see [first](a1#2026-09-10T11:00:00Z), [second](a1#2026-09-10T12:00:00Z-1) \
               and [gone](a1#2026-09-10T13:00:00Z)."
        .into();
    let mut a1 = task("a1", "Child A1", Status::Hairy, 3, Some("a0"));
    a1.body = "Desc.".into();
    for (ts, text) in [
        ("2026-09-10T11:00:00Z", "one"),
        ("2026-09-10T12:00:00Z", "two"),
        ("2026-09-10T12:00:00Z", "three"),
    ] {
        a1.body = crate::store::append_note(&a1.body, ts, Some("joel"), text);
    }
    App::new(vec![a0, a1])
}

#[test]
fn following_a_note_link_lands_on_that_note_and_o_returns() {
    // yaks-b6a7
    let mut app = linked_notes();
    enter_key(&mut app); // focus detail on a0
    draw(&app, 80, 20); // measure the pane
    // The Children row for a1, the first note link, then the second:
    // `12:00:00Z-1`, the later note of that second.
    for _ in 0..3 {
        tab_key(&mut app);
    }
    let from = app.detail.line;
    enter_key(&mut app);
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    let lines = app.detail_dlines();
    let at = &lines[app.detail.line];
    assert!(at.text.starts_with("\u{25b8} joel"), "{}", at.text);
    assert_eq!(
        lines[app.detail.line + 1].text.trim(),
        "three",
        "the cursor is on the third note"
    );
    assert_eq!(
        app.notification.as_deref(),
        Some("→ a1#2026-09-10T12:00:00Z-1")
    );
    press(&mut app, "o");
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    assert_eq!(app.detail.line, from);
}

#[test]
fn following_a_link_to_a_missing_note_opens_the_yak_at_the_top() {
    let mut app = linked_notes();
    enter_key(&mut app);
    draw(&app, 80, 20);
    // The row for a1 under Children, then the three note links.
    for _ in 0..4 {
        tab_key(&mut app);
    }
    enter_key(&mut app);
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    assert_eq!(app.detail.line, 0);
    assert_eq!(
        app.notification.as_deref(),
        Some("→ a1 (no note 2026-09-10T13:00:00Z)")
    );
}

#[test]
fn follow_link_to_a_dead_yak_shows_it_in_the_pane_and_leaves_the_list() {
    // yaks-cc52, then yaks-a2c5: d0 is Dead and no list shows Dead, so the
    // cursor can't land on it. The pane shows it anyway, says it is not in
    // this list, and the list stays on a0; `o` goes back to a0.
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "see [d0](d0) for the old plan".into();
    let mut app = App::new(vec![a0, task("d0", "Dead plan", Status::Dead, 3, None)]);
    assert!(
        app.views.iter().all(|v| v.status != Some(Status::Dead)),
        "no pinned view for Dead"
    );
    enter_key(&mut app); // focus detail on a0
    tab_key(&mut app); // -> the d0 link line
    enter_key(&mut app); // follow it
    let frame = draw(&app, 72, 16);
    assert_eq!(app.notification.as_deref(), Some("→ d0"));
    assert_eq!(app.selected_id().as_deref(), Some("d0"));
    assert_eq!(app.pane_yak.as_deref(), Some("d0"));
    assert_eq!(
        app.row_yak().map(|t| t.id.as_str()),
        Some("a0"),
        "list stays"
    );
    assert!(frame.contains("d0  task     p3  Dead plan"), "{frame}");
    assert!(frame.contains("not in this list"), "{frame}");
    assert!(app.state_header().contains("pane_yak=d0"));
    // Two stops: the list before the pane opened (yaks-aec7), and a0.
    assert_eq!(app.history.back.len(), 2, "the jump is recorded");
    // `J`/`K`, the list and Esc bring the row's own yak back.
    handle_key(&mut app, key('o'));
    assert_eq!(app.pane_yak, None);
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    handle_key(&mut app, key('i'));
    assert_eq!(app.selected_id().as_deref(), Some("d0"));
    esc_key(&mut app);
    assert_eq!(app.focus, Focus::List);
    assert_eq!(app.pane_yak, None);
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
}

#[test]
fn a_link_to_a_yak_the_list_has_moves_the_cursor_and_keeps_the_view() {
    // yaks-a2c5: following a link no longer switches to the target's status
    // view. In All (flat, every status) the cursor moves to it; with a
    // query that hides it, the pane shows it from outside the list.
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "see [s1](s1) and then [a1](a1)".into();
    let s1 = task("s1", "Shaving one", Status::Shaving, 3, None);
    let a1 = task("a1", "Other", Status::Hairy, 3, None);
    let mut app = App::new(vec![a0, s1, a1]);
    let recent = app
        .views
        .iter()
        .position(|v| v.key == view::ALL_KEY)
        .unwrap();
    app.set_view(recent);
    app.cursor = app
        .rows()
        .iter()
        .position(|r| r.yak().is_some_and(|t| t.id == "a0"))
        .unwrap();
    enter_key(&mut app);
    tab_key(&mut app); // the s1 link
    enter_key(&mut app);
    assert_eq!(app.active_view().key, view::ALL_KEY, "the view stays");
    assert_eq!(app.selected_id().as_deref(), Some("s1"));
    assert_eq!(app.pane_yak, None, "it is a row of this list");
}

#[test]
fn nav_history_back_and_forward() {
    // o/i retrace the link-follow chain (yaksrs-5d63).
    let mut app = linked();
    enter_key(&mut app); // detail on a0
    tab_key(&mut app); // -> first link line (a1)
    enter_key(&mut app); // follow it -> a1
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    handle_key(&mut app, key('o')); // back -> a0
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    assert_eq!(app.focus, Focus::Detail);
    handle_key(&mut app, key('i')); // forward -> a1
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    handle_key(&mut app, key('i')); // nothing further
    assert_eq!(app.notification.as_deref(), Some("no later location"));
}

/// a0 and a1 are unrelated roots (so a0's only link is in its body) with long
/// bodies, so the detail pane scrolls; a0's link to a1 sits near its bottom.
fn linked_long() -> App {
    let filler: String = (1..=30).map(|i| format!("filler line {i}\n\n")).collect();
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = format!("{filler}now follow [a1](a1) please");
    let mut a1 = task("a1", "Other A1", Status::Hairy, 3, None);
    a1.body = filler;
    let mut app = App::new(vec![a0, a1]);
    app.detail_page = 16 - 3; // as runtime sets it for an 80x16 terminal
    app
}

/// Render at 80x16, blanking the transient notification row (it differs by
/// design: "→ a1" vs "← a0") so frames compare on the detail content alone.
fn navpos_frame(app: &App) -> String {
    let f = draw(app, 80, 16);
    let mut rows: Vec<&str> = f.lines().collect();
    rows[1] = "";
    rows.join("\n")
}

#[test]
fn nav_history_restores_cursor_and_scroll() {
    // o/i return to the detail cursor + scroll each yak was left at, not the
    // top (yaks-28b4).
    let mut app = linked_long();
    enter_key(&mut app); // detail on a0
    tab_key(&mut app); // -> the a1 link line, deep in the body (scrolls)
    let (a0_line, a0_scroll) = (app.detail.line, app.detail.scroll);
    assert!(a0_scroll > 0, "a0 scrolled down to its link");
    let frame_a0 = navpos_frame(&app);
    enter_key(&mut app); // follow -> a1, at the top
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    assert_eq!((app.detail.line, app.detail.scroll), (0, 0));
    press(&mut app, &"j".repeat(20)); // move a1's cursor down (scrolls)
    let (a1_line, a1_scroll) = (app.detail.line, app.detail.scroll);
    assert!(a1_scroll > 0, "a1 scrolled");
    let frame_a1 = navpos_frame(&app);
    handle_key(&mut app, key('o')); // back -> a0 where we left it
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    assert_eq!((app.detail.line, app.detail.scroll), (a0_line, a0_scroll));
    let frame_back = navpos_frame(&app);
    assert_eq!(frame_back, frame_a0, "back renders a0 exactly as left");
    handle_key(&mut app, key('i')); // forward -> a1 where we left it
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    assert_eq!((app.detail.line, app.detail.scroll), (a1_line, a1_scroll));
    assert_eq!(navpos_frame(&app), frame_a1, "forward renders a1 as left");
    if let Ok(dir) = std::env::var("YAKS_NAVPOS_FRAMES") {
        let out = format!(
            "== a0, scrolled to its a1 link ==\n{frame_a0}\n\n== a1 after following + j x20 ==\n{frame_a1}\n\n== o (back): a0 restored ==\n{frame_back}\n"
        );
        std::fs::write(std::path::Path::new(&dir).join("navpos-frames.txt"), out).unwrap();
    }
}

#[test]
fn nav_back_on_empty_history_is_noop() {
    let mut app = linked();
    // Opening the pane is a jump (yaks-aec7): `o` closes it, back on the list.
    enter_key(&mut app);
    handle_key(&mut app, key('o'));
    assert_eq!(app.focus, Focus::List);
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    // From there, nothing earlier.
    handle_key(&mut app, key('o'));
    assert_eq!(app.notification.as_deref(), Some("no earlier location"));
}

#[test]
fn detail_tab_cycles_link_lines() {
    // Tab snaps the line cursor onto successive link lines; Shift-Tab back.
    let mut app = linked();
    enter_key(&mut app);
    assert_eq!(app.detail.line, 0);
    tab_key(&mut app);
    let first = app.detail.line;
    assert!(first > 0, "moved onto a link line");
    tab_key(&mut app);
    assert!(app.detail.line > first, "advanced to the next link line");
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE),
    );
    assert_eq!(app.detail.line, first, "back to the first link line");
}

#[test]
fn detail_visual_selection_and_esc_clears() {
    let mut app = linked();
    enter_key(&mut app);
    assert_eq!(app.detail.anchor, None);
    handle_key(&mut app, key('v')); // anchor at the current line (0)
    assert_eq!(app.detail.anchor, Some(0));
    handle_key(&mut app, key('j')); // cursor -> 1
    handle_key(&mut app, key('j')); // cursor -> 2
    assert_eq!(app.selection_range(), Some((0, 2)));
    esc_key(&mut app); // Esc peels back the selection first
    assert_eq!(app.detail.anchor, None);
    assert_eq!(
        app.focus,
        Focus::Detail,
        "still in detail after clearing sel"
    );
}

/// A single yak whose body makes a long detail, entered with the detail focused.
fn long_detail_app(body_lines: usize) -> App {
    let mut t = task("d0", "Long", Status::Hairy, 3, None);
    t.body = (0..body_lines)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        // Hard breaks (trailing backslash), so each source line stays its own
        // row under CommonMark soft-break rendering (yaks-649d).
        .join("\\\n");
    let mut app = App::new(vec![t]);
    enter_key(&mut app);
    app
}

#[test]
fn scroll_into_view_is_stable_and_minimal() {
    let mut app = long_detail_app(60);
    draw(&app, 80, 13); // capture the detail width
    app.detail_page = 10; // the pane: its header row, then 9 rows of body
    app.detail.scroll = 5; // currently rows 5..14
    app.scroll_line_into_view(8); // already visible -> unchanged
    assert_eq!(app.detail.scroll, 5);
    app.scroll_line_into_view(2); // above -> scroll up to it
    assert_eq!(app.detail.scroll, 2);
    app.detail.scroll = 5;
    // Below -> land it on the last row that is actually visible: the pane
    // shell's header costs one row at every scroll, so 9 rows show
    // (yaks-15c7, yaks-fe9b).
    app.scroll_line_into_view(20);
    assert_eq!(app.detail.scroll, 20 - (9 - 1));
}

#[test]
fn detail_last_line_is_visible_with_a_blank_row_below() {
    // yaks-15c7: scrolling to the end must show the last line, and leave a
    // blank row beneath it rather than abutting the viewport edge.
    let mut app = long_detail_app(40);
    let (w, h) = (80, 16);
    app.detail_page = h - 3; // as runtime sets it
    draw(&app, w, h);
    handle_key(&mut app, key('G'));
    let frame = draw(&app, w, h);
    println!("--- after G (yaks-15c7) ---\n{frame}");
    let rows: Vec<&str> = frame.lines().collect();
    // Rows: tabs, gap, detail area (h - 3 rows), help bar.
    let last = rows
        .iter()
        .position(|l| l.contains("line 39"))
        .unwrap_or_else(|| panic!("last line not on screen:\n{frame}"));
    let area_bottom = 2 + (h as usize - 3); // exclusive
    assert!(
        last + 1 < area_bottom,
        "last line abuts the bottom edge (row {last} of area ending {area_bottom}):\n{frame}"
    );
    assert!(
        rows[last + 1]
            .trim_start_matches(['\u{2502}', ' '])
            .is_empty(),
        "expected a blank row under the last line:\n{frame}"
    );
    // Stepping down from the top one line at a time also never loses the cursor.
    let mut app = long_detail_app(40);
    app.detail_page = h - 3;
    draw(&app, w, h);
    for _ in 0..80 {
        handle_key(&mut app, key('j'));
        let f = draw(&app, w, h);
        let cursor_row = app.detail.line as isize - app.detail.scroll as isize;
        let shown = app.detail_rows_shown(app.detail.scroll) as isize;
        assert!(
            (0..shown).contains(&cursor_row),
            "cursor off-screen at line {} scroll {}:\n{f}",
            app.detail.line,
            app.detail.scroll
        );
    }
    assert_eq!(app.detail.scroll, app.detail_max_scroll());
}

#[test]
fn the_pane_header_stays_on_top_at_every_scroll() {
    // yaks-fe9b: the pane shell's header (once yaks-66a3's pinned header,
    // shown only when scrolled) is the pane's top row at every scroll, and
    // the body starts under it.
    let mut app = long_detail_app(40);
    let (w, h) = (80, 16);
    app.detail_page = h - 3;
    draw(&app, w, h);
    handle_key(&mut app, key('G'));
    let frame = draw(&app, w, h);
    let rows: Vec<&str> = frame.lines().collect();
    let hdr = rows
        .iter()
        .position(|l| l.contains("d0") && l.contains("Long") && l.contains("p3"))
        .unwrap_or_else(|| panic!("no pane header:\n{frame}"));
    assert!(
        rows[hdr + 1].contains("line "),
        "content should start right under the header:\n{frame}"
    );
    assert_eq!(
        app.detail_rows_shown(app.detail.scroll),
        (h - 3 - 1) as usize
    );
    // At the top the header is the same row, the fields under it.
    app.detail.scroll = 0;
    let top = draw(&app, w, h);
    let rows: Vec<&str> = top.lines().collect();
    assert!(
        rows[hdr].contains("d0") && rows[hdr].contains("Long"),
        "{top}"
    );
    assert!(rows[hdr + 1].contains("Title:"), "{top}");
}

#[test]
fn full_detail_header_shows_the_status_emoji() {
    // yaks-66a3: the Status field carries the same icon as the pane header.
    let app = long_detail_app(1);
    let frame = draw(&app, 80, 16);
    let row = frame
        .lines()
        .find(|l| l.contains("Status:"))
        .unwrap_or_else(|| panic!("no Status row:\n{frame}"));
    // (the text frame pads a wide glyph, so check the glyph and word apart)
    assert!(
        row.contains(Status::Hairy.emoji()) && row.contains("hairy"),
        "{row}"
    );
}

// -- view substrate (6b-i) --------------------------------------------

#[test]
fn pinned_marker_and_tab_bar() {
    let mut app = sample();
    handle_key(&mut app, key('*')); // pin a0
    insta::assert_snapshot!(draw(&app, 72, 14));
}

/// yaks-3a2a: a pinned yak's pane header ends in the pin marker, an unpinned
/// one's does not.
#[test]
fn a_pinned_yaks_pane_header_shows_the_marker() {
    let mut app = sample(); // cursor on a0
    enter_key(&mut app); // open its pane
    let header = |app: &App| {
        draw(app, 100, 14)
            .lines()
            .find(|l| l.contains("a0") && l.contains("task"))
            .map(str::to_string)
            .expect("the pane header names the yak")
    };
    assert!(
        !header(&app).contains(super::render::PIN),
        "{}",
        header(&app)
    );
    handle_key(&mut app, key('*'));
    assert!(
        header(&app).contains(super::render::PIN),
        "{}",
        header(&app)
    );
    handle_key(&mut app, key('*'));
    assert!(
        !header(&app).contains(super::render::PIN),
        "{}",
        header(&app)
    );
}

#[test]
fn default_views_and_tab_cycling() {
    let mut app = sample();
    assert_eq!(app.views.len(), 9); // 3 status + All + Inbox + Due + Pinned + Doks + Sheds
    assert_eq!(app.view, 0);
    assert_eq!(app.filter.statuses, vec![Status::Hairy]);
    tab_key(&mut app); // -> Shaving
    assert_eq!(app.view, 1);
    assert_eq!(app.filter.statuses, vec![Status::Shaving]);
}

#[test]
fn all_view_is_flat_over_all_tasks() {
    let mut app = sample();
    // All is index 3 (after the 3 status views), where Recent was (yaks-7350).
    app.set_view(3);
    assert_eq!(app.active_view().key, view::ALL_KEY);
    assert_eq!(app.active_view().lens.arrange, crate::lens::Arrange::Flat);
    let rows = app.rows();
    assert_eq!(rows.len(), 4); // all sample tasks, flat
    assert!(rows.iter().all(|r| r.depth == 0 && !r.ghost));
}

#[test]
fn star_toggles_and_starred_view_lists_it() {
    let mut app = sample(); // cursor on a0
    handle_key(&mut app, key('*'));
    assert!(app.is_starred("a0"));
    // Starred view (index 6, after Due) lists the starred task.
    app.set_view(6);
    assert_eq!(app.active_view().key, "working-set");
    let ids: Vec<&str> = app
        .rows()
        .iter()
        .map(|r| r.yak().unwrap().id.as_str())
        .collect();
    assert_eq!(ids, vec!["a0"]);
    // Unstar removes it.
    app.set_view(0);
    handle_key(&mut app, key('*'));
    assert!(!app.is_starred("a0"));
}

#[test]
fn save_view_creates_and_activates_custom_view() {
    // `V` saves the facets, including the drawer's search row; the `/` query
    // is the same for every view and is not part of one (yaks-a25c).
    let mut app = sample();
    set_drawer_search(&mut app, "child"); // the view's own search, not the query
    handle_key(&mut app, key('V')); // save view
    typ(&mut app, "kids");
    enter_key(&mut app); // commit name
    assert_eq!(app.views.len(), 10);
    assert_eq!(app.view, 9);
    let v = app.active_view();
    assert_eq!(v.name, "kids");
    assert_eq!(v.spec.search.as_deref(), Some("child"));
    assert!(!v.builtin && v.pinned);
}

// -- view picker (6b-ii) ----------------------------------------------

#[test]
fn view_picker_overlay() {
    let mut app = sample();
    handle_key(&mut app, key('`'));
    assert!(matches!(app.overlay, Overlay::ViewPicker(_)));
    insta::assert_snapshot!(draw(&app, 72, 16));
}

#[test]
fn picker_activates_selected_view() {
    let mut app = sample();
    handle_key(&mut app, key('`'));
    for _ in 0..3 {
        handle_key(&mut app, key('j'));
    }
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.active_view().key, view::ALL_KEY);
}

#[test]
fn picker_unpin_removes_from_tab_bar() {
    let mut app = sample();
    handle_key(&mut app, key('`'));
    handle_key(&mut app, key('j')); // sel 1 = Shaving
    handle_key(&mut app, key('p')); // unpin
    assert!(!app.views[1].pinned);
    assert!(!app.pinned_indices().contains(&1));
}

#[test]
fn picker_move_keeps_active_view() {
    let mut app = sample(); // active = Hairy (0)
    handle_key(&mut app, key('`'));
    handle_key(&mut app, key('J')); // move Hairy down
    assert_eq!(app.views[0].status, Some(Status::Shaving));
    assert_eq!(app.views[1].status, Some(Status::Hairy));
    assert_eq!(app.active_view().status, Some(Status::Hairy)); // followed the move
}

#[test]
fn picker_rename_returns_to_picker() {
    let mut app = sample();
    handle_key(&mut app, key('`'));
    handle_key(&mut app, key('r')); // seeded with the current name
    typ(&mut app, "Fuzz");
    enter_key(&mut app);
    assert!(app.views[0].name.contains("Fuzz") && app.views[0].name != "Hairy");
    assert!(matches!(app.overlay, Overlay::ViewPicker(0)));
}

#[test]
fn picker_deletes_custom_but_not_builtin() {
    let mut app = sample();
    // Create a custom view first.
    set_drawer_search(&mut app, "x");
    handle_key(&mut app, key('V'));
    typ(&mut app, "mine");
    enter_key(&mut app);
    assert_eq!(app.views.len(), 10);
    // Delete it via the picker (active view is the custom one, last index).
    handle_key(&mut app, key('`'));
    handle_key(&mut app, key('d'));
    assert_eq!(app.views.len(), 9);
    // Deleting a built-in is refused.
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    handle_key(&mut app, key('`'));
    // selection is clamped to a built-in row; delete refuses.
    handle_key(&mut app, key('g')); // no-op; ensure sel 0 path
    let before = app.views.len();
    // move selection to top then delete
    handle_key(&mut app, key('k'));
    handle_key(&mut app, key('k'));
    handle_key(&mut app, key('k'));
    handle_key(&mut app, key('k'));
    handle_key(&mut app, key('k'));
    handle_key(&mut app, key('d'));
    assert_eq!(app.views.len(), before);
    assert_eq!(
        app.notification.as_deref(),
        Some("can't delete a built-in view")
    );
}

#[test]
fn esc_reverts_modified_filter_to_view() {
    let mut app = sample();
    set_drawer_search(&mut app, "zzz");
    assert!(app.is_view_modified());
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(!app.is_view_modified());
    assert_eq!(app.filter.statuses, vec![Status::Hairy]); // back to Hairy view spec
}

/// Open the filter drawer, type `text` into its search row and apply.
fn set_drawer_search(app: &mut App, text: &str) {
    handle_key(app, key('f'));
    for _ in 0..4 {
        down_key(app);
    }
    typ(app, text);
    enter_key(app);
}

#[test]
fn detail_find_matches_and_cycles() {
    let mut app = linked();
    enter_key(&mut app); // focus detail
    handle_key(&mut app, key('/')); // open detail find
    typ(&mut app, "child");
    assert_eq!(app.register.as_deref(), Some("child"));
    assert!(app.detail_find_matches().len() >= 2); // both child lines
    enter_key(&mut app); // keep the find
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.detail.matched, Some(0));
    handle_key(&mut app, key('n'));
    assert_eq!(app.detail.matched, Some(1));
    handle_key(&mut app, key('N'));
    assert_eq!(app.detail.matched, Some(0));
}

/// yaks-fc9e: the line cursor goes with the view to each match, while typing
/// and on `n`/`N`, so the next `j` or Enter starts from the match.
#[test]
fn the_detail_cursor_follows_find_matches() {
    let mut app = linked();
    enter_key(&mut app);
    let at = |app: &App, i: usize| app.detail_find_matches()[i].0;
    handle_key(&mut app, key('/'));
    typ(&mut app, "child");
    assert_eq!(app.detail.line, at(&app, 0), "while typing");
    enter_key(&mut app);
    handle_key(&mut app, key('n'));
    assert_eq!(app.detail.line, at(&app, 1), "on n");
    handle_key(&mut app, key('N'));
    assert_eq!(app.detail.line, at(&app, 0), "on N");
    // Esc out of a fresh find puts the cursor back.
    app.detail.line = 0;
    handle_key(&mut app, key('/'));
    typ(&mut app, "x");
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    );
    assert_eq!(app.detail.line, 0);
}

#[test]
fn detail_body_wraps_at_narrow_width() {
    let mut t = task("a0", "Root A", Status::Hairy, 2, None);
    t.body = "alpha beta gamma delta epsilon zeta eta theta iota kappa".into();
    let mut app = App::new(vec![t]);
    enter_key(&mut app); // focus detail
    // Wide: the body fits on a single row.
    let _ = draw(&app, 200, 24);
    let wide = app.detail_line_count();
    // Narrow: the body must wrap into extra rows, and the trailing word
    // (off the right edge if it ran off unwrapped) stays visible.
    let out = draw(&app, 44, 24);
    let narrow = app.detail_line_count();
    assert!(
        narrow > wide,
        "narrow pane should wrap the body into more rows"
    );
    assert!(
        out.contains("kappa"),
        "the last body word should still be visible"
    );
}

#[test]
fn detail_find_ctrl_c_restores() {
    let mut app = linked();
    enter_key(&mut app);
    handle_key(&mut app, key('/'));
    typ(&mut app, "zzz");
    assert_eq!(app.register.as_deref(), Some("zzz"));
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    );
    assert!(matches!(app.overlay, Overlay::None));
    assert!(app.register.is_none());
}

#[test]
fn detail_find_esc_enters_normal_in_vim() {
    let mut app = linked();
    enter_key(&mut app);
    handle_key(&mut app, key('/'));
    typ(&mut app, "zz");
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(matches!(app.overlay, Overlay::Find(_)));
    if let Overlay::Find(sb) = &app.overlay {
        assert_eq!(sb.query.borrow().mode, EditorMode::Normal);
    }
}

#[test]
fn detail_find_overlay() {
    let mut app = linked();
    enter_key(&mut app);
    handle_key(&mut app, key('/'));
    typ(&mut app, "child");
    insta::assert_snapshot!(draw(&app, 72, 16));
}

#[test]
fn detail_find_enter_lands_cursor_on_match() {
    // Enter commits the find on the current match (vi-like): the detail
    // cursor moves ONTO the match line and the scroll stays put, rather
    // than snapping back to where the cursor was before the search.
    let mut app = linked();
    enter_key(&mut app); // focus detail; cursor + scroll at the top
    assert_eq!(app.detail.line, 0);
    handle_key(&mut app, key('/'));
    typ(&mut app, "child"); // matches "Child A1" (line 2), "Child A2" (line 3)
    let m = app.detail_find_matches();
    assert!(m.len() >= 2);
    let match_line = m[app.detail.matched.unwrap()].0;
    assert!(match_line > 0, "match should be below the pre-find cursor");
    let scroll = app.detail.scroll as usize;
    let page = app.detail_viewport().page;
    assert!(
        (scroll..scroll + page).contains(&match_line),
        "the find scrolled the match into view"
    );
    enter_key(&mut app); // commit
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.focus, Focus::Detail);
    // Cursor sits ON the current match; the find's scroll is preserved.
    assert_eq!(app.detail.line, match_line);
    assert_eq!(app.detail.scroll as usize, scroll);
}

#[test]
fn detail_find_enter_commits_the_cycled_match() {
    // Cycling with n before committing lands the cursor on that later
    // match, not always the first one.
    let mut app = linked();
    enter_key(&mut app);
    handle_key(&mut app, key('/'));
    typ(&mut app, "child");
    enter_key(&mut app); // commit on match 0
    handle_key(&mut app, key('n')); // advance to match 1
    assert_eq!(app.detail.matched, Some(1));
    let second = app.detail_find_matches()[1].0;
    handle_key(&mut app, key('/')); // reopen (query + match index persist)
    enter_key(&mut app); // commit on the current match (1)
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.detail.matched, Some(1));
    assert_eq!(app.detail.line, second);
}

#[test]
fn detail_find_esc_restores_pre_find_position() {
    // Esc abandons the find and returns the cursor + scroll to where they
    // were before it opened (vi restores the origin on cancel).
    let mut app = linked();
    enter_key(&mut app); // focus detail
    handle_key(&mut app, key('j')); // move the cursor off the top
    let origin_line = app.detail.line;
    let origin_scroll = app.detail.scroll;
    assert!(origin_line > 0);
    handle_key(&mut app, key('/'));
    typ(&mut app, "child"); // scrolls the pane to the first match
    assert!(app.detail_find_matches().len() >= 2);
    assert_ne!(
        app.detail.scroll, origin_scroll,
        "find should move the view"
    );
    // Vim single-line field: first Esc drops to Normal, the rapid second
    // Esc is the cancel gesture.
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    handle_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(matches!(app.overlay, Overlay::None));
    assert!(app.register.is_none());
    assert_eq!(app.detail.line, origin_line);
    assert_eq!(app.detail.scroll, origin_scroll);
}

#[test]
fn dep_picker_overlay() {
    // D on Root A: results (self excluded) in the right pane, query at foot.
    let mut app = sample();
    handle_key(&mut app, key('D'));
    assert!(matches!(app.overlay, Overlay::Fuzzy(_)));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn reparent_picker_overlay() {
    // R on Child A1 (has a parent) shows the clear-parent row first.
    let mut app = sample();
    handle_key(&mut app, key('j')); // move to a1
    handle_key(&mut app, key('R'));
    assert!(matches!(app.overlay, Overlay::Fuzzy(_)));
    insta::assert_snapshot!(draw(&app, 72, 14));
}

#[test]
fn needs_badge_renders_on_a_blocked_row() {
    // A yak carrying a `needs` block gets the ⏳ badge; an unblocked one
    // does not (the badge is per-row, on the right).
    let mut blocked = task("t0", "waiting on a human", Status::Hairy, 3, None);
    blocked.needs = Some("human".into());
    let app = App::new(vec![blocked, task("t1", "free", Status::Hairy, 3, None)]);
    let out = draw(&app, 80, 8);
    assert!(out.contains('\u{23f3}'), "hourglass badge present:\n{out}");
}

/// `needs: agent` (answered) is not awaiting a human: no hourglass, no
/// warning accent in the detail pane, and `a` requests (more agent work)
/// instead of answering; the row carries the answered badge instead.
#[test]
fn answered_yak_is_not_rendered_as_awaiting_a_human() {
    let mut answered = task("t0", "answered already", Status::Hairy, 3, None);
    answered.needs = Some("agent".into());
    let mut app = App::new(vec![answered]);
    let out = draw(&app, 80, 8);
    assert!(!out.contains('\u{23f3}'), "no hourglass:\n{out}");
    assert!(out.contains('\u{2705}'), "answered badge:\n{out}");
    app.open_answer_or_request();
    match &app.overlay {
        Overlay::BlockEdit(be) => assert!(matches!(be.editor.action, EditAction::Request(_))),
        _ => panic!("expected the request editor"),
    }
}

#[test]
fn inbox_view_lists_needs_blocked_across_statuses() {
    // The Inbox is every yak with a `needs`, regardless of status (a
    // shorn-but-blocked yak still surfaces), grouped by who it waits on.
    let mut hairy = task("t0", "ask me", Status::Hairy, 3, None);
    hairy.needs = Some("human".into());
    let mut shorn = task("t1", "still blocked", Status::Shorn, 3, None);
    shorn.needs = Some("human".into());
    let free = task("t2", "unblocked", Status::Hairy, 3, None);
    let mut app = App::new(vec![hairy, shorn, free]);
    let idx = app
        .views
        .iter()
        .position(|v| v.key == "inbox")
        .expect("inbox view present in defaults");
    app.set_view(idx);
    assert_eq!(
        app.active_view().lens.arrange,
        crate::lens::Arrange::Group(crate::lens::GroupBy::Needs, crate::lens::Inner::Flat)
    );
    let mut ids: Vec<String> = app
        .rows()
        .iter()
        .filter_map(|r| Some(r.yak()?.id.clone()))
        .collect();
    ids.sort();
    assert_eq!(ids, vec!["t0".to_string(), "t1".to_string()]);
    // The free (unblocked) yak never appears in the inbox.
    assert!(!ids.contains(&"t2".to_string()));
    // The tab/picker count reflects the awaiting-a-human set, not the farm.
    assert_eq!(app.view_count(app.active_view()), 2);
    // Switching to the Hairy view drops the shorn yak again — inbox is a
    // view/filter, not a persistent override.
    app.set_view(0);
    let ids: Vec<String> = app
        .rows()
        .iter()
        .map(|r| r.yak().unwrap().id.clone())
        .collect();
    assert!(ids.contains(&"t0".to_string()) && ids.contains(&"t2".to_string()));
    assert!(
        !ids.contains(&"t1".to_string()),
        "shorn hidden in Hairy view"
    );
}

/// The Inbox groups by who a yak waits on: a dim header, then the yaks
/// awaiting a human, then a header and those awaiting an agent, newest first
/// within each (no index here: ties fall back to the id). Headers are not
/// counted.
#[test]
fn the_inbox_groups_awaiting_a_human_then_an_agent() {
    let mut a = task("a", "answered", Status::Hairy, 3, None);
    a.needs = Some("agent".into());
    let mut h2 = task("h2", "ask", Status::Shaving, 3, None);
    h2.needs = Some("human".into());
    let mut h1 = task("h1", "ask", Status::Shorn, 3, None);
    h1.needs = Some("human".into());
    let mut app = App::new(vec![a, h2, h1, task("x", "free", Status::Hairy, 3, None)]);
    let idx = app.views.iter().position(|v| v.key == "inbox").unwrap();
    app.set_view(idx);
    let rows: Vec<String> = app
        .rows()
        .iter()
        .map(|r| match r.item {
            tree::Item::Header(h) => format!("# {h}"),
            tree::Item::Dir(d) => format!("dir:{d}"),
            _ => r.yak().unwrap().id.clone(),
        })
        .collect();
    assert_eq!(
        rows,
        [
            "# \u{23f3} Awaiting a human",
            "h1",
            "h2",
            "# \u{2705} Awaiting an agent",
            "a"
        ]
    );
    assert_eq!(app.view_count(app.active_view()), 3);
    // The view opens on its first yak, not on the header.
    assert_eq!(app.selected_id().as_deref(), Some("h1"));
    // A header is no yak: yak keys find nothing on it.
    app.cursor = 3;
    assert!(app.selected().is_none());
}

#[test]
fn drawer_inbox_chip_composes_with_status_scope() {
    // The inbox facet is the third chip in the drawer's `deps` row: toggling
    // it sets `needs_only` on the built spec without disturbing the rest of
    // the filter, so the inbox composes with any status scope.
    let base = FilterSpec {
        statuses: vec![Status::Hairy],
        ..Default::default()
    };
    let mut d = Drawer::from_filter(false, &base, Vec::new());
    d.row = 6; // deps row
    d.chip_idx = 2; // inbox chip
    d.toggle_chip();
    let spec = d.build_spec();
    assert!(spec.needs_only);
    assert_eq!(spec.statuses, vec![Status::Hairy], "status scope preserved");
    // Toggling it back off round-trips cleanly.
    let mut d2 = Drawer::from_filter(false, &spec, Vec::new());
    d2.row = 6;
    d2.chip_idx = 2;
    d2.toggle_chip();
    assert!(!d2.build_spec().needs_only);
}

#[test]
fn drawer_herd_chip_scopes_the_filter_in_a_multi_herd_farm() {
    // On a multi-herd farm the drawer grows a `herd` chip row (mirroring the
    // status row): toggling a chip sets FilterSpec.herds without disturbing the
    // rest of the filter. A single-herd farm keeps the fixed 8-row layout.
    let mut app = App::new(vec![
        task("api-0001", "a", Status::Hairy, 3, None),
        task("web-0001", "w", Status::Hairy, 3, None),
    ]);
    app.open_drawer();
    let Overlay::Drawer(d) = &mut app.overlay else {
        panic!("expected drawer overlay")
    };
    // The gated herd row is the last navigable row on a multi-herd farm, and it
    // is populated from `App::herd_choices()` (prefixes present, sorted).
    assert_eq!(d.row_count(), 8, "multi-herd farm adds the herd row");
    assert_eq!(d.herd_choices, vec!["api".to_string(), "web".to_string()]);
    d.row = d.row_count() - 1; // herd row
    d.chip_idx = 1; // "web"
    d.toggle_chip();
    let spec = d.build_spec();
    assert_eq!(spec.herds, vec!["web".to_string()]);
    // Toggling the same chip back off round-trips to an unconstrained scope.
    d.toggle_chip();
    assert!(d.build_spec().herds.is_empty());

    // A single-herd farm has no herd row (no layout / snapshot change).
    let mut single = App::new(vec![
        task("yak-0001", "a", Status::Hairy, 3, None),
        task("yak-0002", "b", Status::Hairy, 3, None),
    ]);
    single.open_drawer();
    let Overlay::Drawer(d) = &single.overlay else {
        panic!("expected drawer overlay")
    };
    assert!(!d.multi_herd());
    assert_eq!(d.row_count(), 7, "single-herd farm keeps the fixed rows");
}

// -- live mutation through a temp farm --------------------------------

mod live {
    use super::*;
    use std::fs;

    fn enter(app: &mut App) {
        handle_key(app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    }

    fn tab(app: &mut App) {
        handle_key(app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    }

    fn back_tab(app: &mut App) {
        handle_key(app, KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE));
    }

    fn arrow_right(app: &mut App) {
        handle_key(app, KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
    }

    fn arrow_left(app: &mut App) {
        handle_key(app, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    }

    fn ctrl_s(app: &mut App) {
        handle_key(
            app,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
        );
    }

    fn esc(app: &mut App) {
        handle_key(app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    }

    fn ctrl(app: &mut App, c: char) {
        handle_key(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
    }

    /// The text in the open in-place (comment) editor.
    fn block_text(app: &App) -> String {
        match &app.overlay {
            Overlay::BlockEdit(be) => be.editor.text(),
            _ => panic!("expected the comment editor"),
        }
    }

    #[test]
    fn state_pick_transitions_and_reloads() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        // S then n → the optional shear comment; Enter (empty) → shorn.
        press(&mut app, "Sn");
        enter(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        let t = app.task("t0").unwrap();
        assert_eq!(t.status, Status::Shorn);
        assert_eq!(app.notification.as_deref(), Some("t0 → shorn"));
    }

    /// The one-yak shear prompt's text, as typed so far.
    fn shear_prompt_text(app: &App) -> String {
        match &app.overlay {
            Overlay::Edit(ed) => {
                assert!(matches!(ed.action, EditAction::Shear(_)));
                ed.text()
            }
            _ => panic!("expected the shear prompt"),
        }
    }

    /// The `kind: change` notes of `id` as `(section, text)`.
    fn change_notes(app: &App, id: &str) -> Vec<(Option<String>, String)> {
        crate::store::parse_notes(&app.task(id).unwrap().body)
            .into_iter()
            .filter(|n| n.kind() == Some("change"))
            .map(|n| (n.get("section").map(str::to_string), n.text.trim().into()))
            .collect()
    }

    #[test]
    fn state_pick_shear_prefills_the_title_as_the_change_line() {
        // yaks-bcb8: the prompt starts with the title; Enter unedited writes
        // it as the yak's `kind: change` note, with no stored section.
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Sn");
        assert_eq!(shear_prompt_text(&app), "solo");
        // The prompt alone shears nothing.
        assert_eq!(app.task("t0").unwrap().status, Status::Hairy);
        enter(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.task("t0").unwrap().status, Status::Shorn);
        assert_eq!(change_notes(&app, "t0"), vec![(None, "solo".to_string())]);
        assert_eq!(app.notification.as_deref(), Some("t0 → shorn"));
    }

    #[test]
    fn state_pick_shear_writes_the_edited_change_line() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Sn");
        press(&mut app, " now faster");
        assert_eq!(shear_prompt_text(&app), "solo now faster");
        enter(&mut app);
        assert_eq!(app.task("t0").unwrap().status, Status::Shorn);
        assert_eq!(
            change_notes(&app, "t0"),
            vec![(None, "solo now faster".to_string())]
        );
    }

    #[test]
    fn state_pick_shear_with_empty_line_adds_no_note() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Sn");
        for _ in 0.."solo".len() {
            handle_key(
                &mut app,
                KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
            );
        }
        assert_eq!(shear_prompt_text(&app), "");
        enter(&mut app);
        let t = app.task("t0").unwrap();
        assert_eq!(t.status, Status::Shorn);
        // Only the transition's own `moved:` note, no change line.
        assert_eq!(crate::store::parse_notes(&t.body).len(), 1, "{}", t.body);
    }

    #[test]
    fn state_pick_shear_cancel_leaves_the_yak() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Sn");
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        );
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.task("t0").unwrap().status, Status::Hairy);
    }

    #[test]
    fn bulk_shear_comment_goes_on_every_moved_yak() {
        let (_dir, farm) = temp_farm(&[
            task("t0", "one", Status::Hairy, 3, None),
            task("t1", "two", Status::Shorn, 3, None),
            task("t2", "three", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "mjm"); // mark the two hairy rows (t1 is hidden)
        app.selected.insert("t1".to_string()); // and the already-shorn one
        assert_eq!(app.selected.len(), 3);
        press(&mut app, "Sn");
        press(&mut app, "batch done");
        enter(&mut app);
        for id in ["t0", "t2"] {
            let t = app.task(id).unwrap();
            assert_eq!(t.status, Status::Shorn);
            assert!(t.body.contains("batch done"), "{id}: {}", t.body);
        }
        // t1 was already shorn: no move, so no note.
        assert!(!app.task("t1").unwrap().body.contains("batch done"));
        assert_eq!(app.notification.as_deref(), Some("2/3 → shorn"));
    }

    #[test]
    fn bulk_state_transition_shorns_the_marked_set() {
        let (_dir, farm) = temp_farm(&[
            task("t0", "one", Status::Hairy, 3, None),
            task("t1", "two", Status::Hairy, 3, None),
            task("t2", "three", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        // Mark all three rows (m, j, m, j, m) -- order-independent.
        press(&mut app, "mjmjm");
        assert_eq!(app.selected.len(), 3);
        // `S` with marks opens the bulk picker; `n` + Enter (no comment)
        // shorns the whole set.
        press(&mut app, "Sn");
        enter(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        for id in ["t0", "t1", "t2"] {
            assert_eq!(app.task(id).unwrap().status, Status::Shorn);
        }
        // The selection is cleared and the count is reported.
        assert!(app.selected.is_empty());
        assert_eq!(app.notification.as_deref(), Some("3/3 → shorn"));
    }

    #[test]
    fn bulk_shear_takes_children_before_their_parent() {
        // The parent's id sorts before its child's, so an id-ordered walk would
        // reach a0 while z0 is still hairy and be refused (yaks-62f2).
        let (_dir, farm) = temp_farm(&[
            task("a0", "parent", Status::Hairy, 3, None),
            task("z0", "child", Status::Hairy, 3, Some("a0")),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        // Only the parent marked: refused, the count says so.
        press(&mut app, "mSn");
        enter(&mut app);
        assert_eq!(app.task("a0").unwrap().status, Status::Hairy);
        assert_eq!(
            app.notification.as_deref(),
            Some("0/1 → shorn · 1 skipped: unfinished children")
        );
        // Parent and child marked: the family shears whole.
        press(&mut app, "mjmSn");
        enter(&mut app);
        assert_eq!(app.task("a0").unwrap().status, Status::Shorn);
        assert_eq!(app.task("z0").unwrap().status, Status::Shorn);
        assert_eq!(app.notification.as_deref(), Some("2/2 → shorn"));
    }

    #[test]
    fn refused_shear_leaves_no_comment_and_regrow_takes_parents_first() {
        // A shear the family invariant refuses must not leave its comment
        // behind; a bulk regrow of a shorn family walks parents first
        // (yaks-35a4).
        let (_dir, farm) = temp_farm(&[
            task("z0", "parent", Status::Shaving, 3, None),
            task("a0", "child", Status::Hairy, 3, Some("z0")),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        app.select_id("z0");
        app.open_shear_comment(ShearTarget::One("z0".into()));
        if let Overlay::Edit(_) = app.overlay {
        } else {
            panic!("expected the shear prompt");
        }
        app.overlay = Overlay::None;
        app.commit_shear(ShearTarget::One("z0".into()), "all done");
        assert!(change_notes(&app, "z0").is_empty());
        let notice = app.notification.clone();
        app.apply_write(crate::tui::refresh::Keep::Clamp); // read what is on disk, not the cached rows
        app.notification = notice;
        assert_eq!(app.task("z0").unwrap().status, Status::Shaving);
        assert!(!app.task("z0").unwrap().body.contains("all done"));
        assert!(
            app.notification
                .as_deref()
                .unwrap_or_default()
                .contains("unfinished children"),
            "{:?}",
            app.notification
        );
        // Shear the family (child first), then regrow both: the child's id
        // sorts first, so an id-ordered walk would hit the finished parent.
        app.bulk_transition(&["z0".into(), "a0".into()], Status::Shorn, None);
        assert_eq!(app.task("z0").unwrap().status, Status::Shorn);
        app.bulk_transition(&["a0".into(), "z0".into()], Status::Hairy, None);
        assert_eq!(app.notification.as_deref(), Some("2/2 → hairy"));
        assert_eq!(app.task("a0").unwrap().status, Status::Hairy);
    }

    /// yaks-15e4: a write re-reads only the yaks it names, so a shave that
    /// lifts a hairy ancestor must name the ancestor too, or its row stays
    /// stale until the watcher catches up.
    #[test]
    fn a_shave_that_lifts_an_ancestor_refreshes_that_row_too() {
        let (_dir, farm) = temp_farm(&[
            task("p0", "parent", Status::Hairy, 3, None),
            task("c0", "child", Status::Hairy, 3, Some("p0")),
            task("s0", "solo", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        app.bulk_transition(&["c0".into()], Status::Shaving, None);
        assert_eq!(app.task("c0").unwrap().status, Status::Shaving);
        assert_eq!(app.task("p0").unwrap().status, Status::Shaving, "lifted");
        assert_eq!(app.task("s0").unwrap().status, Status::Hairy);
        // The single-yak path (`transition_one`) names its lifts the same way.
        let (_dir, farm) = temp_farm(&[
            task("p0", "parent", Status::Hairy, 3, None),
            task("c0", "child", Status::Hairy, 3, Some("p0")),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        app.transition_one("c0", Status::Shaving, None);
        assert_eq!(app.task("p0").unwrap().status, Status::Shaving, "lifted");
        // And the rows are what a full read gives.
        let patched: Vec<_> = app.all.iter().map(|t| (t.id.clone(), t.status)).collect();
        app.apply_write(crate::tui::refresh::Keep::Clamp);
        let full: Vec<_> = app.all.iter().map(|t| (t.id.clone(), t.status)).collect();
        assert_eq!(patched, full);
    }

    #[test]
    fn bulk_slaughter_skips_yaks_with_children() {
        // p0 has a live child (c0); t0 is childless. Marking both and bulk-
        // slaughtering must skip the parent (would orphan c0) and only slay
        // the childless one -- mirroring the single-path guard (yaks-5c51).
        let (_dir, farm) = temp_farm(&[
            task("p0", "parent", Status::Hairy, 3, None),
            task("c0", "child", Status::Hairy, 3, Some("p0")),
            task("t0", "solo", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        // Mark p0 and t0 (skip over the child row c0 between them).
        press(&mut app, "mjjm");
        assert_eq!(app.selected.len(), 2);
        // `S` opens the bulk picker; `x` slaughters the set.
        press(&mut app, "Sx");
        assert!(matches!(app.overlay, Overlay::None));
        // The parent survives (skipped); the childless yak is dead.
        assert_eq!(app.task("p0").unwrap().status, Status::Hairy);
        assert_eq!(app.task("c0").unwrap().status, Status::Hairy);
        assert_eq!(app.task("t0").unwrap().status, Status::Dead);
        assert!(app.selected.is_empty());
        assert_eq!(
            app.notification.as_deref(),
            Some("1/2 → dead · 1 skipped: unfinished children")
        );
    }

    #[test]
    fn detail_pane_mirrors_multi_select_mark() {
        // `m` marks the cursor's yak from the detail pane too (mirrored from
        // the list pane; yaks-5c51). The mark set is shared with the list.
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        // Enter focuses the detail pane, then `m` marks t0.
        enter_key(&mut app);
        press(&mut app, "m");
        assert!(matches!(app.focus, Focus::Detail));
        assert!(app.selected.contains("t0"));
        // `m` again unmarks it.
        press(&mut app, "m");
        assert!(app.selected.is_empty());
    }

    #[test]
    fn priority_pick_updates_and_reloads() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "P1");
        assert_eq!(app.task("t0").unwrap().priority, 1);
        assert_eq!(app.notification.as_deref(), Some("t0 → p1"));
    }

    #[test]
    fn type_pick_updates_and_reloads() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Yb");
        assert_eq!(app.task("t0").unwrap().kind, "bug");
        assert_eq!(app.notification.as_deref(), Some("t0 → bug"));
    }

    #[test]
    fn herd_pick_moves_yak_to_another_herd() {
        // A multi-herd farm: two distinct id prefixes (`web`, `api`). Moving
        // `web-0001` to the `api` herd renames it `api-0001`, keeping the tail
        // (yaks-71d1). Distinct tails avoid a collision with the seeded api yak.
        let (_dir, farm) = temp_farm(&[
            task("web-0001", "web one", Status::Hairy, 3, None),
            task("api-0002", "api two", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        assert!(app.is_multi_herd());
        app.select_id("web-0001");
        // `H` opens the herd picker; candidates are herd_choices() minus the
        // current herd -> just ["api"], so `1` picks it.
        press(&mut app, "H1");
        assert!(matches!(app.overlay, Overlay::None));
        // The yak now lives in the `api` herd, tail preserved, and still exists.
        assert!(app.task("web-0001").is_none(), "old id is gone");
        assert!(app.task("api-0001").is_some(), "renamed into the api herd");
        assert_eq!(app.notification.as_deref(), Some("moved to api"));
    }

    #[test]
    fn herd_pick_works_from_the_detail_pane() {
        // The detail pane is the "full edit UI"; H must move the herd there too,
        // not only from the list (yaks-71d1). Enter detail with `l`, then `H1`.
        let (_dir, farm) = temp_farm(&[
            task("web-0001", "web one", Status::Hairy, 3, None),
            task("api-0002", "api two", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        app.select_id("web-0001");
        press(&mut app, "lH1");
        assert!(
            app.task("api-0001").is_some(),
            "moved to the api herd from detail"
        );
        assert_eq!(app.notification.as_deref(), Some("moved to api"));
    }

    #[test]
    fn herd_pick_single_herd_is_a_hint_noop() {
        // Herds only exist in a multi-herd farm; a single-herd farm no-ops with
        // a hint rather than opening an empty picker.
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        assert!(!app.is_multi_herd());
        press(&mut app, "H");
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(
            app.notification.as_deref(),
            Some("herds need a multi-herd farm")
        );
    }

    #[test]
    fn slaughter_confirm_moves_to_dead() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Xy");
        // Dead stays in the model (so deps/ancestors still resolve) but is
        // hidden from the default Hairy view.
        assert_eq!(app.task("t0").unwrap().status, Status::Dead);
        assert!(app.rows().iter().all(|r| r.yak().unwrap().id != "t0"));
        assert_eq!(app.notification.as_deref(), Some("slaughtered t0"));
    }

    #[test]
    fn dead_is_loaded_but_hidden_until_filtered() {
        let (_dir, farm) = temp_farm(&[
            task("t0", "alive", Status::Hairy, 3, None),
            task("t1", "slain", Status::Dead, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        // Loaded into the model, but not shown on the default Hairy view.
        assert_eq!(app.task("t1").unwrap().status, Status::Dead);
        assert!(app.rows().iter().all(|r| r.yak().unwrap().id != "t1"));
        // Filtering to Dead surfaces it in the tree.
        app.filter.statuses = vec![Status::Dead];
        let ids: Vec<&str> = app
            .rows()
            .iter()
            .map(|r| r.yak().unwrap().id.as_str())
            .collect();
        assert_eq!(ids, vec!["t1"]);
        // All (flat, where Recent was) lists it: All is every status.
        app.set_view(3);
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert!(
            app.rows()
                .iter()
                .any(|r| r.yak().is_some_and(|t| t.id == "t1"))
        );
    }

    #[test]
    fn fuzzy_picker_esc_enters_normal_then_ctrl_c_cancels() {
        let (_dir, farm) = temp_farm(&[
            task("t0", "solo", Status::Hairy, 3, None),
            task("t1", "other", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "D"); // dependency picker on the selected task
        assert!(matches!(app.overlay, Overlay::Fuzzy(_)));
        esc(&mut app); // a lone Esc drops the query to Normal, not cancel
        assert!(matches!(app.overlay, Overlay::Fuzzy(_)));
        if let Overlay::Fuzzy(fp) = &app.overlay {
            assert_eq!(fp.query.borrow().mode, EditorMode::Normal);
        }
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        );
        assert!(matches!(app.overlay, Overlay::None));
    }

    #[test]
    fn fuzzy_normal_jk_moves_selection() {
        let (_dir, farm) = temp_farm(&[
            task("t0", "solo", Status::Hairy, 3, None),
            task("t1", "aaa", Status::Hairy, 3, None),
            task("t2", "bbb", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "D"); // dependency picker on t0
        esc(&mut app); // Normal
        let sel0 = match &app.overlay {
            Overlay::Fuzzy(fp) => fp.sel,
            _ => panic!("picker closed"),
        };
        press(&mut app, "j");
        let sel1 = match &app.overlay {
            Overlay::Fuzzy(fp) => fp.sel,
            _ => panic!("picker closed"),
        };
        assert_eq!(sel1, sel0 + 1, "j moves the selection down");
        press(&mut app, "k");
        let sel2 = match &app.overlay {
            Overlay::Fuzzy(fp) => fp.sel,
            _ => panic!("picker closed"),
        };
        assert_eq!(sel2, sel0, "k moves it back up");
    }

    #[test]
    fn slaughter_family_confirm_moves_family_to_dead() {
        // A parent with an open child and grandchild: X raises the family
        // confirm; `y` slaughters all three, deepest first (yaks-05da).
        let (_dir, farm) = temp_farm(&[
            task("t0", "parent", Status::Hairy, 3, None),
            task("t1", "child", Status::Shaving, 3, Some("t0")),
            task("t2", "grandchild", Status::Hairy, 3, Some("t1")),
            task("t3", "bystander", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "X");
        match &app.overlay {
            Overlay::Confirm { prompt, .. } => {
                assert!(
                    prompt.contains("AND its 2 unfinished descendants"),
                    "{prompt}"
                )
            }
            _ => panic!("expected the family confirm"),
        }
        press(&mut app, "y");
        for id in ["t0", "t1", "t2"] {
            assert_eq!(app.task(id).unwrap().status, Status::Dead, "{id}");
        }
        assert_eq!(app.task("t3").unwrap().status, Status::Hairy);
        assert_eq!(
            app.notification.as_deref(),
            Some("slaughtered t0 + family (3 yaks)")
        );
    }

    #[test]
    fn slaughter_family_declined_keeps_family() {
        let (_dir, farm) = temp_farm(&[
            task("t0", "parent", Status::Hairy, 3, None),
            task("t1", "child", Status::Hairy, 3, Some("t0")),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Xn");
        assert_eq!(app.task("t0").unwrap().status, Status::Hairy);
        assert_eq!(app.task("t1").unwrap().status, Status::Hairy);
    }

    #[test]
    fn slaughter_declined_keeps_task() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Xn");
        assert_eq!(app.task("t0").unwrap().status, Status::Hairy);
        assert_eq!(app.notification.as_deref(), Some("cancelled"));
    }

    #[test]
    fn state_pick_same_status_is_noop() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Sh");
        assert_eq!(app.task("t0").unwrap().status, Status::Hairy);
        assert_eq!(app.notification.as_deref(), Some("t0 already hairy"));
    }

    #[test]
    fn create_root_via_form() {
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c"); // open the create form (title row)
        press(&mut app, "foo"); // type the title
        tab(&mut app); // -> type row
        arrow_right(&mut app); // task -> bug (single-select cursor)
        ctrl_s(&mut app); // create
        assert!(matches!(app.overlay, Overlay::None));
        let created = app.all.iter().find(|t| t.title == "foo").expect("created");
        assert_eq!(created.kind, "bug");
        assert_eq!(created.priority, 3); // default p3
        assert_eq!(created.status, Status::Hairy);
        // The cursor lands on the new task.
        assert_eq!(app.selected().map(|t| t.title.as_str()), Some("foo"));
    }

    #[test]
    fn create_form_sets_priority_and_labels() {
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c"); // title row
        press(&mut app, "tuned");
        tab(&mut app); // -> type
        tab(&mut app); // -> priority (default p3 == idx 2)
        arrow_left(&mut app); // p3 -> p2
        tab(&mut app); // -> labels
        press(&mut app, "rust, tui");
        ctrl_s(&mut app); // create
        let created = app
            .all
            .iter()
            .find(|t| t.title == "tuned")
            .expect("created");
        assert_eq!(created.priority, 2);
        assert_eq!(created.tags, vec!["rust".to_string(), "tui".to_string()]);
    }

    #[test]
    fn reload_preserving_selection_picks_up_external_add() {
        let (_dir, farm) = temp_farm(&[
            task("t0", "first", Status::Hairy, 3, None),
            task("t1", "second", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "j"); // cursor -> t1
        assert_eq!(app.selected_id().as_deref(), Some("t1"));
        // Simulate an external write to the farm (as the file watcher would
        // observe), then refresh from disk.
        app.farm
            .as_ref()
            .unwrap()
            .create(NewTask {
                title: "third".into(),
                prefix: None,
                kind: Some("task".into()),
                priority: Some(3),
                parent: None,
                tags: vec![],
                depends_on: vec![],
                source: None,
                key: None,
                prs: vec![],
                description: None,
                verify: None,
                fields: vec![],
            })
            .unwrap();
        app.apply_write(crate::tui::refresh::Keep::Selection);
        assert!(app.all.iter().any(|t| t.title == "third"), "picked up add");
        assert_eq!(app.selected_id().as_deref(), Some("t1"), "cursor kept");
    }

    #[test]
    fn priority_change_follows_selection_to_new_slot() {
        // yaks-f207: bumping the open yak's priority resorts the list; the
        // index-based cursor must follow it to its new slot rather than
        // point at whatever yak now occupies the old one.
        let (_dir, farm) = temp_farm(&[
            task("t0", "first", Status::Hairy, 1, None),
            task("t1", "second", Status::Hairy, 2, None),
            task("t2", "third", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        // Roots sort by priority ascending: t0, t1, t2. Cursor is on t0.
        assert_eq!(app.selected_id().as_deref(), Some("t0"));
        enter_key(&mut app); // open t0 in the detail pane
        assert!(matches!(app.focus, Focus::Detail));
        press(&mut app, "P5"); // t0 -> p5, resorting it last: t1, t2, t0
        assert_eq!(app.task("t0").unwrap().priority, 5);
        // The cursor followed t0 to its new (last) slot.
        assert_eq!(
            app.selected_id().as_deref(),
            Some("t0"),
            "cursor follows the edited yak"
        );
        assert_eq!(app.cursor, 2, "t0 moved to the last slot");
        // Still in the list, so the detail pane stays open.
        assert!(matches!(app.focus, Focus::Detail));
    }

    #[test]
    fn priority_change_out_of_view_closes_detail() {
        // yaks-f207: when a priority change filters the open yak out of the
        // current view, the detail pane -- which tracks a list slot -- must
        // close (human-confirmed drop-out behavior (a): close, not keep).
        let (_dir, farm) = temp_farm(&[
            task("t0", "leaving", Status::Hairy, 1, None),
            task("t1", "survivor", Status::Hairy, 1, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        // Constrain the live view to p1; both tasks match, cursor on t0.
        app.filter.priorities = vec![1];
        assert_eq!(app.selected_id().as_deref(), Some("t0"));
        enter_key(&mut app); // open t0 in the detail pane
        assert!(matches!(app.focus, Focus::Detail));
        press(&mut app, "P5"); // t0 -> p5, dropping it out of the p1 view
        assert_eq!(app.task("t0").unwrap().priority, 5);
        assert!(
            app.rows().iter().all(|r| r.yak().unwrap().id != "t0"),
            "t0 filtered out of the view"
        );
        // Detail closed: focus is back on the list.
        assert!(
            matches!(app.focus, Focus::List),
            "detail closes when the yak drops out"
        );
    }

    #[test]
    fn create_child_sets_parent() {
        let (_dir, farm) = temp_farm(&[task("p0", "parent", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "C"); // create child of the selected task
        press(&mut app, "kid");
        ctrl_s(&mut app); // create (defaults: task, p3)
        let created = app.all.iter().find(|t| t.title == "kid").expect("child");
        assert_eq!(created.parent.as_deref(), Some("p0"));
        assert_eq!(created.kind, "task");
    }

    /// Walk the open create/edit form to row `n` with Tab.
    fn tab_to(app: &mut App, n: usize) {
        while !matches!(&app.overlay, Overlay::Create(f) if f.row == n) {
            tab(app);
        }
    }

    /// The day `days` from today on the app's (pinned) clock: what `+Nd` counts
    /// from in the form and the snooze prompt (the farm's clock, yaks-ac6a).
    fn day_in(days: i64) -> String {
        (when::Clock::test_default().today() + chrono::Duration::days(days))
            .format("%Y-%m-%d")
            .to_string()
    }

    #[test]
    fn the_create_form_sets_due_every_and_wake() {
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "weekly sweep");
        tab_to(&mut app, 5);
        press(&mut app, "+2d");
        tab(&mut app);
        press(&mut app, "P1W");
        tab(&mut app);
        arrow_right(&mut app); // wake: none -> agent
        ctrl_s(&mut app);
        let t = app
            .all
            .iter()
            .find(|t| t.title == "weekly sweep")
            .expect("created");
        let field = |k: &str| t.fields.get(k).and_then(|v| v.as_str().map(String::from));
        assert_eq!(field("due").as_deref(), Some(day_in(2).as_str()));
        assert_eq!(field("every").as_deref(), Some("P1W"));
        assert_eq!(field("wake").as_deref(), Some("agent"));
    }

    #[test]
    fn the_edit_form_shows_changes_and_clears_the_schedule_fields() {
        let mut t = task("s0", "recurring", Status::Hairy, 3, None);
        t.fields
            .set("due", &crate::fields::Value::Plain("2026-12-01".into()));
        t.fields
            .set("every", &crate::fields::Value::Plain("P1M".into()));
        t.fields
            .set("wake", &crate::fields::Value::Plain("human".into()));
        let (_dir, farm) = temp_farm(&[t]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        match &app.overlay {
            Overlay::Create(f) => {
                assert_eq!(f.due.borrow().lines.to_string(), "2026-12-01");
                assert_eq!(f.every.borrow().lines.to_string(), "P1M");
                assert_eq!(crate::tui::WAKE_CHOICES[f.wake_idx], "human");
            }
            _ => panic!("E opens the edit form"),
        }
        // Saved untouched: nothing is written.
        let before = app.task("s0").unwrap().render();
        ctrl_s(&mut app);
        assert_eq!(
            app.task("s0").unwrap().render(),
            before,
            "an untouched form writes nothing"
        );

        // Change due to a relative date, clear every, clear wake.
        press(&mut app, "E");
        tab_to(&mut app, 5);
        // The cursor starts at the front of a seeded field: go to the end, then
        // erase what was there.
        let end = |app: &mut App| handle_key(app, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        let erase = |app: &mut App, n: usize| {
            for _ in 0..n {
                handle_key(app, KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
            }
        };
        end(&mut app);
        erase(&mut app, "2026-12-01".len());
        press(&mut app, "+1w");
        tab(&mut app);
        end(&mut app);
        erase(&mut app, "P1M".len());
        tab(&mut app);
        arrow_left(&mut app); // human -> agent
        arrow_left(&mut app); // agent -> none
        ctrl_s(&mut app);
        let t = app.task("s0").unwrap();
        let field = |k: &str| t.fields.get(k).and_then(|v| v.as_str().map(String::from));
        assert_eq!(field("due").as_deref(), Some(day_in(7).as_str()));
        assert_eq!(field("every"), None, "a blank row clears the field");
        assert_eq!(field("wake"), None, "none clears wake");
    }

    #[test]
    fn a_due_that_does_not_read_keeps_the_form_open_and_says_why() {
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "bad due");
        tab_to(&mut app, 5);
        press(&mut app, "next week");
        ctrl_s(&mut app);
        assert!(
            matches!(app.overlay, Overlay::Create(_)),
            "the form stays open"
        );
        let note = app.notification.clone().unwrap_or_default();
        assert!(note.starts_with("due:") && note.contains("+2d"), "{note}");
        assert!(
            app.all.iter().all(|t| t.title != "bad due"),
            "nothing was created"
        );

        // Fix it: the cursor is after "next week", so erase it and retype.
        for _ in 0.."next week".len() {
            handle_key(
                &mut app,
                KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
            );
        }
        press(&mut app, "2026-12-24");
        tab(&mut app);
        press(&mut app, "weekly");
        ctrl_s(&mut app);
        assert!(
            matches!(app.overlay, Overlay::Create(_)),
            "a bad every also holds it"
        );
        assert!(
            app.notification
                .clone()
                .unwrap_or_default()
                .starts_with("every:")
        );
    }

    fn open_note_text(app: &App) -> Option<String> {
        match &app.overlay {
            Overlay::Edit(ed) => Some(ed.text()),
            _ => None,
        }
    }

    #[test]
    fn z_snoozes_the_selected_yak_and_records_a_note() {
        let mut t = task("z0", "put me off", Status::Hairy, 3, None);
        t.fields
            .set("due", &crate::fields::Value::Plain("2026-01-01".into()));
        let (_dir, farm) = temp_farm(&[t]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Z");
        assert!(
            matches!(&app.overlay, Overlay::Edit(ed) if matches!(ed.action, EditAction::Snooze(_)))
        );
        press(&mut app, "+1w");
        handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        let t = app.task("z0").unwrap();
        assert_eq!(
            t.fields
                .get("due")
                .and_then(|v| v.as_str().map(String::from)),
            Some(day_in(7))
        );
        let notes = crate::store::parse_notes(&t.body);
        let n = notes.last().expect("a snooze note");
        assert_eq!(n.kind(), Some("snooze"));
        assert!(n.text.contains("was due 2026-01-01"), "{}", n.text);
        assert_eq!(
            app.notification.as_deref(),
            Some(format!("z0 snoozed until {}", day_in(7)).as_str())
        );
    }

    #[test]
    fn z_with_nothing_typed_is_a_day_and_a_bad_date_keeps_the_prompt() {
        let (_dir, farm) = temp_farm(&[task("z1", "tomorrow", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Z");
        press(&mut app, "next friday");
        handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(
            open_note_text(&app).as_deref(),
            Some("next friday"),
            "typed text is kept"
        );
        assert!(app.notification.clone().unwrap_or_default().contains("+2d"));
        assert!(
            app.task("z1").unwrap().fields.get("due").is_none(),
            "nothing written"
        );

        // The prompt came back seeded with what was typed, cursor at the front
        // (as any seeded field): go to the end, clear it and take the default.
        handle_key(&mut app, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        for _ in 0.."next friday".len() {
            handle_key(
                &mut app,
                KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
            );
        }
        assert_eq!(open_note_text(&app).as_deref(), Some(""));
        handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(
            app.task("z1")
                .unwrap()
                .fields
                .get("due")
                .and_then(|v| v.as_str().map(String::from)),
            Some(day_in(1))
        );
    }

    #[test]
    fn z_over_marked_rows_snoozes_the_open_ones_and_counts_the_finished() {
        let a = task("z2", "open a", Status::Hairy, 3, None);
        let b = task("z3", "open b", Status::Hairy, 3, None);
        let (_dir, farm) = temp_farm(&[a, b]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "m");
        press(&mut app, "j");
        press(&mut app, "m");
        press(&mut app, "Z");
        match &app.overlay {
            Overlay::Edit(ed) => assert!(ed.label.contains("2 marked"), "{}", ed.label),
            _ => panic!("Z opens the prompt"),
        }
        press(&mut app, "+3d");
        handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        for id in ["z2", "z3"] {
            assert_eq!(
                app.task(id)
                    .unwrap()
                    .fields
                    .get("due")
                    .and_then(|v| v.as_str().map(String::from)),
                Some(day_in(3)),
                "{id}"
            );
        }
        assert!(app.selected.is_empty(), "the marks are spent");
        assert_eq!(
            app.notification.as_deref(),
            Some(format!("2/2 snoozed until {}", day_in(3)).as_str())
        );
    }

    #[test]
    fn the_schedule_rows_make_a_form_dirty() {
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        tab_to(&mut app, 5);
        press(&mut app, "+1d");
        let dirty = match &app.overlay {
            Overlay::Create(f) => app.form_is_dirty(f),
            _ => panic!(),
        };
        assert!(
            dirty,
            "typing a due date is an edit worth confirming before it is lost"
        );
    }

    #[test]
    fn create_form_backtab_from_description_focuses_previous_field() {
        // Regression (yaks-f433): shift-tab (BackTab) while editing the
        // description content block used to forward the key straight to
        // edtui, whose `KeyCode::from` is `unimplemented!` for BackTab and
        // panicked the whole TUI. It must instead focus the previous field.
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c"); // open the create form (title row)
        for _ in 0..HEADER_ROWS {
            tab(&mut app); // -> type ... -> wake -> description (content block)
        }
        match &app.overlay {
            Overlay::Create(f) => assert!(f.is_content_row(), "on the description block"),
            _ => panic!("create form open"),
        }
        // Must not panic, and focus moves back to the row above it (wake).
        back_tab(&mut app);
        match &app.overlay {
            Overlay::Create(f) => {
                assert_eq!(f.row, HEADER_ROWS - 1, "focus moved back a field");
                assert!(!f.is_line_text_row(), "back on the wake chip row");
            }
            _ => panic!("create form still open"),
        }
    }

    #[test]
    fn create_form_drops_unconvertible_editor_key_without_panic() {
        // Belt-and-suspenders: any key edtui can't convert (here Insert)
        // must be dropped rather than forwarded, on both the content and
        // single-line rows. Reaching edtui with it would panic.
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c"); // title row (single-line text)
        handle_key(&mut app, KeyEvent::new(KeyCode::Insert, KeyModifiers::NONE));
        for _ in 0..HEADER_ROWS {
            tab(&mut app); // -> type ... -> wake -> description (content block)
        }
        handle_key(&mut app, KeyEvent::new(KeyCode::Insert, KeyModifiers::NONE));
        match &app.overlay {
            Overlay::Create(f) => assert!(f.is_content_row(), "still on the description"),
            _ => panic!("create form still open"),
        }
    }

    #[test]
    fn create_empty_title_ctrl_s_is_noop() {
        // Ctrl-S with an empty title keeps the form open (`(need title)`).
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        ctrl_s(&mut app);
        assert!(matches!(app.overlay, Overlay::Create(_)));
        assert!(app.all.is_empty());
    }

    #[test]
    fn create_cancelled_with_esc() {
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "foo");
        esc(&mut app); // vim: a lone Esc drops the title field to Normal
        assert!(
            matches!(app.overlay, Overlay::Create(_)),
            "lone Esc is modal"
        );
        esc(&mut app); // rapid double-Esc requests cancel
        // Dirty (typed "foo"), so a discard confirmation appears first.
        assert!(matches!(app.overlay, Overlay::Confirm { .. }));
        press(&mut app, "d"); // discard (not keep as a draft)
        assert!(matches!(app.overlay, Overlay::None));
        assert!(app.all.is_empty());
        assert_eq!(app.notification.as_deref(), Some("changes discarded"));
    }

    #[test]
    fn labels_edit_commits() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "T"); // empty labels field
        press(&mut app, "x, y");
        enter(&mut app);
        assert_eq!(
            app.task("t0").unwrap().tags,
            vec!["x".to_string(), "y".to_string()]
        );
    }

    /// Label input is normalized (yaks-7cb3): commas and/or spaces separate
    /// labels, duplicates collapse, and a legacy `ui,docs` label is re-split.
    #[test]
    fn labels_edit_normalizes_commas_and_spaces() {
        let mut legacy = task("t0", "legacy", Status::Hairy, 3, None);
        legacy.tags = vec!["ui,docs".into()];
        let (_dir, farm) = temp_farm(&[legacy, task("t1", "plain", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "T"); // seeded "ui,docs"; accepting it re-splits
        enter(&mut app);
        assert_eq!(app.task("t0").unwrap().tags, ["ui", "docs"]);
        press(&mut app, "j"); // -> t1 (no labels)
        press(&mut app, "T");
        press(&mut app, "rust tui, rust,,cli");
        enter(&mut app);
        assert_eq!(app.task("t1").unwrap().tags, ["rust", "tui", "cli"]);
        // The create form's labels field splits on spaces too.
        press(&mut app, "c");
        press(&mut app, "fresh");
        tab(&mut app); // -> type
        tab(&mut app); // -> priority
        tab(&mut app); // -> labels
        press(&mut app, "a b, c");
        ctrl_s(&mut app);
        let created = app.all.iter().find(|t| t.title == "fresh").unwrap();
        assert_eq!(created.tags, ["a", "b", "c"]);
    }

    #[test]
    fn create_form_saves_its_description() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c"); // create form, focus on title
        press(&mut app, "new yak");
        for _ in 0..HEADER_ROWS {
            tab(&mut app); // -> description block
        }
        press(&mut app, "hello");
        ctrl_s(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        let id = app.selected_id().unwrap();
        assert_eq!(app.task(&id).unwrap().title, "new yak");
        assert_eq!(app.task(&id).unwrap().body, "hello");
    }

    #[test]
    fn comment_appends_timestamped_note() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M"); // open the multi-line comment editor
        press(&mut app, "a helpful note");
        ctrl_s(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        let body = &app.task("t0").unwrap().body;
        assert!(body.contains("a helpful note"), "note text present");
        assert!(
            !crate::store::parse_notes(body).is_empty(),
            "the comment is a note with a timestamp"
        );
    }

    #[test]
    fn attach_file_writes_artifact_and_links_body() {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let src = proj.join("shot.png");
        fs::write(&src, b"not-really-a-png").unwrap();
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "A"); // attach prompt
        press(&mut app, src.to_str().unwrap());
        enter(&mut app); // single-line commit -> attach
        let body = &app.task("t0").unwrap().body;
        assert!(
            body.contains("![shot](t0/shot.png)"),
            "body links artifact: {body}"
        );
        assert!(
            proj.join(".yaks/t0/yaks/t0/shot.png").is_file(),
            "artifact copied into the farm"
        );
    }

    /// r on an attachment's image link (detail pane) renames the file and
    /// rewrites the link; the extension is kept when the new name omits it.
    #[test]
    fn rename_attachment_from_detail_link() {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let _ = farm
            .attach("t0", "paste-20260921-234927.png", b"png")
            .unwrap();
        let mut app = App::with_farm(farm).unwrap();
        enter_key(&mut app); // detail pane
        press(&mut app, "r"); // cursor not on the link yet
        assert!(
            matches!(app.overlay, Overlay::None),
            "no link under cursor -> no prompt"
        );
        tab(&mut app); // cursor -> the `Attachments:` row (a directory)
        press(&mut app, "r");
        assert!(
            matches!(app.overlay, Overlay::None),
            "a directory is not renamed"
        );
        tab(&mut app); // cursor -> the image link
        press(&mut app, "r");
        assert!(draw(&app, 100, 20).contains("Rename paste-20260921-234927.png to"));
        press(&mut app, "login page");
        enter(&mut app);
        let body = &app.task("t0").unwrap().body;
        assert!(
            body.contains("![login-page](t0/login-page.png)"),
            "link rewritten: {body}"
        );
        let dir = proj.join(".yaks/t0/yaks/t0");
        assert!(dir.join("login-page.png").is_file());
        assert!(!dir.join("paste-20260921-234927.png").exists());
        assert_eq!(
            app.notification.as_deref(),
            Some("renamed paste-20260921-234927.png → login-page.png")
        );
    }

    /// The clipboard-PNG attach asks for a name (empty keeps paste-<ts>.png).
    #[test]
    fn paste_attach_prompts_for_a_name() {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        app.open_paste_name("t0".into(), b"png".to_vec());
        assert!(draw(&app, 100, 20).contains("Name pasted PNG (empty = paste-"));
        press(&mut app, "dashboard");
        enter(&mut app);
        let body = &app.task("t0").unwrap().body;
        assert!(body.contains("![dashboard](t0/dashboard.png)"), "{body}");
        assert!(proj.join(".yaks/t0/yaks/t0/dashboard.png").is_file());
    }

    #[test]
    fn edit_form_changes_type_and_priority() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        tab(&mut app); // -> type
        arrow_right(&mut app); // task -> bug
        tab(&mut app); // -> priority (p3 == idx 2)
        arrow_left(&mut app); // p3 -> p2
        arrow_left(&mut app); // p2 -> p1
        ctrl_s(&mut app);
        let t = app.task("t0").unwrap();
        assert_eq!(t.kind, "bug");
        assert_eq!(t.priority, 1);
    }

    #[test]
    fn edit_form_shows_herd_row_seeded_to_current_herd() {
        // The edit affordance carries a herd chip row on a multi-herd farm,
        // seeded to the yak's current herd (yaks-71d1).
        let (_dir, farm) = temp_farm(&[
            task("web-0001", "web one", Status::Hairy, 3, None),
            task("api-0002", "api two", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        app.select_id("web-0001");
        press(&mut app, "E");
        match &app.overlay {
            Overlay::Create(f) => {
                assert!(f.is_editing());
                assert!(f.has_herd_row(), "edit form shows the herd row");
                assert_eq!(f.target_herd().as_deref(), Some("web"));
            }
            _ => panic!("expected edit form"),
        }
    }

    #[test]
    fn edit_form_herd_change_renames_on_commit() {
        // Changing the herd chip and saving renames the id prefix (tail kept),
        // the form's fold-in of the H move (yaks-71d1).
        let (_dir, farm) = temp_farm(&[
            task("web-0001", "web one", Status::Hairy, 3, None),
            task("api-0002", "api two", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        app.select_id("web-0001");
        press(&mut app, "E");
        // title -> type -> priority -> labels -> herd (HEADER_ROWS tabs).
        for _ in 0..HEADER_ROWS {
            tab(&mut app);
        }
        // Herds are sorted ["api", "web"]; current is web (idx 1) -> left = api.
        arrow_left(&mut app);
        ctrl_s(&mut app);
        assert!(app.task("web-0001").is_none(), "old id is gone");
        assert!(app.task("api-0001").is_some(), "renamed into the api herd");
    }

    #[test]
    fn edit_form_cancel_leaves_task_unchanged() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        press(&mut app, "zzz"); // edits the title field in place
        esc(&mut app); // vim: drops the title field to Normal (no cancel)
        esc(&mut app); // rapid double-Esc requests cancel
        assert!(
            matches!(app.overlay, Overlay::Confirm { .. }),
            "dirty -> confirm"
        );
        press(&mut app, "d"); // discard (not keep as a draft)
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.task("t0").unwrap().title, "solo");
        assert_eq!(app.notification.as_deref(), Some("changes discarded"));
    }

    /// A yak whose body `content::assemble` would normalize (stray blank
    /// lines, trailing spaces): any rebuild of the body shows up as a diff.
    fn untidy_body_app() -> (std::path::PathBuf, App, String) {
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        t.body = "Desc  \n\n\n---\n\u{25b8} 2026-01-01T00:00:00Z [joel]\n\nnote   \n\n\n".into();
        let (dir, farm) = temp_farm(&[t]);
        let app = App::with_farm(farm).unwrap();
        let before = app.task("t0").unwrap().body.clone();
        (dir, app, before)
    }

    /// The edit form has the create form's shape: the header rows, then the
    /// description editor, seeded with the description and never the comments.
    #[test]
    fn edit_form_has_the_description_row_seeded_without_the_comments() {
        let (_d, mut app, _) = untidy_body_app();
        app.focus = Focus::List;
        press(&mut app, "E");
        let Overlay::Create(f) = &app.overlay else {
            panic!("expected the edit form")
        };
        assert_eq!(f.row_count(), f.header_rows() + 1);
        assert_eq!(f.row, 0, "focus starts at the title");
        assert_eq!(f.description_text(), "Desc");
        let out = draw(&app, 90, 24);
        assert!(out.contains("Edit t0") && out.contains("title"), "{out}");
        assert!(out.contains("description"), "description row: {out}");
        assert!(out.contains("Desc"), "seeded: {out}");
        assert!(!out.contains("note"), "never the comments: {out}");
        // Ctrl-N walks the header rows, then the description, then wraps.
        let n = f.row_count();
        let ctrl_n = |app: &mut App| {
            handle_key(
                app,
                KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL),
            )
        };
        for _ in 0..n - 1 {
            ctrl_n(&mut app);
        }
        assert!(matches!(&app.overlay, Overlay::Create(f) if f.is_content_row()));
        ctrl_n(&mut app);
        assert!(matches!(&app.overlay, Overlay::Create(f) if f.row == 0));
    }

    /// A yak with comments and an empty description: `E`, Tab to the
    /// description, type, save. The description lands and the comments are
    /// byte for byte what they were (yaks-255d).
    #[test]
    fn edit_form_sets_an_empty_description_and_keeps_the_notes() {
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        let notes = "---\n\u{25b8} 2026-01-01T00:00:00Z [joel]\n\nfirst   \n\n\n\
                     ---\n\u{25b8} 2026-01-02T00:00:00Z\n\nsecond";
        t.body = notes.into();
        let (proj, farm) = temp_farm(&[t]);
        let mut app = App::with_farm(farm).unwrap();
        app.focus = Focus::List;
        press(&mut app, "E");
        for _ in 0..HEADER_ROWS {
            tab(&mut app); // title -> ... -> wake -> description
        }
        assert!(matches!(&app.overlay, Overlay::Create(f) if f.is_content_row()));
        press(&mut app, "now described");
        ctrl_s(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        let want = format!("now described\n\n{notes}");
        assert_eq!(app.task("t0").unwrap().body, want);
        let file = fs::read_to_string(proj.join(".yaks/t0/yaks/t0.md")).unwrap();
        assert!(file.contains(&want), "on disk: {file}");
    }

    /// Header fields and the description are saved together.
    #[test]
    fn edit_form_saves_the_header_and_a_changed_description_together() {
        let (_d, mut app, before) = untidy_body_app();
        app.focus = Focus::List;
        press(&mut app, "E");
        press(&mut app, "Z"); // title
        for _ in 0..HEADER_ROWS {
            tab(&mut app);
        }
        if app.editor_vim() {
            press(&mut app, "i"); // a seeded editor opens in Normal
        }
        press(&mut app, "!"); // at the cursor, the start of the description
        ctrl_s(&mut app);
        let t = app.task("t0").unwrap();
        assert!(t.title.contains('Z'), "{:?}", t.title);
        // The comments are the loaded body's, from their first `---` on.
        let notes = &before[before.find("---").unwrap()..];
        assert_eq!(t.body, format!("!Desc\n\n{notes}"));
    }

    /// A description saved against a body that has since changed (not just a
    /// comment appended) writes nothing, header fields included.
    #[test]
    fn edit_form_description_conflict_writes_nothing() {
        let (_d, mut app, _) = untidy_body_app();
        app.focus = Focus::List;
        press(&mut app, "E");
        press(&mut app, "Z"); // title
        for _ in 0..HEADER_ROWS {
            tab(&mut app);
        }
        press(&mut app, "mine ");
        // Someone else rewrites the description while the form is open.
        let farm = app.farm.as_ref().unwrap();
        farm.update(
            "t0",
            crate::farm::TaskEdit {
                description: Some("theirs".into()),
                ..Default::default()
            },
        )
        .unwrap();
        ctrl_s(&mut app);
        let t = app.task("t0").unwrap();
        assert_eq!(t.body, "theirs");
        assert_eq!(t.title, "solo");
        assert!(
            app.notification
                .as_deref()
                .is_some_and(|n| n.contains("changed on disk")),
            "{:?}",
            app.notification
        );
    }

    #[test]
    fn edit_form_title_edit_leaves_the_body_byte_identical() {
        let (_d, mut app, before) = untidy_body_app();
        app.focus = Focus::List;
        press(&mut app, "E");
        press(&mut app, "Z"); // title field: insert at the cursor
        ctrl_s(&mut app);
        let t = app.task("t0").unwrap();
        assert!(t.title.contains('Z'), "title edited: {:?}", t.title);
        assert_eq!(t.body, before);
    }

    #[test]
    fn edit_form_without_edits_is_not_dirty_and_keeps_the_body() {
        let (_d, mut app, before) = untidy_body_app();
        app.focus = Focus::List;
        press(&mut app, "E");
        ctrl_s(&mut app);
        assert_eq!(app.task("t0").unwrap().body, before);
    }

    #[test]
    fn create_form_still_has_its_description_block() {
        let mut app = App::new(vec![task("t0", "t", Status::Hairy, 3, None)]);
        app.open_create(false);
        let Overlay::Create(f) = &app.overlay else {
            panic!("expected the create form")
        };
        assert_eq!(f.row_count(), f.header_rows() + 1);
        let out = draw(&app, 90, 24);
        assert!(out.contains("description"), "{out}");
    }

    #[test]
    fn block_edit_deletes_an_emptied_comment() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        press(&mut app, "note to remove");
        ctrl_s(&mut app);
        assert!(!crate::store::parse_notes(&app.task("t0").unwrap().body).is_empty());
        app.open_block_edit(Some(1)); // the comment, in place
        press(&mut app, "dd"); // Normal mode: delete its only line
        ctrl_s(&mut app);
        let body = &app.task("t0").unwrap().body;
        assert!(!body.contains('\u{25b8}'), "comment deleted: {body:?}");
        assert!(
            body.trim().is_empty(),
            "body empty after deletion: {body:?}"
        );
    }

    #[test]
    fn lone_esc_stays_in_the_comment_editor() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        press(&mut app, "draft");
        esc(&mut app); // multiline: Esc drops to Normal, does NOT cancel
        assert!(
            matches!(app.overlay, Overlay::BlockEdit(_)),
            "editor stays open"
        );
    }

    #[test]
    fn double_esc_cancels_the_comment_editor() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        press(&mut app, "draft");
        esc(&mut app); // -> Normal
        esc(&mut app); // rapid second Esc == Ctrl-C -> request cancel
        // The draft is dirty, so a discard confirmation appears first.
        assert!(matches!(app.overlay, Overlay::Confirm { .. }));
        press(&mut app, "d"); // discard (not keep as a draft)
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.notification.as_deref(), Some("changes discarded"));
        assert!(app.task("t0").unwrap().body.is_empty(), "comment not saved");
    }

    #[test]
    fn double_esc_cancels_the_edit_form_from_a_content_row() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        for _ in 0..4 {
            tab(&mut app); // title -> ... -> description (a content row)
        }
        esc(&mut app); // content row: Esc drops to Normal, form stays
        assert!(matches!(app.overlay, Overlay::Create(_)), "form stays open");
        esc(&mut app); // rapid second Esc cancels the whole edit
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.notification.as_deref(), Some("edit cancelled"));
    }

    #[test]
    fn declining_the_discard_confirm_returns_to_the_editor() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "foo");
        esc(&mut app);
        esc(&mut app); // dirty -> discard confirm
        assert!(matches!(app.overlay, Overlay::Confirm { .. }));
        press(&mut app, "n"); // decline -> back to the form, work intact
        match &app.overlay {
            Overlay::Create(f) => assert_eq!(f.title_text(), "foo", "draft preserved"),
            _ => panic!("expected the form to be restored"),
        }
    }

    #[test]
    fn clean_cancel_skips_the_confirm() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E"); // open edit, make no changes
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        );
        assert!(
            matches!(app.overlay, Overlay::None),
            "clean cancel is immediate"
        );
        assert_eq!(app.notification.as_deref(), Some("edit cancelled"));
    }

    // -- drafts (yaks-683f) ---------------------------------------------------

    /// Open the cancel prompt on a dirty form or comment: vim's double Esc.
    fn dismiss(app: &mut App) {
        esc(app);
        esc(app);
    }

    fn form(app: &App) -> &CreateForm {
        match &app.overlay {
            Overlay::Create(f) => f,
            _ => panic!("expected the form"),
        }
    }

    #[test]
    fn dismissing_a_dirty_form_asks_keep_discard_or_back() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "foo");
        dismiss(&mut app);
        let frame = draw(&app, 100, 14);
        assert!(
            frame.contains(
                "Unsaved changes: k keep draft (Enter) · d discard · Esc back to editing"
            ),
            "{frame}"
        );
        assert!(!frame.contains("Discard changes?"));
    }

    #[test]
    fn keeping_a_create_draft_restores_it_on_the_next_c() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "half a title");
        dismiss(&mut app);
        press(&mut app, "k");
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.notification.as_deref(), Some("draft saved"));
        assert!(app.all.iter().all(|t| t.title != "half a title"));
        press(&mut app, "c");
        assert_eq!(form(&app).title_text(), "half a title");
        assert!(form(&app).draft.is_some());
        let frame = draw(&app, 100, 20);
        assert!(
            frame.contains("New yak  draft (saved just now) · Ctrl-R original"),
            "{frame}"
        );
        assert_eq!(
            app.notification.as_deref(),
            Some("restored draft — Ctrl-R for original")
        );
    }

    #[test]
    fn enter_at_the_prompt_keeps_the_draft_too() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "x");
        dismiss(&mut app);
        enter(&mut app);
        press(&mut app, "c");
        assert_eq!(form(&app).title_text(), "x");
    }

    #[test]
    fn a_create_draft_belongs_to_its_parent() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "C"); // a child of t0
        press(&mut app, "kid");
        dismiss(&mut app);
        press(&mut app, "k");
        press(&mut app, "c"); // a root yak: not the child's draft
        assert_eq!(form(&app).title_text(), "");
        assert!(form(&app).draft.is_none());
    }

    #[test]
    fn keeping_an_edit_draft_restores_every_field() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        press(&mut app, "zzz"); // the title
        tab_to(&mut app, 1);
        arrow_right(&mut app); // type: bug
        tab_to(&mut app, 3);
        press(&mut app, "red, blue");
        dismiss(&mut app);
        press(&mut app, "k");
        assert_eq!(app.task("t0").unwrap().title, "solo", "nothing was saved");
        press(&mut app, "E");
        let f = form(&app);
        assert_eq!(f.title_text(), "zzzsolo");
        assert_eq!(f.tags_vec(), vec!["red".to_string(), "blue".to_string()]);
        assert_eq!(TYPE_CHOICES[f.kind_idx], "bug");
        assert!(f.draft.is_some());
    }

    #[test]
    fn discarding_deletes_the_draft() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        press(&mut app, "one");
        dismiss(&mut app);
        press(&mut app, "k"); // a draft exists...
        press(&mut app, "E");
        press(&mut app, "two");
        dismiss(&mut app);
        press(&mut app, "d"); // ...and discarding the restored form removes it
        assert_eq!(app.notification.as_deref(), Some("changes discarded"));
        press(&mut app, "E");
        assert!(form(&app).draft.is_none(), "no draft after a discard");
        assert_eq!(form(&app).title_text(), "solo");
    }

    #[test]
    fn esc_at_the_prompt_goes_back_and_writes_nothing() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "foo");
        dismiss(&mut app);
        esc(&mut app); // back to editing
        assert_eq!(form(&app).title_text(), "foo");
        // Nothing was kept: dismiss for real, discard, and `c` is blank.
        ctrl(&mut app, 'c'); // (an Esc here would pair with the one above)
        press(&mut app, "d");
        press(&mut app, "c");
        assert_eq!(form(&app).title_text(), "");
    }

    #[test]
    fn committing_the_form_clears_its_draft() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        press(&mut app, "zzz");
        dismiss(&mut app);
        press(&mut app, "k");
        press(&mut app, "E"); // restored
        assert!(form(&app).draft.is_some());
        ctrl_s(&mut app);
        assert_eq!(app.task("t0").unwrap().title, "zzzsolo");
        press(&mut app, "E");
        assert!(form(&app).draft.is_none(), "the commit spent the draft");
        assert_eq!(form(&app).title_text(), "zzzsolo");
    }

    #[test]
    fn creating_the_yak_clears_the_create_draft() {
        let (_dir, farm) = temp_farm(&[]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "new one");
        dismiss(&mut app);
        press(&mut app, "k");
        press(&mut app, "c");
        ctrl_s(&mut app);
        assert!(app.all.iter().any(|t| t.title == "new one"));
        press(&mut app, "c");
        assert!(form(&app).draft.is_none());
        assert_eq!(form(&app).title_text(), "");
    }

    #[test]
    fn ctrl_r_reverts_a_restored_form_to_the_yak() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        press(&mut app, "zzz");
        dismiss(&mut app);
        press(&mut app, "k");
        press(&mut app, "E");
        assert_eq!(form(&app).title_text(), "zzzsolo");
        ctrl(&mut app, 'r');
        assert_eq!(form(&app).title_text(), "solo");
        assert!(form(&app).draft.is_none());
        assert_eq!(app.notification.as_deref(), Some("draft reverted"));
        // The draft is gone for good: close clean and reopen.
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        );
        press(&mut app, "E");
        assert!(form(&app).draft.is_none());
    }

    #[test]
    fn a_draft_of_a_yak_that_changed_since_warns() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        press(&mut app, "zzz");
        dismiss(&mut app);
        press(&mut app, "k");
        // Someone else edits the yak meanwhile (its `updated` moves).
        app.farm
            .as_ref()
            .unwrap()
            .update(
                "t0",
                TaskEdit {
                    add_tags: vec!["other".into()],
                    ..Default::default()
                },
            )
            .unwrap();
        app.apply_write(crate::tui::refresh::Keep::Clamp);
        press(&mut app, "E");
        assert!(form(&app).draft.as_ref().unwrap().stale);
        let frame = draw(&app, 120, 20);
        assert!(
            frame.contains("yak changed since) · Ctrl-R original"),
            "{frame}"
        );
        // Still the draft's text, not the yak's.
        assert_eq!(form(&app).title_text(), "zzzsolo");
    }

    #[test]
    fn keeping_a_comment_draft_restores_it_on_the_next_m() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        press(&mut app, "half a thought");
        dismiss(&mut app);
        let frame = draw(&app, 100, 20);
        assert!(frame.contains("Unsaved changes: k keep draft"), "{frame}");
        press(&mut app, "k");
        assert!(
            app.task("t0").unwrap().body.is_empty(),
            "not saved as a note"
        );
        press(&mut app, "M");
        assert_eq!(block_text(&app), "half a thought");
        let frame = draw(&app, 100, 20);
        assert!(frame.contains("draft · saved just now"), "{frame}");
        // Ctrl-R empties it and drops the draft.
        ctrl(&mut app, 'r');
        assert_eq!(block_text(&app), "");
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        );
        press(&mut app, "M");
        assert_eq!(block_text(&app), "");
    }

    #[test]
    fn sending_a_comment_clears_its_draft() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        press(&mut app, "later");
        dismiss(&mut app);
        press(&mut app, "k");
        press(&mut app, "M");
        ctrl_s(&mut app);
        assert!(app.task("t0").unwrap().body.contains("later"));
        press(&mut app, "M");
        assert_eq!(block_text(&app), "", "the sent comment's draft is gone");
    }

    #[test]
    fn quitting_with_a_dirty_form_open_keeps_it() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "mid-sentence");
        app.flush_open_draft(); // what the event loop does as the app exits
        let (_dir2, farm2) = (&_dir, app.farm.take().unwrap());
        let mut again = App::with_farm(farm2).unwrap();
        press(&mut again, "c");
        assert_eq!(form(&again).title_text(), "mid-sentence");
    }

    #[test]
    fn a_clean_form_flushes_nothing_and_clears_an_old_draft() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        app.flush_open_draft();
        let mut again = App::with_farm(app.farm.take().unwrap()).unwrap();
        press(&mut again, "E");
        assert!(form(&again).draft.is_none());
    }

    #[test]
    fn colon_q_bang_deletes_a_kept_draft() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        press(&mut app, "one");
        dismiss(&mut app);
        press(&mut app, "k");
        press(&mut app, "M"); // restored
        esc(&mut app);
        press(&mut app, ":q!");
        enter(&mut app);
        press(&mut app, "M");
        assert_eq!(block_text(&app), "");
    }

    #[test]
    fn colon_wq_commits_the_comment() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        press(&mut app, "a note");
        esc(&mut app); // Normal
        press(&mut app, ":wq"); // open cmdline + type
        enter(&mut app); // run
        assert!(matches!(app.overlay, Overlay::None));
        assert!(app.task("t0").unwrap().body.contains("a note"));
    }

    #[test]
    fn colon_q_bang_discards_the_comment() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        press(&mut app, "draft");
        esc(&mut app); // Normal
        press(&mut app, ":q!"); // force-quit, no discard confirm
        enter(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        assert!(app.task("t0").unwrap().body.is_empty());
    }

    #[test]
    fn colon_w_saves_the_create_form() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "new yak");
        for _ in 0..HEADER_ROWS {
            tab(&mut app); // -> description block (empty -> Insert)
        }
        press(&mut app, "hello");
        esc(&mut app); // Normal
        press(&mut app, ":w");
        enter(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        let id = app.selected_id().unwrap();
        assert_eq!(app.task(&id).unwrap().body, "hello");
    }

    #[test]
    fn colon_unknown_command_notifies_and_stays_open() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "M");
        esc(&mut app); // empty comment -> Normal
        press(&mut app, ":nope");
        enter(&mut app);
        assert!(
            matches!(app.overlay, Overlay::BlockEdit(_)),
            "editor stays open"
        );
        assert_eq!(app.notification.as_deref(), Some("unknown command: :nope"));
    }

    fn with_deps(id: &str, status: Status, deps: &[&str]) -> Task {
        let mut t = task(id, id, status, 3, None);
        t.depends_on = deps.iter().map(|s| s.to_string()).collect();
        t
    }

    #[test]
    fn dep_add_via_picker() {
        let (_dir, farm) = temp_farm(&[
            task("t0", "t0", Status::Hairy, 3, None),
            task("t1", "t1", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        assert_eq!(app.selected_id().as_deref(), Some("t0"));
        press(&mut app, "D"); // open picker (t0 excluded)
        enter(&mut app); // pick first candidate (t1)
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.task("t0").unwrap().depends_on, vec!["t1".to_string()]);
        assert_eq!(app.notification.as_deref(), Some("t0 depends on t1"));
    }

    #[test]
    fn dep_cycle_target_is_excluded() {
        // t1 already depends on t0, so t0 -> t1 would cycle: t1 is not offered.
        let (_dir, farm) = temp_farm(&[
            task("t0", "t0", Status::Hairy, 3, None),
            with_deps("t1", Status::Hairy, &["t0"]),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        assert_eq!(app.selected_id().as_deref(), Some("t0"));
        press(&mut app, "D");
        enter(&mut app); // no candidates -> nothing selected
        assert!(app.task("t0").unwrap().depends_on.is_empty());
        assert_eq!(app.notification.as_deref(), Some("nothing selected"));
    }

    #[test]
    fn reparent_via_picker() {
        let (_dir, farm) = temp_farm(&[
            task("p0", "p0", Status::Hairy, 3, None),
            task("t0", "t0", Status::Hairy, 3, None),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "j"); // move to t0
        assert_eq!(app.selected_id().as_deref(), Some("t0"));
        press(&mut app, "R");
        enter(&mut app); // pick first candidate (p0)
        assert_eq!(app.task("t0").unwrap().parent.as_deref(), Some("p0"));
        assert_eq!(app.notification.as_deref(), Some("t0 reparented under p0"));
    }

    #[test]
    fn reparent_clear_to_root() {
        let (_dir, farm) = temp_farm(&[
            task("p0", "p0", Status::Hairy, 3, None),
            task("c0", "c0", Status::Hairy, 3, Some("p0")),
        ]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "j"); // move to c0 (child of p0)
        assert_eq!(app.selected_id().as_deref(), Some("c0"));
        press(&mut app, "R"); // p0 excluded (current parent); only clear-parent row
        enter(&mut app);
        assert!(app.task("c0").unwrap().parent.is_none());
        assert_eq!(app.notification.as_deref(), Some("c0 moved to top level"));
    }

    #[test]
    fn create_form_source_is_saved() {
        // yaks-b0b4: the Source row lands in the new yak's `source:`.
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "c");
        press(&mut app, "linked");
        for _ in 0..4 {
            tab(&mut app);
        }
        press(&mut app, "https://example.com/X-1");
        ctrl_s(&mut app);
        let id = app.selected_id().unwrap();
        let t = app.task(&id).unwrap();
        assert_eq!(t.title, "linked");
        assert_eq!(t.source.as_deref(), Some("https://example.com/X-1"));
    }

    #[test]
    fn edit_form_source_set_and_clear() {
        // yaks-b0b4: E seeds the Source row from `source:`; editing replaces it
        // and emptying it clears the field.
        let mut t0 = task("t0", "solo", Status::Hairy, 3, None);
        t0.source = Some("https://old.example/1".into());
        let (_dir, farm) = temp_farm(&[t0]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "E");
        for _ in 0..4 {
            tab(&mut app);
        }
        match &app.overlay {
            Overlay::Create(f) => assert_eq!(f.source_text(), "https://old.example/1"),
            _ => panic!("expected edit form"),
        }
        handle_key(&mut app, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        for _ in 0.."https://old.example/1".len() {
            handle_key(
                &mut app,
                KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
            );
        }
        press(&mut app, "https://new.example/2");
        ctrl_s(&mut app);
        assert_eq!(
            app.task("t0").unwrap().source.as_deref(),
            Some("https://new.example/2")
        );
        // Clear it.
        press(&mut app, "E");
        for _ in 0..4 {
            tab(&mut app);
        }
        handle_key(&mut app, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        for _ in 0.."https://new.example/2".len() {
            handle_key(
                &mut app,
                KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
            );
        }
        ctrl_s(&mut app);
        assert!(app.task("t0").unwrap().source.is_none());
    }

    /// yaks-ce5e: `a` on a yak awaiting a human opens the multi-line comment
    /// editor; a multi-line answer saved with Ctrl-S hands the yak to an agent
    /// and lands whole as the note (not as a plain comment).
    #[test]
    fn answer_editor_saves_a_multi_line_answer() {
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        t.needs = Some("human".into());
        let (_dir, farm) = temp_farm(&[t]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "a");
        match &app.overlay {
            Overlay::BlockEdit(be) => {
                assert!(matches!(be.editor.action, EditAction::Answer(_)))
            }
            _ => panic!("expected the answer editor"),
        }
        press(&mut app, "Use the cache.");
        enter(&mut app);
        press(&mut app, "Second line.");
        assert!(
            matches!(app.overlay, Overlay::BlockEdit(_)),
            "Enter is a newline"
        );
        ctrl_s(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        let t = app.task("t0").unwrap();
        assert_eq!(t.needs.as_deref(), Some("agent"));
        assert!(
            t.body.contains("Use the cache.\nSecond line."),
            "{}",
            t.body
        );
        assert_eq!(
            app.notification.as_deref(),
            Some("answered t0: needs agent (awaiting pickup)")
        );
    }

    /// yaks-b75b: `a` on a yak not awaiting a human opens the request editor;
    /// a multi-line request saved with Ctrl-S sets `needs: agent` and lands
    /// whole in a `requested: needs agent` note.
    #[test]
    fn request_editor_saves_a_multi_line_request() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "a");
        match &app.overlay {
            Overlay::BlockEdit(be) => {
                assert!(matches!(be.editor.action, EditAction::Request(_)))
            }
            _ => panic!("expected the request editor"),
        }
        press(&mut app, "Tidy the body.");
        enter(&mut app);
        press(&mut app, "Then summarize.");
        ctrl_s(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        let t = app.task("t0").unwrap();
        assert_eq!(t.needs.as_deref(), Some("agent"));
        assert!(
            t.body
                .contains("requested: needs agent\n\nTidy the body.\nThen summarize."),
            "{}",
            t.body
        );
        assert_eq!(
            app.notification.as_deref(),
            Some("requested t0: needs agent (awaiting pickup)")
        );
    }

    /// yaks-ce5e / yaks-b75b: the ask editor (now `Q`) is multi-line too;
    /// Ctrl-S sets `needs: human` and records the whole question in the ask
    /// note.
    #[test]
    fn ask_editor_saves_a_multi_line_question() {
        let (_dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let mut app = App::with_farm(farm).unwrap();
        press(&mut app, "Q");
        match &app.overlay {
            Overlay::BlockEdit(be) => assert!(matches!(be.editor.action, EditAction::Ask(_))),
            _ => panic!("expected the ask editor"),
        }
        press(&mut app, "Which cache?");
        enter(&mut app);
        press(&mut app, "- the disk one");
        ctrl_s(&mut app);
        assert!(matches!(app.overlay, Overlay::None));
        let t = app.task("t0").unwrap();
        assert_eq!(t.needs.as_deref(), Some("human"));
        assert!(
            t.body.contains("Which cache?\n- the disk one"),
            "{}",
            t.body
        );
    }

    /// An empty answer still answers (no note), as the one-line prompt did;
    /// cancelling an empty editor changes nothing.
    #[test]
    fn answer_editor_empty_save_and_cancel() {
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        t.needs = Some("human".into());
        let (_dir, farm) = temp_farm(&[t]);
        let mut app = App::with_farm(farm).unwrap();
        let before = app.task("t0").unwrap().body.clone();
        press(&mut app, "a");
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        );
        assert!(
            matches!(app.overlay, Overlay::None),
            "empty cancel: no confirm"
        );
        assert_eq!(app.task("t0").unwrap().needs.as_deref(), Some("human"));
        press(&mut app, "a");
        ctrl_s(&mut app);
        let t = app.task("t0").unwrap();
        assert_eq!(t.needs.as_deref(), Some("agent"));
        assert_eq!(t.body, before, "no note for an empty answer");
    }
}

// -- ephemeral status line placement ----------------------------------

#[test]
fn status_notification_drops_below_tabs_when_it_would_overlap() {
    // The ephemeral yellow status line lives right-aligned on the tab row,
    // but must not scribble over the tabs. At a narrow width it can't fit
    // beside them, so it drops to the blank gap row directly below the tabs;
    // at a wide width it stays inline on the tab row. This is a pure
    // render-time decision, so the same App re-lays-out on width alone.
    const NOTE: &str = "quarterly-planning";
    let mut app = sample();
    app.notification = Some("saved view: quarterly-planning".into());

    // Narrow: no room beside the tabs -> dropped to the gap row (row 1).
    let narrow = draw(&app, 90, 8);
    let nlines: Vec<&str> = narrow.lines().collect();
    assert!(
        !nlines[0].contains(NOTE),
        "narrow: the tab row must not carry the notification\n{narrow}"
    );
    assert!(
        nlines[1].contains(NOTE),
        "narrow: the notification drops to the blank row below the tabs\n{narrow}"
    );
    insta::assert_snapshot!("status_notification_below_tabs_narrow", narrow);

    // Wide: fits beside the tabs -> stays inline on the tab row (row 0),
    // leaving the gap row blank.
    let wide = draw(&app, 160, 8);
    let wlines: Vec<&str> = wide.lines().collect();
    assert!(
        wlines[0].contains(NOTE),
        "wide: the notification stays inline on the tab row\n{wide}"
    );
    assert!(
        !wlines[1].contains(NOTE),
        "wide: the gap row below the tabs stays blank\n{wide}"
    );
    insta::assert_snapshot!("status_notification_inline_wide", wide);
}

#[test]
fn list_scroll_up_moves_viewport_minimally() {
    // yaks-9009: scrolling up from the bottom must not re-pin the cursor to
    // the bottom edge each frame; the viewport stays put until the cursor
    // reaches its top edge, then scrolls one row at a time.
    let tasks: Vec<Task> = (0..30)
        .map(|i| {
            task(
                &format!("t{i:02}"),
                &format!("task {i:02}"),
                Status::Hairy,
                3,
                None,
            )
        })
        .collect();
    let mut app = App::new(tasks);
    let (w, h) = (60, 16);
    // Like the live loop, render after every key so the offset carries over.
    handle_key(&mut app, key('G'));
    let bottom = draw(&app, w, h);
    assert!(bottom.contains("task 29"));
    let top_of_viewport = app.list_offset.get();
    handle_key(&mut app, key('k'));
    draw(&app, w, h);
    handle_key(&mut app, key('k'));
    let after = draw(&app, w, h);
    // Moving up within the viewport doesn't scroll it at all.
    assert_eq!(app.list_offset.get(), top_of_viewport);
    assert!(
        after.contains("task 29"),
        "bottom row still visible:\n{after}"
    );
    insta::assert_snapshot!(after);
    // Walk up past the viewport's top edge: it scrolls by exactly one row per
    // step, keeping the cursor on the top row (not the bottom).
    for _ in 0..(app.cursor - top_of_viewport + 1) {
        handle_key(&mut app, key('k'));
        draw(&app, w, h);
    }
    assert_eq!(app.list_offset.get(), top_of_viewport - 1);
    assert_eq!(app.cursor, app.list_offset.get());
}

#[test]
fn hash_opens_goto_picker_and_enter_jumps_to_detail() {
    // `#` opens the fuzzy picker over every yak and document; typing an id and
    // Enter jumps to its detail — across views — and records o/i history (yaks-63f3).
    let mut app = sample(); // Hairy view, cursor on a0; b0 is Shaving
    handle_key(&mut app, key('#'));
    assert!(matches!(&app.overlay, Overlay::Fuzzy(fp) if fp.label == "Go to"));
    press(&mut app, "b0");
    insta::assert_snapshot!("goto_picker_with_id_typed", draw(&app, 72, 14));
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_id().as_deref(), Some("b0"));
    assert_eq!(app.notification.as_deref(), Some("→ b0"));
    insta::assert_snapshot!("goto_jumped_to_detail", draw(&app, 72, 14));
    // `o` comes back to where we jumped from.
    handle_key(&mut app, key('o'));
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
}

#[test]
fn hash_from_detail_pane_matches_title_too() {
    let mut app = sample();
    enter_key(&mut app); // detail on a0
    handle_key(&mut app, key('#'));
    press(&mut app, "child a1");
    enter_key(&mut app);
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
}

fn set_goto_doks(app: &mut App) {
    use crate::tui::doks_tab::{DocGroup, DoksEntry};
    let entry = |path: &str, title: &str, group| DoksEntry {
        path: path.into(),
        title: title.into(),
        kind: "note".into(),
        tags: vec![],
        group,
        text: String::new(),
    };
    app.set_doks_entries(vec![
        entry("doks/design/layout.md", "Layout design", DocGroup::Dok),
        entry("doks/research/a0-notes.md", "Notes", DocGroup::Dok),
        entry("sources/2026-01-01-abcd.md", "A paper", DocGroup::Source),
        entry(
            "sessions/2026/01/02-x.md",
            "Session on layout",
            DocGroup::Session,
        ),
    ]);
}

fn goto_rows(app: &App) -> Vec<(crate::tui::fuzzy::PickKind, String)> {
    let Overlay::Fuzzy(fp) = &app.overlay else {
        panic!("expected the picker")
    };
    crate::tui::fuzzy::candidates(app, fp)
        .iter()
        .map(|c| (c.kind, c.key.to_string()))
        .collect()
}

#[test]
fn hash_finds_a_dok_a_source_and_a_session_by_title_and_path() {
    use crate::tui::fuzzy::PickKind::*;
    let mut app = sample();
    set_goto_doks(&mut app);
    handle_key(&mut app, key('#'));
    // Title match across kinds: a dok and a session mention "layout".
    press(&mut app, "layout");
    assert_eq!(
        goto_rows(&app),
        vec![
            (Dok, "doks/design/layout.md".to_string()),
            (Session, "sessions/2026/01/02-x.md".to_string()),
        ]
    );
    // A path prefix (`doks/`) ranks before a path substring and a title match.
    let mut app = sample();
    set_goto_doks(&mut app);
    handle_key(&mut app, key('#'));
    press(&mut app, "sources/");
    assert_eq!(
        goto_rows(&app),
        vec![(Source, "sources/2026-01-01-abcd.md".to_string())]
    );
}

#[test]
fn hash_ranks_id_prefix_then_substring_then_title_across_kinds() {
    use crate::tui::fuzzy::PickKind::*;
    // The yak `a0` is an id prefix; the dok `a0-notes` holds `a0` in its path
    // (substring); a title match comes last.
    let mut app = sample();
    set_goto_doks(&mut app);
    handle_key(&mut app, key('#'));
    press(&mut app, "a0");
    let rows = goto_rows(&app);
    assert_eq!(rows[0], (Yak, "a0".to_string()));
    assert_eq!(rows[1], (Dok, "doks/research/a0-notes.md".to_string()));
}

#[test]
fn hash_enter_on_a_dok_opens_it_in_the_viewer_and_o_comes_back() {
    let (_dir, farm) = temp_farm(&[
        task("a0", "Root A", Status::Hairy, 2, None),
        task("l1", "Layout of the board", Status::Hairy, 3, None),
    ]);
    std::fs::create_dir_all(farm.root().join("doks")).unwrap();
    std::fs::write(
        farm.root().join("doks/layout.md"),
        "---\ntitle: Layout design\nkind: note\n---\n\nbody text\n",
    )
    .unwrap();
    let mut app = App::with_farm(farm).unwrap();
    handle_key(&mut app, key('#'));
    press(&mut app, "layout");
    insta::assert_snapshot!("goto_picker_yak_and_dok_rows", draw(&app, 72, 14));
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert!(
        app.attach()
            .is_some_and(|v| v.path.ends_with("doks/layout.md")),
        "the dok opens in the viewer"
    );
    handle_key(&mut app, key('o'));
    assert!(app.attach().is_none());
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
}

/// A farm for the `#` picker's files: yak `a0` with an attachment and an
/// attached directory, a dok with a sibling directory, a source and a
/// session note without any.
fn goto_files_app() -> (PathBuf, App) {
    let (dir, farm) = temp_farm(&[
        task("a0", "Root A", Status::Hairy, 2, None),
        task("b0", "Other", Status::Hairy, 3, None),
    ]);
    let put = |rel: &str, data: &str| {
        let p = farm.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    };
    let a0 = crate::store::yak_rel_dir("a0");
    put(
        &format!("{a0}/sketch notes.md"),
        "# sketch\n\nthe sketch body\n",
    );
    put(&format!("{a0}/proj/main.rs"), "fn main() {}\n");
    put(
        "doks/layout.md",
        "---\ntitle: Layout design\nkind: note\n---\n\nbody text\n",
    );
    put("doks/layout/diagram.txt", "a diagram\n");
    let app = App::with_farm(farm).unwrap();
    (dir, app)
}

#[test]
fn hash_lists_attachments_directories_and_sheds_with_their_kind() {
    use crate::tui::fuzzy::PickKind::*;
    let (_dir, mut app) = goto_files_app();
    app.apply_sheds_snapshot(crate::tui::sheds_tab::fixture::snapshot());
    handle_key(&mut app, key('#'));
    press(&mut app, "sketch");
    let a0 = crate::store::yak_rel_dir("a0");
    assert_eq!(
        goto_rows(&app),
        vec![(Attachment, "a0/sketch notes.md".to_string())]
    );
    for typed in ["a0/proj", "layout/diag", "tex-1"] {
        let mut app2 = goto_files_app().1;
        app2.apply_sheds_snapshot(crate::tui::sheds_tab::fixture::snapshot());
        handle_key(&mut app2, key('#'));
        press(&mut app2, typed);
        let first = goto_rows(&app2).remove(0);
        let want = match typed {
            "a0/proj" => (Directory, "a0/proj/".to_string()),
            "layout/diag" => (Attachment, "doks/layout/diagram.txt".to_string()),
            _ => (Shed, "tex-1".to_string()),
        };
        assert_eq!(first, want, "{typed}");
    }
    let _ = a0;
    let shown = draw(&app, 100, 14);
    assert!(shown.contains("attach"), "{shown}");
}

#[test]
fn hash_enter_on_an_attachment_opens_it_and_o_comes_back() {
    let (_dir, mut app) = goto_files_app();
    handle_key(&mut app, key('#'));
    press(&mut app, "a0/sketch");
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert!(
        app.attach()
            .is_some_and(|v| v.target.ends_with("sketch%20notes.md")),
        "the attachment opens in the viewer: {:?}",
        app.notification
    );
    handle_key(&mut app, key('o'));
    assert!(app.doc.is_none());
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
}

#[test]
fn hash_enter_on_a_directory_opens_the_directory_view_and_o_comes_back() {
    let (_dir, mut app) = goto_files_app();
    // A yak's attachment directory, and a directory inside it.
    handle_key(&mut app, key('#'));
    press(&mut app, "a0/proj");
    enter_key(&mut app);
    let d = app.dir().expect("the directory view");
    assert!(d.rel.ends_with("a0/proj"), "{}", d.rel);
    handle_key(&mut app, key('o'));
    assert!(app.doc.is_none());
    // A dok's sibling directory.
    handle_key(&mut app, key('#'));
    press(&mut app, "doks/layout/");
    let first = goto_rows(&app).remove(0);
    assert_eq!(
        first,
        (
            crate::tui::fuzzy::PickKind::Directory,
            "doks/layout/".to_string()
        )
    );
    enter_key(&mut app);
    assert_eq!(app.dir().expect("the directory view").rel, "doks/layout");
    handle_key(&mut app, key('o'));
    assert!(app.doc.is_none());
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
}

#[test]
fn hash_enter_on_a_shed_shows_it_in_the_sheds_tab_and_o_comes_back() {
    let (_dir, mut app) = goto_files_app();
    // A shed lists only when a yak of this farm is under it (yaks-9c3e).
    let mut snap = crate::tui::sheds_tab::fixture::snapshot();
    snap.report.sheds[1].touched[0].id = "a0".into();
    app.apply_sheds_snapshot(snap);
    let before = app.active_view().key.clone();
    assert_ne!(before, crate::views::SHEDS_KEY);
    handle_key(&mut app, key('#'));
    press(&mut app, "walk-1");
    assert_eq!(
        goto_rows(&app)[0],
        (crate::tui::fuzzy::PickKind::Shed, "walk-1".to_string())
    );
    enter_key(&mut app);
    assert_eq!(app.active_view().key, crate::views::SHEDS_KEY);
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_shed().map(|s| s.name.as_str()), Some("walk-1"));
    handle_key(&mut app, key('o'));
    assert_eq!(app.active_view().key, before);
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
}

#[test]
fn only_the_goto_picker_offers_files_and_sheds() {
    let (_dir, mut app) = goto_files_app();
    app.apply_sheds_snapshot(crate::tui::sheds_tab::fixture::snapshot());
    for k in ['D', 'R'] {
        handle_key(&mut app, key(k));
        let rows = goto_rows(&app);
        assert!(
            rows.iter()
                .all(|(kind, _)| *kind == crate::tui::fuzzy::PickKind::Yak),
            "{k}"
        );
        esc_key(&mut app);
        esc_key(&mut app);
    }
    // Link completion offers documents, never attachments or sheds.
    open_body_editor(&mut app);
    typ(&mut app, "see /doks/");
    tab(&mut app);
    assert!(
        goto_rows(&app).iter().all(|(kind, _)| matches!(
            kind,
            crate::tui::fuzzy::PickKind::Dok
                | crate::tui::fuzzy::PickKind::Source
                | crate::tui::fuzzy::PickKind::Session
        )),
        "{:?}",
        goto_rows(&app)
    );
}

#[test]
fn the_picker_ranks_once_per_query_not_per_frame() {
    let (_dir, mut app) = goto_files_app();
    handle_key(&mut app, key('#'));
    let before = crate::tui::fuzzy::rankings();
    press(&mut app, "sk");
    let rows = |app: &App| {
        let Overlay::Fuzzy(fp) = &app.overlay else {
            panic!("the picker")
        };
        crate::tui::fuzzy::candidates(app, fp)
            .iter()
            .map(|c| c.key.to_string())
            .collect::<Vec<_>>()
    };
    let first = rows(&app);
    draw(&app, 100, 14);
    draw(&app, 100, 14);
    assert_eq!(first, rows(&app));
    assert_eq!(
        crate::tui::fuzzy::rankings(),
        before + 1,
        "three reads and two frames, one ranking"
    );
    press(&mut app, "e");
    rows(&app);
    assert_eq!(
        crate::tui::fuzzy::rankings(),
        before + 2,
        "a keystroke ranks again"
    );
}

#[test]
fn dependency_and_reparent_pickers_offer_only_yaks() {
    for k in ['D', 'R'] {
        let mut app = sample();
        set_goto_doks(&mut app);
        handle_key(&mut app, key(k));
        let rows = goto_rows(&app);
        assert!(!rows.is_empty(), "{k}: yak rows");
        assert!(
            rows.iter()
                .all(|(kind, _)| *kind == crate::tui::fuzzy::PickKind::Yak),
            "{k}: only yaks"
        );
    }
}

#[test]
fn b_opens_references_picker_over_incoming_yaks_and_enter_goes() {
    // `B` lists only the yaks that point at the selected one, each tagged with
    // how: a0's children a1 and a2 (a2 also depends on it); a1 is mentioned in
    // a0's body and a note of b0's.
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "follow [a1](a1) then [a2](a2)".into();
    let mut a2 = task("a2", "Child A2", Status::Hairy, 3, Some("a0"));
    a2.depends_on = vec!["a0".into()];
    let mut b0 = task("b0", "Unrelated B", Status::Hairy, 3, None);
    b0.body = "desc\n\n---\n▸ 2026-01-02T00:00:00Z [ann]\n\nsee [a1](a1), not a10".into();
    let mut app = App::new(vec![
        a0,
        task("a1", "Child A1", Status::Hairy, 3, Some("a0")),
        a2,
        b0,
    ]);
    handle_key(&mut app, key('B')); // cursor on a0
    let Overlay::Fuzzy(fp) = &app.overlay else {
        panic!("B must open the fuzzy picker")
    };
    assert_eq!(fp.label, "References to a0");
    let rows: Vec<(String, String)> = crate::tui::fuzzy::candidates(&app, fp)
        .iter()
        .map(|c| (c.key.to_string(), fp.only.as_ref().unwrap()[c.key].clone()))
        .collect();
    let s = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(rows, vec![s("a1", "child"), s("a2", "child, depends")]);
    esc_key(&mut app); // query to Normal
    esc_key(&mut app); // close
    assert!(matches!(app.overlay, Overlay::None));

    // From a1: mentioned by a0's description and by b0's note.
    app.goto_task("a1");
    handle_key(&mut app, key('B'));
    insta::assert_snapshot!("backrefs_picker", draw(&app, 72, 14));
    let Overlay::Fuzzy(fp) = &app.overlay else {
        panic!("B must open the fuzzy picker from detail")
    };
    let ids: Vec<&str> = crate::tui::fuzzy::candidates(&app, fp)
        .iter()
        .map(|c| c.key)
        .collect();
    assert_eq!(ids, vec!["a0", "b0"]);
    press(&mut app, "b0");
    enter_key(&mut app);
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_id().as_deref(), Some("b0"));
}

/// A farm where yak `a0` is linked from a dok (line 3), from a session note
/// (one of `a0`'s notes) and by yak `b0`, and the dok `doks/layout.md` is
/// linked from `a0`'s description and from the session note.
fn backrefs_farm() -> (PathBuf, App) {
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "see [the layout](/doks/layout.md)".into();
    let mut b0 = task("b0", "Other B", Status::Hairy, 3, None);
    b0.body = "needs a0".into();
    let (dir, farm) = temp_farm(&[a0, b0]);
    let put = |rel: &str, data: &str| {
        let p = farm.root().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    };
    put(
        "doks/layout.md",
        "---\ntitle: Layout design\nkind: note\n---\n\nintro\n\nthe root is [a0](a0)\n",
    );
    put(
        "sessions/2026/01/02-x.md",
        "---\ntitle: Session on layout\n---\n\nWorked on [that note](a0#2026-01-02T00:00:00Z).\n\nAnd [the layout](/doks/layout.md).\n",
    );
    (dir, App::with_farm(farm).unwrap())
}

/// The open picker's rows as `(key, tag)`.
fn backref_rows(app: &App) -> Vec<(String, String)> {
    let Overlay::Fuzzy(fp) = &app.overlay else {
        panic!("expected the picker")
    };
    crate::tui::fuzzy::candidates(app, fp)
        .iter()
        .map(|c| (c.key.to_string(), fp.only.as_ref().unwrap()[c.key].clone()))
        .collect()
}

#[test]
fn b_on_a_yak_also_lists_the_doks_and_session_notes_that_link_it() {
    let (_dir, mut app) = backrefs_farm();
    handle_key(&mut app, key('B')); // cursor on a0
    let s = |a: &str, b: &str| (a.to_string(), b.to_string());
    let mut rows = backref_rows(&app);
    rows.sort();
    assert_eq!(
        rows,
        vec![
            s("b0", "body:L1"),
            s("doks/layout.md", "L3"),
            s("sessions/2026/01/02-x.md", "note:2026-01-02T00:00:00Z"),
        ]
    );
    insta::assert_snapshot!("backrefs_picker_yak_with_documents", draw(&app, 100, 14));
    // Enter on a document row opens it in the viewer.
    press(&mut app, "sessions");
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert!(
        app.attach()
            .is_some_and(|v| v.target == "sessions/2026/01/02-x.md"),
        "the session note opens in the viewer"
    );
}

#[test]
fn b_on_a_dok_row_lists_the_yaks_and_documents_that_link_it() {
    let (_dir, mut app) = backrefs_farm();
    let docs = app
        .views
        .iter()
        .position(|v| v.key == crate::views::DOKS_KEY)
        .unwrap();
    app.set_view(docs);
    cursor_to_doc(&mut app, "doks/layout.md");
    handle_key(&mut app, key('B'));
    let Overlay::Fuzzy(fp) = &app.overlay else {
        panic!("B must open the picker on a dok row")
    };
    assert_eq!(fp.label, "References to doks/layout.md");
    let s = |a: &str, b: &str| (a.to_string(), b.to_string());
    let mut rows = backref_rows(&app);
    rows.sort();
    assert_eq!(
        rows,
        vec![s("a0", "L1"), s("sessions/2026/01/02-x.md", "L3")]
    );
    // Enter on a yak row goes to the yak, as `#` does.
    press(&mut app, "a0");
    enter_key(&mut app);
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
}

#[test]
fn b_in_the_viewer_lists_what_links_the_open_dok_and_enter_opens_a_document() {
    let (_dir, mut app) = backrefs_farm();
    app.open_farm_doc("doks/layout.md", None, None);
    assert!(app.attach().is_some());
    handle_key(&mut app, key('B'));
    insta::assert_snapshot!("backrefs_picker_from_viewer", draw(&app, 100, 14));
    let s = |a: &str, b: &str| (a.to_string(), b.to_string());
    let mut rows = backref_rows(&app);
    rows.sort();
    assert_eq!(
        rows,
        vec![s("a0", "L1"), s("sessions/2026/01/02-x.md", "L3")]
    );
    press(&mut app, "sessions");
    enter_key(&mut app);
    assert!(
        app.attach()
            .is_some_and(|v| v.target == "sessions/2026/01/02-x.md"),
        "Enter opens the session note in the viewer"
    );
}

#[test]
fn b_with_no_incoming_references_says_so() {
    let mut app = sample();
    handle_key(&mut app, key('j')); // a1: nothing points at it
    handle_key(&mut app, key('B'));
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.notification.as_deref(), Some("nothing refers to a1"));
}

#[test]
fn goto_lands_even_when_an_ad_hoc_search_hides_the_target() {
    // The jump switches to the target's status view (resetting the live
    // filter to that view's spec), so a search that hid it doesn't block it.
    let mut app = sample();
    app.filter.search = Some("no such yak".into());
    handle_key(&mut app, key('#'));
    press(&mut app, "a1");
    enter_key(&mut app);
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
}

#[test]
fn main_split_clamps_detail_width_and_goes_modal_when_narrow() {
    let at = |w: u16| {
        let (l, r) = main_split(ratatui::layout::Rect::new(0, 2, w, 10));
        assert_eq!(l.width + r.width, w, "split must cover the area at {w}");
        assert_eq!(r.x, l.width, "pane starts where the list ends at {w}");
        (l.width, r.width)
    };
    // Narrowest split: the list just reaches LIST_MIN_WIDTH beside a 66% pane.
    assert_eq!(at(140), (LIST_MIN_WIDTH, 92));
    // Clamped at the max: extra width goes to the list.
    assert_eq!(at(200), (200 - DETAIL_MAX_WIDTH, DETAIL_MAX_WIDTH));
    assert_eq!(at(220), (220 - DETAIL_MAX_WIDTH, DETAIL_MAX_WIDTH));
    // Below that the list would be starved: the pane covers everything (modal).
    assert_eq!(at(139), (0, 139));
    assert_eq!(at(80), (0, 80));
    assert_eq!(at(40), (0, 40));
}

#[test]
fn modal_detail_shows_back_affordance_only_when_covering_the_list() {
    let mut app = sample();
    enter_key(&mut app);
    assert_eq!(app.focus, Focus::Detail);
    let wide = draw(&app, 160, 12);
    assert!(
        !wide.contains('\u{25c2}'),
        "split view has no chevron:\n{wide}"
    );
    let narrow = draw(&app, 60, 12);
    let row = narrow.lines().nth(2).unwrap();
    assert!(
        row.starts_with('\u{25c2}'),
        "modal pane tips its divider with a chevron:\n{narrow}"
    );
    // At 220 cols the pane stops at DETAIL_MAX_WIDTH; its divider sits at the
    // list/pane boundary.
    let huge = draw(&app, 220, 12);
    let row = huge.lines().nth(3).unwrap();
    let col = row.chars().position(|c| c == '\u{2502}').unwrap();
    assert_eq!(
        col as u16,
        220 - DETAIL_MAX_WIDTH,
        "divider column:\n{huge}"
    );
}

/// yaks-ce5e: the ask/answer editors (the multi-line comment editor) name
/// their verb in the header and say what Ctrl-S does, so the two stay
/// distinguishable now that they share `M`'s affordance.
#[test]
fn ask_and_answer_editors_name_the_verb_and_the_save() {
    let mut app = sample();
    app.open_ask();
    press(&mut app, "hello");
    let out = draw(&app, 120, 14);
    assert!(out.contains("▸ Ask a0 · you · now"), "ask header\n{out}");
    assert!(out.contains("Ctrl-S ask (needs: human)"), "ask hint\n{out}");
    assert!(out.contains("hello"), "typed text\n{out}");
    let mut app = sample();
    app.open_needs_edit(NeedsVerb::Answer);
    press(&mut app, "hello");
    let out = draw(&app, 120, 14);
    assert!(
        out.contains("▸ Answer a0 · you · now"),
        "answer header\n{out}"
    );
    assert!(
        out.contains("Ctrl-S answer (needs: agent)"),
        "answer hint\n{out}"
    );
    let mut app = sample();
    app.open_answer_or_request();
    press(&mut app, "hello");
    let out = draw(&app, 120, 14);
    assert!(
        out.contains("▸ Request a0 · you · now"),
        "request header\n{out}"
    );
    assert!(
        out.contains("Ctrl-S request (needs: agent)"),
        "request hint\n{out}"
    );
}

/// yaks-b75b: the open request editor (`a` on a plain yak), with a multi-line
/// request typed.
#[test]
fn request_editor_open() {
    let mut t = task("t0", "Messy notes", Status::Hairy, 3, None);
    t.body = "Decision: one\nEvidence: two".into();
    let mut app = App::new(vec![t]);
    app.detail_page = 17;
    handle_key(&mut app, key('a'));
    press(&mut app, "Tidy the body for CommonMark.");
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    press(&mut app, "Keep the decisions as a list.");
    insta::assert_snapshot!(draw(&app, 100, 20));
}

/// yaks-ce5e: the open answer editor, with a multi-line answer typed.
#[test]
fn answer_editor_open() {
    let mut t = task("t0", "Pick a cache", Status::Hairy, 3, None);
    t.needs = Some("human".into());
    t.body = "Which cache should the index use?".into();
    let mut app = App::new(vec![t]);
    app.detail_page = 17;
    app.open_answer_or_request();
    press(&mut app, "The disk one.");
    handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    press(&mut app, "It survives restarts.");
    insta::assert_snapshot!(draw(&app, 100, 20));
}

/// yaks-2d17: a header field that soft-wraps in the detail pane must style its
/// continuation row as value text, not with the field-label colour in the
/// columns where the label sat on the first row.
#[test]
fn wrapped_detail_field_continuation_is_not_label_coloured() {
    let long = "E1: Jev-as-grouper probe per-candidate role Choice composition evaluate \
                on Burrito drops standalone Stage-A kind Gemini deferred";
    let mut app = App::new(vec![task("t0", long, Status::Hairy, 3, None)]);
    enter_key(&mut app); // focus the detail pane
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 20)).unwrap();
    // Draw twice: the first frame records the pane width the wrap uses.
    term.draw(|f| render(&app, f)).unwrap();
    term.draw(|f| render(&app, f)).unwrap();
    let buf = term.backend().buffer();
    let text = buffer_to_string(buf);
    // Locate "Title:" by cell position (emoji rows make string offsets lie).
    let (title_x, title_y) = (0..buf.area.height)
        .flat_map(|y| (0..buf.area.width.saturating_sub(6)).map(move |x| (x, y)))
        .find(|&(x, y)| {
            (0..6u16)
                .map(|i| buf[(x + i, y)].symbol().to_string())
                .collect::<String>()
                == "Title:"
        })
        .unwrap_or_else(|| panic!("title row\n{text}"));
    // Sanity: the label on the first row is the dim label colour.
    assert_eq!(buf[(title_x, title_y)].fg, Color::DarkGray);
    // The continuation row: same column range, all value text (default fg).
    let cont_y = title_y + 1;
    let cont: String = (title_x..title_x + 13)
        .map(|x| buf[(x, cont_y)].symbol().to_string())
        .collect();
    assert!(
        !cont.trim().is_empty() && !cont.contains("Status:"),
        "expected the title to wrap onto the next row\n{text}"
    );
    for x in title_x..title_x + 13 {
        assert_ne!(
            buf[(x, cont_y)].fg,
            Color::DarkGray,
            "continuation cell {x} took the label colour\n{text}"
        );
    }
}

// -- paste (yaks-f2aa) ----------------------------------------------------

/// Open the create form on `app` and focus its description block.
fn focus_description(app: &mut App) {
    app.open_create(false);
    for _ in 0..HEADER_ROWS {
        tab(app); // title -> type -> ... -> wake -> description
    }
    assert!(matches!(&app.overlay, Overlay::Create(f) if f.description_editor().is_some()));
}

fn description_text(app: &App) -> String {
    match &app.overlay {
        Overlay::Create(f) => f.description_text(),
        _ => panic!("expected the create form"),
    }
}

#[test]
fn bracketed_paste_bulk_inserts_into_the_description() {
    let mut app = App::new(vec![task("t0", "t", Status::Hairy, 3, None)]);
    focus_description(&mut app);
    // CRLF normalizes; a `yaks-` + Tab doesn't pop the ref picker mid-paste.
    handle_event(
        &mut app,
        Event::Paste("line one\r\nsee yaks-\tthen **two**".into()),
    );
    assert!(
        matches!(app.overlay, Overlay::Create(_)),
        "no picker opened"
    );
    assert_eq!(description_text(&app), "line one\nsee yaks-\tthen **two**");
}

#[test]
fn vim_normal_mode_paste_inserts_literally_not_as_commands() {
    // In Normal mode pasting `dd` must insert text, not delete a line (it
    // would, replayed as keys).
    let mut app = App::new(vec![task("t0", "t", Status::Hairy, 3, None)]);
    focus_description(&mut app);
    handle_paste(&mut app, "First line.\nSecond line.");
    match &app.overlay {
        Overlay::Create(f) => f.description.borrow_mut().mode = EditorMode::Normal,
        _ => panic!("expected the create form"),
    }
    handle_paste(&mut app, "dd");
    let text = description_text(&app);
    assert!(text.contains("dd"), "pasted literally: {text:?}");
    assert!(text.contains("First line.") && text.contains("Second line"));
}

#[test]
fn paste_into_a_single_line_field_flattens_newlines() {
    let mut app = App::new(vec![task("t0", "t", Status::Hairy, 3, None)]);
    app.open_edit(); // focus starts on the title row
    handle_paste(&mut app, "a\nb");
    match &app.overlay {
        Overlay::Create(f) => assert_eq!(f.title_text(), "a bt"), // at the cursor (col 0)
        _ => panic!("expected the edit form"),
    }
}

#[test]
fn paste_into_search_updates_the_live_filter() {
    let mut app = sample();
    handle_key(&mut app, key('/'));
    handle_paste(&mut app, "child\n");
    assert_eq!(app.query.as_deref(), Some("child "));
}

#[test]
fn paste_outside_a_text_field_is_not_a_command_stream() {
    let mut app = sample();
    handle_paste(&mut app, "qXc");
    assert!(!app.quit);
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn pump_drains_a_keystroke_burst_before_the_next_redraw() {
    // A terminal without bracketed paste sends a paste as keys; the loop must
    // handle the whole queued burst in one pump (one frame), not one per key.
    let mut app = App::new(vec![task("t0", "t", Status::Hairy, 3, None)]);
    focus_description(&mut app);
    let text = "hello world ".repeat(40);
    let mut queue = text
        .chars()
        .map(|c| Event::Key(key(c)))
        .collect::<std::collections::VecDeque<_>>();
    let first = queue.pop_front().unwrap();
    let n = pump_events(&mut app, first, Duration::from_secs(5), || {
        Ok(queue.pop_front())
    })
    .unwrap();
    assert_eq!(n, text.chars().count());
    assert_eq!(description_text(&app), text);
}

#[test]
fn pump_stops_draining_once_the_app_quits() {
    let mut app = sample();
    let mut queue: std::collections::VecDeque<_> =
        [Event::Key(key('j')), Event::Key(key('j'))].into();
    let n = pump_events(
        &mut app,
        Event::Key(key('q')),
        Duration::from_secs(5),
        || Ok(queue.pop_front()),
    )
    .unwrap();
    assert_eq!(n, 1);
    assert!(app.quit);
}

/// Timing evidence for yaks-f2aa: the old loop redrew after every key, so a
/// keystroke-stream paste cost one full frame per char; now a burst (or a
/// bracketed paste) costs one frame. `cargo test -p yaks --release paste_bench
/// -- --ignored --nocapture`.
#[test]
#[ignore]
fn paste_bench() {
    use std::time::Instant;
    let tasks: Vec<_> = (0..300)
        .map(|i| {
            task(
                &format!("t{i}"),
                &format!("task number {i}"),
                Status::Hairy,
                3,
                None,
            )
        })
        .collect();
    let text = "The quick brown fox jumps over the lazy dog, **bold** and `code`.\n".repeat(30);
    let n = text.chars().count();
    let keys = || {
        text.chars().map(|c| {
            Event::Key(if c == '\n' {
                KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)
            } else {
                key(c)
            })
        })
    };
    let mut term = Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    // Before: one full redraw per key event.
    let mut app = App::new(tasks.clone());
    focus_description(&mut app);
    let t0 = Instant::now();
    for ev in keys() {
        handle_event(&mut app, ev);
        term.draw(|f| render(&app, f)).unwrap();
    }
    let before = t0.elapsed();
    // After (no bracketed paste): the burst drains in one pump, one redraw.
    let mut app = App::new(tasks.clone());
    focus_description(&mut app);
    let t0 = Instant::now();
    let mut q: std::collections::VecDeque<_> = keys().collect();
    let first = q.pop_front().unwrap();
    pump_events(&mut app, first, Duration::from_millis(50), || {
        Ok(q.pop_front())
    })
    .unwrap();
    term.draw(|f| render(&app, f)).unwrap();
    let drained = t0.elapsed();
    // After (bracketed paste): one Paste event, one redraw.
    let mut app = App::new(tasks);
    focus_description(&mut app);
    let t0 = Instant::now();
    handle_event(&mut app, Event::Paste(text.clone()));
    term.draw(|f| render(&app, f)).unwrap();
    let pasted = t0.elapsed();
    eprintln!("PASTE_BENCH {n} chars @160x50, 300 yaks");
    eprintln!(
        "PASTE_BENCH before  (redraw per key):      {before:?} ({:?}/char)",
        before / n as u32
    );
    eprintln!("PASTE_BENCH after   (drained key burst):   {drained:?}");
    eprintln!("PASTE_BENCH after   (bracketed Paste):     {pasted:?}");
    // The resulting frame, for eyeballing: a markdown paste into a fresh form.
    let mut app = App::new(vec![task("t0", "paste target", Status::Hairy, 3, None)]);
    focus_description(&mut app);
    handle_event(
        &mut app,
        Event::Paste(
            "# Pasted\r\n\r\nA **bold** line and `code`, see yaks-\tx.\r\n- one\r\n- two".into(),
        ),
    );
    eprintln!("PASTE_FRAME\n{}", draw(&app, 90, 18));
}

#[test]
fn rendered_body_reflows_and_yank_copies_the_source_markdown() {
    // yaks-649d: the body is rendered (markers hidden, soft breaks joined,
    // list items hanging), and yanking rendered rows copies the source.
    let mut t = task("m0", "Md", Status::Hairy, 3, None);
    t.body = "Some **bold**\ntext here.\n\n- item one that is long enough to wrap around".into();
    let mut app = App::new(vec![t]);
    enter_key(&mut app);
    let frame = draw(&app, 40, 20);
    assert!(frame.contains("Some bold text here."), "{frame}");
    assert!(!frame.contains("**"), "{frame}");
    let lines = app.detail_dlines();
    let first = lines
        .iter()
        .position(|l| l.text == "Some bold text here.")
        .unwrap();
    let last = lines.len() - 1;
    assert!(
        lines[last].text.starts_with("  "),
        "hanging indent: {:?}",
        lines[last].text
    );
    assert_eq!(
        app.selection_text(first, last).unwrap(),
        "Some **bold**\ntext here.\n\n- item one that is long enough to wrap around"
    );
}

// -- yaks-c733: no-wrap blocks scroll sideways, per block -------------------

/// A yak whose body holds a long code block, a prose line and a wide table.
fn hscroll_app() -> App {
    let mut t = task("h0", "Scroll", Status::Hairy, 3, None);
    t.body = "Intro.\n\n```java\nclass Long { void aVeryLongMethodNameThatOverflows() {} }\nshort\n```\n\nOutro.\n\n| a | b |\n|---|---|\n| first column text | second column text that is wide |\n"
        .into();
    let mut app = App::new(vec![t]);
    enter_key(&mut app);
    let _ = draw(&app, 30, 30); // measure the pane width
    app
}

fn press_char(app: &mut App, c: char) {
    handle_key(app, key(c));
}

/// The frame's detail-pane rows, without the pane's left divider.
fn pane_rows(frame: &str) -> Vec<String> {
    frame
        .lines()
        .map(|l| l.strip_prefix("│ ").unwrap_or(l).to_string())
        .collect()
}

/// The detail line index of the first row whose text contains `needle`.
fn dline_of(app: &App, needle: &str) -> usize {
    app.detail_dlines()
        .iter()
        .position(|l| l.text.contains(needle))
        .unwrap_or_else(|| panic!("no detail row contains {needle:?}"))
}

#[test]
fn code_block_shows_language_label_and_clips_with_a_marker() {
    let app = hscroll_app();
    let frame = draw(&app, 30, 30);
    assert!(!frame.contains("```"), "fences are hidden:\n{frame}");
    assert!(
        pane_rows(&frame).iter().any(|l| l.trim() == "java"),
        "label row:\n{frame}"
    );
    let long = pane_rows(&frame)
        .into_iter()
        .find(|l| l.contains("class Long"))
        .unwrap_or_else(|| panic!("no code row:\n{frame}"));
    assert!(
        long.trim_end().ends_with('›'),
        "right edge marker: {long:?}"
    );
    assert!(
        !long.contains('‹'),
        "nothing hidden on the left yet: {long:?}"
    );
}

#[test]
fn l_scrolls_only_the_block_under_the_cursor_and_h_returns() {
    let mut app = hscroll_app();
    let code = dline_of(&app, "class Long");
    let table = dline_of(&app, "first column");
    app.detail.line = code;
    let before = draw(&app, 30, 30);
    press_char(&mut app, 'l');
    let after = draw(&app, 30, 30);
    let row = |f: &str, needle: &str| pane_rows(f).into_iter().find(|l| l.contains(needle));
    assert_ne!(row(&before, "class Long"), row(&after, "class Long"));
    assert!(
        pane_rows(&after).iter().any(|l| l.starts_with('‹')),
        "left marker once scrolled:\n{after}"
    );
    // The label, the prose and the table did not move.
    assert_eq!(row(&before, "Intro."), row(&after, "Intro."));
    assert_eq!(row(&before, "first column"), row(&after, "first column"));
    assert_eq!(row(&before, "java"), row(&after, "java"));
    // `l` on prose scrolls nothing (and does not leave the pane).
    app.detail.line = dline_of(&app, "Intro.");
    press_char(&mut app, 'l');
    assert_eq!(app.focus, Focus::Detail);
    // ...and scrolling is per block: the table starts at 0.
    app.detail.line = table;
    let t = draw(&app, 30, 30);
    assert!(
        !pane_rows(&t).iter().any(|l| l.starts_with('‹')),
        "the table was not scrolled:\n{t}"
    );
}

#[test]
fn h_scrolls_back_and_at_zero_stays_in_the_pane() {
    // yaks-7c6e: `h` and `l` only scroll, however far; Esc leaves.
    let mut app = hscroll_app();
    app.detail.line = dline_of(&app, "class Long");
    press_char(&mut app, 'l');
    press_char(&mut app, 'l');
    press_char(&mut app, 'h');
    assert_eq!(app.focus, Focus::Detail, "still scrolled: h scrolls back");
    for _ in 0..5 {
        press_char(&mut app, 'h');
        assert_eq!(app.focus, Focus::Detail, "at 0, h does nothing");
    }
    assert_eq!(app.detail.hscroll.map(|(_, x)| x), Some(0));
}

#[test]
fn h_and_the_left_arrow_never_leave_the_pane_and_esc_always_does() {
    let mut app = hscroll_app();
    app.detail.line = dline_of(&app, "Intro.");
    press_char(&mut app, 'h');
    left_key(&mut app);
    press_char(&mut app, 'l');
    assert_eq!(app.focus, Focus::Detail, "h and l on prose do nothing");
    esc_key(&mut app);
    assert_eq!(app.focus, Focus::List, "Esc leaves");
    let mut app = hscroll_app();
    app.detail.line = dline_of(&app, "class Long");
    press_char(&mut app, 'l');
    esc_key(&mut app);
    assert_eq!(app.focus, Focus::List, "Esc leaves even a scrolled block");
}

#[test]
fn scroll_clamps_at_the_widest_row_and_resets_when_the_cursor_leaves() {
    let mut app = hscroll_app();
    app.detail.line = dline_of(&app, "class Long");
    for _ in 0..40 {
        press_char(&mut app, 'l');
    }
    let frame = draw(&app, 30, 30);
    let row = pane_rows(&frame)
        .into_iter()
        .find(|l| l.contains("Overflows"))
        .unwrap_or_else(|| panic!("end of the line is visible:\n{frame}"));
    assert!(
        !row.trim_end().ends_with('›'),
        "no right marker at the end: {row:?}"
    );
    // Leaving the block (j onto the next row is still the block; go to prose).
    app.detail.line = dline_of(&app, "Outro.");
    press_char(&mut app, 'j');
    app.detail.line = dline_of(&app, "class Long");
    let back = draw(&app, 30, 30);
    assert!(
        back.lines().any(|l| l.contains("class Long")),
        "the block starts at its left edge again:\n{back}"
    );
}

#[test]
fn yank_of_a_scrolled_code_row_copies_the_full_source_line() {
    let mut app = hscroll_app();
    let code = dline_of(&app, "class Long");
    app.detail.line = code;
    press_char(&mut app, 'l');
    assert_eq!(
        app.selection_text(code, code).unwrap(),
        "class Long { void aVeryLongMethodNameThatOverflows() {} }"
    );
}

/// A yak whose body has a footnote, an attachment link and a URL link.
fn linked_footnote() -> App {
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "Claim[^1].\n\nSee [the docs](https://example.com/docs) and [log](a0/log.txt).\n\n[^1]: Because.\n"
        .into();
    App::new(vec![a0])
}

#[test]
fn following_a_footnote_reference_jumps_to_its_definition_and_o_returns() {
    // yaks-1bbb
    let mut app = linked_footnote();
    enter_key(&mut app);
    draw(&app, 80, 20); // measure the pane
    tab_key(&mut app);
    let from = app.detail.line;
    assert!(app.detail_dlines()[from].text.starts_with("Claim[1]"));
    enter_key(&mut app);
    let to = app.detail.line;
    assert!(to > from);
    assert_eq!(app.detail_dlines()[to].text, "[1] Because.");
    press(&mut app, "o");
    assert_eq!(app.detail.line, from);
}

#[test]
fn status_bar_shows_the_destination_of_the_link_under_the_cursor() {
    // yaks-3b8d
    let mut app = linked_footnote();
    enter_key(&mut app);
    draw(&app, 80, 20);
    tab_key(&mut app); // the footnote row: nothing to show
    tab_key(&mut app); // the row holding the URL and the attachment
    let frame = draw(&app, 80, 20);
    let status = frame.lines().last().unwrap();
    assert_eq!(status, "→ https://example.com/docs", "{frame}");
    // A row with no external link goes back to the key hints.
    press(&mut app, "g");
    assert!(
        draw(&app, 80, 20)
            .lines()
            .last()
            .unwrap()
            .contains("Enter:follow")
    );
}

#[test]
fn status_bar_shows_path_lines_and_pin_of_a_source_link() {
    // yaks-da5e
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "See [the code](../src/foo.rs#L2-L4) and [then](../blob/abc1234def/src/foo.rs#L9).\n"
        .into();
    let mut app = App::new(vec![a0]);
    enter_key(&mut app);
    draw(&app, 80, 20);
    tab_key(&mut app);
    let frame = draw(&app, 80, 20);
    assert!(frame.contains("See the code and then."), "{frame}");
    let status = frame.lines().last().unwrap();
    assert_eq!(status, "→ src/foo.rs:L2-L4", "{frame}");
}

/// A farm whose only yak `t0` has attachment `name` holding `data`, opened
/// with the detail cursor on its link.
fn app_on_attachment(name: &str, data: &[u8]) -> (PathBuf, App) {
    let (dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
    farm.attach("t0", name, data).unwrap();
    let mut app = App::with_farm(farm).unwrap();
    enter_key(&mut app);
    draw(&app, 100, 24); // measure the pane
    // The first stop is the `Attachments:` row (yaks-3329); the body's link
    // is the second.
    tab_key(&mut app);
    tab_key(&mut app);
    (dir, app)
}

#[test]
fn enter_on_a_markdown_attachment_opens_the_viewer_rendered() {
    // yaks-699b: a text attachment opens in the TUI, markdown rendered.
    let (_dir, mut app) = app_on_attachment(
        "notes.md",
        b"# Findings\n\nSome **bold** text\nthat reflows.\n\n- one\n- two\n",
    );
    enter_key(&mut app);
    assert!(app.attach().is_some());
    assert_eq!(app.notification.as_deref(), Some("viewing t0/notes.md"));
    let frame = draw(&app, 100, 24);
    assert!(frame.contains("t0/notes.md  markdown"), "{frame}");
    // Markers hidden, soft break joined, bullets drawn.
    assert!(
        frame.contains("Findings") && !frame.contains("# Findings"),
        "{frame}"
    );
    assert!(frame.contains("Some bold text that reflows."), "{frame}");
    assert!(frame.contains("• one"), "{frame}");
    // The hint bar's keys, from the table (it is wider than 100 columns).
    assert!(draw(&app, 130, 24).contains("O:take out"));
    esc_key(&mut app);
    assert!(app.doc.is_none(), "Esc closes the viewer");
}

#[test]
fn a_plain_text_attachment_is_shown_verbatim_and_scrolls() {
    let text: String = (1..=60)
        .map(|i| format!("line {i} **not bold**\n"))
        .collect();
    let (_dir, mut app) = app_on_attachment("run.log", text.as_bytes());
    enter_key(&mut app);
    let frame = draw(&app, 100, 24);
    assert!(frame.contains("t0/run.log  text"), "{frame}");
    assert!(frame.contains("line 1 **not bold**"), "{frame}");
    press(&mut app, "G");
    let frame = draw(&app, 100, 24);
    assert!(frame.contains("line 60 **not bold**"), "{frame}");
    assert!(!frame.contains("line 1 **"), "{frame}");
    press(&mut app, "g");
    assert!(draw(&app, 100, 24).contains("line 1 **not bold**"));
}

#[test]
fn an_image_or_binary_attachment_still_opens_externally() {
    // The OS opener is stubbed under `cargo test`; the overlay must stay shut.
    let (_dir, mut app) = app_on_attachment("shot.png", b"plain text but an image name");
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.notification.as_deref(), Some("opened t0/shot.png"));
    let (_dir, mut app) = app_on_attachment("blob.bin", &[0xff, 0xfe, 0x00, 0x01]);
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.notification.as_deref(), Some("opened t0/blob.bin"));
}

/// A `w`×`h` RGB PNG, red on the top half and blue on the bottom.
fn two_tone_png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = (0..h)
        .flat_map(|y| (0..w).flat_map(move |_| if y < h / 2 { [255, 0, 0] } else { [0, 0, 255] }))
        .collect();
    enc.write_header().unwrap().write_image_data(&data).unwrap();
    out
}

#[test]
fn enter_on_an_image_attachment_shows_it_in_the_pane() {
    // yaks-4305: a decodable image opens in the TUI, drawn as half-block cells
    // when the terminal speaks no graphics protocol (as under test).
    let (_dir, mut app) = app_on_attachment("shot.png", &two_tone_png(64, 64));
    enter_key(&mut app);
    assert!(app.image().is_some());
    assert_eq!(app.notification.as_deref(), Some("viewing t0/shot.png"));
    let mut term = Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
    term.draw(|f| render(&app, f)).unwrap();
    let buf = term.backend().buffer();
    let text = buffer_to_string(buf);
    assert!(text.contains("t0/shot.png  image 64×64"), "{text}");
    assert!(text.contains("O take out"), "{text}");
    // Red over blue: pixels were drawn as colored cells, not a placeholder.
    let has = |rgb: Color| buf.content.iter().any(|c| c.fg == rgb || c.bg == rgb);
    assert!(has(Color::Rgb(255, 0, 0)), "no red cells:\n{text}");
    assert!(has(Color::Rgb(0, 0, 255)), "no blue cells:\n{text}");
    esc_key(&mut app);
    assert!(app.doc.is_none(), "Esc closes the viewer");
}

#[test]
fn an_undecodable_image_attachment_falls_back_to_the_os_opener() {
    // A corrupt png and a malformed svg are images by name but cannot be
    // decoded: neither opens the viewer.
    for (name, data) in [
        ("broken.png", &b"\x89PNG\r\n\x1a\nnot really"[..]),
        ("broken.svg", &b"<svg"[..]),
    ] {
        let (_dir, mut app) = app_on_attachment(name, data);
        enter_key(&mut app);
        assert!(matches!(app.overlay, Overlay::None), "{name}");
        assert_eq!(
            app.notification.as_deref(),
            Some(format!("opened t0/{name}").as_str())
        );
    }
}

#[test]
fn enter_on_an_svg_attachment_rasterizes_it_into_the_pane() {
    // yaks-4e9c: toque rasterizes svg with its embedded fonts, so the viewer
    // shows it with no system font and no cache (the cache is off under test).
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120">
        <rect width="120" height="60" fill="#ff0000"/>
        <rect y="60" width="120" height="60" fill="#0000ff"/></svg>"##;
    let (_dir, mut app) = app_on_attachment("diagram.svg", svg);
    enter_key(&mut app);
    assert!(app.image().is_some());
    let mut term = Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
    term.draw(|f| render(&app, f)).unwrap();
    let buf = term.backend().buffer();
    let text = buffer_to_string(buf);
    assert!(text.contains("t0/diagram.svg  image 120×120"), "{text}");
    let has = |rgb: Color| buf.content.iter().any(|c| c.fg == rgb || c.bg == rgb);
    assert!(
        has(Color::Rgb(255, 0, 0)) && has(Color::Rgb(0, 0, 255)),
        "{text}"
    );
}

#[test]
fn an_svg_png_is_cached_by_content_and_reused() {
    let dir = std::env::temp_dir().join(format!("yaks-svgcache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="#00ff00"/></svg>"##;
    let path = crate::tui::cache::svg_png_path_in(&dir, svg);
    assert!(!path.exists());
    let first = imageview::svg_png(svg, Some(&dir)).unwrap();
    assert!(path.exists(), "written on a miss");
    assert_eq!(std::fs::read(&path).unwrap(), first);
    // A hit is served from the file: change it and the new bytes come back.
    std::fs::write(&path, b"cached").unwrap();
    assert_eq!(imageview::svg_png(svg, Some(&dir)).unwrap(), b"cached");
    // Different content is a different cache file.
    let other = br#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"/>"#;
    assert_ne!(path, crate::tui::cache::svg_png_path_in(&dir, other));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn o_in_the_image_viewer_opens_the_take_out_menu_and_o_opens_externally() {
    let (_dir, mut app) = app_on_attachment("shot.png", &two_tone_png(8, 8));
    enter_key(&mut app);
    press(&mut app, "O");
    assert!(matches!(app.overlay, Overlay::TakeOut(_)));
    press(&mut app, "o");
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.notification.as_deref(), Some("opened t0/shot.png"));
}

/// yaks-e5f9: a 400x300 two-tone PNG in the image viewer, drawn once so the
/// pane is measured.
fn image_viewer_on(w: u32, h: u32) -> (PathBuf, App) {
    let (dir, mut app) = app_on_attachment("shot.png", &two_tone_png(w, h));
    enter_key(&mut app);
    assert!(app.image().is_some());
    draw(&app, 100, 24);
    (dir, app)
}

fn left_key(app: &mut App) {
    handle_key(app, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
}

/// Whether a `w`x`h` frame has any red / blue pixel cells.
fn image_colors(app: &App, w: u16, h: u16) -> (bool, bool) {
    let mut term = Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
    term.draw(|f| render(app, f)).unwrap();
    let buf = term.backend().buffer();
    let has = |rgb: Color| buf.content.iter().any(|c| c.fg == rgb || c.bg == rgb);
    (has(Color::Rgb(255, 0, 0)), has(Color::Rgb(0, 0, 255)))
}

#[test]
fn the_image_viewer_starts_fit_and_shows_it_in_the_status_line() {
    let (_dir, app) = image_viewer_on(400, 300);
    let v = app.image().unwrap();
    assert_eq!(v.zoom(), imageview::Zoom::Fit);
    assert_eq!(v.offset(), (0, 0));
    assert!(v.scale() < 1.0, "a 400x300 image shrinks into the pane");
    assert!(!v.pannable(), "fit never overflows the pane");
    let text = draw(&app, 100, 24);
    assert!(text.contains("zoom fit ·"), "{text}");
    assert!(text.contains("w width"), "{text}");
    assert!(!text.contains("pan"), "nothing to pan at fit: {text}");
    let mut app = app;
    press(&mut app, "0");
    assert!(draw(&app, 100, 24).contains("h/j/k/l pan"));
}

#[test]
fn plus_and_minus_zoom_by_steps_from_the_fit_size() {
    let (_dir, mut app) = image_viewer_on(400, 300);
    let fit = app.image().unwrap().scale();
    press(&mut app, "+");
    let v = app.image().unwrap();
    let imageview::Zoom::Scale(up) = v.zoom() else {
        panic!("+ leaves fit for a factor: {:?}", v.zoom());
    };
    assert!(up > fit, "{up} > {fit}");
    press(&mut app, "=");
    let imageview::Zoom::Scale(more) = app.image().unwrap().zoom() else {
        panic!()
    };
    assert!(more > up, "= zooms in too: {more} > {up}");
    press(&mut app, "-");
    assert_eq!(app.image().unwrap().zoom(), imageview::Zoom::Scale(up));
    assert!(draw(&app, 100, 24).contains(&format!("zoom {}%", (up * 100.0).round())));
    // Out past the smallest step stops there.
    for _ in 0..40 {
        press(&mut app, "-");
    }
    assert_eq!(app.image().unwrap().zoom(), imageview::Zoom::Scale(0.05));
}

#[test]
fn zero_is_actual_size_w_fits_the_width_and_f_fits_the_pane() {
    let (_dir, mut app) = image_viewer_on(400, 300);
    press(&mut app, "0");
    let v = app.image().unwrap();
    assert_eq!(v.zoom(), imageview::Zoom::Scale(1.0));
    assert_eq!(v.zoom_label(), "100%");
    assert!(draw(&app, 100, 24).contains("zoom 100% ·"));
    press(&mut app, "w");
    let v = app.image().unwrap();
    assert_eq!(v.zoom(), imageview::Zoom::FitWidth);
    assert!(draw(&app, 100, 24).contains("zoom fit width ·"));
    let (pw, _) = v.pane_px();
    assert_eq!(
        v.scale(),
        f64::from(pw) / 400.0,
        "the picture spans the pane"
    );
    press(&mut app, "f");
    let v = app.image().unwrap();
    assert_eq!(v.zoom(), imageview::Zoom::Fit);
    assert_eq!(v.offset(), (0, 0));
    assert!(draw(&app, 100, 24).contains("zoom fit ·"));
}

#[test]
fn hjkl_and_arrows_pan_a_zoomed_image_and_esc_closes_it() {
    let (_dir, mut app) = image_viewer_on(400, 300);
    // Fit: nothing to pan.
    press(&mut app, "jl");
    assert_eq!(app.image().unwrap().offset(), (0, 0));
    press(&mut app, "0");
    assert!(app.image().unwrap().pannable());
    // Actual size zooms about the middle of the window; go to the corner.
    let mid = app.image().unwrap().offset();
    assert!(mid.0 > 0 && mid.1 > 0, "centered: {mid:?}");
    for _ in 0..40 {
        press(&mut app, "hk");
    }
    assert_eq!(app.image().unwrap().offset(), (0, 0));
    press(&mut app, "l");
    let (x1, y1) = app.image().unwrap().offset();
    assert!(x1 > 0 && y1 == 0, "l pans right: {x1},{y1}");
    press(&mut app, "j");
    let (x2, y2) = app.image().unwrap().offset();
    assert!(x2 == x1 && y2 > 0, "j pans down: {x2},{y2}");
    // h pans back (it no longer closes), as does the left arrow.
    press(&mut app, "h");
    assert_eq!(app.image().unwrap().offset().0, 0, "h pans left");
    press(&mut app, "l");
    left_key(&mut app);
    assert_eq!(app.image().unwrap().offset().0, 0, "← pans left");
    press(&mut app, "k");
    assert_eq!(app.image().unwrap().offset(), (0, 0), "k pans up");
    assert!(app.doc.is_some(), "h/← never close the viewer");
    // Panning stops at the picture's far edge.
    for _ in 0..40 {
        press(&mut app, "lj");
    }
    let v = app.image().unwrap();
    let (pw, ph) = v.pane_px();
    assert_eq!(v.offset(), (400 - pw, 300 - ph));
    esc_key(&mut app);
    assert!(app.doc.is_none(), "Esc closes the viewer");
}

#[test]
fn zooming_keeps_the_middle_of_the_window_in_place() {
    let (_dir, mut app) = image_viewer_on(400, 300);
    press(&mut app, "0");
    let before = app.image().unwrap().pane_px();
    press(&mut app, "ll");
    let v = app.image().unwrap();
    let (ox, oy) = v.offset();
    let mid = |o: u32, pane: u32| f64::from(o) + f64::from(pane) / 2.0;
    let (cx, cy) = (mid(ox, before.0), mid(oy, before.1));
    press(&mut app, "+");
    let v = app.image().unwrap();
    let s = v.scale();
    let (ox, oy) = v.offset();
    let (nx, ny) = (mid(ox, before.0) / s, mid(oy, before.1) / s);
    assert!(
        (nx - cx).abs() <= 1.0 && (ny - cy).abs() <= 1.0,
        "{nx},{ny} vs {cx},{cy}"
    );
}

#[test]
fn half_block_frames_show_the_window_at_fit_and_zoomed_and_panned() {
    let (_dir, mut app) = image_viewer_on(400, 300);
    // Fit: the whole picture, both halves.
    assert_eq!(image_colors(&app, 100, 24), (true, true));
    // Actual size, top-left: the window is 100x44 pixels of the 300-pixel
    // image, all of it the red upper half.
    press(&mut app, "0");
    for _ in 0..40 {
        press(&mut app, "hk");
    }
    assert_eq!(
        image_colors(&app, 100, 24),
        (true, false),
        "top is red only"
    );
    // Panned to the bottom: the blue lower half only.
    for _ in 0..40 {
        press(&mut app, "j");
    }
    assert_eq!(
        image_colors(&app, 100, 24),
        (false, true),
        "bottom is blue only"
    );
}

fn put_attachment(farm: &crate::farm::Farm, id: &str, name: &str, data: &[u8]) {
    let dir = crate::store::artifact_dir(farm.root(), id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(name), data).unwrap();
}

/// A farm whose yak `t0` has body `body` and a 120x120 two-tone PNG attachment
/// `shot.png`, opened in the detail pane at 80 columns.
fn app_with_inline_image(body: &str, inline: bool) -> (PathBuf, App) {
    let mut t0 = task("t0", "solo", Status::Hairy, 3, None);
    t0.body = body.to_string();
    let (dir, farm) = temp_farm(&[t0]);
    // Written straight into the attachment directory: `Farm::attach` would
    // also append its own image link to the body, hiding what each test sets.
    put_attachment(&farm, "t0", "shot.png", &two_tone_png(120, 120));
    let mut app = App::with_farm(farm).unwrap();
    app.inline_images = inline;
    HeadlessApp::on_resize(&mut app, 100, 40);
    enter_key(&mut app);
    draw(&app, 100, 40); // measure the pane
    (dir, app)
}

fn image_rows(app: &App) -> Vec<usize> {
    app.detail_dlines()
        .iter()
        .enumerate()
        .filter(|(_, l)| l.image.is_some())
        .map(|(i, _)| i)
        .collect()
}

#[test]
fn an_image_alone_in_a_paragraph_reserves_rows_in_the_detail_pane() {
    // yaks-0bf0: 120x120 px at the half-block picker's 10x20 px cells is 12x6
    // cells, under the pane width and the row cap.
    let (_dir, app) = app_with_inline_image("Before.\n\n![shot](t0/shot.png)\n\nAfter.", true);
    let rows = image_rows(&app);
    assert_eq!(rows.len(), 6, "{rows:?}");
    assert!(rows.windows(2).all(|w| w[1] == w[0] + 1), "contiguous");
    let lines = app.detail_dlines();
    let slot = |i: usize| lines[i].image.as_ref().unwrap();
    assert_eq!((slot(rows[0]).cols, slot(rows[0]).rows), (12, 6));
    assert_eq!(
        rows.iter().map(|&i| slot(i).row).collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 4, 5]
    );
    // The rows follow the `🖼 shot` link row, which stays followable.
    let link = rows[0] - 1;
    assert!(
        lines[link].text.contains("🖼 shot"),
        "{:?}",
        lines[link].text
    );
    assert!(!lines[link].links.is_empty());
    // And they belong to the paragraph: same source block as the link row.
    assert_eq!(
        lines[rows[0]].src.unwrap().block,
        lines[link].src.unwrap().block
    );
}

/// yaks-0370: an image in the middle of a paragraph is drawn too, under the
/// paragraph, in order; the paragraph's text is not split.
#[test]
fn an_image_among_text_is_drawn_under_its_paragraph() {
    for body in [
        "Here's an image: ![shot](t0/shot.png)\n\nAfter.",
        "Before ![shot](t0/shot.png) after.\n\nAfter.",
        "![shot](t0/shot.png) then text.\n\nAfter.",
    ] {
        let (_dir, app) = app_with_inline_image(body, true);
        let lines = app.detail_dlines();
        let rows = image_rows(&app);
        assert_eq!(rows.len(), 6, "{body:?}: {rows:?}");
        assert!(rows.windows(2).all(|w| w[1] == w[0] + 1), "contiguous");
        // The picture follows the paragraph's last text row; a blank row and
        // then "After." come after it.
        let after = lines
            .iter()
            .position(|l| l.text.starts_with("After."))
            .unwrap();
        assert_eq!(rows[5] + 2, after, "{body:?}");
        assert!(!lines[rows[0] - 1].text.is_empty(), "{body:?}");
        assert_eq!(image_pixel_rows(&app, 100, 40), 6, "{body:?}: drawn");
    }
    // Two images in one paragraph: both drawn, one after the other.
    let (_dir, app) =
        app_with_inline_image("One ![a](t0/shot.png) and two ![b](t0/shot.png).", true);
    let rows = image_rows(&app);
    assert_eq!(rows.len(), 12, "{rows:?}");
    let lines = app.detail_dlines();
    let first_rows: Vec<usize> = rows
        .iter()
        .copied()
        .filter(|&i| lines[i].image.as_ref().unwrap().row == 0)
        .collect();
    assert_eq!(first_rows.len(), 2, "two pictures");
}

/// The text of every detail row, for a frame-free look at what is under what.
fn detail_texts(app: &App) -> Vec<String> {
    app.detail_dlines().iter().map(|l| l.text.clone()).collect()
}

/// yaks-0370: an image's markdown title is its caption, on the row after the
/// picture (or after the link row when nothing is drawn): dim italic, wrapped
/// to the pane, in the paragraph's own source block.
#[test]
fn an_image_title_is_a_caption_under_the_picture() {
    let (_dir, app) = app_with_inline_image(
        "Context: ![shot](t0/shot.png \"The login page on mobile\")\n\nAfter.",
        true,
    );
    let lines = app.detail_dlines();
    let rows = image_rows(&app);
    assert_eq!(rows.len(), 6);
    let cap = rows[5] + 1;
    assert_eq!(lines[cap].text, "The login page on mobile");
    assert_eq!(
        lines[cap].image, None,
        "a caption is text, not picture rows"
    );
    assert_eq!(lines[cap].md[0].style, crate::tui::palette::caption());
    assert_eq!(lines[cap + 1].text, "", "the paragraph's blank row follows");
    assert!(lines[cap + 2].text.starts_with("After."));
    assert_eq!(
        lines[cap].src.unwrap().block,
        lines[rows[0] - 1].src.unwrap().block
    );
    // Not drawn: still a caption, under the link row.
    for (body, inline) in [
        ("![x](t0/shot.png \"No picture\")", false),
        ("![x](https://example.com/a.png \"Remote\")", true),
        ("![x](t0/missing.png \"Gone\")", true),
    ] {
        let (_dir, app) = app_with_inline_image(body, inline);
        assert!(image_rows(&app).is_empty(), "{body:?}");
        let texts = detail_texts(&app);
        let at = texts.iter().position(|t| t.contains("🖼 x")).unwrap();
        assert_eq!(
            texts[at + 1],
            body.split('"').nth(1).unwrap(),
            "{body:?}: {texts:?}"
        );
    }
    // A long caption wraps to the pane; one caption per image, in order.
    let long = "word ".repeat(40);
    let (_dir, app) = app_with_inline_image(
        &format!(
            "![a](t0/shot.png \"{}\") ![b](t0/shot.png \"second\")",
            long.trim()
        ),
        true,
    );
    let texts = detail_texts(&app);
    let first = texts.iter().position(|t| t.starts_with("word ")).unwrap();
    let wraps = texts[first..]
        .iter()
        .take_while(|t| t.starts_with("word"))
        .count();
    assert!(wraps >= 2, "{texts:?}");
    assert!(texts.iter().any(|t| t == "second"), "{texts:?}");
    // A caption in a list or quote has no paragraph to sit under: unchanged.
    let (_dir, app) = app_with_inline_image("- ![x](t0/shot.png \"Listed\")", true);
    assert!(!detail_texts(&app).iter().any(|t| t == "Listed"));
}

/// yaks-0370: an svg is drawn in place like any other image; its size comes
/// from rasterizing it (a header has none), cached by content.
#[test]
fn an_svg_attachment_is_drawn_in_place() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120">
        <rect width="120" height="60" fill="#ff0000"/>
        <rect y="60" width="120" height="60" fill="#0000ff"/></svg>"##;
    let mut t0 = task("t0", "solo", Status::Hairy, 3, None);
    t0.body = "Diagram: ![d](t0/diagram.svg \"An svg\")".into();
    let (_dir, farm) = temp_farm(&[t0]);
    put_attachment(&farm, "t0", "diagram.svg", svg);
    let mut app = App::with_farm(farm).unwrap();
    HeadlessApp::on_resize(&mut app, 100, 40);
    enter_key(&mut app);
    draw(&app, 100, 40);
    let rows = image_rows(&app);
    assert_eq!(rows.len(), 6, "a 120x120 svg takes 12x6 cells like a png");
    assert_eq!(image_pixel_rows(&app, 100, 40), 6, "drawn");
    assert_eq!(detail_texts(&app)[rows[5] + 1], "An svg");
    // A malformed svg is no picture, and no crash.
    let mut t1 = task("t1", "solo", Status::Hairy, 3, None);
    t1.body = "![bad](t1/bad.svg)".into();
    let (_dir, farm) = temp_farm(&[t1]);
    put_attachment(&farm, "t1", "bad.svg", b"<svg");
    let mut app = App::with_farm(farm).unwrap();
    HeadlessApp::on_resize(&mut app, 100, 40);
    enter_key(&mut app);
    draw(&app, 100, 40);
    assert!(image_rows(&app).is_empty());
}

#[test]
fn an_image_in_a_table_or_with_inline_images_off_stays_a_link_row() {
    for body in ["| h |\n|---|\n| ![shot](t0/shot.png) |"] {
        let (_dir, app) = app_with_inline_image(body, true);
        assert!(image_rows(&app).is_empty(), "{body:?}");
        assert!(detail_texts(&app).iter().any(|t| t.contains("🖼 shot")));
    }
    let (_dir, app) = app_with_inline_image("![shot](t0/shot.png)", false);
    assert!(image_rows(&app).is_empty(), "inline_images off");
    // A remote image or a missing file has no rows to reserve either.
    for body in ["![x](https://example.com/a.png)", "![x](t0/missing.png)"] {
        let (_dir, app) = app_with_inline_image(body, true);
        assert!(image_rows(&app).is_empty(), "{body:?}");
    }
}

/// yaks-bc4a: an image in a list item or a quote, nested too, is drawn under
/// its text, in the container's gutter, with its caption; a quote's bar runs
/// down beside it.
#[test]
fn an_image_in_a_list_item_or_a_quote_is_drawn_in_the_containers_gutter() {
    for (body, gutter, bar) in [
        ("- ![shot](t0/shot.png)", 2, false),
        ("1. ![shot](t0/shot.png)", 3, false),
        ("- one\n  - ![shot](t0/shot.png)", 4, false),
        ("> ![shot](t0/shot.png)", 2, true),
        ("> - ![shot](t0/shot.png)", 4, true),
        ("> > ![shot](t0/shot.png)", 4, true),
    ] {
        let (_dir, app) = app_with_inline_image(body, true);
        let lines = app.detail_dlines();
        let rows = image_rows(&app);
        assert_eq!(rows.len(), 6, "{body:?}: {:?}", detail_texts(&app));
        let slot = lines[rows[0]].image.as_ref().unwrap();
        assert_eq!(usize::from(slot.x), gutter, "{body:?}");
        assert_eq!(
            lines[rows[0]].text.starts_with('\u{258E}'),
            bar,
            "{body:?}: the quote bar runs beside the picture"
        );
        assert_eq!(image_pixel_rows(&app, 100, 40), 6, "{body:?}: drawn");
        // The picture starts at the gutter, not at the pane's left edge.
        let (_dir, flat) = app_with_inline_image("![shot](t0/shot.png)", true);
        assert_eq!(
            draw_left(&app, 100, 40),
            draw_left(&flat, 100, 40) + usize::from(slot.x),
            "{body:?}"
        );
    }
    // The caption sits under the picture, in the same gutter.
    let (_dir, app) = app_with_inline_image("> - ![x](t0/shot.png \"Listed\")", true);
    let rows = image_rows(&app);
    let texts = detail_texts(&app);
    assert_eq!(texts[rows[5] + 1].trim_end(), "\u{258E}   Listed");
    // A caption in a list shows, drawn or not.
    let (_dir, app) = app_with_inline_image("- ![x](t0/missing.png \"Gone\")", true);
    assert!(image_rows(&app).is_empty());
    assert!(detail_texts(&app).iter().any(|t| t == "  Gone"));
}

/// The leftmost column of any picture pixel in a frame.
fn draw_left(app: &App, w: u16, h: u16) -> usize {
    let mut term = Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
    term.draw(|f| render(app, f)).unwrap();
    let buf = term.backend().buffer();
    let is_img = |c: Color| c == Color::Rgb(255, 0, 0) || c == Color::Rgb(0, 0, 255);
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| is_img(buf[(x, y)].fg) || is_img(buf[(x, y)].bg))
        .map(|(x, _)| x as usize)
        .min()
        .unwrap_or(usize::MAX)
}

#[test]
fn an_explicit_size_sets_the_reserved_rows() {
    // `=x60` is 60 px tall: 3 rows of 20 px, width from the aspect (6 cols).
    let (_dir, app) = app_with_inline_image("![shot =x60](t0/shot.png)", true);
    let lines = app.detail_dlines();
    let rows = image_rows(&app);
    assert_eq!(rows.len(), 3);
    let s = lines[rows[0]].image.as_ref().unwrap();
    assert_eq!((s.cols, s.rows), (6, 3));
}

#[test]
fn the_line_cursor_steps_over_an_inline_image_in_one_move() {
    // yaks-0bf0: the image's reserved rows are not cursor stops, so one `j`
    // from its link row lands on the row after the image and one `k` comes back.
    let (_dir, mut app) = app_with_inline_image("Before.\n\n![shot](t0/shot.png)\n\nAfter.", true);
    let rows = image_rows(&app);
    assert_eq!(rows.len(), 6);
    let (link, after) = (rows[0] - 1, rows[5] + 1);
    app.detail.line = link;
    press(&mut app, "j");
    assert_eq!(app.detail.line, after, "one j crosses the whole image");
    press(&mut app, "k");
    assert_eq!(app.detail.line, link, "one k comes back to its link row");
    // From above: the row before the link row steps onto it, then over.
    app.detail.line = link - 1;
    press(&mut app, "j");
    assert_eq!(app.detail.line, link);
    // A count of steps counts the image as one: three `j` from the row above
    // the link reach link, after, and the row after that.
    app.detail.line = link - 1;
    for _ in 0..3 {
        press(&mut app, "j");
    }
    assert_eq!(app.detail.line, after + 1);
}

#[test]
fn paging_and_g_never_land_inside_an_inline_image() {
    // The image is the last thing in the body, so `G` and a big `d` would end
    // in its reserved rows; they stop on its link row instead.
    let (_dir, mut app) = app_with_inline_image("Intro.\n\n![shot](t0/shot.png)", true);
    let rows = image_rows(&app);
    let link = rows[0] - 1;
    press(&mut app, "G");
    assert_eq!(app.detail.line, link, "G stops on the last non-image row");
    app.detail.line = 0;
    app.move_detail_line(1000);
    assert_eq!(app.detail.line, link, "a long move down too");
    // Moving up from the end of the image block skips to its link row.
    app.detail.line = rows[5];
    press(&mut app, "k");
    assert_eq!(app.detail.line, link);
    // And a cursor already inside the block (a click, a reflow) leaves it in
    // the direction of travel without stopping on a reserved row.
    app.detail.line = rows[2];
    press(&mut app, "k");
    assert_eq!(app.detail.line, link);
}

#[test]
fn clicking_an_inline_image_selects_its_link_row_and_a_second_click_opens_it() {
    let (_dir, mut app) = app_with_inline_image("![shot](t0/shot.png)", true);
    draw(&app, 100, 40);
    let rows = image_rows(&app);
    let link = rows[0] - 1;
    let top = app.hits.borrow().detail.expect("detail rect").y;
    let click_row = |app: &mut App, line: usize| {
        let y = top + (line as u16 - app.detail.scroll);
        app.handle_mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Down(
                ratatui::crossterm::event::MouseButton::Left,
            ),
            column: 12,
            row: y,
            modifiers: KeyModifiers::NONE,
        });
    };
    click_row(&mut app, rows[3]);
    assert_eq!(
        app.detail.line, link,
        "a click on the picture lands on its link row"
    );
    click_row(&mut app, rows[1]);
    assert!(app.image().is_some(), "the second click opens the viewer");
}

/// Screen rows of a `w`x`h` frame that carry image pixels. The test image is
/// pure red over pure blue; the half-block encoder paints a uniform cell as a
/// background color on a space, so look at colors, not glyphs.
fn image_pixel_rows(app: &App, w: u16, h: u16) -> usize {
    let mut term = Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
    term.draw(|f| render(app, f)).unwrap();
    let buf = term.backend().buffer();
    let is_img = |c: Color| c == Color::Rgb(255, 0, 0) || c == Color::Rgb(0, 0, 255);
    (0..h)
        .filter(|&y| {
            (0..w).any(|x| {
                let c = &buf[(x, y)];
                is_img(c.fg) || is_img(c.bg)
            })
        })
        .count()
}

#[test]
fn an_inline_image_is_drawn_clipped_at_the_pane_edge_and_scrolls() {
    // A short pane so the image straddles the bottom edge, then the top.
    let body = format!(
        "{}\n\n![shot](t0/shot.png)\n\nEnd.",
        "Line.\n\nMore.\n\n".repeat(3)
    );
    let (_dir, mut app) = app_with_inline_image(&body, true);
    // The image is an attachment link, which the detail pane peeks in a pane
    // of its own; this pane is too short to share, so the test hides it.
    app.peek_shown = false;
    HeadlessApp::on_resize(&mut app, 100, 14);
    draw(&app, 100, 14);
    let first = image_rows(&app)[0];
    // Scroll so the image starts two rows above the bottom edge of the content
    // area (the pane's header row sits above it): two of
    // its six rows are visible, clipped, not hidden.
    let shown = app.detail_rows_shown(1);
    app.detail.scroll = (first + 2 - shown) as u16;
    let n = image_pixel_rows(&app, 100, 14);
    assert_eq!(n, 2, "two rows visible, clipped at the pane edge");
    // Scrolled so the whole image is in view: every row drawn.
    app.detail.scroll = first as u16 - 1;
    assert_eq!(image_pixel_rows(&app, 100, 14), 6, "whole image drawn");
    // Scrolled until it is off the top: nothing drawn.
    app.detail.scroll = (image_rows(&app)[5] + 1) as u16;
    assert_eq!(image_pixel_rows(&app, 100, 14), 0, "off the top: not drawn");
}

/// A farm in a git repository, whose dok-side file `doks/shot.png` is a
/// 120x120 two-tone picture at the commit returned, and a 40x40 one today.
/// Yak `t0` has body `body` (`{sha}` in it is the commit).
fn app_with_pinned_image(body: &str) -> (PathBuf, App, String) {
    let git = |dir: &Path, args: &[&str]| -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    let (dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
    let root = farm.root().to_path_buf();
    std::fs::create_dir_all(root.join("doks")).unwrap();
    std::fs::write(root.join("doks/shot.png"), two_tone_png(120, 120)).unwrap();
    std::fs::write(
        root.join("doks/pics.md"),
        "# Pics\n\n- Bullet.\n\n  ![shot](shot.png)\n",
    )
    .unwrap();
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "pin"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    // Today's file is another picture, smaller.
    std::fs::write(root.join("doks/shot.png"), two_tone_png(40, 40)).unwrap();
    let mut t0 = task("t0", "solo", Status::Hairy, 3, None);
    t0.body = body.replace("{sha}", &sha);
    crate::store::write::save(&root, &t0).unwrap();
    let mut app = App::with_farm(Farm::at(&root).ok().unwrap()).unwrap();
    HeadlessApp::on_resize(&mut app, 100, 40);
    enter_key(&mut app);
    draw(&app, 100, 40);
    (dir, app, sha)
}

/// yaks-bc4a: an image pinned to a commit (`/doks/shot.png@<sha>`) is drawn as
/// it was there, not as the working copy is: a pinned image in a list item is
/// the 120x120 picture (6 rows), though the file is 40x40 (2 rows) today. The
/// cache keys on the rev, so an unpinned image of the same file is the small
/// one beside it.
#[test]
fn a_pinned_image_is_drawn_as_it_was_at_its_commit() {
    let (_dir, app, sha) = app_with_pinned_image(
        "- Pinned: ![then](/doks/shot.png@{sha})\n- Today: ![now](/doks/shot.png)",
    );
    let lines = app.detail_dlines();
    let slots: Vec<_> = lines
        .iter()
        .filter_map(|l| l.image.as_ref().filter(|s| s.row == 0))
        .collect();
    assert_eq!(slots.len(), 2, "{:?}", detail_texts(&app));
    assert_eq!(slots[0].rev.as_deref(), Some(sha.as_str()));
    assert_eq!(
        (slots[0].cols, slots[0].rows),
        (12, 6),
        "the pinned picture"
    );
    assert_eq!(slots[1].rev, None);
    assert_eq!((slots[1].cols, slots[1].rows), (4, 2), "today's picture");
    assert_eq!(image_pixel_rows(&app, 100, 40), 8, "both drawn");
    assert_eq!(app.inline_cache.borrow().len(), 2, "one entry per rev");
    // An unknown commit draws nothing, and does not crash.
    let (_dir, app, _) = app_with_pinned_image("- ![x](/doks/shot.png@0123456789abcdef)");
    assert!(image_rows(&app).is_empty());
}

/// yaks-bc4a: a pinned document (`x.md@<sha>`) draws its own images as they
/// were at its commit (the 120x120 picture, 6 rows), where the unpinned one
/// draws today's file (40x40, 2 rows).
#[test]
fn a_pinned_document_draws_its_images_at_its_commit() {
    let (_dir, mut app, sha) = app_with_pinned_image("Body.");
    let drawn = |app: &App| {
        let (rows, _) = app.attachment_rows().unwrap();
        let slot = rows.iter().find_map(|r| r.image.clone()).expect("drawn");
        (slot.rev, slot.rows, image_pixel_rows(app, 100, 40))
    };
    app.open_dest("/doks/pics.md");
    draw(&app, 100, 40);
    assert_eq!(drawn(&app), (None, 2, 2), "today's file");
    app.open_dest(&format!("/doks/pics.md@{sha}"));
    draw(&app, 100, 40);
    assert!(app.attach().unwrap().rev.is_some(), "pinned");
    assert_eq!(drawn(&app), (Some(sha), 6, 6), "the file at the commit");
}

/// yaks-91d9 + yaks-c5d7: a dok in the document viewer draws a lone image
/// in place, whether it is a yak's attachment (`<id>/<file>`) or a farm file
/// named from the root (`/sources/<id>/shot.png`, which used to be read as an
/// attachment and fail with "no such attachment").
#[test]
fn a_dok_in_the_viewer_draws_attachment_and_farm_root_images_in_place() {
    for (dest, place) in [
        ("t0/shot.png", None),
        (
            "/sources/2026-10-26-cc589301/shot.png",
            Some("sources/2026-10-26-cc589301"),
        ),
    ] {
        let (dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        let png = two_tone_png(120, 120);
        match place {
            None => put_attachment(&farm, "t0", "shot.png", &png),
            Some(d) => {
                std::fs::create_dir_all(farm.root().join(d)).unwrap();
                std::fs::write(farm.root().join(d).join("shot.png"), &png).unwrap();
            }
        }
        std::fs::create_dir_all(farm.root().join("doks")).unwrap();
        std::fs::write(
            farm.root().join("doks/pics.md"),
            format!("---\ntitle: Pics\n---\n\nBefore.\n\n![shot]({dest})\n\nAfter.\n"),
        )
        .unwrap();
        let mut app = App::with_farm(farm).unwrap();
        HeadlessApp::on_resize(&mut app, 100, 40);
        app.open_farm_doc("doks/pics.md", None, None);
        draw(&app, 100, 40);
        let (rows, _) = app.attachment_rows().unwrap();
        let reserved = rows.iter().filter(|r| r.image.is_some()).count();
        assert_eq!(reserved, 6, "{dest}: rows reserved for the image");
        assert_eq!(image_pixel_rows(&app, 100, 40), 6, "{dest}: drawn");
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// A dok in the viewer shows its note log as a yak's pane does (yaks-e052):
/// the description, then each note under a header row; `M` adds a note, which
/// is written as `update <dok> --note` writes it; a note anchor lands on the
/// note's header row.
#[test]
fn a_dok_in_the_viewer_shows_its_notes_and_m_adds_one() {
    let (dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
    std::fs::create_dir_all(farm.root().join("doks")).unwrap();
    std::fs::write(
        farm.root().join("doks/design.md"),
        "---\ntitle: Design\n---\n\nThe design.\n\n\
         #### 2026-09-09T10:00:00Z\n\n*alice · kind: review*\n\nFirst review note.\n\n\
         #### 2026-09-09T11:30:00Z\n\n*bob*\n\nSecond note, with a [link](/doks/design.md).\n",
    )
    .unwrap();
    let mut app = App::with_farm(farm).unwrap();
    HeadlessApp::on_resize(&mut app, 100, 30);
    app.open_farm_doc("doks/design.md", None, None);
    let frame = draw(&app, 100, 30);
    assert!(frame.contains("The design."), "{frame}");
    assert!(
        frame.contains("alice \u{b7} yesterday 10:00 UTC \u{b7} review"),
        "{frame}"
    );
    assert!(frame.contains("First review note."), "{frame}");
    assert!(frame.contains("bob \u{b7} yesterday 11:30 UTC"), "{frame}");
    assert!(
        !frame.contains("#### 2026"),
        "headings are header rows: {frame}"
    );
    // A note anchor lands on that note's header.
    let anchor = crate::links::parse_anchor("2026-09-09t113000z").unwrap();
    app.scroll_to_anchor(Some(&anchor));
    let (rows, _) = app.attachment_rows().unwrap();
    let line = app.attach().unwrap().nav.line;
    assert!(rows[line].text.contains("bob"), "{}", rows[line].text);
    // `M` opens the note editor; Ctrl-S appends the note to the file.
    press(&mut app, "M");
    match &app.overlay {
        Overlay::Edit(ed) => assert!(matches!(ed.action, EditAction::NoteOnDok(..))),
        _ => panic!("M in a dok's viewer should open the note editor"),
    }
    press(&mut app, "ia third note");
    ctrl_key(&mut app, 's');
    let text = std::fs::read_to_string(app.attach().unwrap().path.clone()).unwrap();
    assert!(text.contains("a third note"), "{text}");
    assert_eq!(crate::store::parse_notes(&text).len(), 3, "{text}");
    assert!(draw(&app, 100, 30).contains("a third note"));
    // A source has no note log: `M` says so and opens nothing.
    let _ = std::fs::remove_dir_all(dir);
}

/// yaks-be20: an evidence document attached to a yak embeds its images by
/// bare file name (`![x](shot.png)`, which any markdown viewer resolves
/// beside the file). In the viewer they are the yak's own attachments: drawn
/// in place, and the same link opens through its canonical `<id>/<file>`.
#[test]
fn a_markdown_attachment_draws_its_sibling_images_in_place() {
    let (dir, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
    put_attachment(&farm, "t0", "shot.png", &two_tone_png(120, 120));
    put_attachment(
        &farm,
        "t0",
        "evidence.md",
        b"# Evidence\n\nBefore.\n\n![shot](shot.png)\n\nAfter.\n",
    );
    let mut app = App::with_farm(farm).unwrap();
    HeadlessApp::on_resize(&mut app, 100, 40);
    app.open_dest("t0/evidence.md");
    assert!(app.attach().is_some(), "{:?}", app.notification);
    draw(&app, 100, 40);
    let (rows, _) = app.attachment_rows().unwrap();
    assert_eq!(rows.iter().filter(|r| r.image.is_some()).count(), 6);
    assert_eq!(image_pixel_rows(&app, 100, 40), 6, "drawn in place");
    // The link under the cursor is the canonical attachment path, so Enter
    // opens it like any attachment.
    let target = rows
        .iter()
        .flat_map(|r| r.links.iter())
        .find_map(|(_, _, t)| matches!(t, detail::Target::Artifact(_)).then(|| t.clone()))
        .expect("an attachment link");
    assert_eq!(target, detail::Target::Artifact("t0/shot.png".into()));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_broken_inline_image_is_not_retried_every_frame_and_draws_nothing() {
    let mut t0 = task("t0", "solo", Status::Hairy, 3, None);
    t0.body = "![shot](t0/shot.png)".into();
    let (_dir, farm) = temp_farm(&[t0]);
    // A PNG header that `into_dimensions` accepts, then garbage: layout
    // reserves rows, decode fails at draw time.
    let mut png = two_tone_png(40, 40);
    png.truncate(png.len() / 2);
    put_attachment(&farm, "t0", "shot.png", &png);
    let mut app = App::with_farm(farm).unwrap();
    HeadlessApp::on_resize(&mut app, 100, 30);
    enter_key(&mut app);
    for _ in 0..3 {
        assert_eq!(image_pixel_rows(&app, 100, 30), 0);
    }
    assert_eq!(app.inline_cache.borrow().len(), 1, "one remembered failure");
}

/// The attachment viewer's `E` (yaks-56c1): open the editor over the file.
fn edit_attachment(app: &mut App) -> &Editor {
    press(app, "E");
    match &app.overlay {
        Overlay::Edit(ed) => {
            assert!(matches!(ed.action, EditAction::EditAttachment(..)));
            ed
        }
        _ => panic!("E in the viewer should open the editor"),
    }
}

fn ctrl_key(app: &mut App, c: char) {
    handle_key(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
}

#[test]
fn e_in_the_viewer_edits_the_attachment_and_saves_it_back() {
    let (dir, mut app) = app_on_attachment("notes.md", b"- one\n- two");
    let path = dir.join(".yaks/t0/yaks/t0/notes.md");
    enter_key(&mut app);
    assert_eq!(edit_attachment(&mut app).text(), "- one\n- two");
    let frame = draw(&app, 100, 24);
    assert!(frame.contains("Edit t0/notes.md"), "{frame}");
    // Vim Normal on existing text: `i` inserts at the cursor (the start).
    press(&mut app, "i# Findings");
    enter_key(&mut app);
    press(&mut app, "**new** ");
    esc_key(&mut app);
    ctrl_key(&mut app, 's');
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "# Findings\n**new** - one\n- two"
    );
    assert_eq!(app.notification.as_deref(), Some("saved t0/notes.md"));
    // Back in the viewer, the new text rendered as markdown.
    assert!(app.attach().is_some());
    let frame = draw(&app, 100, 24);
    assert!(
        frame.contains("Findings") && !frame.contains("# Findings"),
        "{frame}"
    );
    assert!(
        frame.contains("new - one") && !frame.contains("**new**"),
        "{frame}"
    );
    assert!(frame.contains("E:edit"), "{frame}");
}

/// A markdown attachment with links, a footnote and a repeated word, for the
/// viewer's navigation (yaks-84e0).
const LINKED_NOTES: &[u8] = b"# Findings\n\nThe cache is slow[^1].\n\nSee [the docs](https://example.com/docs) and t0.\n\nThe cache again.\n\n[^1]: Measured twice.\n";

/// The viewer open on `notes.md` holding `LINKED_NOTES`, its pane measured.
fn viewer_on_linked_notes() -> (PathBuf, App) {
    let (dir, mut app) = app_on_attachment("notes.md", LINKED_NOTES);
    enter_key(&mut app);
    assert!(app.attach().is_some());
    draw(&app, 100, 24); // measure the pane
    (dir, app)
}

fn viewer_nav(app: &App) -> &super::linenav::LineNav {
    match app.attach() {
        Some(v) => &v.nav,
        None => panic!("the viewer should be open"),
    }
}

#[test]
fn the_viewer_moves_a_line_cursor_like_the_detail_pane() {
    // yaks-84e0: j/k/G/g move a cursor, not just the scroll.
    let (_dir, mut app) = viewer_on_linked_notes();
    assert_eq!(viewer_nav(&app).line, 0);
    press(&mut app, "jj");
    assert_eq!(viewer_nav(&app).line, 2);
    press(&mut app, "G");
    let last = viewer_nav(&app).line;
    assert!(last > 2);
    press(&mut app, "k");
    assert_eq!(viewer_nav(&app).line, last - 1);
    press(&mut app, "g");
    assert_eq!(viewer_nav(&app).line, 0);
}

#[test]
fn tab_in_the_viewer_moves_to_the_next_link_and_enter_follows_it() {
    let (_dir, mut app) = viewer_on_linked_notes();
    tab_key(&mut app); // the footnote reference
    let footnote_row = viewer_nav(&app).line;
    tab_key(&mut app); // the URL and the yak id
    let link_row = viewer_nav(&app).line;
    assert!(link_row > footnote_row);
    let frame = draw(&app, 100, 24);
    // The status bar shows where the URL points, as in the detail pane.
    assert_eq!(frame.lines().last().unwrap(), "→ https://example.com/docs");
    // Shift-Tab goes back; a footnote is followed within the file, `o` returns.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE),
    );
    assert_eq!(viewer_nav(&app).line, footnote_row);
    enter_key(&mut app);
    assert!(viewer_nav(&app).line > link_row, "on the definition");
    assert_eq!(app.notification.as_deref(), Some("→ [1] (o to go back)"));
    press(&mut app, "o");
    assert_eq!(viewer_nav(&app).line, footnote_row);
    assert!(app.attach().is_some());
}

#[test]
fn enter_on_a_yak_id_in_the_viewer_opens_that_yak() {
    let (_dir, mut app) = app_on_attachment("notes.md", b"About t0.\n");
    enter_key(&mut app);
    draw(&app, 100, 24);
    tab_key(&mut app);
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_id().as_deref(), Some("t0"));
}

#[test]
fn find_in_the_viewer_highlights_matches_and_n_cycles_them() {
    let (_dir, mut app) = viewer_on_linked_notes();
    press(&mut app, "/cache");
    let frame = draw(&app, 100, 24);
    assert_eq!(frame.lines().last().unwrap().trim_end(), "find: cache");
    enter_key(&mut app);
    let nav = viewer_nav(&app);
    assert_eq!(app.register.as_deref(), Some("cache"));
    let first = nav.line;
    press(&mut app, "n");
    let nav = viewer_nav(&app);
    assert_eq!(nav.matched, Some(1));
    assert!(nav.line > first, "stepped to the second match");
    assert_eq!(nav.line, nav.line.max(nav.scroll as usize), "and in view");
    // Esc drops the search first, then closes the viewer.
    esc_key(&mut app);
    assert_eq!(app.register, None);
    esc_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
}

#[test]
fn the_viewer_with_its_cursor_on_a_link() {
    // The frame attached to yaks-84e0 as evidence: the cursor row's
    // background and the current link's emphasis are styles, so the text
    // snapshot shows the layout and the status bar's link destination.
    let (_dir, mut app) = viewer_on_linked_notes();
    tab_key(&mut app);
    tab_key(&mut app);
    insta::assert_snapshot!(draw(&app, 100, 16));
}

// -- the viewer is part of the pane, not an overlay (yaks-0906) ------------

#[test]
fn with_a_dok_open_u_requests_a_sync_and_the_dok_stays_open() {
    let (_dir, mut app) = viewer_on_linked_notes();
    assert!(matches!(app.overlay, Overlay::None));
    press(&mut app, "U");
    assert!(matches!(app.pending_farm_op, Some(FarmOp::Sync)));
    assert!(app.attach().is_some(), "the dok stays open");
    app.pending_farm_op = None;
    press(&mut app, "W");
    assert!(matches!(app.pending_farm_op, Some(FarmOp::Commit)));
    assert!(app.attach().is_some());
}

#[test]
fn help_opens_over_a_dok_and_closing_it_returns_to_the_dok() {
    let (_dir, mut app) = viewer_on_linked_notes();
    tab_key(&mut app);
    let line = viewer_nav(&app).line;
    press(&mut app, "?");
    assert!(app.keys_popup);
    press(&mut app, "?");
    assert!(matches!(app.overlay, Overlay::Help(_)));
    let frame = draw(&app, 120, 24);
    assert!(frame.contains("Help — keys"), "{frame}");
    assert!(frame.contains("j/k scroll"), "the help hint: {frame}");
    // `?` closes it again; so does Esc, and neither closes the dok.
    press(&mut app, "?");
    assert!(matches!(app.overlay, Overlay::None));
    assert!(app.attach().is_some());
    press(&mut app, "?");
    esc_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(viewer_nav(&app).line, line, "the cursor is where it was");
    let frame = draw(&app, 120, 24);
    assert!(frame.contains("t0/notes.md  markdown"), "{frame}");
}

#[test]
fn hash_in_a_dok_opens_the_goto_picker_and_choosing_a_yak_closes_the_dok() {
    let (_dir, mut app) = viewer_on_linked_notes();
    press(&mut app, "#");
    assert!(matches!(app.overlay, Overlay::Fuzzy(_)));
    // Cancelling leaves the dok as it was.
    esc_key(&mut app);
    esc_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert!(app.attach().is_some());
    press(&mut app, "#");
    enter_key(&mut app);
    assert!(app.doc.is_none(), "another subject replaces the dok");
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.selected_id().as_deref(), Some("t0"));
}

#[test]
fn esc_from_a_dok_opened_from_a_yak_detail_returns_to_that_detail() {
    let (_dir, mut app) = viewer_on_linked_notes();
    assert_eq!(app.doc.as_ref().map(|d| d.from), Some(Focus::Detail));
    assert_eq!(app.surface_ctx(), keymap::Ctx::Viewer);
    esc_key(&mut app);
    assert!(app.doc.is_none());
    assert_eq!(app.focus, Focus::Detail);
    assert_eq!(app.surface_ctx(), keymap::Ctx::Detail);
    let frame = draw(&app, 100, 24);
    assert!(frame.contains("solo"), "the yak's detail: {frame}");
}

#[test]
fn switching_view_or_moving_to_another_row_closes_the_dok() {
    let (_dir, mut app) = viewer_on_linked_notes();
    app.jump_view(1);
    assert!(app.doc.is_none(), "a view switch closes the dok");
    assert_eq!(app.focus, Focus::List);
    let (_dir, mut app) = viewer_on_linked_notes();
    let pushed = app.history.back.len();
    app.detail_next_task(1);
    assert!(app.doc.is_none(), "J/K close the dok");
    assert_eq!(app.history.back.len(), pushed, "moving is not a jump");
}

#[test]
fn the_list_stays_drawn_beside_an_open_dok() {
    let (_dir, app) = viewer_on_linked_notes();
    let frame = draw(&app, 140, 24);
    let row = frame.lines().find(|l| l.contains("solo")).unwrap();
    assert!(row.contains("t0/notes.md"), "list left, dok right: {frame}");
    assert!(app.doc.is_some() && app.focus == Focus::Detail);
}

#[test]
fn cancelling_an_attachment_edit_leaves_the_file_unchanged() {
    let (dir, mut app) = app_on_attachment("run.log", b"line 1\n");
    let path = dir.join(".yaks/t0/yaks/t0/run.log");
    enter_key(&mut app);
    edit_attachment(&mut app);
    press(&mut app, "iextra");
    // Ctrl-C on typed text asks first; declining keeps the edit.
    ctrl_key(&mut app, 'c');
    assert!(matches!(app.overlay, Overlay::Confirm { .. }));
    press(&mut app, "n");
    assert!(matches!(app.overlay, Overlay::Edit(_)));
    ctrl_key(&mut app, 'c');
    press(&mut app, "y");
    assert!(app.attach().is_some(), "back to the viewer");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "line 1\n");
    // An untouched edit cancels straight back to the viewer.
    edit_attachment(&mut app);
    ctrl_key(&mut app, 'c');
    assert!(app.attach().is_some());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "line 1\n");
}

#[test]
fn an_attachment_changed_on_disk_meanwhile_is_not_overwritten() {
    let (dir, mut app) = app_on_attachment("run.log", b"line 1\n");
    let path = dir.join(".yaks/t0/yaks/t0/run.log");
    enter_key(&mut app);
    edit_attachment(&mut app);
    press(&mut app, "imine");
    std::fs::write(&path, "theirs\n").unwrap();
    ctrl_key(&mut app, 's');
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "theirs\n");
    match &app.overlay {
        Overlay::Edit(ed) => assert_eq!(ed.text(), "mineline 1\n"),
        _ => panic!("the editor stays open with the typed text"),
    }
    // A second save is a deliberate overwrite.
    ctrl_key(&mut app, 's');
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "mineline 1\n");
    assert!(app.attach().is_some());
}

#[test]
fn an_image_attachment_offers_no_edit() {
    // An image never reaches the viewer, so there is no `E` to press.
    let (dir, mut app) = app_on_attachment("shot.png", b"plain text but an image name");
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    press(&mut app, "E");
    assert!(!matches!(
        &app.overlay,
        Overlay::Edit(Editor {
            action: EditAction::EditAttachment(..),
            ..
        })
    ));
    assert_eq!(
        std::fs::read(dir.join(".yaks/t0/yaks/t0/shot.png")).unwrap(),
        b"plain text but an image name"
    );
}

#[test]
fn rendering_a_code_block_does_not_rebuild_rows_per_row() {
    // yaks-48d6: render_detail asked `block_hscroll` (and so `selected()`,
    // and so a full `rows()` rebuild) once per row of every no-wrap block, so
    // a long code block made each frame cost one view rebuild per code line.
    let mut t = task("c0", "Code", Status::Hairy, 3, None);
    let code: Vec<String> = (0..40).map(|i| format!("let x{i} = {i};")).collect();
    t.body = format!("Intro.\n\n```rust\n{}\n```", code.join("\n"));
    let mut app = App::new(vec![t]);
    enter_key(&mut app);
    draw(&app, 100, 60); // capture the pane width
    let before = super::viewmodel::ROWS_CALLS.with(|c| c.get());
    draw(&app, 100, 60);
    let per_frame = super::viewmodel::ROWS_CALLS.with(|c| c.get()) - before;
    assert!(
        per_frame <= 10,
        "one frame rebuilt the rows {per_frame} times (40 code rows on screen)"
    );
}

/// In-place block editing (yaks-597d): `E` on a body row and `M` edit one
/// content block inside the detail pane.
mod block_edit {
    use super::*;

    const DESC: &str = "The description.\n\n## Plan\n\n- one\n- two";

    /// A farm-backed yak: a description and two comments (the second a list,
    /// one item per source line), with the detail pane open and measured.
    fn app_with_comments() -> (std::path::PathBuf, App) {
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        let b = crate::store::append_note(DESC, "2026-01-01T00:00:00Z", Some("joel"), "first note");
        t.body = crate::store::append_note(
            &b,
            "2026-01-02T00:00:00Z",
            Some("agent-1"),
            "- alpha\n- beta\n- gamma",
        );
        let (dir, farm) = temp_farm(&[t]);
        let mut app = App::with_farm(farm).unwrap();
        app.detail_page = 27;
        enter_key(&mut app);
        let _ = draw(&app, 90, 30); // measure the pane width
        (dir, app)
    }

    fn ctrl(app: &mut App, c: char) {
        handle_key(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
    }

    /// Append `text` to the cursor's line from Normal mode (`A`, which edtui
    /// binds with SHIFT, then the text).
    fn append(app: &mut App, text: &str) {
        handle_key(app, KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT));
        typ(app, text);
    }

    fn body(app: &App) -> String {
        app.task("t0").unwrap().body.clone()
    }

    fn block_edit(app: &App) -> &BlockEdit {
        match &app.overlay {
            Overlay::BlockEdit(be) => be,
            _ => panic!("expected the in-place editor"),
        }
    }

    #[test]
    fn e_on_a_comment_row_opens_the_editor_on_the_source_line_under_the_cursor() {
        let (_d, mut app) = app_with_comments();
        app.detail.line = dline_of(&app, "beta");
        handle_key(&mut app, key('E'));
        let be = block_edit(&app);
        assert!(matches!(
            &be.editor.action,
            EditAction::Block { block: 2, .. }
        ));
        assert_eq!(be.editor.text(), "- alpha\n- beta\n- gamma");
        assert_eq!(
            be.editor.state.borrow().cursor.row,
            1,
            "source line of `beta`"
        );
        // Shows raw source in place, under its own header, bar in the gutter.
        let frame = draw(&app, 90, 30);
        assert!(frame.contains("┃- beta"), "{frame}");
        assert!(frame.contains("agent-1 · "), "{frame}");
        assert!(
            frame.contains("editing · Ctrl-S save · Ctrl-C cancel"),
            "{frame}"
        );
        // ...and the other blocks stay rendered around it.
        assert!(frame.contains("The description."), "{frame}");
        assert!(frame.contains("first note"), "{frame}");
    }

    #[test]
    fn e_on_the_description_edits_block_zero() {
        let (_d, mut app) = app_with_comments();
        app.detail.line = dline_of(&app, "The description.");
        handle_key(&mut app, key('E'));
        assert!(matches!(
            &block_edit(&app).editor.action,
            EditAction::Block { block: 0, .. }
        ));
        assert_eq!(block_edit(&app).editor.state.borrow().cursor.row, 0);
    }

    #[test]
    fn e_on_a_header_row_still_opens_the_form() {
        let (_d, mut app) = app_with_comments();
        app.detail.line = dline_of(&app, "Title:");
        handle_key(&mut app, key('E'));
        assert!(matches!(app.overlay, Overlay::Create(_)));
    }

    #[test]
    fn rows_above_the_editor_stay_put() {
        let (_d, mut app) = app_with_comments();
        let before = pane_rows(&draw(&app, 90, 30));
        app.detail.line = dline_of(&app, "beta");
        handle_key(&mut app, key('E'));
        let after = pane_rows(&draw(&app, 90, 30));
        let header = after
            .iter()
            .position(|l| l.contains("agent-1 · "))
            .expect("the edited block's header");
        assert_eq!(app.detail.scroll, 0, "no scroll needed: the editor fits");
        assert_eq!(&before[..header - 1], &after[..header - 1]);
    }

    #[test]
    fn ctrl_s_saves_only_that_block() {
        let (_d, mut app) = app_with_comments();
        let before = body(&app);
        app.detail.line = dline_of(&app, "beta");
        handle_key(&mut app, key('E'));
        // Normal mode, cursor on `- beta`: append to the line.
        append(&mut app, "!");
        ctrl(&mut app, 's');
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(body(&app), before.replace("- beta", "- beta!"));
        // The description and the first comment are byte-identical.
        let a = content::parse(&before);
        let b = content::parse(&body(&app));
        assert_eq!(a[0], b[0]);
        assert_eq!(a[1], b[1]);
        assert_ne!(a[2], b[2]);
    }

    /// yaks-b8cd: a comment's metadata shows compactly in its header
    /// (`kind` first, then `key value`), and editing the comment keeps it.
    #[test]
    fn a_comment_header_shows_its_metadata_and_an_edit_keeps_it() {
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        let b = crate::store::append_note_meta(
            DESC,
            "2026-01-01T00:00:00Z",
            Some("tex-1"),
            &[("kind", "checkpoint"), ("commit", "47076b0")],
            "Atlas and UVs done.",
        );
        t.body = crate::store::append_note(&b, "2026-01-02T00:00:00Z", Some("joel"), "plain");
        let (_d, farm) = temp_farm(&[t]);
        let mut app = App::with_farm(farm).unwrap();
        app.detail_page = 27;
        enter_key(&mut app);
        let frame = draw(&app, 90, 30);
        assert!(
            frame.contains("tex-1 \u{b7} ")
                && frame.contains(" \u{b7} checkpoint \u{b7} commit 47076b0 "),
            "{frame}"
        );
        assert!(
            !frame.contains("kind:"),
            "metadata lines must not leak: {frame}"
        );
        insta::assert_snapshot!("comment_header_with_metadata", frame);

        let before = body(&app);
        app.detail.line = dline_of(&app, "Atlas");
        handle_key(&mut app, key('E'));
        append(&mut app, "!");
        ctrl(&mut app, 's');
        assert_eq!(body(&app), before.replace("done.", "done.!"));
        assert!(body(&app).contains("kind: checkpoint\ncommit: 47076b0\n---\n"));
    }

    #[test]
    fn ctrl_s_without_edits_changes_nothing() {
        let (_d, mut app) = app_with_comments();
        let before = body(&app);
        app.detail.line = dline_of(&app, "first note");
        handle_key(&mut app, key('E'));
        ctrl(&mut app, 's');
        assert_eq!(body(&app), before);
        assert_eq!(app.notification.as_deref(), Some("t0 unchanged"));
    }

    #[test]
    fn saving_the_description_leaves_the_comments_alone() {
        let (_d, mut app) = app_with_comments();
        let before = body(&app);
        app.detail.line = dline_of(&app, "The description.");
        handle_key(&mut app, key('E'));
        append(&mut app, " edited");
        ctrl(&mut app, 's');
        assert_eq!(
            body(&app),
            before.replacen("The description.", "The description. edited", 1)
        );
    }

    /// yaks-9f5c: a note another writer appends while the editor is open
    /// survives the save.
    #[test]
    fn saving_keeps_a_note_appended_meanwhile() {
        let (_d, mut app) = app_with_comments();
        app.detail.line = dline_of(&app, "The description.");
        handle_key(&mut app, key('E'));
        let other = crate::farm::TaskEdit {
            note: Some("written by another shed".into()),
            ..Default::default()
        };
        app.farm.as_ref().unwrap().update("t0", other).unwrap();
        append(&mut app, " edited");
        ctrl(&mut app, 's');
        assert!(matches!(app.overlay, Overlay::None));
        let now = body(&app);
        assert!(now.starts_with("The description. edited\n"), "{now}");
        assert!(now.contains("- gamma"), "{now}");
        assert!(now.ends_with("\n\nwritten by another shed"), "{now}");
        assert_eq!(app.notification.as_deref(), Some("t0 updated"));
    }

    /// yaks-9f5c: a concurrent rewrite is a conflict: nothing is written and
    /// the editor reopens on the fresh yak holding the user's text.
    #[test]
    fn a_conflicting_save_writes_nothing_and_keeps_the_text() {
        let (_d, mut app) = app_with_comments();
        app.detail.line = dline_of(&app, "beta");
        handle_key(&mut app, key('E'));
        let theirs = body(&app).replace("first note", "their rewrite");
        let other = crate::farm::TaskEdit {
            description: Some(theirs.clone()),
            ..Default::default()
        };
        app.farm.as_ref().unwrap().update("t0", other).unwrap();
        append(&mut app, "!");
        ctrl(&mut app, 's');
        assert_eq!(body(&app), theirs, "nothing written; the App reloaded");
        let be = block_edit(&app);
        assert_eq!(be.editor.text(), "- alpha\n- beta!\n- gamma");
        assert!(be.is_dirty(), "a cancel still asks");
        assert_eq!(
            app.notification.as_deref(),
            Some("t0 changed on disk; not saved: review and Ctrl-S again")
        );
        let frame = draw(&app, 90, 30);
        assert!(frame.contains("their rewrite"), "{frame}");
        assert!(frame.contains("┃- beta!"), "{frame}");
        // Saving again goes against the fresh body and keeps their rewrite.
        ctrl(&mut app, 's');
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(body(&app), theirs.replace("- beta", "- beta!"));
    }

    #[test]
    fn after_saving_the_line_cursor_stays_on_the_same_source_line() {
        let (_d, mut app) = app_with_comments();
        app.detail.line = dline_of(&app, "beta");
        handle_key(&mut app, key('E'));
        append(&mut app, "!");
        ctrl(&mut app, 's');
        assert_eq!(app.detail.line, dline_of(&app, "beta!"));
    }

    #[test]
    fn m_adds_a_comment_at_the_end() {
        let (_d, mut app) = app_with_comments();
        let before = body(&app);
        handle_key(&mut app, key('M'));
        assert!(matches!(
            &block_edit(&app).editor.action,
            EditAction::Comment(_)
        ));
        let frame = draw(&app, 90, 30);
        assert!(frame.contains("· now"), "provisional header:\n{frame}");
        assert!(
            frame.contains("• gamma"),
            "the comments stay visible:\n{frame}"
        );
        typ(&mut app, "a fresh note");
        ctrl(&mut app, 's');
        assert!(matches!(app.overlay, Overlay::None));
        let now = body(&app);
        assert!(now.starts_with(&before), "existing blocks untouched");
        assert!(now.ends_with("\n\na fresh note"), "{now:?}");
        let blocks = content::parse(&now);
        assert_eq!(blocks.len(), 4);
        // The line cursor sits on the new comment's header.
        assert_eq!(
            app.detail_dlines()[app.detail.line].src.map(|s| s.block),
            Some(3)
        );
    }

    #[test]
    fn an_empty_new_comment_is_not_saved() {
        let (_d, mut app) = app_with_comments();
        let before = body(&app);
        handle_key(&mut app, key('M'));
        ctrl(&mut app, 's');
        assert_eq!(body(&app), before);
        assert_eq!(app.notification.as_deref(), Some("comment cancelled"));
    }

    #[test]
    fn esc_esc_with_edits_asks_to_confirm_and_n_returns_to_the_editor() {
        let (_d, mut app) = app_with_comments();
        let before = body(&app);
        app.detail.line = dline_of(&app, "beta");
        handle_key(&mut app, key('E'));
        append(&mut app, "!");
        esc_key(&mut app);
        esc_key(&mut app); // rapid double-Esc = cancel
        assert!(matches!(app.overlay, Overlay::Confirm { .. }));
        // The editor region stays drawn behind the prompt.
        assert!(draw(&app, 90, 30).contains("┃- beta!"));
        press(&mut app, "n");
        assert_eq!(block_edit(&app).editor.text(), "- alpha\n- beta!\n- gamma");
        esc_key(&mut app);
        esc_key(&mut app);
        press(&mut app, "y");
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(body(&app), before, "nothing saved");
        assert_eq!(app.notification.as_deref(), Some("changes discarded"));
    }

    #[test]
    fn ctrl_c_without_edits_cancels_at_once() {
        let (_d, mut app) = app_with_comments();
        app.detail.line = dline_of(&app, "beta");
        handle_key(&mut app, key('E'));
        ctrl(&mut app, 'c');
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.notification.as_deref(), Some("cancelled"));
    }

    #[test]
    fn a_tall_editor_is_capped_and_scrolls_inside() {
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        let long: Vec<String> = (0..60).map(|i| format!("- item {i}")).collect();
        t.body = format!("Intro.\n\n{}", long.join("\n"));
        let (_d, farm) = temp_farm(&[t]);
        let mut app = App::with_farm(farm).unwrap();
        app.detail_page = 27;
        enter_key(&mut app);
        let _ = draw(&app, 90, 30);
        app.detail.line = dline_of(&app, "item 40");
        handle_key(&mut app, key('E'));
        let lines = app.detail_dlines();
        let rows = lines
            .iter()
            .filter(|l| l.kind == detail::Kind::Editor)
            .count();
        assert!(rows < 27, "{rows} editor rows must leave context");
        assert_eq!(app.edit_slot().unwrap().rows, rows);
        // The whole editor is on screen, and the cursor's item is in it.
        let frame = draw(&app, 90, 30);
        assert!(frame.contains("┃- item 40"), "{frame}");
        let first = lines
            .iter()
            .position(|l| l.kind == detail::Kind::Editor)
            .unwrap();
        let (top, shown) = (
            app.detail.scroll as usize,
            app.detail_rows_shown(app.detail.scroll),
        );
        assert!(
            first > top && first + rows <= top + shown,
            "editor within the viewport"
        );
    }

    /// yaks-6f42: the link picker takes the editor's rows out of the detail
    /// pane while it is open (the scroll is clamped to what is left), so a pick
    /// or a cancel must scroll the editor back into view.
    #[test]
    fn returning_from_the_link_picker_shows_the_editor_again() {
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        let long: Vec<String> = (0..60).map(|i| format!("- item {i}")).collect();
        t.body = format!("Intro.\n\n{}", long.join("\n"));
        for pick in [true, false] {
            let (_d, farm) = temp_farm(&[t.clone()]);
            let mut app = App::with_farm(farm).unwrap();
            app.detail_page = 27;
            enter_key(&mut app);
            let _ = draw(&app, 90, 30);
            handle_key(&mut app, key('M'));
            typ(&mut app, "see yak-t0");
            tab(&mut app);
            assert!(matches!(app.overlay, Overlay::Fuzzy(_)), "picker open");
            let _ = draw(&app, 90, 30);
            if pick {
                handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            } else {
                ctrl(&mut app, 'c');
            }
            assert!(app.block_edit().is_some(), "back in the editor");
            let frame = draw(&app, 90, 30);
            assert!(
                frame.contains("see "),
                "pick={pick}: the editor is on screen\n{frame}"
            );
            assert!(
                frame.contains("now ─"),
                "pick={pick}: its header too\n{frame}"
            );
        }
    }

    #[test]
    fn typing_grows_the_editor_and_keeps_it_on_screen() {
        let (_d, mut app) = app_with_comments();
        handle_key(&mut app, key('M'));
        let rows = |app: &App| {
            app.detail_dlines()
                .iter()
                .filter(|l| l.kind == detail::Kind::Editor)
                .count()
        };
        let before = rows(&app);
        for _ in 0..5 {
            handle_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        }
        assert!(rows(&app) > before);
        assert!(draw(&app, 90, 30).contains("now ─"));
    }
}

/// Memoized rows and detail lines (yaks-bc30): `ROWS_CALLS` / `DLINES_CALLS`
/// count the actual rebuilds, and every cache hit is checked against a fresh
/// build under `cfg(test)`, so a stale cache cannot pass silently.
mod memo {
    use super::*;
    use crate::tui::{memo::DLINES_CALLS, viewmodel::ROWS_CALLS};

    fn counts() -> (usize, usize) {
        (ROWS_CALLS.with(|c| c.get()), DLINES_CALLS.with(|c| c.get()))
    }

    /// Rebuilds `(rows, detail lines)` done while running `f`.
    fn builds(f: impl FnOnce()) -> (usize, usize) {
        let (r, d) = counts();
        f();
        let (r2, d2) = counts();
        (r2 - r, d2 - d)
    }

    /// A farm-ish app: `n` hairy yaks, the first with a long code block, the
    /// detail pane focused and measured.
    fn app_in_detail() -> App {
        let mut tasks: Vec<Task> = (0..30)
            .map(|i| {
                task(
                    &format!("t{i:02}"),
                    &format!("yak {i}"),
                    Status::Hairy,
                    3,
                    None,
                )
            })
            .collect();
        let code: Vec<String> = (0..30).map(|i| format!("let x{i} = {i};")).collect();
        tasks[0].body = format!("Intro.\n\n```rust\n{}\n```\n\nTail.", code.join("\n"));
        let mut app = App::new(tasks);
        let _ = draw(&app, 100, 40);
        enter_key(&mut app);
        let _ = draw(&app, 100, 40);
        app
    }

    #[test]
    fn a_detail_keypress_rebuilds_the_rows_and_lines_at_most_once() {
        let mut app = app_in_detail();
        for k in ['j', 'j', 'k', 'l', 'h', 'l'] {
            let b = builds(|| {
                handle_key(&mut app, key(k));
                let _ = draw(&app, 100, 40);
            });
            assert!(b.0 <= 1 && b.1 <= 1, "{k:?} rebuilt rows/lines {b:?} times");
        }
    }

    #[test]
    fn a_plain_redraw_and_a_cursor_move_inside_the_pane_rebuild_nothing() {
        let mut app = app_in_detail();
        let _ = draw(&app, 100, 40); // warm
        let b = builds(|| {
            let _ = draw(&app, 100, 40);
            let _ = draw(&app, 100, 40);
            handle_key(&mut app, key('j')); // same selection: no change of input
            let _ = draw(&app, 100, 40);
        });
        assert_eq!(b, (0, 0));
    }

    #[test]
    fn changing_the_selection_rebuilds_the_lines_once_and_not_the_rows() {
        let mut app = App::new(
            (0..5)
                .map(|i| task(&format!("t{i}"), "yak", Status::Hairy, 3, None))
                .collect(),
        );
        let _ = app.detail_dlines();
        let b = builds(|| {
            handle_key(&mut app, key('j'));
            let _ = draw(&app, 100, 20);
            let _ = app.detail_dlines();
            let _ = app.detail_dlines();
        });
        assert_eq!(b, (0, 1));
    }

    #[test]
    fn every_input_change_shows_up_in_the_next_read() {
        // Each step changes one input; the next reads must equal a fresh
        // build (the hit path asserts that) and reflect the change.
        let mut app = App::new(vec![
            task("a0", "Root", Status::Hairy, 2, None),
            task("a1", "Child", Status::Hairy, 2, Some("a0")),
            task("b0", "Other", Status::Hairy, 1, None),
        ]);
        let _ = draw(&app, 80, 20);
        assert_eq!(app.row_count(), 3);
        app.collapsed.insert("a0".into());
        assert_eq!(app.row_count(), 2);
        app.collapsed.clear();
        assert_eq!(app.row_count(), 3);
        app.filter.search = Some("other".into());
        assert_eq!(app.row_count(), 1, "only the match is left");
        assert_eq!(app.selected_id().as_deref(), Some("b0"));
        app.filter.types = vec!["nope".into()];
        assert_eq!(app.row_count(), 0);
        app.filter = FilterSpec::default();
        app.family_scope
            .insert("status:hairy".into(), view::FamilyScope::Lone);
        let _ = app.rows();
        app.family_scope.clear();
        app.set_view(1); // Shaving
        assert_eq!(app.row_count(), 0);
        app.set_view(0);
        // Farm data replaced (with `touch`): the new title is shown.
        let sel = app.selected_id().unwrap();
        let at = app.all.iter().position(|t| t.id == sel).unwrap();
        app.all[at].title = "Renamed".into();
        app.touch();
        assert_eq!(app.selected().unwrap().title, "Renamed");
        // Detail lines follow the width, the selection and the data.
        let w0 = app.detail_dlines().len();
        app.all[at].body = "one\n\ntwo\n\nthree".into();
        app.touch();
        assert!(app.detail_dlines().len() > w0);
        app.detail_width.set(20);
        let narrow = app.detail_dlines().len();
        app.detail_width.set(120);
        assert!(app.detail_dlines().len() <= narrow);
    }

    #[test]
    fn the_clock_minute_invalidates_relative_dates() {
        let mut t = task("a0", "Root", Status::Hairy, 2, None);
        t.created = Some("2026-09-10T11:55:00Z".into());
        let mut app = App::new(vec![t]);
        let _ = draw(&app, 80, 20);
        let text = |app: &App| {
            app.detail_dlines()
                .iter()
                .map(|l| l.text.clone())
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert!(text(&app).contains("5m ago"));
        let later = chrono::DateTime::parse_from_rfc3339("2026-09-10T12:10:00Z")
            .unwrap()
            .to_utc();
        app.clock = when::Clock::Fixed(later, chrono::FixedOffset::east_opt(0).unwrap());
        assert!(text(&app).contains("15m ago"));
    }

    #[test]
    #[should_panic(expected = "stale rows cache")]
    fn a_missed_touch_is_caught_by_the_test_assertion() {
        let mut app = App::new(vec![task("a0", "Root", Status::Hairy, 2, None)]);
        let _ = app.rows(); // fill the cache
        app.all.push(task("a1", "New", Status::Hairy, 2, None)); // no touch()
        let _ = app.rows();
    }

    // -- farm git-state chip + W/U keys (yaks-ce5d) --------------------------

    fn with_chip(dirty: usize, sync: Option<(Option<&str>, usize, usize)>) -> App {
        let mut app = sample();
        app.farm_sync = Some(FarmSync {
            dirty,
            sync: sync.map(|(upstream, ahead, behind)| crate::status::SyncState {
                branch: "yaks".into(),
                upstream: upstream.map(String::from),
                ahead,
                behind,
            }),
        });
        app
    }

    #[test]
    fn chip_is_absent_when_the_farm_is_clean_and_up_to_date() {
        let app = with_chip(0, Some((Some("origin/yaks"), 0, 0)));
        insta::assert_snapshot!(draw(&app, 140, 8));
    }

    #[test]
    fn chip_shows_the_uncommitted_count() {
        insta::assert_snapshot!(draw(&with_chip(3, None), 140, 8));
    }

    #[test]
    fn chip_shows_ahead_and_behind() {
        let app = with_chip(2, Some((Some("origin/yaks"), 2, 1)));
        insta::assert_snapshot!(draw(&app, 140, 8));
    }

    #[test]
    fn chip_says_not_published_without_an_upstream() {
        insta::assert_snapshot!(draw(&with_chip(0, Some((None, 0, 0))), 140, 8));
    }

    #[test]
    fn chip_sits_right_of_a_notification() {
        let mut app = with_chip(1, None);
        app.notification = Some("syncing…".into());
        insta::assert_snapshot!(draw(&app, 140, 8));
    }

    #[test]
    fn chip_goes_compact_when_the_tabs_leave_little_room() {
        // 120 columns: `● 1 uncommitted not published` does not fit, `●1 unpub` does.
        insta::assert_snapshot!(draw(&with_chip(1, Some((None, 0, 0))), 120, 8));
    }

    #[test]
    fn chip_yields_when_the_tabs_leave_no_room() {
        insta::assert_snapshot!(draw(&with_chip(3, None), 30, 6));
    }

    #[test]
    fn only_behind_is_a_warning() {
        let segs = FarmSync {
            dirty: 1,
            sync: Some(crate::status::SyncState {
                branch: "yaks".into(),
                upstream: Some("origin/yaks".into()),
                ahead: 2,
                behind: 1,
            }),
        }
        .segments(false);
        assert_eq!(
            segs,
            vec![
                ("● 1 uncommitted".to_string(), false),
                ("↑2".to_string(), false),
                ("↓1".to_string(), true),
            ]
        );
    }

    #[test]
    fn help_lists_the_commit_and_sync_keys() {
        let text: String = help_content(&Keymap::default())
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|s| s.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Commit the farm"), "{text}");
        assert!(text.contains("Sync the farm"), "{text}");
    }

    #[test]
    fn help_overlay_shows_the_farm_keys() {
        let mut app = sample();
        app.overlay = Overlay::Help(55);
        insta::assert_snapshot!(draw(&app, 100, 20));
    }

    fn git_in(dir: &std::path::Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    #[test]
    fn w_commits_a_dirty_team_farm_and_the_chip_goes() {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        git_in(&proj, &["init", "-q"]);
        git_in(&proj, &["config", "user.name", "t"]);
        git_in(&proj, &["config", "user.email", "t@t"]);
        git_in(&proj, &["add", "."]);
        git_in(&proj, &["commit", "-q", "-m", "init"]);
        let mut app = App::with_farm(farm).unwrap();
        assert_eq!(app.farm_sync.as_ref().map(|f| f.dirty), Some(0));
        assert!(!draw(&app, 140, 8).contains("uncommitted"));

        // A TUI mutation dirties the farm; the chip appears via the reload.
        press(&mut app, "Sn");
        enter_key(&mut app);
        // The yak's file, plus `.yaks/.gitignore` that the first write creates.
        assert_eq!(app.farm_sync.as_ref().map(|f| f.dirty), Some(2));
        assert!(draw(&app, 140, 8).contains("● 2 uncommitted"));

        // W queues the commit and says so; nothing is committed until it runs.
        handle_key(&mut app, key('W'));
        assert_eq!(app.notification.as_deref(), Some("committing…"));
        assert_eq!(app.farm_sync.as_ref().map(|f| f.dirty), Some(2));
        app.run_pending_farm_op();
        let note = app.notification.clone().unwrap();
        assert!(note.starts_with("committed "), "{note}");
        assert!(!note.contains('\n'));
        assert_eq!(app.farm_sync.as_ref().map(|f| f.dirty), Some(0));
        assert!(!draw(&app, 140, 8).contains("uncommitted"));
        let log = std::process::Command::new("git")
            .arg("-C")
            .arg(&proj)
            .args(["log", "--oneline"])
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&log.stdout).lines().count(), 2);
    }

    #[test]
    fn w_on_a_clean_farm_says_so_and_u_on_a_non_branch_farm_errors_in_one_line() {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        git_in(&proj, &["init", "-q"]);
        git_in(&proj, &["add", "."]);
        git_in(
            &proj,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-q",
                "-m",
                "i",
            ],
        );
        let mut app = App::with_farm(farm).unwrap();
        handle_key(&mut app, key('W'));
        app.run_pending_farm_op();
        assert_eq!(app.notification.as_deref(), Some("nothing to commit"));
        handle_key(&mut app, key('U'));
        assert_eq!(app.notification.as_deref(), Some("syncing…"));
        app.run_pending_farm_op();
        let note = app.notification.clone().unwrap();
        assert!(note.starts_with("error: "), "{note}");
        assert!(!note.contains('\n'));
    }

    #[test]
    fn w_and_u_do_nothing_without_a_farm() {
        let mut app = sample();
        handle_key(&mut app, key('W'));
        handle_key(&mut app, key('U'));
        assert!(app.notification.is_none() && app.pending_farm_op.is_none());
    }
}

fn with_due(mut t: Task, due: &str) -> Task {
    t.fields
        .set("due", &crate::fields::Value::Plain(due.into()));
    t
}

/// The Due view and the overdue chip (yaks-f561). The test clock is 2026-09-10.
fn due_sample() -> App {
    App::new(vec![
        with_due(
            task("t0", "late a day", Status::Hairy, 2, None),
            "2026-09-09",
        ),
        with_due(
            task("t1", "late a week", Status::Shaving, 3, None),
            "2026-09-03",
        ),
        with_due(
            task("t2", "due today", Status::Hairy, 3, None),
            "2026-09-10",
        ),
        with_due(
            task("t3", "next month", Status::Hairy, 3, None),
            "2026-10-10",
        ),
        with_due(
            task("t4", "done late", Status::Shorn, 3, None),
            "2026-09-01",
        ),
        with_due(task("t5", "dropped", Status::Dead, 3, None), "2026-09-01"),
        task("t6", "undated", Status::Hairy, 4, None),
    ])
}

#[test]
fn the_due_view_lists_open_dated_yaks_soonest_first() {
    let mut app = due_sample();
    let i = app
        .views
        .iter()
        .position(|v| v.key == "due")
        .expect("a Due view");
    assert!(!app.views[i].pinned, "like Inbox: reached from the picker");
    app.set_view(i);
    let ids: Vec<&str> = app
        .rows()
        .iter()
        .map(|r| r.yak().unwrap().id.as_str())
        .collect();
    // Overdue first (oldest deadline first), then today, then later; a shorn,
    // a dead and an undated yak are not due.
    assert_eq!(ids, vec!["t1", "t0", "t2", "t3"]);
    assert_eq!(app.view_count(&app.views[i]), 4);
    insta::assert_snapshot!(draw(&app, 72, 10));
}

/// yaks-bdfb. The test clock is 2026-09-10: a weekly yak shorn with `due:`
/// 09-05 regrows 09-12, between a yak due 09-09 and one due 09-30.
fn regrow_sample() -> App {
    let weekly = |id: &str, title: &str, status: Status, due: &str, every: Option<&str>| {
        let mut t = with_due(task(id, title, status, 3, None), due);
        if let Some(e) = every {
            t.fields
                .set("every", &crate::fields::Value::Plain(e.into()));
        }
        t
    };
    App::new(vec![
        weekly("t0", "late a day", Status::Hairy, "2026-09-09", None),
        weekly("t1", "next month", Status::Hairy, "2026-09-30", None),
        weekly(
            "t2",
            "sweep the queue",
            Status::Shorn,
            "2026-09-05",
            Some("P1W"),
        ),
        weekly("t3", "shorn, no every", Status::Shorn, "2026-09-11", None),
        weekly(
            "t4",
            "monthly tidy",
            Status::Shorn,
            "2026-09-01",
            Some("P1M"),
        ),
    ])
}

#[test]
fn the_due_view_mixes_in_yaks_that_will_regrow_dimmed() {
    let mut app = regrow_sample();
    let i = app.views.iter().position(|v| v.key == "due").unwrap();
    app.set_view(i);
    let rows = app.rows();
    let seen: Vec<(&str, bool)> = rows
        .iter()
        .map(|r| (r.yak().unwrap().id.as_str(), r.ghost))
        .collect();
    // By date: 09-09, the weekly's 09-12, 09-30, the monthly's 10-01; the
    // shorn yak with no `every:` is not there. The regrowing rows are dim
    // context, so the tab counts only the two open ones.
    assert_eq!(
        seen,
        [("t0", false), ("t2", true), ("t1", false), ("t4", true)]
    );
    drop(rows);
    assert_eq!(app.view_count(&app.views[i]), 2);
    let frame = draw(&app, 72, 10);
    assert!(frame.contains("regrows 2026-09-12"), "{frame}");
    assert!(frame.contains("regrows 2026-10-01"), "{frame}");
    insta::assert_snapshot!(draw(&app, 72, 10));
    // No other view lists them as due: Shorn lists them as shorn yaks only.
    app.set_view(2);
    assert!(!draw(&app, 72, 10).contains("regrows"));
}

#[test]
fn the_overdue_chip_counts_open_late_yaks_on_every_tab() {
    let mut app = due_sample();
    assert_eq!(
        app.overdue_count(),
        2,
        "a day late and a week late; today is not late yet"
    );
    let chip = |app: &App, w: u16| draw(app, w, 6).lines().next().unwrap().to_string();
    // (A width-2 glyph takes two cells in the frame, so the gap after it reads
    // wider than the one space the chip writes.)
    let wide = chip(&app, 130);
    assert!(
        wide.contains('\u{23f0}') && wide.contains("2 overdue"),
        "{wide}"
    );
    // The same on another tab: it counts the farm, not the view's rows.
    app.set_view(3);
    assert!(chip(&app, 130).contains("2 overdue"));
    // Too narrow for the words, it shortens like the git chip does (117
    // columns here; "Pinned" is a letter shorter than "Starred"); with no
    // room at all it is left out rather than cut.
    let narrow = chip(&app, 117);
    assert!(
        narrow.contains('\u{23f0}') && !narrow.contains("overdue"),
        "{narrow}"
    );
    // (Narrow tabs shrink to their icons before the chip gives way, so that takes a narrower row
    // than it once did.)
    assert!(chip(&app, 100).contains('\u{23f0}'), "{}", chip(&app, 100));
    assert!(!chip(&app, 44).contains('\u{23f0}'), "{}", chip(&app, 44));
    // Nothing late, no chip.
    let calm = App::new(vec![with_due(
        task("c0", "later", Status::Hairy, 3, None),
        "2026-12-01",
    )]);
    assert_eq!(calm.overdue_count(), 0);
    assert!(!chip(&calm, 130).contains('\u{23f0}'));
}

#[test]
fn the_due_view_survives_a_saved_views_file_that_predates_it() {
    // A views file from before the Due tab: it lands next to Inbox, unpinned.
    let entries: Vec<serde_json::Value> = ["status:hairy", "recent", "inbox", "working-set"]
        .iter()
        .map(|k| serde_json::json!({"key": k, "name": null, "pinned": true}))
        .collect();
    let out = crate::views::reconcile(&entries, view::default_views());
    let keys: Vec<&str> = out.iter().map(|v| v.key.as_str()).collect();
    let at = keys
        .iter()
        .position(|k| *k == "due")
        .expect("Due was added");
    assert_eq!(keys[at - 1], "inbox", "{keys:?}");
    assert!(!out[at].pinned);
    assert!(out[at].spec.due_only && out[at].lens.sort.key == crate::lens::SortKey::Due);
}

#[test]
fn an_overdue_date_shows_red_on_the_list_row_and_in_the_detail() {
    // The test clock is 2026-09-10: one yak a day late, one not due yet, one
    // shorn (never late), one with no date.
    let app = App::new(vec![
        with_due(task("t0", "late one", Status::Hairy, 2, None), "2026-09-09"),
        with_due(task("t1", "not yet", Status::Hairy, 3, None), "2026-09-30"),
        with_due(
            task("t2", "done late", Status::Shorn, 3, None),
            "2026-09-01",
        ),
        task("t3", "undated", Status::Hairy, 4, None),
    ]);
    insta::assert_snapshot!(draw(&app, 72, 10));

    // The overdue date is red; the future one is dim. The cursor goes to the
    // undated row: the selected row's style resets the foreground.
    let mut app = app;
    down_key(&mut app);
    down_key(&mut app);
    let mut term = Terminal::new(ratatui::backend::TestBackend::new(72, 10)).unwrap();
    term.draw(|f| render(&app, f)).unwrap();
    let buf = term.backend().buffer();
    // Cell columns, not string offsets: the status emoji are two cells wide.
    let date_fg = |row_text: &str, date: &str| {
        let row =
            |y: u16| -> Vec<&str> { (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect() };
        let y = (0..buf.area.height)
            .find(|&y| row(y).concat().contains(row_text))
            .unwrap();
        let first = &date[..1];
        let x = (0..buf.area.width)
            .find(|&x| {
                let tail: String = row(y)[x as usize..].concat();
                buf[(x, y)].symbol() == first && tail.starts_with(date)
            })
            .expect(date);
        buf[(x, y)].fg
    };
    assert_eq!(date_fg("late one", "2026-09-09"), Color::Red);
    assert_eq!(date_fg("not yet", "2026-09-30"), Color::DarkGray);

    // The detail header carries the warning accent when overdue, and a plain
    // row otherwise.
    let rows = |t: &Task| detail::build(t, &app.all);
    let late = rows(&app.all[0]);
    let due = late.iter().find(|l| l.text.starts_with("Due:")).unwrap();
    assert!(due.text.contains("2026-09-09 (overdue)"), "{}", due.text);
    assert_eq!(due.kind, detail::Kind::Warn);
    let fine = rows(&app.all[1]);
    let due = fine.iter().find(|l| l.text.starts_with("Due:")).unwrap();
    assert_eq!(due.kind, detail::Kind::Field);
    assert!(!due.text.contains("overdue"));
    // Shorn: the date shows, not as a warning.
    let done = rows(&app.all[2]);
    let due = done.iter().find(|l| l.text.starts_with("Due:")).unwrap();
    assert_eq!(due.kind, detail::Kind::Field);
}

#[test]
fn the_tui_regrows_a_recurring_yak_on_load_and_on_the_tick() {
    let mut weekly = task("t0", "water the ferns", Status::Shorn, 3, None);
    weekly
        .fields
        .set("every", &crate::fields::Value::Plain("P1W".into()));
    weekly
        .fields
        .set("due", &crate::fields::Value::Plain("2020-01-01".into()));
    let (_proj, farm) = temp_farm(&[weekly]);
    // On load: it is hairy before the first frame, with a notice.
    let mut app = App::with_farm(farm).unwrap();
    let t = app.all.iter().find(|t| t.id == "t0").unwrap();
    assert_eq!(t.status, Status::Hairy);
    assert!(t.fields.get("regrown").is_some());
    assert_eq!(
        app.notification.as_deref(),
        Some("regrew t0: water the ferns")
    );

    // On the tick: shear it again and give it a past due; the tick reopens it
    // and says the farm moved (so the event loop reloads).
    let farm = app.farm.as_ref().unwrap();
    farm.transition("t0", Status::Shorn, None).unwrap();
    farm.update(
        "t0",
        crate::farm::TaskEdit {
            fields: vec![(
                "due".into(),
                crate::fields::Value::Plain("2020-01-01".into()),
            )],
            ..Default::default()
        },
    )
    .unwrap();
    app.notification = None;
    // Tests switch the interval sync off; turn it on, a second out.
    let t0 = std::time::Instant::now();
    let every = std::time::Duration::from_secs(1);
    app.auto_sync = AutoSync::new(Some(every), false, t0);
    assert!(!app.tick_auto_sync(t0), "not due yet: no tick");
    assert!(app.tick_auto_sync(t0 + every));
    app.apply_write(crate::tui::refresh::Keep::Selection);
    assert_eq!(
        app.all.iter().find(|t| t.id == "t0").unwrap().status,
        Status::Hairy
    );
    assert!(app.notification.is_some());
    // And a tick with nothing to regrow says nothing.
    assert!(!app.tick_auto_sync(t0 + every * 2));
}

// -- notifications last until the next key ----------------------------

#[test]
fn search_commit_leaves_no_stale_filter_toast() {
    // `/widget` Enter used to write `filter: widget`, which then outlived the
    // search (the filter chip already says it). Now the commit is silent, and
    // the next key clears whatever notification was showing.
    let mut app = sample();
    handle_key(&mut app, key('/'));
    typ(&mut app, "widget");
    enter_key(&mut app);
    assert_eq!(app.notification, None, "a kept query is not toasted");
    tab_key(&mut app);
    assert_eq!(app.notification, None);
    let frame = draw(&app, 100, 8);
    let tab_row = frame.lines().next().unwrap_or_default();
    assert!(!tab_row.contains("filter:"), "tab row: {tab_row}");
    insta::assert_snapshot!("search_commit_then_tab_no_toast", frame);
}

#[test]
fn notification_clears_on_next_key_and_next_mouse_event() {
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let mouse = |kind| MouseEvent {
        kind,
        column: 0,
        row: 0,
        modifiers: KeyModifiers::NONE,
    };
    let mut app = sample();
    app.notification = Some("sync finished".into());
    handle_key(&mut app, key('j'));
    assert_eq!(app.notification, None, "the next key clears it");

    // Mouse capture reports every pointer motion: a bare move keeps it.
    app.notification = Some("sync finished".into());
    app.handle_mouse(mouse(MouseEventKind::Moved));
    assert_eq!(app.notification.as_deref(), Some("sync finished"));

    app.handle_mouse(mouse(MouseEventKind::Down(MouseButton::Left)));
    assert_eq!(app.notification, None, "a click clears it");
}

#[test]
fn empty_search_commit_still_says_cleared() {
    let mut app = sample();
    handle_key(&mut app, key('/'));
    enter_key(&mut app);
    assert_eq!(app.notification.as_deref(), Some("search cleared"));
}

/// The global query and the All view (yaks-a25c, design §4).
mod query {
    use super::*;
    use crate::tui::doks_tab::{DocGroup, DoksEntry};

    /// A farm with a dead yak and a body that only the query's body match
    /// finds, plus a dok and a source whose *text* says `widget`.
    fn farm() -> App {
        let shaving = task("w1", "Shave the widget", Status::Shaving, 2, None);
        let mut hairy = task("w2", "Plain", Status::Hairy, 2, None);
        hairy.body = "mentions the Widget in passing".into();
        let dead = task("w3", "Dead widget", Status::Dead, 2, None);
        let other = task("w4", "Unrelated", Status::Shaving, 2, None);
        let mut app = App::new(vec![shaving, hairy, dead, other]);
        app.set_doks_entries(vec![
            DoksEntry {
                path: "doks/plan.md".into(),
                title: "Plan".into(),
                kind: "note".into(),
                tags: vec![],
                group: DocGroup::Dok,
                text: "---\ntitle: plan\n---\n\nthe quarterly widget plan\n".into(),
            },
            DoksEntry {
                path: "doks/other.md".into(),
                title: "Other".into(),
                kind: "note".into(),
                tags: vec![],
                group: DocGroup::Dok,
                text: "nothing here".into(),
            },
            DoksEntry {
                path: "sources/2026-01-01-abcd/source.md".into(),
                title: "A paper".into(),
                kind: "source".into(),
                tags: vec![],
                group: DocGroup::Source,
                text: "the extracted widget text".into(),
            },
        ]);
        app
    }

    fn go(app: &mut App, key: &str) {
        let i = app.views.iter().position(|v| v.key == key).unwrap();
        app.set_view(i);
        // These tests read the rows a query keeps: narrowed (`z`).
        app.narrowed = true;
    }

    /// `/q` Enter, replacing any query (`/` opens seeded with it), narrowed
    /// to its matches (`z`), as these tests read the rows a query keeps.
    fn search(app: &mut App, q: &str) {
        app.query = None;
        handle_key(app, key('/'));
        typ(app, q);
        enter_key(app);
        app.narrowed = true;
    }

    fn ids(app: &App) -> Vec<String> {
        app.rows()
            .iter()
            .map(|r| match r.item {
                tree::Item::Yak(t) => t.id.clone(),
                tree::Item::Doc(e) => e.path.clone(),
                tree::Item::Shed(s) => format!("shed:{}", s.name),
                tree::Item::Place(d) => d.to_string(),
                tree::Item::Header(h) => format!("header:{h}"),
                tree::Item::Dir(d) => format!("dir:{d}"),
            })
            .collect()
    }

    fn count(app: &App, key: &str) -> usize {
        let v = app.views.iter().find(|v| v.key == key).unwrap();
        app.view_count(v)
    }

    #[test]
    fn the_query_survives_a_view_switch_and_does_not_mark_the_tab() {
        let mut app = farm();
        go(&mut app, "status:shaving");
        search(&mut app, "widget");
        assert_eq!(ids(&app), vec!["w1"]);
        assert!(!app.is_view_modified(), "a query does not `*` the tab");
        assert!(app.filter.search.is_none());
        // Tab to the Hairy view: the query comes along and filters it.
        handle_key(&mut app, key(']'));
        assert_eq!(app.active_view().key, "status:shorn");
        assert_eq!(app.query.as_deref(), Some("widget"));
        go(&mut app, "status:hairy");
        assert_eq!(ids(&app), vec!["w2"], "matched through the body");
        // The query is opened again seeded with itself.
        handle_key(&mut app, key('/'));
        if let Overlay::Search(sb) = &app.overlay {
            assert_eq!(sb.query_text(), "widget");
        } else {
            panic!("the search box should be open");
        }
    }

    #[test]
    fn tab_counts_apply_the_query() {
        let mut app = farm();
        assert_eq!(count(&app, "status:shaving"), 2);
        assert_eq!(count(&app, "status:hairy"), 1);
        search(&mut app, "widget");
        assert_eq!(count(&app, "status:shaving"), 1, "w1 of w1, w4");
        assert_eq!(count(&app, "status:hairy"), 1);
        assert_eq!(
            count(&app, view::ALL_KEY),
            5,
            "every yak and document that matches"
        );
        assert_eq!(
            count(&app, view::DOKS_KEY),
            2,
            "the dok and the source whose text matches: the tab's rows"
        );
        let frame = draw(&app, 120, 8);
        let tabs = frame.lines().next().unwrap();
        assert!(tabs.contains("Shaving (1)"), "{tabs}");
    }

    #[test]
    fn esc_clears_the_query_then_reverts_the_facets() {
        let mut app = farm();
        set_drawer_search(&mut app, "plain"); // the view's own facet
        search(&mut app, "widget");
        assert!(app.is_view_modified());
        esc_key(&mut app);
        assert!(app.query.is_none(), "the first Esc clears the query");
        assert!(app.is_view_modified(), "...and leaves the facets");
        esc_key(&mut app);
        assert!(!app.is_view_modified(), "the second Esc reverts them");
    }

    #[test]
    fn a_saved_views_own_search_ands_with_the_query() {
        let mut app = farm();
        go(&mut app, "status:hairy");
        set_drawer_search(&mut app, "plain");
        handle_key(&mut app, key('V'));
        typ(&mut app, "mine");
        enter_key(&mut app);
        assert_eq!(app.active_view().spec.search.as_deref(), Some("plain"));
        assert_eq!(ids(&app), vec!["w2"]);
        search(&mut app, "zzz");
        assert!(ids(&app).is_empty(), "both must match");
        // w2's body has `widget`: it passes both.
        search(&mut app, "widget");
        assert_eq!(ids(&app), vec!["w2"]);
        // w1 matches the query but not the view's own search.
        search(&mut app, "shave");
        assert!(ids(&app).is_empty());
    }

    #[test]
    fn the_all_view_lists_dead_yaks_then_doks_and_sources() {
        let mut app = farm();
        go(&mut app, "all");
        assert!(
            app.active_view().pinned,
            "a tab, where Recent was (yaks-7350)"
        );
        assert_eq!(app.active_view().lens.arrange, crate::lens::Arrange::Flat);
        // Newest-modified first, dead included (no index here, so no times:
        // every row ties and falls back to its kind, then its id or path).
        assert_eq!(
            ids(&app),
            vec![
                "w1",
                "w2",
                "w3",
                "w4",
                "doks/other.md",
                "doks/plan.md",
                "sources/2026-01-01-abcd/source.md"
            ]
        );
        assert_eq!(count(&app, "all"), 7);
        // Narrowing a yak facet drops the documents (a dok has no priority).
        app.filter.priorities = vec![2];
        assert_eq!(ids(&app).len(), 4);
    }

    /// yaks-c14e: the status chips of the drawer scope a flat view like any
    /// other facet; before, only `dead` did, so turning `shorn` off kept them.
    #[test]
    fn the_drawer_status_chips_scope_flat_views() {
        let shorn = task("s1", "Done", Status::Shorn, 2, None);
        let mut app = App::new(vec![
            task("h1", "Open", Status::Hairy, 2, None),
            task("w1", "Busy", Status::Shaving, 2, None),
            shorn,
            task("d1", "Gone", Status::Dead, 2, None),
        ]);
        go(&mut app, "all");
        assert_eq!(ids(&app).len(), 4, "All lists every status");
        // Shorn and dead off, as in the drawer's `hairy shaving` state.
        app.filter.statuses = vec![Status::Hairy, Status::Shaving];
        let mut shown = ids(&app);
        shown.sort();
        assert_eq!(shown, vec!["h1", "w1"], "no shorn row remains");
        // Just shorn: the facet narrows a flat view to it.
        app.filter.statuses = vec![Status::Shorn];
        assert_eq!(ids(&app), vec!["s1"]);
        // A flat view with no status axis: everything but dead, until asked.
        app.filter.statuses = vec![];
        assert_eq!(ids(&app).len(), 3);
        app.filter.statuses = vec![Status::Dead];
        assert_eq!(ids(&app), vec!["d1"]);
    }

    /// A view's tab count follows the view's own statuses by the same rule.
    #[test]
    fn a_flat_views_count_follows_its_statuses() {
        let mut app = App::new(vec![
            task("h1", "Open", Status::Hairy, 2, None),
            task("s1", "Done", Status::Shorn, 2, None),
            task("d1", "Gone", Status::Dead, 2, None),
        ]);
        assert_eq!(count(&app, "all"), 3);
        assert_eq!(count(&app, "inbox"), 0);
        let i = app
            .views
            .iter()
            .position(|v| v.key == view::ALL_KEY)
            .unwrap();
        app.views[i].spec.statuses = vec![Status::Hairy];
        assert_eq!(count(&app, view::ALL_KEY), 1, "a spec's status is honored");
        go(&mut app, view::ALL_KEY);
        assert_eq!(app.row_count(), 1, "and its rows agree");
    }

    #[test]
    fn a_query_matching_only_a_dok_body_finds_it_on_doks_and_all() {
        let mut app = farm();
        search(&mut app, "quarterly");
        go(&mut app, view::DOKS_KEY);
        // The Doks is a tree: the dok under its directory (yaks-9c3e).
        assert_eq!(ids(&app), vec!["dir:doks/", "doks/plan.md"]);
        go(&mut app, "all");
        assert_eq!(ids(&app), vec!["doks/plan.md"]);
        // A source is found through its extracted text.
        search(&mut app, "extracted");
        assert_eq!(ids(&app), vec!["sources/2026-01-01-abcd/source.md"]);
    }

    /// A parent whose child says `widget`, a dok that does, and an
    /// unrelated yak: what a widened search shows as a tree.
    fn family() -> App {
        let parent = task("p1", "Rendering", Status::Hairy, 2, None);
        let child = task("c1", "Shave the widget", Status::Shaving, 2, Some("p1"));
        let other = task("o1", "Unrelated", Status::Shaving, 2, None);
        let mut app = App::new(vec![parent, child, other]);
        app.set_doks_entries(vec![DoksEntry {
            path: "doks/plan.md".into(),
            title: "Plan".into(),
            kind: "note".into(),
            tags: vec![],
            group: DocGroup::Dok,
            text: "the widget plan".into(),
        }]);
        app
    }

    #[test]
    fn s_with_a_query_widens_to_all_as_a_tree_and_o_comes_back() {
        let mut app = family();
        go(&mut app, "status:shaving");
        search(&mut app, "widget");
        let shaving = ids(&app);
        handle_key(&mut app, key('s'));
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert_eq!(app.query.as_deref(), Some("widget"), "the query is kept");
        // The child under its parent (context), the dok among them.
        assert_eq!(
            ids(&app),
            vec!["p1", "c1", "dir:doks/", "doks/plan.md"]
                .into_iter()
                .map(String::from)
                .collect::<Vec<_>>()
        );
        let rows = app.rows();
        assert!(
            rows[0].ghost && rows[0].has_children,
            "the parent is dimmed context"
        );
        assert_eq!((rows[1].depth, rows[1].ghost), (1, false));
        assert_eq!(
            app.selected_id().as_deref(),
            Some("c1"),
            "the cursor kept its row"
        );
        // One jump: `o` is back in Shaving, flat as it was, query and all.
        press(&mut app, "o");
        assert_eq!(app.active_view().key, "status:shaving");
        assert_eq!(app.query.as_deref(), Some("widget"));
        assert_eq!(ids(&app), shaving, "the view as it was");
        // `i` goes forward to the widened All again.
        press(&mut app, "i");
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert_eq!(ids(&app)[..2], ["p1", "c1"]);
    }

    #[test]
    fn the_widened_tree_is_not_the_saved_all_view() {
        let mut app = family();
        go(&mut app, "status:shaving");
        search(&mut app, "widget");
        handle_key(&mut app, key('s'));
        assert_eq!(app.row_count(), 4);
        let all = app
            .views
            .iter()
            .position(|v| v.key == view::ALL_KEY)
            .unwrap();
        assert_eq!(app.views[all].lens.arrange, crate::lens::Arrange::Flat);
        // Tab away and back: All is flat, as saved.
        while app.active_view().key == view::ALL_KEY {
            handle_key(&mut app, key(']'));
        }
        while app.active_view().key != view::ALL_KEY {
            handle_key(&mut app, key(']'));
        }
        assert_eq!(ids(&app), vec!["c1", "doks/plan.md"], "flat, no ancestors");
        assert!(app.rows().iter().all(|r| !r.ghost && r.depth == 0));
    }

    #[test]
    fn s_in_the_pane_widens_and_leaves_the_pane_on_its_yak() {
        let mut app = family();
        go(&mut app, "status:shaving");
        search(&mut app, "widget");
        enter_key(&mut app);
        assert_eq!(app.focus, Focus::Detail);
        handle_key(&mut app, key('s'));
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert_eq!(app.focus, Focus::Detail, "the pane stays open");
        assert_eq!(app.selected_id().as_deref(), Some("c1"));
        assert_eq!(app.row_count(), 4);
        press(&mut app, "o");
        assert_eq!(app.active_view().key, "status:shaving");
    }

    #[test]
    fn s_with_no_query_opens_the_search_and_widens_on_enter() {
        let mut app = family();
        go(&mut app, "status:hairy");
        handle_key(&mut app, key('s'));
        assert!(matches!(app.overlay, Overlay::Search(_)));
        assert_eq!(app.active_view().key, "status:hairy", "nothing moves yet");
        typ(&mut app, "widget");
        enter_key(&mut app);
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert_eq!(app.query.as_deref(), Some("widget"));
        assert_eq!(app.row_count(), 4);
        press(&mut app, "o");
        assert_eq!(app.active_view().key, "status:hairy");
        // Esc leaves the search without widening.
        let mut app = family();
        handle_key(&mut app, key('s'));
        typ(&mut app, "widget");
        esc_key(&mut app);
        esc_key(&mut app);
        assert_eq!(app.active_view().key, app.views[0].key);
        assert_eq!(app.query, None);
        // And a plain `/` never widens.
        search(&mut app, "widget");
        assert_eq!(app.active_view().key, app.views[0].key);
    }

    #[test]
    fn a_click_on_n_in_all_widens() {
        let mut app = family();
        go(&mut app, "status:shaving");
        search(&mut app, "widget");
        app.narrowed = false; // the status view's own mode: highlight
        let frame = draw(&app, 130, 8);
        let chip = app.hits.borrow().widen.expect("the chip has a hit area");
        let tabs = frame.lines().next().unwrap();
        let at: String = tabs
            .chars()
            .skip(chip.x as usize)
            .take(chip.width as usize)
            .collect();
        assert!(at.contains("2 in All"), "{at:?} in {tabs}");
        app.handle_mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Down(
                ratatui::crossterm::event::MouseButton::Left,
            ),
            column: chip.x + 2,
            row: chip.y,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert_eq!(app.row_count(), 4);
        press(&mut app, "o");
        assert_eq!(app.active_view().key, "status:shaving");
    }

    #[test]
    fn the_chip_shows_the_query_and_the_all_count() {
        let mut app = farm();
        go(&mut app, "status:shaving");
        let before = draw(&app, 130, 8);
        assert!(!before.lines().next().unwrap().contains(" in All"));
        search(&mut app, "widget");
        app.narrowed = false; // the status view's own mode: highlight
        // w1, w2 (body), w3 (dead), the dok and the source.
        assert_eq!(count(&app, "all"), 5);
        let frame = draw(&app, 130, 8);
        let tabs = frame.lines().next().unwrap();
        assert!(tabs.contains("/\"widget\" \u{b7} 5 in All"), "{tabs}");
        assert!(
            !tabs.contains("filter:"),
            "the facets' chip is separate: {tabs}"
        );
        // Facets get their own chip beside it.
        set_drawer_search(&mut app, "shave");
        let tabs = draw(&app, 160, 8);
        let tabs = tabs.lines().next().unwrap();
        assert!(tabs.contains("/\"widget\" \u{b7} 5 in All"), "{tabs}");
        assert!(tabs.contains("filter: \u{201c}shave\u{201d}"), "{tabs}");
    }
}

// -- `/` highlights, `z` narrows, `n`/`N` step through matches (yaks-32d1) ---

mod highlight {
    use super::*;

    /// Four hairy roots; the first and third say `needle` (in the title and
    /// the body), and one shaving yak says it too.
    fn farm() -> App {
        let mut b = task("h2", "Bravo", Status::Hairy, 2, None);
        b.body = "a needle in the body".into();
        App::new(vec![
            task("h0", "Alpha needle", Status::Hairy, 2, None),
            task("h1", "Plain", Status::Hairy, 2, None),
            b,
            task("h3", "Other", Status::Hairy, 2, None),
            task("s0", "Shaving needle", Status::Shaving, 2, None),
        ])
    }

    fn search(app: &mut App, q: &str) {
        handle_key(app, key('/'));
        typ(app, q);
        enter_key(app);
    }

    fn ids(app: &App) -> Vec<String> {
        app.rows()
            .iter()
            .filter_map(|r| r.yak().map(|t| t.id.clone()))
            .collect()
    }

    fn matched(app: &App) -> Vec<String> {
        app.rows()
            .iter()
            .filter(|r| r.matched)
            .filter_map(|r| r.yak().map(|t| t.id.clone()))
            .collect()
    }

    fn cursor_id(app: &App) -> Option<String> {
        app.row_yak().map(|t| t.id.clone())
    }

    fn go(app: &mut App, key: &str) {
        let i = app.views.iter().position(|v| v.key == key).unwrap();
        app.jump_view(i);
    }

    fn count(app: &App, key: &str) -> usize {
        let v = app.views.iter().find(|v| v.key == key).unwrap();
        app.view_count(v)
    }

    #[test]
    fn slash_keeps_every_row_and_marks_the_matches() {
        let mut app = farm();
        search(&mut app, "needle");
        assert!(!app.narrowed);
        assert_eq!(ids(&app), ["h0", "h1", "h2", "h3"], "no row hidden");
        assert_eq!(matched(&app), ["h0", "h2"]);
        // The match is drawn in the highlight style; the other rows are not.
        let mut term = Terminal::new(ratatui::backend::TestBackend::new(80, 8)).unwrap();
        term.draw(|f| render(&app, f)).unwrap();
        let buf = term.backend().buffer().clone();
        // The style of the cell that starts `text` (titles are ASCII here).
        let style_of = |text: &str| {
            let first = text.chars().next().unwrap().to_string();
            let (x, y) = (0..buf.area.height)
                .flat_map(|y| (0..buf.area.width).map(move |x| (x, y)))
                .find(|&(x, y)| {
                    buf[(x, y)].symbol() == first
                        && (0..text.len() as u16)
                            .all(|i| buf[(x + i, y)].symbol() == &text[i as usize..i as usize + 1])
                })
                .unwrap();
            buf[(x, y)].style()
        };
        assert_eq!(style_of("Bravo").bg, Some(Color::Yellow));
        assert!(style_of("Bravo").add_modifier.contains(Modifier::BOLD));
        assert_ne!(style_of("Other").bg, Some(Color::Yellow));
    }

    #[test]
    fn typing_a_search_puts_the_cursor_on_a_match() {
        let mut app = farm();
        app.cursor = 1; // h1, no match
        search(&mut app, "needle");
        assert_eq!(cursor_id(&app).as_deref(), Some("h2"), "the next match");
    }

    #[test]
    fn z_narrows_and_back_and_the_chip_says_so() {
        let mut app = farm();
        search(&mut app, "needle");
        let tabs = |app: &App| draw(app, 130, 8).lines().next().unwrap().to_string();
        assert!(!tabs(&app).contains("narrowed"), "{}", tabs(&app));
        handle_key(&mut app, key('z'));
        assert!(app.narrowed);
        assert_eq!(ids(&app), ["h0", "h2"]);
        assert!(
            tabs(&app).contains("/\"needle\" \u{b7} narrowed"),
            "{}",
            tabs(&app)
        );
        handle_key(&mut app, key('z'));
        assert!(!app.narrowed);
        assert_eq!(ids(&app), ["h0", "h1", "h2", "h3"]);
        // No query, nothing to narrow.
        esc_key(&mut app);
        handle_key(&mut app, key('z'));
        assert!(!app.narrowed);
        assert_eq!(
            app.notification.as_deref(),
            Some("nothing to narrow: / sets the search")
        );
    }

    #[test]
    fn all_starts_narrowed_and_the_others_highlight() {
        let mut app = farm();
        search(&mut app, "needle");
        go(&mut app, view::ALL_KEY);
        assert!(app.narrowed, "All narrows");
        assert_eq!(app.row_count(), 3, "only the matches: h0, h2, s0");
        go(&mut app, "status:shaving");
        assert!(!app.narrowed, "a status view highlights");
        // `z` on Hairy does not carry to the next view: each starts in its own.
        go(&mut app, "status:hairy");
        handle_key(&mut app, key('z'));
        go(&mut app, "status:shaving");
        assert!(!app.narrowed);
    }

    #[test]
    fn tab_counts_are_the_matches_in_either_mode() {
        let mut app = farm();
        search(&mut app, "needle");
        assert_eq!(count(&app, "status:hairy"), 2);
        assert_eq!(count(&app, "status:shaving"), 1);
        assert_eq!(count(&app, view::ALL_KEY), 3);
        handle_key(&mut app, key('z'));
        assert_eq!(count(&app, "status:hairy"), 2);
        assert!(
            draw(&app, 130, 8)
                .lines()
                .next()
                .unwrap()
                .contains("Hairy (2)")
        );
    }

    #[test]
    fn n_steps_across_matching_rows_and_into_the_pane() {
        let mut app = farm();
        search(&mut app, "needle");
        app.cursor = 0;
        handle_key(&mut app, key('n'));
        assert_eq!(cursor_id(&app).as_deref(), Some("h2"), "past h1");
        handle_key(&mut app, key('n'));
        assert_eq!(cursor_id(&app).as_deref(), Some("h2"), "no more");
        assert_eq!(
            app.notification.as_deref(),
            Some("no more matches for \"needle\"")
        );
        handle_key(&mut app, key('N'));
        assert_eq!(cursor_id(&app).as_deref(), Some("h0"));
        // With the pane open (and no find of its own), n shows each match.
        enter_key(&mut app);
        assert_eq!(app.focus, Focus::Detail);
        handle_key(&mut app, key('n'));
        assert_eq!(app.focus, Focus::Detail, "the pane stays open");
        assert_eq!(app.selected_id().as_deref(), Some("h2"));
        // A pane find steps its own matches, then the next row by the same
        // rule: past h2's last `needle`, nothing further on Hairy.
        handle_key(&mut app, key('N'));
        assert_eq!(app.selected_id().as_deref(), Some("h0"));
    }

    #[test]
    fn the_mode_survives_o_and_i() {
        let mut app = farm();
        search(&mut app, "needle");
        handle_key(&mut app, key('z'));
        assert!(app.narrowed);
        go(&mut app, "status:shaving");
        assert!(!app.narrowed);
        handle_key(&mut app, key('o'));
        assert_eq!(app.active_view().key, "status:hairy");
        assert!(app.narrowed, "back to Hairy, still narrowed");
        assert_eq!(ids(&app), ["h0", "h2"]);
        handle_key(&mut app, key('i'));
        assert!(!app.narrowed, "forward to Shaving, highlighting");
    }

    #[test]
    fn widening_narrows() {
        let mut app = farm();
        search(&mut app, "needle");
        handle_key(&mut app, key('s'));
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert!(app.narrowed);
        assert_eq!(ids(&app).len(), 3);
    }
}

// -- one search register for every text subject (yaks-c215) -----------------

/// Three root yaks whose bodies hold "needle" in the first and the third (the
/// first twice): a register hit moves between them, skipping the middle one.
fn needles() -> App {
    let mut a0 = task("a0", "Root A", Status::Hairy, 2, None);
    a0.body = "needle one\n\nfiller\n\nneedle again\n\nsee [a1](a1)".into();
    let mut a1 = task("a1", "Root B", Status::Hairy, 2, None);
    a1.body = "nothing here".into();
    let mut a2 = task("a2", "Root C", Status::Hairy, 2, None);
    a2.body = "a needle\n\nand a second needle".into();
    let mut app = App::new(vec![a0, a1, a2]);
    app.detail_page = 20;
    app
}

/// The last line of a frame, trimmed: the status bar.
fn status_line(app: &App) -> String {
    draw(app, 110, 20).lines().last().unwrap().trim_end().into()
}

#[test]
fn a_slash_in_the_pane_sets_the_register_and_not_the_list_query() {
    let mut app = needles();
    enter_key(&mut app);
    press(&mut app, "/needle");
    enter_key(&mut app);
    assert_eq!(app.register.as_deref(), Some("needle"));
    assert_eq!(app.query, None, "the list is not filtered");
    assert_eq!(app.row_count(), 3);
}

#[test]
fn esc_in_the_find_box_restores_the_previous_register() {
    let mut app = needles();
    app.register = Some("old".into());
    enter_key(&mut app);
    press(&mut app, "/x"); // the box is seeded with the register
    // (The cursor starts at the front, as in the list's own search box.)
    assert_eq!(app.register.as_deref(), Some("xold"));
    esc_key(&mut app);
    esc_key(&mut app);
    assert!(matches!(app.overlay, Overlay::None));
    assert_eq!(app.register.as_deref(), Some("old"));
}

#[test]
fn the_register_survives_j_and_k_and_highlights_the_next_yak() {
    let mut app = needles();
    enter_key(&mut app);
    press(&mut app, "/needle");
    enter_key(&mut app);
    assert_eq!(app.detail_find_matches().len(), 2);
    press(&mut app, "J");
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    assert_eq!(app.register.as_deref(), Some("needle"));
    assert_eq!(app.detail.matched, None, "only the match index resets");
    assert!(app.detail_find_matches().is_empty());
    press(&mut app, "J");
    assert_eq!(app.register.as_deref(), Some("needle"));
    assert_eq!(
        app.detail_find_matches().len(),
        2,
        "highlighted as it opens"
    );
    press(&mut app, "K");
    press(&mut app, "K");
    assert_eq!(app.register.as_deref(), Some("needle"));
    assert_eq!(app.detail_find_matches().len(), 2);
}

#[test]
fn following_a_link_and_o_i_keep_the_register() {
    let mut app = needles();
    app.all[1].body = "needle in a1".into();
    enter_key(&mut app);
    press(&mut app, "/needle");
    enter_key(&mut app);
    draw(&app, 110, 20);
    // Tab to the `a1` link on the last row of a0, and follow it.
    tab_key(&mut app);
    enter_key(&mut app);
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    assert_eq!(app.register.as_deref(), Some("needle"));
    assert_eq!(app.detail_find_matches().len(), 1);
    assert_eq!(app.detail.matched, None);
    press(&mut app, "o");
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    assert_eq!(app.register.as_deref(), Some("needle"));
    press(&mut app, "i");
    assert_eq!(app.selected_id().as_deref(), Some("a1"));
    assert_eq!(app.register.as_deref(), Some("needle"));
}

#[test]
fn n_past_the_last_match_moves_to_the_next_matching_yak() {
    let mut app = needles();
    enter_key(&mut app);
    draw(&app, 110, 20);
    press(&mut app, "/needle");
    enter_key(&mut app);
    assert_eq!(app.detail.matched, Some(0));
    press(&mut app, "n");
    assert_eq!(app.detail.matched, Some(1));
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    // Past a0's last match: a1 does not match, so a2, on its first match.
    press(&mut app, "n");
    assert_eq!(app.selected_id().as_deref(), Some("a2"));
    assert_eq!(app.detail.matched, Some(0));
    let first = app.detail_find_matches()[0].0;
    // The new yak opens at its top: the match is in view, so no scroll.
    assert_eq!((app.detail.line, app.detail.scroll), (first, 0));
    assert_eq!(app.focus, Focus::Detail);
    press(&mut app, "n");
    assert_eq!(app.detail.matched, Some(1));
    // Nothing further: it stays, and says so.
    press(&mut app, "n");
    assert_eq!(app.selected_id().as_deref(), Some("a2"));
    assert_eq!(app.detail.matched, Some(1));
    assert_eq!(
        app.notification.as_deref(),
        Some("no more matches for \"needle\"")
    );
    // N goes back the same way, onto the previous yak's last match.
    press(&mut app, "N");
    assert_eq!(app.detail.matched, Some(0));
    press(&mut app, "N");
    assert_eq!(app.selected_id().as_deref(), Some("a0"));
    assert_eq!(app.detail.matched, Some(1));
}

#[test]
fn the_viewers_n_wraps() {
    let (_dir, mut app) = viewer_on_linked_notes();
    press(&mut app, "/cache");
    enter_key(&mut app);
    assert_eq!(viewer_nav(&app).matched, Some(0));
    press(&mut app, "n");
    assert_eq!(viewer_nav(&app).matched, Some(1));
    press(&mut app, "n");
    assert_eq!(viewer_nav(&app).matched, Some(0), "wraps to the first");
    press(&mut app, "N");
    assert_eq!(viewer_nav(&app).matched, Some(1), "and back to the last");
    assert!(app.attach().is_some());
}

#[test]
fn a_viewer_opens_with_the_register_set_in_a_yak() {
    let (_dir, mut app) = app_on_attachment("notes.md", LINKED_NOTES);
    // Set before the dok opens (from a yak's detail, say).
    app.register = Some("cache".into());
    enter_key(&mut app);
    draw(&app, 100, 24);
    assert!(app.attach().is_some());
    assert_eq!(viewer_nav(&app).matched, None);
    let status = status_line(&app);
    assert!(
        status.starts_with("match 0/2 \"cache\""),
        "the dok's matches are counted as it opens: {status}"
    );
    // The first `n` lands on the first match, not the second.
    press(&mut app, "n");
    assert_eq!(viewer_nav(&app).matched, Some(0));
    // `/` in the viewer edits the same register.
    press(&mut app, "/s");
    assert_eq!(app.register.as_deref(), Some("scache"));
    esc_key(&mut app);
    esc_key(&mut app);
    assert_eq!(app.register.as_deref(), Some("cache"));
}

#[test]
fn the_detail_footer_shows_which_match_it_is_on() {
    let mut app = needles();
    enter_key(&mut app);
    draw(&app, 110, 20);
    assert!(
        !status_line(&app).contains("match "),
        "no register, no chip"
    );
    press(&mut app, "/needle");
    enter_key(&mut app);
    let status = status_line(&app);
    assert!(status.starts_with("match 1/2 \"needle\"  "), "{status}");
    press(&mut app, "n");
    assert!(status_line(&app).starts_with("match 2/2 \"needle\""));
    press(&mut app, "J");
    assert!(status_line(&app).starts_with("match 0/0 \"needle\""));
    // The list shows none of it.
    esc_key(&mut app); // peels the register
    assert_eq!(app.register, None);
    assert!(!status_line(&app).contains("match "));
}

#[test]
fn n_in_a_list_with_no_query_applies_the_register_as_the_query() {
    let mut app = needles();
    app.register = Some("second".into());
    press(&mut app, "n");
    assert_eq!(app.query.as_deref(), Some("second"));
    let matched = |app: &App| app.rows().iter().filter(|r| r.matched).count();
    assert_eq!(matched(&app), 1, "only a2 mentions it");
    assert_eq!(app.row_yak().map(|t| t.id.as_str()), Some("a2"), "on it");
    // With a query set, n and N step through its matches, not the register.
    app.register = Some("again".into());
    press(&mut app, "n");
    press(&mut app, "N");
    assert_eq!(app.query.as_deref(), Some("second"));
    // Esc clears the query; with no register, n has nothing to apply.
    esc_key(&mut app);
    assert_eq!(app.query, None);
    app.register = None;
    press(&mut app, "N");
    assert_eq!(app.query, None);
    assert_eq!(
        app.notification.as_deref(),
        Some("nothing to find: / sets the search")
    );
}

#[test]
fn n_is_the_next_match_and_n_the_previous_on_every_row() {
    use keymap::{Cmd, Ctx};
    let lookup = |ctx, kind, k: &KeyEvent| Keymap::default().lookup(ctx, kind, k);
    let key = |ch| KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE);
    let (yak, doc) = (Some(tree::RowKind::Yak), Some(tree::RowKind::Doc));
    assert_eq!(lookup(Ctx::List, yak, &key('n')), Some(Cmd::FindNext));
    assert_eq!(lookup(Ctx::List, yak, &key('N')), Some(Cmd::FindPrev));
    assert_eq!(lookup(Ctx::List, doc, &key('n')), Some(Cmd::FindNext));
    assert_eq!(lookup(Ctx::List, doc, &key('N')), Some(Cmd::FindPrev));
    assert_eq!(lookup(Ctx::List, doc, &key('c')), Some(Cmd::DokNew));
}

/// The key rework (yaks-7c6e): the pane, the family, the popup, the views.
mod keys {
    use super::*;
    use crate::tui::keymap::Family;
    use edtui::EditorMode;

    fn f1(app: &mut App) {
        handle_key(app, KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE));
    }

    fn standard(mut app: App) -> App {
        app.keymap.family = Family::Standard;
        app
    }

    fn mode(app: &App) -> EditorMode {
        match &app.overlay {
            Overlay::Edit(ed) => ed.state.borrow().mode,
            Overlay::BlockEdit(be) => be.editor.state.borrow().mode,
            _ => panic!("no editor is open"),
        }
    }

    // -- item 1: h and l never move between the list and the pane -----------

    #[test]
    fn enter_goes_in_and_esc_comes_out_and_h_and_l_stay_where_they_are() {
        let mut app = sample();
        press(&mut app, "l");
        assert_eq!(
            app.focus,
            Focus::List,
            "l in the list does not open the pane"
        );
        enter_key(&mut app);
        assert_eq!(app.focus, Focus::Detail);
        press(&mut app, "hlhl");
        assert_eq!(app.focus, Focus::Detail, "h and l only scroll a block");
        esc_key(&mut app);
        assert_eq!(app.focus, Focus::List);
        // The arrows are the same keys.
        handle_key(&mut app, KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
        assert_eq!(app.focus, Focus::List, "→ does not open the pane either");
    }

    #[test]
    fn l_expands_a_collapsed_row_then_steps_to_its_first_child_and_h_goes_back() {
        let mut app = sample(); // a0 has the child a1 (and a ghost)
        assert_eq!(app.selected_id().as_deref(), Some("a0"));
        press(&mut app, "h"); // collapse a0
        assert!(app.collapsed.contains("a0"));
        assert_eq!(app.rows().len(), 1);
        press(&mut app, "l"); // expand it
        assert!(!app.collapsed.contains("a0"));
        assert_eq!(app.cursor, 0);
        press(&mut app, "l"); // expanded: the first child
        assert_eq!(app.selected_id().as_deref(), Some("a1"));
        press(&mut app, "l"); // a leaf: nothing
        assert_eq!(app.selected_id().as_deref(), Some("a1"));
        press(&mut app, "h"); // a child: its parent
        assert_eq!(app.selected_id().as_deref(), Some("a0"));
        assert_eq!(app.focus, Focus::List);
        // → is the same as l.
        handle_key(&mut app, KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
        assert_eq!(app.selected_id().as_deref(), Some("a1"));
    }

    #[test]
    fn the_hint_says_enter_and_esc_for_the_pane() {
        let mut app = sample();
        assert!(draw(&app, 120, 14).contains("Enter:detail"));
        enter_key(&mut app);
        assert!(draw(&app, 120, 14).contains("Esc:list"));
    }

    // -- item 2: one family for the whole TUI -------------------------------

    #[test]
    fn standard_mode_turns_the_vim_keys_off_in_the_list_and_the_pane() {
        let mut app = standard(sample());
        press(&mut app, "jjdG");
        assert_eq!(app.cursor, 0, "j, d and G do nothing");
        down_key(&mut app);
        assert_eq!(app.cursor, 1, "the arrow moves");
        handle_key(&mut app, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        assert_eq!(app.cursor, app.rows().len() - 1);
        handle_key(&mut app, KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
        assert_eq!(app.cursor, 0);
        enter_key(&mut app);
        let line = app.detail.line;
        press(&mut app, "j");
        assert_eq!(app.detail.line, line, "j does nothing in the pane");
        down_key(&mut app);
        assert!(app.detail.line > line);
        let ctrl_n = KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL);
        let before = app.detail.line;
        handle_key(&mut app, ctrl_n);
        assert_eq!(
            app.detail.line, before,
            "Ctrl-N is off, and is not `n` either"
        );
    }

    #[test]
    fn standard_mode_uses_the_emacs_editor_and_ctrl_f_finds() {
        let mut app = standard(editable());
        assert!(!app.editor_vim());
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
        );
        assert!(
            matches!(app.overlay, Overlay::Search(_)),
            "Ctrl-F opens the search"
        );
        esc_key(&mut app);
        press(&mut app, "T");
        match &app.overlay {
            Overlay::Edit(ed) => assert!(!ed.vim, "the labels editor is emacs-style"),
            _ => panic!("no editor"),
        }
        // In vim mode Ctrl-F is nothing.
        let mut vim = editable();
        handle_key(
            &mut vim,
            KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
        );
        assert!(matches!(vim.overlay, Overlay::None));
    }

    #[test]
    fn f3_steps_the_pane_matches_in_both_families() {
        for family in [Family::Vim, Family::Standard] {
            let mut t = task("t0", "solo", Status::Hairy, 3, None);
            t.body = "alpha\n\nbeta\n\nalpha again".into();
            let mut app = App::new(vec![t]);
            app.keymap.family = family;
            enter_key(&mut app);
            app.register = Some("alpha".into());
            handle_key(&mut app, KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE));
            let first = app.detail.line;
            handle_key(&mut app, KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE));
            assert!(app.detail.line > first, "{family:?}: F3 is the next match");
            handle_key(&mut app, KeyEvent::new(KeyCode::F(3), KeyModifiers::SHIFT));
            assert_eq!(
                app.detail.line, first,
                "{family:?}: Shift-F3 is the previous"
            );
        }
    }

    #[test]
    fn ctrl_down_and_up_jump_content_blocks_in_both_families() {
        for family in [Family::Vim, Family::Standard] {
            let mut app = App::new(vec![body_with_comments()]);
            app.keymap.family = family;
            enter_key(&mut app);
            let starts = app.block_starts();
            handle_key(
                &mut app,
                KeyEvent::new(KeyCode::Down, KeyModifiers::CONTROL),
            );
            assert_eq!(app.detail.line, starts[1], "{family:?}");
            handle_key(
                &mut app,
                KeyEvent::new(KeyCode::Down, KeyModifiers::CONTROL),
            );
            assert_eq!(app.detail.line, starts[2], "{family:?}");
            handle_key(&mut app, KeyEvent::new(KeyCode::Up, KeyModifiers::CONTROL));
            assert_eq!(app.detail.line, starts[1], "{family:?}");
        }
    }

    #[test]
    fn the_standard_list_hint_names_the_arrows() {
        let app = standard(sample());
        let frame = draw(&app, 120, 14);
        assert!(frame.contains("↑/↓:move"), "{frame}");
        assert!(!frame.contains("j/k:move"), "{frame}");
    }

    // -- item 4: the popup --------------------------------------------------

    #[test]
    fn a_listed_key_in_the_popup_runs_and_closes_it() {
        let mut app = sample();
        press(&mut app, "?");
        assert!(app.keys_popup);
        assert!(
            app.state_header().contains("popup=keys"),
            "headless drivers see it"
        );
        press(&mut app, "j");
        assert!(!app.keys_popup);
        assert!(!app.state_header().contains("popup="));
        assert_eq!(app.cursor, 1, "j ran");
        press(&mut app, "?");
        press(&mut app, "S");
        assert!(!app.keys_popup);
        assert!(
            matches!(app.overlay, Overlay::Pick { .. }),
            "S opened the state picker"
        );
        esc_key(&mut app);
    }

    #[test]
    fn esc_and_an_unlisted_key_only_close_the_popup() {
        let mut app = sample();
        app.query = Some("child".into());
        press(&mut app, "?");
        esc_key(&mut app);
        assert!(!app.keys_popup);
        assert_eq!(
            app.query.as_deref(),
            Some("child"),
            "Esc did not clear the query"
        );
        press(&mut app, "?");
        press(&mut app, "z");
        assert!(!app.keys_popup);
        assert!(matches!(app.overlay, Overlay::None));
        // `?` again is the full reference.
        press(&mut app, "??");
        assert!(matches!(app.overlay, Overlay::Help(_)));
    }

    #[test]
    fn the_popup_is_grouped_on_the_list() {
        let mut app = sample();
        press(&mut app, "?");
        let frame = draw(&app, 110, 24);
        for group in [
            "Move",
            "Open and follow",
            "Find",
            "Change the yak",
            "View and filter",
            "Farm",
            "App",
        ] {
            assert!(frame.contains(group), "{group}:\n{frame}");
        }
        assert!(frame.contains("a listed key runs it"), "{frame}");
    }

    #[test]
    fn f1_opens_the_popup_over_every_kind_of_editor_and_it_comes_back() {
        // (how to open it, what the popup says about it)
        type Opener = fn(&mut App);
        let cases: Vec<(&str, Opener)> = vec![
            ("comment editor", |a| open_body_editor(a)),
            ("labels field", |a| press(a, "T")),
            ("search", |a| press(a, "/")),
            ("go to", |a| press(a, "#")),
            ("filter drawer", |a| press(a, "f")),
            ("edit form title", |a| press(a, "E")),
            ("edit form chips", |a| {
                press(a, "E");
                tab_key(a);
            }),
            ("create form", |a| press(a, "c")),
            ("pane find", |a| {
                enter_key(a);
                press(a, "/");
            }),
            ("in-place editor", |a| {
                enter_key(a);
                press(a, "E");
            }),
        ];
        for family in [Family::Vim, Family::Standard] {
            for (what, open) in &cases {
                let mut app = editable();
                app.keymap.family = family;
                open(&mut app);
                assert!(!matches!(app.overlay, Overlay::None), "{what} is open");
                f1(&mut app);
                assert!(app.keys_popup, "{family:?} {what}: F1 opens the popup");
                let frame = draw(&app, 110, 24);
                assert!(frame.contains("Keys ·"), "{family:?} {what}:\n{frame}");
                assert!(
                    frame.contains("Save and leave") || frame.contains("Rows"),
                    "{family:?} {what}:\n{frame}"
                );
                // F1 again closes it, and the editor is still there.
                f1(&mut app);
                assert!(!app.keys_popup);
                assert!(!matches!(app.overlay, Overlay::None), "{family:?} {what}");
            }
        }
    }

    #[test]
    fn the_editor_popup_lists_the_neighbour_link_forms() {
        let mut app = editable();
        open_body_editor(&mut app);
        f1(&mut app);
        let frame = draw(&app, 120, 40);
        for f in crate::tui::editor::LINK_FORMS {
            assert!(frame.contains(f.prefix), "no {} in\n{frame}", f.prefix);
        }
        assert!(frame.contains("<name>:") && frame.contains("<neighbour herd>-"));
        if std::env::var_os("YAKS_PRINT_FRAME").is_some() {
            println!("{frame}");
        }
    }

    #[test]
    fn the_editor_popup_lists_the_active_familys_keys() {
        let mut vim = editable();
        open_body_editor(&mut vim);
        esc_key(&mut vim); // Normal
        f1(&mut vim);
        let frame = draw(&vim, 120, 24);
        assert!(frame.contains("vim Normal"), "{frame}");
        assert!(frame.contains("dd dw") && frame.contains("yy p"), "{frame}");
        let mut std = standard(editable());
        open_body_editor(&mut std);
        f1(&mut std);
        let frame = draw(&std, 120, 24);
        assert!(
            frame.contains("Ctrl-K") && frame.contains("standard"),
            "{frame}"
        );
        assert!(!frame.contains("dd dw"), "{frame}");
    }

    #[test]
    fn a_listed_key_goes_to_the_editor_and_an_unlisted_one_is_dropped() {
        let mut app = editable();
        open_body_editor(&mut app);
        esc_key(&mut app);
        assert_eq!(mode(&app), EditorMode::Normal);
        f1(&mut app);
        press(&mut app, "i"); // listed: Insert before the cursor
        assert!(!app.keys_popup);
        assert_eq!(mode(&app), EditorMode::Insert, "i reached the editor");
        // Unlisted: closes the popup, and is not typed. (A fresh editor: two
        // quick Escs are the cancel gesture.)
        let mut app = editable();
        open_body_editor(&mut app);
        esc_key(&mut app);
        f1(&mut app);
        press(&mut app, "Z");
        assert!(!app.keys_popup);
        assert_eq!(mode(&app), EditorMode::Normal);
        match &app.overlay {
            Overlay::Edit(ed) => assert_eq!(ed.text(), ""),
            _ => panic!("no editor"),
        }
        // Ctrl-C is listed and cancels, through the popup too (the text
        // typed asks before it is dropped).
        press(&mut app, "i");
        press(&mut app, "hi there");
        f1(&mut app);
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        );
        assert!(!app.keys_popup);
        assert!(
            matches!(app.overlay, Overlay::Confirm { .. }),
            "Ctrl-C reached the editor: {}",
            overlay_name(&app.overlay)
        );
    }

    #[test]
    fn question_mark_opens_the_popup_in_vim_normal_only() {
        let mut app = editable();
        open_body_editor(&mut app); // starts in Insert
        press(&mut app, "?");
        assert!(!app.keys_popup, "in Insert, ? is a character");
        match &app.overlay {
            Overlay::Edit(ed) => assert_eq!(ed.text(), "?"),
            _ => panic!("no editor"),
        }
        esc_key(&mut app);
        press(&mut app, "?");
        assert!(app.keys_popup, "in Normal, ? is the popup");
        match &app.overlay {
            Overlay::Edit(ed) => assert_eq!(ed.text(), "?", "and nothing was typed"),
            _ => panic!("no editor"),
        }
        // Standard mode has no Normal mode: ? is always text.
        let mut std = standard(editable());
        open_body_editor(&mut std);
        press(&mut std, "?");
        assert!(!std.keys_popup);
    }

    #[test]
    fn f1_in_the_list_is_the_popup_too_and_f1_in_a_prompt_does_nothing() {
        let mut app = sample();
        f1(&mut app);
        assert!(app.keys_popup);
        press(&mut app, "q"); // q is listed: it quits, as in the list
        assert!(app.quit);
        // A single-key prompt is no editor.
        let mut app = sample();
        press(&mut app, "S");
        f1(&mut app);
        assert!(!app.keys_popup);
        assert!(matches!(app.overlay, Overlay::Pick { .. }));
    }

    // -- item 5: { and } change views ---------------------------------------

    #[test]
    fn braces_change_views_from_the_list() {
        let mut app = sample();
        assert!(app.active_view().name.contains("Hairy"));
        press(&mut app, "}");
        assert!(app.active_view().name.contains("Shaving"));
        press(&mut app, "{");
        assert!(app.active_view().name.contains("Hairy"));
        assert_eq!(app.focus, Focus::List);
    }

    #[test]
    fn in_the_pane_a_brace_follows_the_yak_to_the_next_view_that_lists_it() {
        // yaks-abdc: the pane keeps its yak; views without it are skipped.
        let mut app = sample();
        enter_key(&mut app);
        assert_eq!(app.selected_id().as_deref(), Some("a0"));
        press(&mut app, "}");
        // Shaving and Shorn list no a0; All does.
        assert!(app.active_view().name.contains("All"));
        assert_eq!(app.focus, Focus::Detail, "the pane stays open");
        assert_eq!(app.selected_id().as_deref(), Some("a0"), "the same yak");
        assert!(draw(&app, 100, 14).contains("Root A"));
        press(&mut app, "{");
        assert!(app.active_view().name.contains("Hairy"));
        assert_eq!(app.focus, Focus::Detail);
        assert_eq!(app.selected_id().as_deref(), Some("a0"));
    }

    #[test]
    fn in_a_viewer_braces_stay_put_when_no_other_view_lists_the_file() {
        let (_dir, mut app) = viewer_on_linked_notes();
        assert!(app.attach().is_some());
        press(&mut app, "}");
        assert!(app.attach().is_some(), "the viewer stays open");
        assert!(app.active_view().name.contains("Hairy"));
        assert_eq!(
            app.notification.as_deref(),
            Some("no other view has t0/notes.md")
        );
        let (_dir, mut app) = image_viewer_on(40, 30);
        press(&mut app, "{");
        assert!(app.image().is_some());
        assert!(
            app.notification
                .as_deref()
                .unwrap()
                .starts_with("no other view has")
        );
    }
}

// -- tag completion in the form's tags field (yaks-8d6a) ---------------

/// An app over a scratch farm whose `schemas/yak.md` knows `tui` and `cli`,
/// with yaks carrying `tui`, `rust` (x2) and `docs`, and the create form open
/// on its tags row.
fn tag_form_app() -> (std::path::PathBuf, App) {
    let mut a = task("t1", "one", Status::Hairy, 3, None);
    a.tags = vec!["rust".into(), "tui".into()];
    let mut b = task("t2", "two", Status::Hairy, 3, None);
    b.tags = vec!["rust".into(), "docs".into()];
    let (dir, farm) = temp_farm(&[a, b]);
    let schemas = farm.root().join("schemas");
    std::fs::create_dir_all(&schemas).unwrap();
    std::fs::write(
        schemas.join("yak.md"),
        "---\ntype: Dok Type\ntags:\n  tui: The terminal UI\n  cli: Commands and flags\n---\n",
    )
    .unwrap();
    let mut app = App::with_farm(farm).unwrap();
    app.open_create(false);
    if let Overlay::Create(f) = &mut app.overlay {
        f.row = 3;
    }
    (dir, app)
}

fn tags_text(app: &App) -> String {
    match &app.overlay {
        Overlay::Create(f) => f.tags.borrow().lines.to_string(),
        _ => panic!("expected the form"),
    }
}

#[test]
fn tab_after_a_partial_tag_opens_the_picker_and_cancel_keeps_the_text() {
    let (_dir, mut app) = tag_form_app();
    typ(&mut app, "docs, ta");
    tab(&mut app);
    match &app.overlay {
        Overlay::Fuzzy(fp) => {
            assert_eq!(fp.query_text(), "ta");
            assert!(fp.tags.is_some(), "a tag picker");
        }
        _ => panic!("expected the tag picker"),
    }
    // Ctrl-C cancels the picker: back in the form, the typed text intact.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    );
    assert!(matches!(app.overlay, Overlay::Create(_)));
    assert_eq!(tags_text(&app), "docs, ta");
}

#[test]
fn tag_picker_replaces_only_the_partial_tag() {
    let (_dir, mut app) = tag_form_app();
    typ(&mut app, "docs, ru");
    tab(&mut app);
    assert!(matches!(&app.overlay, Overlay::Fuzzy(fp) if fp.query_text() == "ru"));
    insta::assert_snapshot!("tag_picker_over_form", draw(&app, 72, 14));
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::Create(_)));
    // The pick leaves the cursor past a separator (yaks-1a16).
    assert_eq!(tags_text(&app), "docs, rust, ");
}

#[test]
fn tab_after_a_picked_tag_moves_to_the_next_field() {
    let (_dir, mut app) = tag_form_app();
    typ(&mut app, "ru");
    tab(&mut app);
    enter_key(&mut app);
    assert_eq!(tags_text(&app), "rust, ");
    tab(&mut app);
    match &app.overlay {
        Overlay::Create(f) => assert_eq!(f.row, 4, "Tab moved on, no picker"),
        _ => panic!("expected the form, not a picker"),
    }
}

#[test]
fn picking_a_tag_before_a_separator_steps_over_it_instead_of_adding_one() {
    let (_dir, mut app) = tag_form_app();
    typ(&mut app, "ru, docs");
    // Back up to just after `ru`.
    for _ in 0..6 {
        handle_key(&mut app, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    }
    tab(&mut app);
    assert!(matches!(&app.overlay, Overlay::Fuzzy(fp) if fp.query_text() == "ru"));
    enter_key(&mut app);
    assert_eq!(tags_text(&app), "rust, docs");
    tab(&mut app);
    assert!(matches!(&app.overlay, Overlay::Create(f) if f.row == 4));
}

/// The `T` editor on the first yak of the tag farm.
fn labels_editor_app() -> (std::path::PathBuf, App) {
    let (dir, mut app) = tag_form_app();
    app.overlay = Overlay::None;
    app.cursor = 0;
    handle_key(&mut app, key('T'));
    assert!(matches!(&app.overlay, Overlay::Edit(ed)
        if matches!(ed.action, crate::tui::EditAction::Labels(_))));
    (dir, app)
}

fn labels_text(app: &App) -> String {
    match &app.overlay {
        Overlay::Edit(ed) => ed.text(),
        _ => panic!("expected the `T` editor"),
    }
}

#[test]
fn tab_in_the_t_editor_completes_a_tag_and_a_pick_moves_past_it() {
    let (_dir, mut app) = labels_editor_app();
    // Clear the existing tags, then type a partial one.
    if let Overlay::Edit(ed) = &mut app.overlay {
        ed.state.borrow_mut().lines = edtui::Lines::from("");
        ed.state.borrow_mut().cursor = edtui::Index2::new(0, 0);
    }
    typ(&mut app, "docs, tu");
    let hint = draw(&app, 80, 10);
    assert!(hint.contains("Tab → complete tag"), "{hint}");
    tab(&mut app);
    assert!(matches!(&app.overlay, Overlay::Fuzzy(fp)
        if fp.tags.is_some() && fp.query_text() == "tu"));
    // Cancel keeps the text.
    handle_key(
        &mut app,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    );
    assert_eq!(labels_text(&app), "docs, tu");
    tab(&mut app);
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::Edit(_)));
    assert!(
        labels_text(&app).starts_with("docs, "),
        "{}",
        labels_text(&app)
    );
    assert!(labels_text(&app).ends_with(", "), "{}", labels_text(&app));
    // Right after the separator Tab has nothing to complete: no picker.
    tab(&mut app);
    assert!(matches!(app.overlay, Overlay::Edit(_)));
}

/// The filter drawer opened over the tag farm, on its tags row.
fn tag_drawer_app() -> (std::path::PathBuf, App) {
    let (dir, mut app) = tag_form_app();
    app.overlay = Overlay::None;
    app.open_drawer();
    if let Overlay::Drawer(d) = &mut app.overlay {
        d.row = 3;
    }
    (dir, app)
}

fn drawer_tags(app: &App) -> String {
    match &app.overlay {
        Overlay::Drawer(d) => d.tags.borrow().lines.to_string(),
        _ => panic!("expected the filter drawer"),
    }
}

#[test]
fn tab_in_the_drawer_tags_row_completes_and_the_pick_reruns_the_filter() {
    let (_dir, mut app) = tag_drawer_app();
    typ(&mut app, "ru");
    assert!(app.filter.tags.is_empty() || app.filter.tags == ["ru"]);
    assert!(draw(&app, 80, 24).contains("Tab → complete tag"));
    tab(&mut app);
    assert!(matches!(&app.overlay, Overlay::Fuzzy(fp)
        if fp.tags.is_some() && fp.query_text() == "ru"));
    enter_key(&mut app);
    assert!(matches!(app.overlay, Overlay::Drawer(_)));
    assert_eq!(drawer_tags(&app), "rust, ");
    assert_eq!(app.filter.tags, ["rust"], "the live preview re-ran");
    // Nothing partial: Tab goes to the next row.
    tab(&mut app);
    assert!(matches!(&app.overlay, Overlay::Drawer(d) if d.row == 4));
}

#[test]
fn tab_on_a_complete_drawer_tags_row_still_moves_to_the_next_row() {
    let (_dir, mut app) = tag_drawer_app();
    tab(&mut app);
    assert!(matches!(&app.overlay, Overlay::Drawer(d) if d.row == 4));
}

#[test]
fn known_tags_rank_before_tags_in_use() {
    let (_dir, mut app) = tag_form_app();
    typ(&mut app, "u");
    tab(&mut app);
    let Overlay::Fuzzy(fp) = &app.overlay else {
        panic!("expected the tag picker");
    };
    // `tui` (known) and `rust` (in use, on 2 yaks) both contain `u`, neither
    // starts with it: the known tag is listed first.
    let rows: Vec<&str> = crate::tui::fuzzy::tag_candidates(fp)
        .iter()
        .map(|(t, _)| t.as_str())
        .collect();
    assert_eq!(rows, ["tui", "rust"]);
}

#[test]
fn an_empty_query_lists_known_tags_first_then_by_count() {
    let (_dir, mut app) = tag_form_app();
    // Tab after a comma and a space is not a partial tag: open the picker
    // directly to see the whole ranking.
    app.open_ref_picker(&crate::tui::editor::Completion {
        len: 0,
        seed: String::new(),
        kind: crate::tui::editor::CompleteKind::Tag,
        in_dest: false,
    });
    let Overlay::Fuzzy(fp) = &app.overlay else {
        panic!("expected the tag picker");
    };
    let rows = crate::tui::fuzzy::tag_candidates(fp);
    let names: Vec<&str> = rows.iter().map(|(t, _)| t.as_str()).collect();
    // Known (schema order) first, then the rest by count: rust (2), docs (1).
    assert_eq!(names, ["tui", "cli", "rust", "docs"]);
    assert_eq!(rows[0].1, "The terminal UI");
    assert_eq!(rows[2].1, "2 yaks");
}

#[test]
fn tab_on_an_empty_tags_field_or_after_a_comma_moves_to_the_next_field() {
    for text in ["", "docs, ", "docs,"] {
        let (_dir, mut app) = tag_form_app();
        typ(&mut app, text);
        tab(&mut app);
        match &app.overlay {
            Overlay::Create(f) => assert_eq!(f.row, 4, "Tab after {text:?} moves on"),
            _ => panic!("expected the form"),
        }
    }
}

// -- yaks-e853: Tab onto a link in a wide no-wrap block scrolls it into view --

/// A yak whose body is a wide table with a link in each of its far columns
/// (a third one sits in a short row), so the links start off screen.
fn wide_table_app() -> App {
    let mut t = task("w0", "Wide", Status::Hairy, 3, None);
    t.body = "Intro.\n\n| name | notes | first | filler | second |\n|---|---|---|---|---|\n| alpha row | some padding text to push things right | [one](https://one.example.com/a) | filler text that is long enough to separate | tail |\n| beta row | more padding text to push things right | x | filler text that is long enough to separate | [two](https://two.example.com/b) |\n"
        .into();
    let mut app = App::new(vec![t]);
    enter_key(&mut app);
    let _ = draw(&app, 40, 30); // measure the pane width
    app
}

fn shift_tab_key(app: &mut App) {
    handle_key(app, KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
}

#[test]
fn tab_onto_an_off_screen_table_link_scrolls_it_into_view_and_back() {
    let mut app = wide_table_app();
    let before = draw(&app, 40, 30);
    assert!(
        !before.contains("one"),
        "the first link starts off screen:\n{before}"
    );
    tab_key(&mut app);
    let first = draw(&app, 40, 30);
    assert!(first.contains("one"), "Tab scrolled to link one:\n{first}");
    assert!(
        pane_rows(&first).iter().any(|l| l.contains("‹")),
        "something is hidden on the left:\n{first}"
    );
    let off_one = app.detail.hscroll.unwrap().1;
    // The second link is further right: the block scrolls on, as little as needed.
    tab_key(&mut app);
    let second = draw(&app, 40, 30);
    assert!(
        second.contains("two"),
        "Tab scrolled to link two:\n{second}"
    );
    let off_two = app.detail.hscroll.unwrap().1;
    assert!(off_two > off_one, "{off_two} > {off_one}");
    // Shift-Tab goes back to link one: scrolls back left.
    shift_tab_key(&mut app);
    let back = draw(&app, 40, 30);
    assert!(back.contains("one"), "Shift-Tab scrolled back:\n{back}");
    assert!(app.detail.hscroll.unwrap().1 < off_two);
    assert!(!back.contains("two"), "link two is hidden again:\n{back}");
}

#[test]
fn tab_in_the_viewer_scrolls_a_wide_table_link_into_view() {
    // yaks-e853: the viewer's link jump scrolls a no-wrap block too.
    let md = "| name | notes | first | filler | second |\n|---|---|---|---|---|\n| alpha row | some padding text to push things right | [one](https://one.example.com/a) | filler text that is long enough to separate | tail |\n";
    let (_dir, mut app) = app_on_attachment("wide.md", md.as_bytes());
    enter_key(&mut app);
    let before = draw(&app, 50, 24);
    assert!(!before.contains("one"), "off screen at first:\n{before}");
    tab_key(&mut app);
    let after = draw(&app, 50, 24);
    assert!(after.contains("one"), "Tab scrolled to the link:\n{after}");
    shift_tab_key(&mut app);
    assert!(draw(&app, 50, 24).contains("one"));
}

// -- the commit view (yaks-3f90) ---------------------------------------------

mod commit_view {
    use super::*;
    use std::path::Path;
    use std::process::Command;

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

    /// A code checkout with a worker commit and the commit it landed as, a
    /// yak `t0` whose description links the landed commit and whose `landed`
    /// note carries both hashes. Returns (checkout, worker, landed, app) with
    /// the yak's pane open and measured.
    fn fixture() -> (PathBuf, String, String, App) {
        let (proj, farm) = temp_farm(&[task("t0", "solo", Status::Hairy, 3, None)]);
        std::fs::create_dir_all(proj.join("src")).unwrap();
        git(&proj, &["init", "-q", "-b", "main"]);
        std::fs::write(proj.join("src/a.rs"), "fn a() {}\n").unwrap();
        git(&proj, &["add", "src"]);
        git(&proj, &["commit", "-q", "-m", "worker: add a.rs"]);
        let worker = git(&proj, &["rev-parse", "HEAD"]);
        std::fs::write(proj.join("src/a.rs"), "fn a() {}\nfn b() {}\n").unwrap();
        std::fs::write(proj.join("README.md"), "# hi\n").unwrap();
        git(&proj, &["add", "src", "README.md"]);
        git(
            &proj,
            &[
                "commit",
                "-q",
                "-m",
                "Add b and a readme",
                "-m",
                "A second line of the message,\nwith a break.",
            ],
        );
        let landed = git(&proj, &["rev-parse", "HEAD"]);
        git(
            &proj,
            &["remote", "add", "origin", "https://github.com/o/r.git"],
        );
        let body = format!("The fix is [the commit](commit:{}).", &landed[..7]);
        let body = crate::store::append_note_meta(
            &body,
            "2026-09-10T11:00:00Z",
            Some("joel"),
            &[
                ("kind", "landed"),
                ("commit", &landed),
                ("source", &worker),
                ("branch", "main"),
            ],
            "Landed.",
        );
        let mut t = task("t0", "solo", Status::Hairy, 3, None);
        t.body = body;
        crate::store::write::save(farm.root(), &t).unwrap();
        let mut app = App::with_farm(farm).unwrap();
        enter_key(&mut app);
        draw(&app, 100, 24);
        (proj, worker, landed, app)
    }

    #[test]
    fn a_notes_commit_and_source_are_short_links_that_keep_the_full_hash() {
        let (proj, worker, landed, mut app) = fixture();
        let frame = draw(&app, 100, 40);
        assert!(
            frame.contains(&format!("commit {}", &landed[..7])),
            "{frame}"
        );
        assert!(
            frame.contains(&format!("source {}", &worker[..7])),
            "{frame}"
        );
        assert!(
            !frame.contains(&landed),
            "only the short hash shows:\n{frame}"
        );
        let shas: Vec<String> = app
            .detail_dlines()
            .iter()
            .flat_map(|l| l.links.iter())
            .filter_map(|(_, _, t)| match t {
                crate::tui::detail::Target::Commit { sha } => Some(sha.clone()),
                _ => None,
            })
            .collect();
        // The `Code:` row (yaks-ccb9), the description's link, then the header's.
        assert_eq!(
            shas,
            [
                landed.clone(),
                landed[..7].to_string(),
                landed.clone(),
                worker.clone()
            ]
        );
        // Tab x3: the header's `commit` link; Enter opens the view.
        tab_key(&mut app);
        tab_key(&mut app);
        tab_key(&mut app);
        draw(&app, 100, 24);
        enter_key(&mut app);
        assert_eq!(app.commit_view().unwrap().sha, landed);
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn enter_on_a_commit_link_shows_the_commit() {
        let (proj, _, landed, mut app) = fixture();
        tab_key(&mut app); // the description's link
        draw(&app, 100, 24);
        enter_key(&mut app);
        assert_eq!(app.surface_ctx(), keymap::Ctx::Commit);
        let frame = draw(&app, 100, 24).replace(&landed, "<sha>");
        insta::assert_snapshot!("commit_view", frame);
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn space_unfolds_a_files_diff_inline_and_enter_on_a_line_opens_it_there() {
        let (proj, _, landed, mut app) = fixture();
        tab_key(&mut app);
        draw(&app, 100, 30);
        enter_key(&mut app);
        draw(&app, 100, 30);
        // README.md, then src/a.rs: unfold src/a.rs.
        press(&mut app, "j");
        press(&mut app, " ");
        let frame = draw(&app, 100, 30).replace(&landed, "<sha>");
        insta::assert_snapshot!("commit_view_diff", frame);
        assert!(frame.contains("@@ -1 +1,2 @@"), "{frame}");
        assert!(frame.contains("+fn b() {}"), "{frame}");
        // Down to the added line (hunk header, context, added), Enter: the
        // code viewer at the commit, on line 2.
        press(&mut app, "j");
        press(&mut app, "j");
        press(&mut app, "j");
        draw(&app, 100, 30);
        enter_key(&mut app);
        let v = app.attach().expect("the code viewer");
        assert_eq!(v.rev.as_deref(), Some(landed.as_str()));
        assert_eq!(v.nav.line, 1, "row 1 is line 2, the added line");
        // `o` comes back with the diff still unfolded and the cursor on it.
        press(&mut app, "o");
        let back = draw(&app, 100, 30);
        assert!(back.contains("+fn b() {}"), "{back}");
        // `h` from a diff line folds it and puts the cursor on its file.
        press(&mut app, "h");
        let folded = draw(&app, 100, 30);
        assert!(!folded.contains("+fn b() {}"), "{folded}");
        // Space on the file row unfolds it again: the cursor is on the file.
        press(&mut app, " ");
        assert!(draw(&app, 100, 30).contains("+fn b() {}"));
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn enter_on_a_file_unfolds_its_diff_and_on_a_diff_line_opens_the_file_at_that_commit() {
        let (proj, _, landed, mut app) = fixture();
        tab_key(&mut app);
        draw(&app, 100, 24);
        enter_key(&mut app);
        draw(&app, 100, 24);
        // The first file is README.md (git lists paths sorted).
        press(&mut app, "j");
        draw(&app, 100, 24);
        // Enter on the file unfolds its diff (yaks-5df7), and folds it again.
        enter_key(&mut app);
        assert!(draw(&app, 100, 24).contains("+fn b() {}"));
        assert!(
            app.attach().is_none(),
            "the file row stays in the commit view"
        );
        enter_key(&mut app);
        assert!(!draw(&app, 100, 24).contains("+fn b() {}"));
        enter_key(&mut app);
        draw(&app, 100, 24);
        // Change the working file: the viewer must show the commit's text.
        std::fs::write(proj.join("src/a.rs"), "changed\n").unwrap();
        // The hunk header's row, then Enter: the file at the commit.
        press(&mut app, "j");
        draw(&app, 100, 24);
        enter_key(&mut app);
        let v = app.attach().expect("the code viewer");
        assert_eq!(v.rev.as_deref(), Some(landed.as_str()));
        let (rows, _) = app.attachment_rows().unwrap();
        assert!(rows.iter().any(|r| r.text.contains("fn b()")), "{rows:?}");
        press(&mut app, "o");
        assert_eq!(app.commit_view().unwrap().sha, landed, "o comes back");
        press(&mut app, "i");
        assert!(app.attach().is_some(), "i goes forward");
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_squashed_worker_commit_says_landed_as_and_links_to_it() {
        let (proj, worker, landed, mut app) = fixture();
        app.open_commit(&worker);
        let frame = draw(&app, 100, 24).replace(&landed, "<sha>");
        assert!(
            frame.contains(&format!("Landed as {}", &landed[..7])),
            "{frame}"
        );
        // The cursor starts on that row: Enter follows it.
        enter_key(&mut app);
        assert_eq!(app.commit_view().unwrap().sha, landed);
        press(&mut app, "o");
        assert_eq!(app.commit_view().unwrap().sha, worker);
        insta::assert_snapshot!("commit_view_landed_as", {
            let f = draw(&app, 100, 24);
            f.replace(&landed, "<landed>").replace(&worker, "<worker>")
        });
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_missing_commit_says_so_and_offers_the_host_link_and_fetch() {
        let (proj, _, _, mut app) = fixture();
        let ghost = "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef";
        app.open_commit(ghost);
        let frame = draw(&app, 100, 24);
        assert!(frame.contains("is not in this checkout"), "{frame}");
        assert!(
            frame.contains(&format!("https://github.com/o/r/commit/{ghost}")),
            "{frame}"
        );
        assert!(frame.contains("yaks commits t0 --fetch"), "{frame}");
        insta::assert_snapshot!("commit_view_missing", frame);
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn o_takes_the_commit_out_g_the_host_url_p_the_hash() {
        let (proj, _, landed, mut app) = fixture();
        app.open_commit(&landed);
        draw(&app, 100, 24);
        press(&mut app, "Og");
        assert_eq!(
            crate::tui::takeout::copied().as_deref(),
            Some(format!("https://github.com/o/r/commit/{landed}").as_str())
        );
        press(&mut app, "Op");
        assert_eq!(
            crate::tui::takeout::copied().as_deref(),
            Some(landed.as_str())
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_pasted_host_commit_url_opens_the_commit_view() {
        let (proj, _, landed, mut app) = fixture();
        app.open_dest(&format!("https://github.com/o/r/commit/{landed}"));
        assert_eq!(app.commit_view().unwrap().sha, landed);
        // Another repository's URL is not read as ours.
        app.close_doc();
        app.open_dest("https://github.com/other/repo/commit/abcdef1234567");
        assert!(app.commit_view().is_none());
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn history_re_reads_the_commit_view_with_its_cursor() {
        let (proj, _, landed, mut app) = fixture();
        tab_key(&mut app);
        draw(&app, 100, 24);
        enter_key(&mut app);
        draw(&app, 100, 24);
        press(&mut app, "j"); // the second file
        enter_key(&mut app); // unfold its diff
        draw(&app, 100, 24);
        press(&mut app, "j"); // its hunk header
        let at = app.commit_view().unwrap().cursor();
        enter_key(&mut app); // into the code viewer
        assert!(app.attach().is_some());
        press(&mut app, "o");
        let v = app.commit_view().expect("o re-reads the commit view");
        assert_eq!((v.sha.as_str(), v.cursor()), (landed.as_str(), at));
        assert_eq!(v.open_folds(), ["src/a.rs"], "and its open diff");
        press(&mut app, "o");
        assert!(app.commit_view().is_none(), "o again: the yak");
        press(&mut app, "i");
        assert_eq!(app.commit_view().unwrap().sha, landed);
        press(&mut app, "i");
        assert!(app.attach().is_some(), "i goes forward to the file");
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_commits_menu_offers_only_the_hash_and_the_host_link() {
        let (proj, _, landed, mut app) = fixture();
        app.open_commit(&landed);
        draw(&app, 100, 24);
        press(&mut app, "O");
        let frame = draw(&app, 100, 24);
        assert!(frame.contains("Take out \u{b7} commit:"), "{frame}");
        assert!(frame.contains("p  copy the commit hash"), "{frame}");
        assert!(!frame.contains("editor at the line"), "{frame}");
        assert!(frame.contains("p hash \u{b7} g host link"), "{frame}");
        // `e`, `o` and `r` are not keys of this menu: it stays up.
        press(&mut app, "e");
        assert!(matches!(app.overlay, Overlay::TakeOut(_)));
        esc_key(&mut app);
        let _ = std::fs::remove_dir_all(proj);
    }
}

// -- starring what the pane shows (yaks-4381) ----------------------------------

mod place_stars {
    use super::*;
    use std::path::Path;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=Ada", "-c", "user.email=ada@example.com"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// A farm (inside a git checkout with `src/a.rs`) whose yak `t0` has a
    /// text attachment, an image, and an attached directory `proj/`.
    /// Returns the checkout, the app and the commit's hash.
    fn farm() -> (PathBuf, App, String) {
        let mut t0 = task("t0", "solo yak", Status::Hairy, 3, None);
        t0.body = "See [notes](t0/notes.md).".into();
        let (proj, farm) = temp_farm(&[t0]);
        farm.attach("t0", "notes.md", b"# Notes\n\nhello\n")
            .unwrap();
        farm.attach("t0", "shot.png", &two_tone_png(16, 16))
            .unwrap();
        let a = crate::store::artifact_dir(farm.root(), "t0");
        for (rel, data) in [
            ("proj/src/main.rs", "fn main() {}\n"),
            ("proj/Cargo.toml", "x\n"),
        ] {
            let p = a.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, data).unwrap();
        }
        std::fs::create_dir_all(proj.join("src")).unwrap();
        git(&proj, &["init", "-q", "-b", "main"]);
        std::fs::write(proj.join("src/a.rs"), "fn a() {}\n").unwrap();
        git(&proj, &["add", "src"]);
        git(&proj, &["commit", "-q", "-m", "add a.rs"]);
        let sha = git(&proj, &["rev-parse", "HEAD"]);
        let app = App::with_farm(farm).unwrap();
        (proj, app, sha)
    }

    fn starred_view(app: &mut App) {
        let i = app
            .views
            .iter()
            .position(|v| v.key == "working-set")
            .unwrap();
        app.set_view(i);
    }

    /// Open `dest` in the pane, star it with `*`, close the pane, and return
    /// the Starred list's frame.
    fn star(app: &mut App, dest: &str) -> String {
        app.open_dest(dest);
        assert!(app.doc.is_some(), "{dest} opened in the pane");
        press(app, "*");
        assert_eq!(app.notification, Some(format!("pinned {dest}")));
        esc_key(app);
        assert!(app.doc.is_none());
        starred_view(app);
        draw(app, 100, 14)
    }

    #[test]
    fn every_kind_of_place_stars_from_the_pane_lists_opens_and_unstars() {
        let (proj, mut app, sha) = farm();
        let commit = format!("commit:{sha}");
        // Archives (yaks-93ee): a file inside one, and a directory inside one.
        let a = crate::store::artifact_dir(app.farm.as_ref().unwrap().root(), "t0");
        crate::entries::fixtures::zip(&a.join("code.zip"), &[("src/lib.rs", b"pub fn f() {}\n")]);
        crate::entries::fixtures::tgz(&a.join("code.tgz"), &[("doc/a.md", b"# A\n")], &[]);
        // (what is starred, the icon, the name, where it lives, what opens)
        let cases: [(&str, &str, &str, &str); 8] = [
            ("t0/notes.md", "\u{1f4ce}", "notes.md", "solo yak"),
            ("t0/shot.png", "\u{1f5bc}", "shot.png", "solo yak"),
            (
                "t0/proj/src/main.rs",
                "\u{1f4c4}",
                "main.rs",
                "t0/proj/src  solo yak",
            ),
            ("t0/proj/src", "\u{1f4c1}", "src/", "t0/proj  solo yak"),
            ("code:src/a.rs", "\u{1f4c4}", "a.rs", "code:src"),
            (&commit, "\u{1f500}", &sha[..7], "commit:"),
            (
                "t0/code.zip/src/lib.rs",
                "\u{1f4c4}",
                "lib.rs",
                "t0/code.zip/src  solo yak",
            ),
            (
                "t0/code.tgz/doc",
                "\u{1f4c1}",
                "doc/",
                "t0/code.tgz  solo yak",
            ),
        ];
        for (dest, icon, name, whence) in cases {
            app.working_set.clear();
            let frame = star(&mut app, dest);
            assert_eq!(app.working_set, [dest.to_string()]);
            let row = frame
                .lines()
                .find(|l| l.contains(icon) && l.contains(name))
                .unwrap_or_else(|| panic!("{dest}: no row with {icon} {name}:\n{frame}"));
            assert!(row.contains(whence), "{dest}: {row}");
            assert!(
                row.contains(super::render::PIN),
                "{dest}: pinned row: {row}"
            );
            assert_eq!(app.row_kind(), tree::RowKind::Place, "{dest}");
            // Enter opens it, a jump: `o` comes back to the list row.
            enter_key(&mut app);
            assert!(app.doc.is_some(), "{dest}: Enter opened it");
            // (The pane names a directory by its farm path; the star is the
            // same name in canonical form.)
            let shown = app
                .doc_link(&app.doc.as_ref().unwrap().view)
                .and_then(|l| crate::links::dest(&l))
                .map(|d| app.star_key(&d));
            assert_eq!(shown, Some(dest.to_string()), "{dest}");
            // `*` in the pane unstars it, `*` on the row stars it back...
            press(&mut app, "*");
            assert!(app.working_set.is_empty(), "{dest}");
            press(&mut app, "*");
            assert_eq!(app.working_set, [dest.to_string()]);
            press(&mut app, "o");
            assert!(app.doc.is_none(), "{dest}: o closes it");
            assert_eq!(app.selected_place().as_deref(), Some(dest), "o: the row");
            // ...and `*` on the row unstars it.
            press(&mut app, "*");
            assert!(app.working_set.is_empty(), "{dest}");
            assert_eq!(app.row_count(), 0, "{dest}: the row goes");
        }
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn starred_yaks_docs_and_places_list_in_that_order_and_a_stale_star_is_skipped() {
        let (proj, mut app, _) = farm();
        crate::tui::doks_tab::fixture::write(&crate::store::artifact_dir(
            app.farm.as_ref().unwrap().root(),
            "t0",
        ));
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        crate::tui::doks_tab::fixture::write(&root);
        app.reload_doks();
        // Starred in the order place, dok, yak, place.
        app.set_working_set(
            [
                "t0/notes.md",
                "doks/howto/release.md",
                "t0",
                "t0/proj",
                // Stale: a deleted attachment, a gone yak, a missing dok.
                "t0/gone.md",
                "t9",
                "/doks/gone.md",
            ]
            .map(String::from)
            .to_vec(),
        );
        starred_view(&mut app);
        let rows: Vec<String> = app
            .rows()
            .iter()
            .map(|r| match r.item {
                tree::Item::Yak(t) => t.id.clone(),
                tree::Item::Doc(e) => e.path.clone(),
                tree::Item::Place(d) => d.to_string(),
                tree::Item::Header(h) => format!("header:{h}"),
                tree::Item::Dir(d) => format!("dir:{d}"),
                tree::Item::Shed(_) => unreachable!(),
            })
            .collect();
        assert_eq!(
            rows,
            ["t0", "doks/howto/release.md", "t0/notes.md", "t0/proj"]
        );
        assert_eq!(app.view_count(app.active_view()), 4);
        // The query matches a place by its name.
        app.query = Some("proj".into());
        app.narrowed = true;
        assert_eq!(app.row_count(), 1);
        assert_eq!(app.selected_place().as_deref(), Some("t0/proj"));
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_place_row_takes_out_its_file_and_its_keys_are_its_own() {
        let (proj, mut app, _) = farm();
        app.set_working_set(vec!["t0/proj/src/main.rs".into()]);
        starred_view(&mut app);
        // A yak key does nothing on a place row.
        press(&mut app, "E");
        assert!(matches!(app.overlay, Overlay::None));
        press(&mut app, "O");
        match &app.overlay {
            Overlay::TakeOut(t) => assert_eq!(t.label, "t0/proj/src/main.rs"),
            _ => panic!("O opens the take-out menu on a place row"),
        }
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_legacy_working_set_file_still_stars_and_unstars_its_dok() {
        let (proj, mut app, _) = farm();
        let root = app.farm.as_ref().unwrap().root().to_path_buf();
        crate::tui::doks_tab::fixture::write(&root);
        app.reload_doks();
        // What an older yaks saved: yak ids and bare `doks/...` paths.
        let file = std::env::temp_dir().join(format!("yaks-legacy-ws-{}.json", std::process::id()));
        std::fs::write(&file, r#"{"v":2,"ids":["t0","doks/howto/release.md"]}"#).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        let _ = std::fs::remove_file(&file);
        let ids: Vec<String> = serde_json::from_str::<serde_json::Value>(&text).unwrap()["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        app.set_working_set(ids);
        assert!(app.is_starred("doks/howto/release.md"));
        starred_view(&mut app);
        assert_eq!(app.row_count(), 2);
        // Open it from its row, then `*` unstars that very star.
        press(&mut app, "j");
        enter_key(&mut app);
        assert_eq!(app.attach().unwrap().target, "doks/howto/release.md");
        press(&mut app, "*");
        assert_eq!(app.working_set, ["t0"]);
        let _ = std::fs::remove_dir_all(proj);
    }

    /// yaks-e61e: the first frame of a big farm. Reads each yak file once (it
    /// used to read them three times: the recurring-yak check, the list, the
    /// startup sheds scan) and is linear in the farm. Ignored: it generates
    /// `YAKS_BENCH_N` yaks (default 10000) with `scripts/gen-farm.py` (needs
    /// `python3`), so it is a bench you run by hand:
    ///
    /// ```sh
    /// YAKS_BENCH_N=50000 cargo test --release -p yaks first_frame_of_a_big_farm \
    ///     -- --ignored --nocapture
    /// ```
    ///
    /// The bound is loose enough for a warm cache but a cold disk cache or a busy
    /// machine can trip it; the printed time is the evidence.
    #[test]
    #[ignore = "bench: generates a big farm with python3; run with --ignored --nocapture"]
    fn first_frame_of_a_big_farm_is_prompt() {
        let n: usize = std::env::var("YAKS_BENCH_N")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(10_000);
        let dir = std::env::temp_dir().join(format!("yaks-bench-farm-{}", std::process::id()));
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/gen-farm.py");
        let made = std::process::Command::new("python3")
            .arg(script)
            .arg(&dir)
            .arg(n.to_string())
            .status()
            .expect("python3 runs scripts/gen-farm.py");
        assert!(made.success());
        let start = std::time::Instant::now();
        let farm = Farm::at(&dir).ok().unwrap();
        let mut app = App::with_farm(farm).unwrap();
        HeadlessApp::on_resize(&mut app, 100, 40);
        HeadlessApp::settle(&mut app);
        let frame = draw(&app, 100, 40);
        let took = start.elapsed();
        println!("first frame of {n} yaks: {took:?}");
        assert!(frame.contains("yak-"), "{frame}");
        let _ = std::fs::remove_dir_all(&dir);
        // 0.35 s at 10k on a warm cache; before the fix about 3x that (three
        // reads of every file), which this bound (about 1 s at 10k) catches.
        let bound = Duration::from_millis(200 + n as u64 / 12);
        assert!(
            took < bound,
            "first frame of {n} yaks took {took:?} (> {bound:?})"
        );
    }
}

/// One scope evaluator, counts from rows, and a complete modified marker
/// (yaks-3ac6).
mod scope {
    use super::*;

    fn go(app: &mut App, key: &str) {
        let i = app.views.iter().position(|v| v.key == key).unwrap();
        app.set_view(i);
    }

    fn ids(app: &App) -> Vec<String> {
        app.rows()
            .iter()
            .filter_map(|r| r.yak().map(|t| t.id.clone()))
            .collect()
    }

    /// yaks-9f3d: the tab row's `filter:` chip names every facet in force, so
    /// it never reads `(all)` while rows are filtered.
    #[test]
    fn the_filter_chip_names_every_facet() {
        use super::super::render::filter_summary;
        assert_eq!(filter_summary(&FilterSpec::default()), "(all)");
        let f = FilterSpec {
            parent: Some("yak-0001".into()),
            herds: vec!["fix".into()],
            paths: vec!["doks/design".into()],
            wheres: vec![crate::query::Where::parse("due=<2026-12-01").unwrap()],
            source: Some("https://x/1".into()),
            due_only: true,
            run_on: true,
            ..FilterSpec::default()
        };
        let s = filter_summary(&f);
        for part in [
            "under yak-0001",
            "herd fix",
            "doks/design",
            "due=<2026-12-01",
            "source https://x/1",
            "due",
            "run-on",
        ] {
            assert!(s.contains(part), "{part:?} missing from {s:?}");
        }
    }

    /// The drawer's `parent` row is the sixth (index 5): type it and apply.
    fn set_drawer_parent(app: &mut App, id: &str) {
        handle_key(app, key('f'));
        for _ in 0..5 {
            down_key(app);
        }
        typ(app, id);
        enter_key(app);
    }

    #[test]
    fn the_parent_facet_scopes_a_flat_view() {
        let mut app = sample();
        go(&mut app, view::ALL_KEY);
        assert_eq!(ids(&app).len(), 4);
        set_drawer_parent(&mut app, "a0");
        assert_eq!(app.filter.parent.as_deref(), Some("a0"));
        let mut got = ids(&app);
        got.sort();
        assert_eq!(got, ["a1", "a2"], "the descendants of a0, not a0 or b0");
        assert_eq!(app.view_count(&app.active_view().clone()), 2);
    }

    #[test]
    fn the_parent_facet_scopes_a_tree_view() {
        let mut app = sample();
        go(&mut app, "status:hairy");
        assert_eq!(ids(&app), ["a0", "a1"]);
        set_drawer_parent(&mut app, "a0");
        // a1 is the one hairy descendant; a0 stays as its dimmed root.
        let rows = app.rows();
        let shown: Vec<(&str, bool)> = rows
            .iter()
            .filter_map(|r| r.yak().map(|t| (t.id.as_str(), r.ghost)))
            .collect();
        assert_eq!(shown, [("a0", true), ("a1", false)]);
        assert_eq!(app.view_count(&app.active_view().clone()), 1);
    }

    #[test]
    fn a_tab_count_is_its_rows_under_modified_facets() {
        let mut app = sample();
        for key in [view::ALL_KEY, "status:hairy", "status:shorn"] {
            go(&mut app, key);
            app.filter.priorities = vec![3];
            app.touch();
            let v = app.active_view().clone();
            let rows = app.rows();
            let shown = rows.iter().filter(|r| !r.ghost).count();
            assert_eq!(app.view_count(&v), shown, "{key}: count is the rows");
        }
    }

    #[test]
    fn a_count_follows_the_facets_of_the_view_it_is_for() {
        let mut app = sample();
        let hairy = app.views.iter().position(|v| v.key == "status:hairy");
        let before = app.view_count(&app.views[hairy.unwrap()].clone());
        // Editing the active (Hairy) view's facets moves only its count.
        app.filter.priorities = vec![3];
        let all = app.views.iter().find(|v| v.key == view::ALL_KEY).unwrap();
        assert_eq!(app.view_count(&all.clone()), 4, "another tab keeps its own");
        let after = app.view_count(&app.views[hairy.unwrap()].clone());
        assert!(after < before, "{after} < {before}");
    }

    #[test]
    fn a_herd_or_inbox_change_marks_the_view_modified_and_esc_reverts() {
        for edit in [
            (|f: &mut FilterSpec| f.herds = vec!["a".into()]) as fn(&mut FilterSpec),
            |f| f.needs_only = true,
            |f| f.run_on = true,
            |f| f.source = Some("http://x".into()),
            |f| f.paths = vec!["doks".into()],
        ] {
            let mut app = sample();
            assert!(!app.is_view_modified());
            edit(&mut app.filter);
            assert!(app.is_view_modified());
            esc_key(&mut app);
            assert!(!app.is_view_modified(), "Esc reverts it");
        }
    }

    #[test]
    fn the_same_facets_in_another_order_are_not_a_change() {
        let mut app = sample();
        app.filter.statuses = vec![Status::Hairy];
        app.filter.types = vec!["task".into(), "bug".into()];
        app.views[0].spec = app.filter.clone();
        app.filter.types.reverse();
        assert!(!app.is_view_modified());
    }
}

// -- one display name for a place (yaks-7ed9) ---------------------------------

mod display_names {
    use super::*;

    /// A farm with yak `yak-1a2b` (kept under `yak/yaks/1a/`) holding a text
    /// attachment, a zip, a directory, and a dok.
    fn fixture() -> (PathBuf, App) {
        let t = task("yak-1a2b", "a faster tokenizer", Status::Shaving, 2, None);
        let (proj, farm) = temp_farm(&[t]);
        let a = crate::store::artifact_dir(farm.root(), "yak-1a2b");
        std::fs::create_dir_all(a.join("dir")).unwrap();
        std::fs::write(a.join("run.log"), "one\ntwo\nthree\n").unwrap();
        std::fs::write(a.join("dir/a.txt"), "a\n").unwrap();
        crate::entries::fixtures::zip(&a.join("code.zip"), &[("src/lib.rs", b"pub fn f() {}\n")]);
        std::fs::create_dir_all(farm.root().join("doks")).unwrap();
        std::fs::write(farm.root().join("doks/x.md"), "# X\n\nbody\n").unwrap();
        let mut app = App::with_farm(farm).unwrap();
        app.farm_sync = None;
        (proj, app)
    }

    /// Open `dest`, and check the pane's header row and the notification
    /// both name it `want`, and neither shows where the farm keeps it.
    fn names(app: &mut App, dest: &str, want: &str) {
        app.open_dest(dest);
        let frame = draw(app, 110, 24);
        let header = frame
            .lines()
            .find(|l| l.contains(want))
            .unwrap_or_else(|| panic!("{dest}: no header naming {want}:\n{frame}"));
        assert!(!header.contains("yak/yaks"), "{dest}: {header}");
        let note = app.notification.clone().unwrap_or_default();
        assert!(note.contains(want), "{dest}: notification {note:?}");
        assert!(!note.contains("yak/yaks"), "{dest}: {note:?}");
        assert!(
            app.doc_name(&app.doc.as_ref().unwrap().view) == want,
            "{dest}"
        );
        press(app, "o");
    }

    #[test]
    fn an_attachment_is_named_as_its_link() {
        let (proj, mut app) = fixture();
        names(&mut app, "yak-1a2b/run.log", "yak-1a2b/run.log");
        // A range is the header's chip, not part of the name.
        names(&mut app, "yak-1a2b/run.log#L2-L3", "yak-1a2b/run.log");
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn an_archive_member_is_named_through_its_archive() {
        let (proj, mut app) = fixture();
        names(
            &mut app,
            "yak-1a2b/code.zip/src/lib.rs",
            "yak-1a2b/code.zip/src/lib.rs",
        );
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn an_attachment_directory_is_named_with_a_trailing_slash() {
        let (proj, mut app) = fixture();
        names(&mut app, "yak-1a2b/", "yak-1a2b/");
        names(&mut app, "yak-1a2b/dir/", "yak-1a2b/dir/");
        names(&mut app, "yak-1a2b/code.zip/src/", "yak-1a2b/code.zip/src/");
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_dok_is_named_by_its_path() {
        let (proj, mut app) = fixture();
        names(&mut app, "/doks/x.md", "doks/x.md");
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn a_path_through_the_farm_reads_like_the_link() {
        use crate::links::{Link, label};
        let farm = |path: &str| Link::Farm {
            path: path.into(),
            rev: None,
            anchor: None,
        };
        assert_eq!(
            label(&farm("yak/yaks/1a/yak-1a2b/run.log")),
            "yak-1a2b/run.log"
        );
        assert_eq!(label(&farm("yak/yaks/1a/yak-1a2b/")), "yak-1a2b/");
        assert_eq!(
            label(&farm("yak/yaks/1a/yak-1a2b/code.zip/src")),
            "yak-1a2b/code.zip/src"
        );
        assert_eq!(label(&farm("yak/yaks/1a/yak-1a2b.md")), "yak-1a2b");
        assert_eq!(label(&farm("doks/x.md")), "doks/x.md");
        assert_eq!(label(&farm("doks/x/sketches/")), "doks/x/sketches/");
    }
}

/// `}`/`{` with the pane open follow its subject (yaks-abdc): the next
/// pinned view that lists it, the pane untouched, the others dimmed.
mod follow_tabs {
    use super::*;

    fn go(app: &mut App, key: &str) {
        let i = app.views.iter().position(|v| v.key == key).unwrap();
        app.set_view(i);
    }

    fn cursor_on(app: &mut App, id: &str) {
        app.cursor = app
            .rows()
            .iter()
            .position(|r| r.yak().is_some_and(|t| t.id == id))
            .unwrap();
    }

    /// h1 (hairy), s1 (shaving) and d1 (dead): Hairy lists h1, Shaving s1,
    /// All all three.
    fn yaks() -> App {
        App::new(vec![
            task("h1", "Hairy one", Status::Hairy, 2, None),
            task("s1", "Shaving one", Status::Shaving, 2, None),
            task("d1", "Dead one", Status::Dead, 2, None),
        ])
    }

    /// Whether the tab named `name` is drawn dim on the strip.
    fn tab_dim(app: &App, name: &str) -> bool {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(130, 6)).unwrap();
        term.draw(|f| render(app, f)).unwrap();
        let buf = term.backend().buffer().clone();
        let cells = |from: u16| -> String {
            (from..130)
                .map(|x| buf[(x, 0)].symbol().to_string())
                .collect()
        };
        let x = (0..130u16)
            .find(|&x| cells(x).starts_with(name))
            .unwrap_or_else(|| panic!("no tab {name}: {}", cells(0)));
        buf[(x, 0)].modifier.contains(Modifier::DIM)
    }

    #[test]
    fn a_yak_in_the_pane_skips_the_views_that_do_not_list_it() {
        let mut app = yaks();
        go(&mut app, "status:hairy");
        enter_key(&mut app);
        assert_eq!(app.focus, Focus::Detail);
        let before = app.history.back.len();
        press(&mut app, "}");
        // Shaving and Shorn do not list h1: All does.
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert_eq!(app.focus, Focus::Detail, "the pane stays open");
        assert_eq!(app.selected_id().as_deref(), Some("h1"), "on the same yak");
        assert_eq!(app.row_yak().map(|t| t.id.as_str()), Some("h1"));
        assert_eq!(app.history.back.len(), before + 1, "one jump");
        // `{` goes back the same way, and `o` undoes one jump at a time.
        press(&mut app, "{");
        assert_eq!(app.active_view().key, "status:hairy");
        assert_eq!(app.selected_id().as_deref(), Some("h1"));
        press(&mut app, "o");
        assert_eq!(app.active_view().key, view::ALL_KEY);
    }

    #[test]
    fn the_cursor_lands_on_the_subject_not_the_first_row() {
        let mut app = yaks();
        go(&mut app, "status:shaving");
        cursor_on(&mut app, "s1");
        enter_key(&mut app);
        press(&mut app, "}");
        assert_eq!(app.active_view().key, view::ALL_KEY);
        let row = app
            .rows()
            .get(app.cursor)
            .and_then(|r| r.yak().map(|t| t.id.clone()));
        assert_eq!(row.as_deref(), Some("s1"));
        assert!(app.cursor > 0 || app.rows()[0].yak().unwrap().id == "s1");
    }

    #[test]
    fn a_followed_yak_the_list_does_not_have_lands_in_the_view_that_does() {
        let mut app = yaks();
        go(&mut app, "status:hairy");
        // A link to a shaving yak: the pane's own yak, not the cursor's row.
        app.goto_task("s1");
        assert_eq!(app.pane_yak.as_deref(), Some("s1"));
        press(&mut app, "}");
        assert_eq!(app.active_view().key, "status:shaving");
        assert_eq!(app.pane_yak, None, "now it is the cursor's row");
        assert_eq!(app.selected_id().as_deref(), Some("s1"));
        assert_eq!(app.focus, Focus::Detail);
    }

    #[test]
    fn a_dok_in_the_pane_follows_to_the_next_view_listing_it() {
        let (proj, farm) = temp_farm(&[task("yaks-0001", "Search", Status::Hairy, 2, None)]);
        crate::tui::doks_tab::fixture::write(farm.root());
        let mut app = App::with_farm(farm).unwrap();
        go(&mut app, view::DOKS_KEY);
        enter_key(&mut app);
        let target = app.attach().unwrap().target.clone();
        press(&mut app, "{");
        // Only All lists a dok besides Doks.
        assert_eq!(app.active_view().key, view::ALL_KEY);
        assert_eq!(app.attach().unwrap().target, target, "the dok stays open");
        assert_eq!(
            app.selected_doc().map(|e| e.path.clone()),
            Some(target.clone())
        );
        press(&mut app, "}");
        assert_eq!(app.active_view().key, view::DOKS_KEY);
        assert_eq!(app.selected_doc().map(|e| e.path.clone()), Some(target));
        let _ = std::fs::remove_dir_all(proj);
    }

    #[test]
    fn no_other_view_holding_it_says_so_and_moves_nothing() {
        let mut app = yaks();
        go(&mut app, view::ALL_KEY);
        cursor_on(&mut app, "d1");
        enter_key(&mut app);
        let before = app.history.back.len();
        let cursor = app.cursor;
        for k in ["}", "{"] {
            press(&mut app, k);
            assert_eq!(app.active_view().key, view::ALL_KEY);
            assert_eq!(app.cursor, cursor);
            assert_eq!(app.focus, Focus::Detail);
            assert_eq!(app.notification.as_deref(), Some("no other view has d1"));
            app.notification = None;
        }
        assert_eq!(app.history.back.len(), before, "not a jump");
    }

    #[test]
    fn with_the_list_focused_the_keys_cycle_every_view() {
        let mut app = yaks();
        go(&mut app, "status:hairy");
        press(&mut app, "}");
        assert_eq!(app.active_view().key, "status:shaving");
        press(&mut app, "}");
        assert_eq!(app.active_view().key, "status:shorn");
        tab_key(&mut app);
        assert_eq!(app.active_view().key, view::ALL_KEY);
        press(&mut app, "{");
        assert_eq!(app.active_view().key, "status:shorn");
    }

    #[test]
    fn tabs_that_do_not_hold_the_subject_are_dimmed_only_with_the_pane_open() {
        let mut app = yaks();
        go(&mut app, "status:hairy");
        // The list is focused: every tab but the active one is dim.
        assert!(tab_dim(&app, "Shaving"));
        assert!(tab_dim(&app, "All"));
        enter_key(&mut app);
        assert!(!tab_dim(&app, "Hairy"), "the active tab is reversed");
        assert!(tab_dim(&app, "Shaving"));
        assert!(tab_dim(&app, "Shorn"));
        assert!(!tab_dim(&app, "All"), "All lists h1: it is not dim");
        // Back on the list, the strip is as it was.
        esc_key(&mut app);
        assert!(tab_dim(&app, "All"));
    }
}
