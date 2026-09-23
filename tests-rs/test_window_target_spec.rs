use super::*;

fn make_window(name: &str, id: usize) -> Window {
    Window {
        root: Node::Split { kind: LayoutKind::Horizontal, sizes: vec![], children: vec![] },
        active_path: vec![],
        name: name.to_string(),
        id,
        area: ratatui::layout::Rect::new(0, 0, 120, 30),
        window_size: None,
        activity_flag: false,
        bell_flag: false,
        silence_flag: false,
        last_output_time: std::time::Instant::now(),
        last_seen_version: 0,
        manual_rename: false,
        layout_index: 0,
        pane_mru: vec![],
        zoom_saved: None,
        linked_from: None,
        floating: Vec::new(),
        floating_focus: None,
    }
}

fn app_with_windows(indices: &[usize]) -> AppState {
    let mut app = AppState::new("target-test".to_string());
    for (position, index) in indices.iter().enumerate() {
        app.windows.push(make_window(&format!("window-{}", index), position));
    }
    app.window_indices = indices.to_vec();
    app
}

#[test]
fn parses_absolute_and_relative_window_targets() {
    assert_eq!(parse_window_target_spec("4"), Ok(WindowTargetSpec::Absolute(4)));
    assert_eq!(parse_window_target_spec(":4"), Ok(WindowTargetSpec::Absolute(4)));
    assert_eq!(parse_window_target_spec("session:=4"), Ok(WindowTargetSpec::Absolute(4)));
    assert_eq!(parse_window_target_spec("+1"), Ok(WindowTargetSpec::Relative(1)));
    assert_eq!(parse_window_target_spec(":-2"), Ok(WindowTargetSpec::Relative(-2)));
    assert_eq!(parse_window_target_spec("session:+3"), Ok(WindowTargetSpec::Relative(3)));
    assert_eq!(parse_window_target_spec("+"), Ok(WindowTargetSpec::Relative(1)));
    assert_eq!(parse_window_target_spec("-"), Ok(WindowTargetSpec::Relative(-1)));
}

#[test]
fn rejects_invalid_or_overflowing_window_targets() {
    assert!(parse_window_target_spec("name").is_err());
    assert!(parse_window_target_spec("+0").is_err());
    assert!(parse_window_target_spec("-0").is_err());
    assert!(parse_window_target_spec("999999999999999999999999999999999").is_err());
    assert!(parse_window_target_spec(":1.2").is_err());
}

#[test]
fn existing_window_relative_resolution_wraps_and_skips_gaps() {
    let app = app_with_windows(&[1, 3, 7]);
    assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Relative(-1), 0), Some(2));
    assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Relative(1), 2), Some(0));
    assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Relative(1), 0), Some(1));
    assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Absolute(3), 0), Some(1));
    assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Absolute(2), 0), None);
}

#[test]
fn single_window_relative_swap_target_is_same_window() {
    let app = app_with_windows(&[1]);
    assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Relative(1), 0), Some(0));
    assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Relative(-1), 0), Some(0));
}

#[test]
fn move_relative_uses_display_index_without_wrapping() {
    let mut app = app_with_windows(&[1, 3, 7]);
    app.active_idx = 1;
    assert_eq!(app.move_active_window_to_target(WindowTargetSpec::Relative(2)), Ok(true));
    assert_eq!(app.window_indices, vec![1, 5, 7]);
    assert_eq!(app.windows[app.active_idx].id, 1);

    let before = app.window_indices.clone();
    assert!(app.move_active_window_to_target(WindowTargetSpec::Relative(-6)).is_err());
    assert_eq!(app.window_indices, before);
}

#[test]
fn swap_relative_changes_window_bindings_but_not_display_indices() {
    let mut app = app_with_windows(&[1, 3, 7]);
    app.active_idx = 1;
    assert_eq!(app.swap_window_targets(None, WindowTargetSpec::Relative(1)), Ok(true));
    assert_eq!(app.window_indices, vec![1, 3, 7]);
    assert_eq!(app.windows.iter().map(|window| window.id).collect::<Vec<_>>(), vec![0, 2, 1]);
    assert_eq!(app.active_idx, 1, "swap-window keeps the active display slot");
}

#[test]
fn base_index_and_renumber_option_do_not_change_relative_traversal() {
    for renumber in [false, true] {
        let mut app = app_with_windows(&[0, 4, 9]);
        app.window_base_index = 0;
        app.renumber_windows = renumber;
        assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Relative(-1), 0), Some(2));

        app.rebase_window_indices(1);
        app.window_base_index = 1;
        assert_eq!(app.resolve_existing_window_target(WindowTargetSpec::Relative(-1), 0), Some(2));
    }
}
